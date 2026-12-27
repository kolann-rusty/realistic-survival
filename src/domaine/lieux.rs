//! Les lieux des défis (lot « cartes ») : quel biome ou quelle construction chercher, à quelle
//! distance de la maison, dans quel ordre balayer la carte, et comment dire où c'est. Aucun appel au
//! jeu ici : `jeu::lieux` fait les recherches, une par une.

use super::saisons::Saison;

/// Ce qu'un défi vise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum But {
    /// Nulle part en particulier (une altitude, une mine de sel, un phare chez soi).
    Aucun,
    /// L'un de ces biomes de surface.
    Biome(&'static [&'static str]),
    /// L'un de ces biomes souterrains : la recherche balaie aussi les hauteurs.
    Grotte(&'static [&'static str]),
    /// L'une de ces constructions, identifiant ou étiquette `#`.
    Construction(&'static [&'static str]),
    /// N'importe où, à plus de tant de blocs de la maison.
    Loin(i32),
    /// Le Nether.
    Nether,
}

impl But {
    /// Faut-il chercher ce but sur la carte du monde ?
    pub fn a_chercher(self) -> bool {
        matches!(self, But::Biome(_) | But::Grotte(_) | But::Construction(_))
    }

    /// Un biome (ou une grotte) fait-il l'affaire ?
    pub fn accepte_biome(self, biome: &str) -> bool {
        match self {
            But::Biome(l) | But::Grotte(l) => l.contains(&biome),
            _ => false,
        }
    }

    /// Une construction fait-elle l'affaire ? Une étiquette est jugée sur les noms qu'elle regroupe :
    /// `#minecraft:village` accepte `minecraft:village_taiga`.
    pub fn accepte_construction(self, id: &str) -> bool {
        let But::Construction(l) = self else { return false };
        l.iter().any(|c| match c.strip_prefix('#') {
            Some(e) => id == e || id.strip_prefix(e).is_some_and(|r| r.starts_with('_')),
            None => *c == id,
        })
    }
}

/// Un lieu retenu au tirage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lieu {
    /// Un point du lieu ; la hauteur d'une construction n'est pas connue (0).
    pub pos: [i32; 3],
    /// L'identifiant du biome ou de la construction trouvés.
    pub id: String,
    pub construction: bool,
}

/// Distance d'un défi : jamais plus près, sauf si le défi demande plus loin encore.
pub const DISTANCE_MIN: i32 = 400;
/// Le réglage `[cartes] distance_max` est celui de l'hiver ; les autres saisons vont plus loin, dans
/// ces proportions (2 500 au printemps et en automne, 3 000 en été, pour 1 600).
pub const DISTANCE_MAX_HIVER: i32 = 1600;
pub const DISTANCE_REGLABLE: (i32, i32) = (500, 8000);

/// La distance maximale d'un défi dans la saison, d'après le réglage de l'hiver.
pub fn distance_max(saison: Saison, hiver: i32) -> i32 {
    let hiver = hiver.clamp(DISTANCE_REGLABLE.0, DISTANCE_REGLABLE.1);
    let pour_1600 = match saison {
        Saison::Hiver => 1600,
        Saison::Printemps | Saison::Automne => 2500,
        Saison::Ete => 3000,
    };
    (hiver as i64 * pour_1600 / DISTANCE_MAX_HIVER as i64) as i32
}

/// Les bornes (min, max) de la distance d'un défi qui demande au moins `voulu` blocs (0 : rien).
pub fn bornes(saison: Saison, hiver: i32, voulu: i32) -> (i32, i32) {
    let max = distance_max(saison, hiver);
    // Un réglage très court garde une marche d'approche, sans rendre tout défi impossible.
    (DISTANCE_MIN.min(max / 2).max(voulu), max)
}

/// Distance à plat, en blocs.
pub fn distance(a: [i32; 3], b: [i32; 3]) -> f32 {
    let (dx, dz) = ((a[0] as f64 - b[0] as f64), (a[2] as f64 - b[2] as f64));
    dx.hypot(dz) as f32
}

// ---------------------------------------------------------------- balayage

/// Le côté d'un carreau de recherche de biome, en blocs : un appel au jeu par carreau, assez petit
/// pour ne pas se sentir (289 colonnes en surface).
pub const CARREAU: i32 = 512;
/// L'écart des points de départ d'une recherche de construction.
pub const ECART_CONSTRUCTIONS: i32 = 800;

/// Les centres à balayer autour de l'origine, du plus proche au plus lointain, sans ceux dont la
/// zone est entièrement hors des bornes.
pub fn centres(ecart: i32, min: i32, max: i32) -> Vec<[i32; 2]> {
    let ecart = ecart.max(16);
    // Le coin le plus éloigné d'une zone de côté `ecart`.
    let coin = ecart as f64 * std::f64::consts::FRAC_1_SQRT_2;
    let n = (max as f64 + coin) as i32 / ecart + 1;
    let mut l = Vec::new();
    for x in -n..=n {
        for z in -n..=n {
            let d = ((x as f64).hypot(z as f64)) * ecart as f64;
            if d - coin <= max as f64 && d + coin >= min as f64 {
                l.push([x * ecart, z * ecart]);
            }
        }
    }
    l.sort_by_key(|c| ((c[0] as i64).pow(2) + (c[1] as i64).pow(2), c[0], c[1]));
    l
}

/// L'écart de la grille où le jeu place une construction, en chunks : un appel cherche par anneaux
/// de cette grille. Une construction sans écart connu prend celui des villages.
pub fn grille(construction: &str) -> i32 {
    let nom = construction.trim_start_matches('#').trim_start_matches("minecraft:");
    match nom {
        "mineshaft" | "buried_treasure" => 1,
        n if n.starts_with("shipwreck") || n == "ancient_city" => 24,
        "desert_pyramid" | "jungle_pyramid" | "igloo" | "swamp_hut" | "monument" | "pillager_outpost" => 32,
        n if n.starts_with("ruined_portal") => 40,
        _ => 34,
    }
}

/// Le rayon d'un appel, en anneaux de la grille, pour couvrir une zone de `ecart` blocs.
pub fn anneaux(construction: &str, ecart: i32) -> i32 {
    let cellule = grille(construction) * 16;
    ((ecart / 2 + cellule - 1) / cellule).clamp(1, 100)
}

/// Garde le meilleur des deux lieux : le plus proche, dans les bornes.
pub fn meilleur(origine: [i32; 3], min: i32, max: i32, avant: Option<Lieu>, trouve: Option<Lieu>) -> Option<Lieu> {
    let dans = |l: &Lieu| (min as f32..=max as f32).contains(&distance(origine, l.pos));
    match (avant, trouve.filter(dans)) {
        (Some(a), Some(b)) => Some(if distance(origine, b.pos) < distance(origine, a.pos) { b } else { a }),
        (a, b) => a.or(b),
    }
}

// ---------------------------------------------------------------- dire où

/// Les huit directions, dans l'ordre des clés `cartes_dir_*`.
pub const DIRECTIONS: [&str; 8] = ["nord", "nord_est", "est", "sud_est", "sud", "sud_ouest", "ouest", "nord_ouest"];

/// La direction de `vers` vue de `de` : 0 au nord (z qui décroît), puis dans le sens de l'horloge.
/// Le lot « retour » a la sienne (`domaine::retour::cap`) : n'en garder qu'une à l'assemblage.
pub fn direction(de: [i32; 3], vers: [i32; 3]) -> u8 {
    let (dx, dz) = (vers[0] as f64 - de[0] as f64, vers[2] as f64 - de[2] as f64);
    if dx == 0.0 && dz == 0.0 {
        return 0;
    }
    let tour = dx.atan2(-dz).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    ((tour * 8.0).round() as i64).rem_euclid(8) as u8
}

/// Ce qu'on parcourt à pied en une minute de jour clair, sans courir.
const BLOCS_PAR_MINUTE: f32 = 4.317 * 60.0;

/// Demi-journées de marche, arrondies à la plus proche, une au moins. Le terrain réel compte double
/// (« compter la moitié », cahier des cartes).
pub fn demi_journees(blocs: f32, minutes_de_jour: f32) -> u32 {
    let par_jour = BLOCS_PAR_MINUTE * minutes_de_jour.max(1.0) / 2.0;
    ((blocs.max(0.0) / par_jour * 2.0).round() as u32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_distance_suit_la_saison_et_le_reglage() {
        assert_eq!(distance_max(Saison::Hiver, 1600), 1600);
        assert_eq!(distance_max(Saison::Printemps, 1600), 2500);
        assert_eq!(distance_max(Saison::Automne, 1600), 2500);
        assert_eq!(distance_max(Saison::Ete, 1600), 3000);
        assert_eq!(distance_max(Saison::Ete, 800), 1500);
        assert_eq!(distance_max(Saison::Hiver, 1), 500, "borné");
        assert_eq!(bornes(Saison::Hiver, 1600, 0), (400, 1600));
        assert_eq!(bornes(Saison::Hiver, 1600, 800), (800, 1600));
        assert_eq!(bornes(Saison::Hiver, 500, 0), (250, 500));
    }

    #[test]
    fn le_balayage_part_du_plus_proche_et_couvre_tout() {
        for (ecart, max) in [(CARREAU, 1600), (CARREAU, 3000), (ECART_CONSTRUCTIONS, 2500)] {
            let l = centres(ecart, 400, max);
            let d = |c: &[i32; 2]| (c[0] as f64).hypot(c[1] as f64);
            assert!(l.windows(2).all(|w| d(&w[0]) <= d(&w[1])));
            // Tout point entre les bornes est dans la zone d'un centre.
            for a in 0..64 {
                let a = a as f64 / 64.0 * std::f64::consts::TAU;
                for r in [400.0, 900.0, max as f64] {
                    let p = [a.cos() * r, a.sin() * r];
                    let demi = ecart as f64 / 2.0 + 1.0;
                    assert!(
                        l.iter().any(|c| (c[0] as f64 - p[0]).abs() <= demi && (c[1] as f64 - p[1]).abs() <= demi),
                        "{p:?} oublié ({ecart}, {max})"
                    );
                }
            }
        }
        assert!(centres(CARREAU, 400, 3000).len() < 200, "un nombre d'appels tenu");
        // Une zone entière sous le minimum ne se cherche pas.
        assert!(!centres(CARREAU, 800, 1600).contains(&[0, 0]));
    }

    #[test]
    fn les_anneaux_couvrent_la_zone_sans_exploser() {
        assert_eq!(anneaux("minecraft:igloo", ECART_CONSTRUCTIONS), 1);
        assert_eq!(anneaux("#minecraft:shipwreck", ECART_CONSTRUCTIONS), 2);
        assert_eq!(anneaux("#minecraft:mineshaft", ECART_CONSTRUCTIONS), 25);
        assert_eq!(grille("mod:tour"), 34);
    }

    #[test]
    fn le_plus_proche_dans_les_bornes_gagne() {
        let l = |x: i32| Some(Lieu { pos: [x, 0, 0], id: "x".into(), construction: true });
        let o = [0, 64, 0];
        assert_eq!(meilleur(o, 400, 1600, None, l(300)), None);
        assert_eq!(meilleur(o, 400, 1600, None, l(1700)), None);
        assert_eq!(meilleur(o, 400, 1600, l(900), l(500)), l(500));
        assert_eq!(meilleur(o, 400, 1600, l(900), l(1200)), l(900));
        assert_eq!(meilleur(o, 400, 1600, l(900), None), l(900));
    }

    #[test]
    fn les_directions_et_la_marche_se_lisent() {
        let o = [0, 0, 0];
        for (vers, d) in [
            ([0, 0, -10], "nord"),
            ([10, 0, -10], "nord_est"),
            ([10, 0, 0], "est"),
            ([10, 0, 10], "sud_est"),
            ([0, 0, 10], "sud"),
            ([-10, 0, 10], "sud_ouest"),
            ([-10, 0, 0], "ouest"),
            ([-10, 0, -10], "nord_ouest"),
            ([-1, 0, -100], "nord"),
        ] {
            assert_eq!(DIRECTIONS[direction(o, vers) as usize], d);
        }
        assert_eq!(direction(o, o), 0);
        // Hiver, 7 min de jour clair : 1 813 blocs en ligne droite, la moitié en terrain réel.
        assert_eq!(demi_journees(900.0, 7.0), 2, "un jour de marche");
        assert_eq!(demi_journees(1400.0, 7.0), 3, "un jour et demi");
        assert_eq!(demi_journees(10.0, 7.0), 1);
    }

    #[test]
    fn une_etiquette_accepte_ses_membres() {
        let village = But::Construction(&["#minecraft:village"]);
        assert!(village.accepte_construction("minecraft:village_taiga"));
        assert!(village.accepte_construction("minecraft:village"));
        assert!(!village.accepte_construction("minecraft:villager"));
        assert!(!But::Construction(&["minecraft:village_taiga"]).accepte_construction("minecraft:village_plains"));
        assert!(But::Grotte(&["minecraft:ice_caves"]).accepte_biome("minecraft:ice_caves"));
        assert!(!But::Aucun.accepte_biome("minecraft:plains"));
    }
}
