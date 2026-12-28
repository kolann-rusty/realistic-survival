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

pub use super::retour::distance;

// ---------------------------------------------------------------- balayage

/// Le côté d'un carreau de recherche de biome, en blocs : un appel au jeu par carreau, assez petit
/// pour ne pas se sentir (289 colonnes en surface).
pub const CARREAU: i32 = 512;
/// L'écart des points de départ d'une recherche de construction.
pub const ECART_CONSTRUCTIONS: i32 = 800;

/// Un appel au jeu plus long que cela, en millisecondes, se sent : la recherche souffle après lui.
pub const APPEL_LENT_MS: f32 = 10.0;
/// La plus longue pause entre deux appels, en tics.
pub const PAUSE_MAX: i64 = 60;

/// Combien de tics attendre après un tic de recherche : une construction coûte cher, une seule toutes les cinq tics ; après
/// un appel lent, un tic pour deux millisecondes prises.
pub fn pause_apres(construction: bool, ms: f32) -> i64 {
    let base = if construction { 5 } else { 1 };
    if ms > APPEL_LENT_MS { ((ms / 2.0).ceil() as i64).clamp(base, PAUSE_MAX) } else { base }
}

/// Ce qu'une recherche a coûté, pour le journal.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cout {
    pub appels: u32,
    pub ms: f32,
    /// L'appel le plus long, et ce qu'il cherchait.
    pub plus_long: f32,
    pub quoi: String,
}

impl Cout {
    pub fn noter(&mut self, quoi: &str, ms: f32) {
        self.appels += 1;
        self.ms += ms;
        if ms > self.plus_long {
            (self.plus_long, self.quoi) = (ms, quoi.to_string());
        }
    }
}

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

/// Autour du joueur, un coffre se cherche à tant de blocs à plat et de haut en bas.
const FOUILLE_A_PLAT: i32 = 48;
const FOUILLE_EN_HAUTEUR: i32 = 32;
/// Plus bas, jusqu'à la cave d'un igloo (33 blocs sous sa neige, davantage en montagne), de moins loin à plat.
const CAVE_A_PLAT: i32 = 32;
const CAVE_PROFONDE: i32 = 64;

/// Une zone de recherche, coin bas et coin haut compris.
pub type Zone = ([i32; 3], [i32; 3]);

/// Où chercher un coffre jamais ouvert autour du joueur : près de lui, puis sous lui, à deux passages différents.
pub fn zones_des_coffres(p: [i32; 3]) -> [Zone; 2] {
    let (r, h, c) = (FOUILLE_A_PLAT, FOUILLE_EN_HAUTEUR, CAVE_A_PLAT);
    [
        ([p[0] - r, p[1] - h, p[2] - r], [p[0] + r, p[1] + h, p[2] + r]),
        ([p[0] - c, p[1] - CAVE_PROFONDE, p[2] - c], [p[0] + c, p[1] - h - 1, p[2] + c]),
    ]
}

// ---------------------------------------------------------------- dire où

/// Les huit directions, dans l'ordre des clés `cartes_dir_*`.
pub const DIRECTIONS: [&str; 8] = ["nord", "nord_est", "est", "sud_est", "sud", "sud_ouest", "ouest", "nord_ouest"];

/// La direction de `vers` vue de `de` (`retour::cap`), en rang de `DIRECTIONS` : 0 au nord, puis dans le sens de
/// l'horloge.
pub fn direction(de: [i32; 3], vers: [i32; 3]) -> u8 {
    super::retour::cap(de, vers) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_recherche_souffle_apres_un_appel_lent() {
        assert_eq!((pause_apres(false, 0.4), pause_apres(true, 0.4), pause_apres(true, 10.0)), (1, 5, 5));
        assert_eq!((pause_apres(false, 12.0), pause_apres(true, 72.0)), (6, 36));
        assert_eq!(pause_apres(true, 5_000.0), PAUSE_MAX);
        let mut c = Cout::default();
        for (quoi, ms) in [("igloo", 3.0), ("village", 72.0), ("igloo", 1.0)] {
            c.noter(quoi, ms);
        }
        assert_eq!((c.appels, c.ms, c.plus_long, c.quoi.as_str()), (3, 76.0, 72.0, "village"));
    }

    #[test]
    fn la_cave_d_un_igloo_se_fouille_au_second_passage() {
        let dans = |z: Zone, p: [i32; 3]| (0..3).all(|a| (z.0[a]..=z.1[a]).contains(&p[a]));
        // L'igloo du troisième essai : le sol à Y 70, le coffre à Y 37.
        let [pres, dessous] = zones_des_coffres([-204, 70, 1660]);
        let coffre = [-204, 37, 1667];
        assert!(!dans(pres, coffre) && dans(dessous, coffre));
        assert_eq!(dessous.1[1] + 1, pres.0[1], "rien entre les deux");
        // Le second passage regarde moins de place que le premier.
        let place = |z: Zone| (0..3).map(|a| i64::from(z.1[a] - z.0[a] + 1)).product::<i64>();
        assert!(place(dessous) < place(pres));
    }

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
    fn les_directions_se_lisent() {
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
