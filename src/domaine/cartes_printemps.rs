//! Les règles des cartes du printemps (`docs/conception-cartes/`), sans dépendance au jeu : ce que
//! chaque carte fait à cet instant (`Effets`), le ciel qu'elle impose (`Temps`), le sort d'une culture,
//! et les petites règles des défis. `jeu::cartes_printemps` les branche.

use super::cartes::{CarteEnJeu, CartesMonde, Genre, Voie};
use super::meteo::{Ciel, Hasard, MeteoJour};

// ---------------------------------------------------------------- effets en cours

/// Un fléau en cours, ou qui s'en va.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mal {
    /// Jours écoulés depuis son premier jour.
    pub jours: f32,
    /// 1, 1,5 ou 2 selon le rang.
    pub force: f32,
    /// 1 tant qu'il court ; vaincu, il recule jusqu'à 0 en deux jours.
    pub part: f32,
}

/// Un fléau vaincu met tant de jours à s'effacer.
pub const JOURS_DE_GUERISON: f32 = 2.0;

/// Ce que les cartes du printemps font au monde à cet instant. Recalculé une fois par seconde, lu
/// partout sans relire la main.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Effets {
    pub rouille: Option<Mal>,
    pub crue: Option<Mal>,
    pub ruches: bool,
    /// La force des mises bas difficiles.
    pub mises_bas: Option<f32>,
    /// Les faveurs : `Some(doublée)`.
    pub portees: Option<bool>,
    pub seve: Option<bool>,
    pub etape: Option<bool>,
    pub pluie_douce: Option<bool>,
}

impl Effets {
    /// `jour` : le jour du calendrier, avec sa fraction.
    pub fn de(m: &CartesMonde, jour: f64) -> Effets {
        let active = |id: &str| m.trouver(id).filter(|c| c.en_cours());
        Effets {
            rouille: m.trouver("rouille").and_then(|c| mal(c, jour)),
            crue: m.trouver("crue").and_then(|c| mal(c, jour)),
            ruches: active("ruches").is_some(),
            mises_bas: active("misesbas").map(|c| c.rang().force()),
            portees: m.faveur("portees"),
            seve: m.faveur("seve"),
            etape: m.faveur("etape"),
            pluie_douce: m.faveur("pluiedouce"),
        }
    }
}

fn mal(c: &CarteEnJeu, jour: f64) -> Option<Mal> {
    if !c.commencee {
        return None;
    }
    let part = match c.conjuree {
        None => 1.0,
        // Vaincu avant d'avoir frappé, il ne laisse rien. Le jour de la victoire compte pour une moitié.
        Some(j) if j < c.debut => 0.0,
        Some(j) => 1.0 - (jour - j as f64 - 0.5).max(0.0) as f32 / JOURS_DE_GUERISON,
    };
    (part > 0.0).then(|| Mal { jours: (jour - c.debut as f64).max(0.0) as f32, force: c.rang().force(), part })
}

// ---------------------------------------------------------------- ciel

/// Ce que les cartes imposent au ciel d'un jour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Temps {
    /// La grande crue : il pleut, ou non.
    pub crue: Option<bool>,
    /// La pluie douce ; vrai la nuit.
    pub douce: Option<bool>,
    /// Les gelées tardives : degrés retirés à la nuit.
    pub gelee: f32,
}

/// Degrés sous la normale d'une nuit de gelée, au rang I.
pub const GELEE_TARDIVE: f32 = 6.0;
pub const NUITS_DE_GELEE: usize = 4;
/// Vent moyen d'un jour de crue qui aurait été beau, et vent le plus fort d'une nuit de pluie douce.
const VENT_DE_CRUE: f32 = 15.0;
const VENT_DOUX: f32 = 12.0;

/// La carte agit-elle ce jour-là ? Vaut aussi pour demain, avant son premier jour.
fn agit_le(c: &CarteEnJeu, jour: i64) -> bool {
    c.exposee && !(c.genre().is_some_and(Genre::mal) && c.levee()) && (c.debut..c.fin).contains(&jour)
}

/// Le ciel que les cartes veulent pour ce jour ; `nuit` : le soleil est couché.
pub fn temps(m: &CartesMonde, graine: u64, jour: i64, nuit: bool) -> Temps {
    let agit = |id: &str| m.trouver(id).filter(|c| agit_le(c, jour));
    Temps {
        crue: agit("crue").map(|c| jour_de_pluie(graine, c.debut, jour)),
        douce: agit("pluiedouce").map(|_| nuit),
        gelee: agit("gelees")
            .filter(|c| nuits_de_gelee(graine, c.debut, c.fin).contains(&jour))
            .map_or(0.0, |c| GELEE_TARDIVE * c.rang().force()),
    }
}

impl Temps {
    /// La météo tirée, telle que les cartes la changent. La pluie douce passe en dernier : même sous la
    /// crue, elle ne laisse tomber la pluie que la nuit.
    pub fn appliquer(&self, tiree: MeteoJour) -> MeteoJour {
        let mut m = tiree;
        m.gelee = self.gelee;
        match self.crue {
            Some(true) if !m.ciel.pleut() => {
                m.ciel = Ciel::Depression;
                m.vent_moyen = m.vent_moyen.max(VENT_DE_CRUE);
            }
            Some(false) if m.ciel.pleut() => m.ciel = Ciel::Anticyclone,
            _ => {}
        }
        match self.douce {
            Some(true) => {
                m.ciel = Ciel::Depression;
                m.vent_moyen = m.vent_moyen.min(VENT_DOUX);
            }
            Some(false) if m.ciel.pleut() => m.ciel = Ciel::Anticyclone,
            _ => {}
        }
        m
    }
}

/// `n` nombres différents de 0 à `parmi`, exclu, dans l'ordre.
fn tirer(graine: u64, sel: u64, n: usize, parmi: i64) -> Vec<i64> {
    let mut l: Vec<i64> = (0..parmi.max(0)).collect();
    let mut h = Hasard::new(graine ^ sel.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    h.suivant();
    for i in (1..l.len()).rev() {
        l.swap(i, (h.suivant() % (i as u64 + 1)) as usize);
    }
    l.truncate(n);
    l.sort_unstable();
    l
}

/// Pleut-il ce jour de crue ? Cinq jours par semaine, soit 20 sur 28.
pub fn jour_de_pluie(graine: u64, debut: i64, jour: i64) -> bool {
    let (semaine, k) = ((jour - debut).div_euclid(7), (jour - debut).rem_euclid(7));
    tirer(graine, 0x4352_5545 ^ (debut as u64) << 20 ^ semaine as u64, 5, 7).contains(&k)
}

/// Les quatre nuits de gelée : du neuvième au vingtième jour du printemps, pour que la première
/// s'annonce déjà la veille. Une saison courte les resserre.
pub fn nuits_de_gelee(graine: u64, debut: i64, fin: i64) -> Vec<i64> {
    let fenetre = (fin - debut - 1).clamp(0, 12);
    tirer(graine, 0x4745_4C45 ^ (debut as u64) << 20, NUITS_DE_GELEE, fenetre).into_iter().map(|k| debut + 1 + k).collect()
}

// ---------------------------------------------------------------- cultures

/// Une culture vue par les cartes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Champ {
    /// Champignons, verrues, baies des grottes : rien ne les touche.
    pub cave: bool,
    /// Sur une terre labourée ou paillée ; les autres s'arrêtent sans mourir (canne, buissons).
    pub laboure: bool,
    /// Elle reçoit la lumière du ciel, à la Surface. Une verrière n'arrête pas la rouille.
    pub ciel: bool,
    /// Hauteur du bloc de terre.
    pub y_sol: i32,
    /// Semée du grain ancien.
    pub ancien: bool,
    /// Sa prochaine pousse donnerait une courge, un melon ou des baies.
    pub fruit: bool,
    /// Un nombre de 0 à 1 propre à sa place : le champ ne noircit pas d'un coup.
    pub place: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perte {
    Rouille,
    Crue,
}

impl Perte {
    /// La clé du message de sa mort.
    pub fn cle(self) -> &'static str {
        match self {
            Perte::Rouille => "printemps_mort_rouille",
            Perte::Crue => "printemps_mort_crue",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sort {
    /// Elle pousse, tant de fois plus vite.
    Pousse(f32),
    /// Pas cette fois.
    Refuse,
    /// Aucune abeille n'a visité sa fleur.
    SansAbeille,
    Meurt(Perte),
}

/// Les champs semés noircissent en trois jours.
pub const JOURS_DE_ROUILLE: f32 = 3.0;
/// Ensuite, un semis noir au plus tard en quelques tics (68 s chacun en moyenne).
const CHANCE_DE_NOIRCIR: f32 = 0.25;
/// Sous cette hauteur, la crue change la terre en boue.
pub const NIVEAU_DE_LA_CRUE: i32 = 66;
/// Les racines pourrissent en trois ou quatre jours : une chance par tic aléatoire.
const CHANCE_DE_POURRIR: f32 = 1.0 / 60.0;

/// Le sort d'une culture à un tic. `tirage` : de 0 à 1.
pub fn culture(e: &Effets, c: &Champ, tirage: f32) -> Sort {
    if c.cave {
        return Sort::Pousse(1.0);
    }
    if let Some(m) = e.rouille.filter(|_| c.ciel && !c.ancien) {
        if m.part < 1.0 {
            // Le pays guérit : plus rien ne meurt, la pousse revient peu à peu.
            if tirage < m.part {
                return Sort::Refuse;
            }
        } else {
            let avance = m.jours * m.force / JOURS_DE_ROUILLE;
            let noire = if avance < 1.0 { avance > c.place } else { tirage < CHANCE_DE_NOIRCIR };
            return if noire && c.laboure { Sort::Meurt(Perte::Rouille) } else { Sort::Refuse };
        }
    }
    if let Some(m) = e.crue.filter(|_| c.ciel && c.laboure && c.y_sol < NIVEAU_DE_LA_CRUE) {
        if m.part < 1.0 {
            if tirage < m.part {
                return Sort::Refuse;
            }
        } else {
            return if tirage < CHANCE_DE_POURRIR * m.force { Sort::Meurt(Perte::Crue) } else { Sort::Refuse };
        }
    }
    if e.ruches && c.fruit {
        return Sort::SansAbeille;
    }
    Sort::Pousse(vitesse_de_la_seve(e.seve))
}

/// La sève montante : 20 % plus vite, 40 % doublée.
pub fn vitesse_de_la_seve(seve: Option<bool>) -> f32 {
    match seve {
        None => 1.0,
        Some(false) => 1.2,
        Some(true) => 1.4,
    }
}

/// La chance, à chaque tic aléatoire d'une pousse d'arbre, de lui donner un coup de poudre d'os. Le jeu la
/// fait grandir une fois sur sept, et la poudre réussit à 45 %.
pub fn coup_de_seve(seve: Option<bool>) -> f32 {
    (vitesse_de_la_seve(seve) - 1.0) / 7.0 / 0.45
}

/// Un nombre de 0 à 1 propre à une place du monde.
pub fn part_du_lieu(pos: [i32; 3]) -> f32 {
    let mut h = Hasard::new((pos[0] as u32 as u64) << 32 ^ (pos[2] as u32 as u64) ^ (pos[1] as u32 as u64) << 17);
    h.suivant();
    h.fraction()
}

/// Un sol naturel que la crue change en boue.
pub fn devient_boue(bloc: &str) -> bool {
    matches!(
        bloc,
        "minecraft:grass_block"
            | "minecraft:dirt"
            | "minecraft:coarse_dirt"
            | "minecraft:rooted_dirt"
            | "minecraft:podzol"
            | "minecraft:mycelium"
            | "minecraft:farmland"
            | "minecraft:moss_block"
            | "minecraft:mud"
            | "minecraft:clay"
            | "realistic_survival:mulch"
            | "realistic_survival:manure"
    )
}

/// Ce que la boue retire à la vitesse de marche : 30 %, 45 % et 60 % selon le rang.
pub fn lenteur_de_la_boue(m: &Mal) -> f32 {
    -(0.3 * m.force).min(0.6) * m.part
}

/// Un chemin tassé donne un quart de vitesse en plus.
pub const VITESSE_DU_CHEMIN: f32 = 0.25;

// ---------------------------------------------------------------- bêtes

/// Une étable compte à partir de cette température.
pub const ETABLE_TIEDE: f32 = 10.0;

/// Chance qu'une naissance hors de l'étable échoue : une sur deux, trois sur quatre, toutes.
pub fn chance_d_echec(force: f32) -> f32 {
    (0.5 * force).clamp(0.0, 1.0)
}

/// Points de vie que perd la mère : trois cœurs par force, sans jamais la tuer.
pub fn blessure_de_la_mere(force: f32, vie: f32) -> f32 {
    (6.0 * force).min(vie - 1.0).max(0.0)
}

/// Les portées doubles : une naissance sur quatre, une sur deux.
pub fn chance_de_jumeaux(doublee: bool) -> f32 {
    if doublee { 0.5 } else { 0.25 }
}

// ---------------------------------------------------------------- rhume des foins

pub const RAYON_DES_FLEURS: i32 = 6;
/// Le pollen reste au sol un quart de jour après la pluie, en tics.
pub const APRES_LA_PLUIE: i64 = 6_000;
/// Un coup donné dans la seconde et demie qui suit un éternuement est raté.
pub const COUP_RATE: i64 = 30;
/// Les monstres entendent un éternuement à tant de blocs.
pub const PORTEE_D_UN_ETERNUEMENT: f64 = 16.0;

/// Une fleur dont le pollen vole : l'étiquette `flowers` du jeu, sans celles du Nether et de l'End ni les
/// feuillages. Un pot n'en est pas une.
pub fn fleur(bloc: &str) -> bool {
    let Some(n) = bloc.strip_prefix("minecraft:") else { return false };
    n.ends_with("_tulip")
        || matches!(
            n,
            "dandelion" | "golden_dandelion" | "poppy" | "blue_orchid" | "allium" | "azure_bluet" | "oxeye_daisy" | "cornflower"
                | "lily_of_the_valley" | "torchflower" | "sunflower" | "lilac" | "peony" | "rose_bush" | "pitcher_plant"
                | "pink_petals" | "wildflowers" | "flowering_azalea" | "cactus_flower"
        )
}

/// Tics avant le prochain éternuement : 20 à 45 s, moins aux rangs II et III.
pub fn prochain_eternuement(force: f32, tirage: f32) -> i64 {
    ((20.0 + 25.0 * tirage.clamp(0.0, 1.0)) * 20.0 / force.max(1.0)) as i64
}

// ---------------------------------------------------------------- fièvre des tiques

/// Des herbes assez hautes pour les jambes.
pub fn haute_herbe(bloc: &str) -> bool {
    matches!(bloc, "minecraft:tall_grass" | "minecraft:large_fern" | "minecraft:tall_dry_grass" | "minecraft:bush")
}

/// Chance d'une piqûre par seconde de marche.
pub fn chance_de_piqure(force: f32) -> f32 {
    0.03 * force
}

/// La fièvre tient-elle le joueur, `ecoule` tics après la piqûre ? Deux jours (trois, quatre) de faiblesse,
/// puis un jour de répit, sans fin.
pub fn fievre(ecoule: i64, force: f32) -> bool {
    let malade = (2.0 * force * 24_000.0) as i64;
    ecoule.rem_euclid(malade + 24_000) < malade
}

// ---------------------------------------------------------------- eaux de source

/// Une gourde remplie à une source du défi « La source haute ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Haute,
    Luxuriante,
}

/// Une source haute est au-dessus de cette hauteur.
pub const SOURCE_HAUTE: i32 = 150;

impl Source {
    pub const TOUTES: [Source; 2] = [Source::Haute, Source::Luxuriante];

    pub fn code(self) -> &'static str {
        match self {
            Source::Haute => "haute",
            Source::Luxuriante => "luxuriante",
        }
    }

    pub fn depuis_code(code: &str) -> Option<Source> {
        Source::TOUTES.into_iter().find(|s| s.code() == code)
    }

    pub fn du_lieu(biome: &str, y: i32) -> Option<Source> {
        if biome == "minecraft:lush_caves" {
            Some(Source::Luxuriante)
        } else {
            (y > SOURCE_HAUTE).then_some(Source::Haute)
        }
    }

    pub fn voie(self) -> Voie {
        match self {
            Source::Haute => Voie::A,
            Source::Luxuriante => Voie::B,
        }
    }

    /// La clé de son message et de sa ligne d'infobulle.
    pub fn cle(self) -> &'static str {
        match self {
            Source::Haute => "printemps_source_haute",
            Source::Luxuriante => "printemps_source_luxuriante",
        }
    }
}

// ---------------------------------------------------------------- une nuit tenue

/// Une condition tenue du coucher au lever du soleil : un feu de veille gardé allumé, une nuit en mer.
/// Marche éveillé comme endormi, puisque la nuit sautée passe d'un jour au suivant. Réutilisable par les
/// autres saisons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Veille {
    nuit: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pas {
    Rien,
    Commence,
    Rompue,
    Gagnee,
}

/// La veille commence au plus tard deux heures après le coucher (heure solaire).
const DEBUT_DE_VEILLE: std::ops::Range<f32> = 18.0..20.0;

impl Veille {
    pub fn en_cours(&self) -> bool {
        self.nuit.is_some()
    }

    /// Une seconde de plus. `jour` : le jour du calendrier, qui change au lever ; `heure` : solaire ; `tient` :
    /// la condition, `None` quand on ne sait pas encore.
    pub fn seconde(&mut self, jour: i64, heure: f32, tient: Option<bool>) -> Pas {
        match self.nuit {
            None if tient == Some(true) && DEBUT_DE_VEILLE.contains(&heure) => {
                self.nuit = Some(jour);
                Pas::Commence
            }
            None => Pas::Rien,
            Some(n) if n == jour => {
                if tient == Some(false) {
                    self.nuit = None;
                    return Pas::Rompue;
                }
                Pas::Rien
            }
            Some(n) => {
                self.nuit = None;
                if jour == n + 1 && tient == Some(true) { Pas::Gagnee } else { Pas::Rompue }
            }
        }
    }
}

/// Un feu de veille : au-dessus de cette hauteur, le joueur à moins de tant de blocs.
pub const HAUTEUR_DE_VEILLE: i32 = 160;
pub const PRES_DU_FEU: f32 = 48.0;

/// Les points à sonder autour d'un navire : trois cercles de huit points, jusqu'à 200 blocs.
pub fn points_en_mer(centre: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
    [200.0_f64, 130.0, 60.0].into_iter().flat_map(move |r| {
        (0..8).map(move |k| {
            let a = f64::from(k) * std::f64::consts::FRAC_PI_4;
            [centre[0] + (a.cos() * r).round() as i32, centre[1] + (a.sin() * r).round() as i32]
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domaine::cartes::carte;

    fn main(id: &str, conjurations: u32) -> CartesMonde {
        let mut c = CarteEnJeu::nouvelle(carte(id).unwrap(), 4, 28, conjurations, [const { None }; 4]);
        (c.exposee, c.commencee) = (true, true);
        CartesMonde { en_jeu: vec![c], ..CartesMonde::default() }
    }

    #[test]
    fn un_fleau_vaincu_recule_en_deux_jours() {
        let mut m = main("rouille", 0);
        let debut = m.en_jeu[0].debut;
        let e = |m: &CartesMonde, j: f64| Effets::de(m, debut as f64 + j).rouille;
        assert_eq!(e(&m, 1.5), Some(Mal { jours: 1.5, force: 1.0, part: 1.0 }));
        m.en_jeu[0].conjuree = Some(debut + 4);
        assert_eq!(e(&m, 4.2).unwrap().part, 1.0);
        assert_eq!(e(&m, 5.5).unwrap().part, 0.5);
        assert_eq!(e(&m, 6.6), None);
        // Vaincue avant de frapper, elle ne laisse rien.
        m.en_jeu[0].conjuree = Some(debut - 1);
        assert_eq!(e(&m, 0.1), None);
        m.en_jeu[0].commencee = false;
        assert_eq!(Effets::de(&m, debut as f64), Effets::default());
    }

    #[test]
    fn la_rouille_noircit_les_champs_en_trois_jours() {
        let e = |jours, part| Effets { rouille: Some(Mal { jours, force: 1.0, part }), ..Effets::default() };
        let c = Champ { laboure: true, ciel: true, y_sol: 70, place: 0.5, ..Champ::default() };
        assert_eq!(culture(&e(1.0, 1.0), &c, 0.0), Sort::Refuse);
        assert_eq!(culture(&e(1.6, 1.0), &c, 0.9), Sort::Meurt(Perte::Rouille));
        // Une part du champ chaque jour.
        let noirs = |j| (0..100).filter(|i| matches!(culture(&e(j, 1.0), &Champ { place: *i as f32 / 100.0, ..c }, 0.9), Sort::Meurt(_))).count();
        assert_eq!((noirs(0.0), noirs(1.5)), (0, 50));
        // Un semis tardif noircit aussi ; grottes, Nether et grain ancien sont épargnés.
        assert_eq!(culture(&e(20.0, 1.0), &c, 0.1), Sort::Meurt(Perte::Rouille));
        assert_eq!(culture(&e(20.0, 1.0), &c, 0.9), Sort::Refuse);
        for sain in [Champ { cave: true, ..c }, Champ { ciel: false, ..c }, Champ { ancien: true, ..c }] {
            assert_eq!(culture(&e(20.0, 1.0), &sain, 0.0), Sort::Pousse(1.0));
        }
        // Un buisson s'arrête sans mourir. Le pays guérit sans plus rien tuer.
        assert_eq!(culture(&e(20.0, 1.0), &Champ { laboure: false, ..c }, 0.0), Sort::Refuse);
        assert_eq!(culture(&e(20.0, 0.5), &c, 0.4), Sort::Refuse);
        assert_eq!(culture(&e(20.0, 0.5), &c, 0.6), Sort::Pousse(1.0));
    }

    #[test]
    fn la_crue_ne_noie_que_les_champs_bas() {
        let e = Effets { crue: Some(Mal { jours: 1.0, force: 1.0, part: 1.0 }), ..Effets::default() };
        let c = Champ { laboure: true, ciel: true, y_sol: 65, ..Champ::default() };
        assert_eq!(culture(&e, &c, 0.01), Sort::Meurt(Perte::Crue));
        assert_eq!(culture(&e, &c, 0.5), Sort::Refuse);
        assert_eq!(culture(&e, &Champ { y_sol: 66, ..c }, 0.01), Sort::Pousse(1.0));
        assert_eq!(culture(&e, &Champ { ciel: false, ..c }, 0.01), Sort::Pousse(1.0));
        let m = |force, part| lenteur_de_la_boue(&Mal { jours: 1.0, force, part });
        assert!((m(1.0, 1.0) + 0.3).abs() < 1e-6 && (m(2.0, 1.0) + 0.6).abs() < 1e-6 && (m(1.0, 0.5) + 0.15).abs() < 1e-6);
        assert!(devient_boue("minecraft:grass_block") && !devient_boue("minecraft:dirt_path") && !devient_boue("minecraft:oak_planks"));
    }

    #[test]
    fn sans_abeille_pas_de_fruit_et_la_seve_presse_le_reste() {
        let e = Effets { ruches: true, seve: Some(false), ..Effets::default() };
        let c = Champ { laboure: true, ciel: true, y_sol: 70, ..Champ::default() };
        assert_eq!(culture(&e, &Champ { fruit: true, ..c }, 0.5), Sort::SansAbeille);
        assert_eq!(culture(&e, &c, 0.5), Sort::Pousse(1.2));
        assert_eq!(culture(&Effets { seve: Some(true), ..Effets::default() }, &c, 0.5), Sort::Pousse(1.4));
        assert_eq!(coup_de_seve(None), 0.0);
        // Une fois sur sept, plus 20 %.
        assert!((coup_de_seve(Some(false)) * 0.45 - 0.2 / 7.0).abs() < 1e-6);
    }

    #[test]
    fn la_crue_donne_vingt_jours_de_pluie_sur_vingt_huit() {
        for graine in 0..40 {
            assert_eq!((0..28).filter(|k| jour_de_pluie(graine, 119, 119 + k)).count(), 20);
        }
        let mut m = main("crue", 0);
        let debut = m.en_jeu[0].debut;
        let beau = MeteoJour::default();
        let orage = MeteoJour { ciel: Ciel::Orage, ..beau };
        for j in debut..debut + 21 {
            let t = temps(&m, 5, j, false);
            assert_eq!(t.appliquer(beau).ciel.pleut(), t.crue.unwrap());
            assert_eq!(t.appliquer(orage).ciel.pleut(), t.crue.unwrap());
        }
        assert_eq!(temps(&m, 5, debut - 1, false), Temps::default());
        m.en_jeu[0].conjuree = Some(debut);
        assert_eq!(temps(&m, 5, debut + 1, false), Temps::default());
    }

    #[test]
    fn la_pluie_douce_ne_tombe_que_la_nuit() {
        let m = main("pluiedouce", 0);
        let j = m.en_jeu[0].debut;
        for ciel in [Ciel::Anticyclone, Ciel::Depression, Ciel::Orage, Ciel::Brouillard] {
            let tiree = MeteoJour { ciel, vent_moyen: 40.0, ..MeteoJour::default() };
            assert!(!temps(&m, 1, j, false).appliquer(tiree).ciel.pleut());
            let nuit = temps(&m, 1, j, true).appliquer(tiree);
            assert_eq!((nuit.ciel, nuit.vent_moyen), (Ciel::Depression, VENT_DOUX));
        }
        // Même sous la crue.
        let t = Temps { crue: Some(true), douce: Some(false), gelee: 0.0 };
        assert!(!t.appliquer(MeteoJour::default()).ciel.pleut());
    }

    #[test]
    fn quatre_nuits_de_gelee_entre_le_neuvieme_et_le_vingtieme_jour() {
        for graine in 0..60 {
            let m = main("gelees", 1);
            let c = &m.en_jeu[0];
            let nuits = nuits_de_gelee(graine, c.debut, c.fin);
            assert_eq!(nuits.len(), NUITS_DE_GELEE);
            let printemps = 4 * 28;
            assert!(nuits.iter().all(|n| (printemps + 8..printemps + 20).contains(n)), "{nuits:?}");
            let froides: Vec<i64> = (printemps..printemps + 28).filter(|j| temps(&m, graine, *j, true).gelee > 0.0).collect();
            assert_eq!(froides, nuits);
            // Rang II : moitié plus froid.
            assert_eq!(temps(&m, graine, nuits[0], true).gelee, 9.0);
        }
        // Une saison de trois jours n'a pas quatre nuits à donner.
        assert_eq!(nuits_de_gelee(1, 10, 12), vec![11]);
        assert!(nuits_de_gelee(1, 10, 11).is_empty());
    }

    #[test]
    fn les_mises_bas_blessent_sans_tuer() {
        assert_eq!([1.0, 1.5, 2.0].map(chance_d_echec), [0.5, 0.75, 1.0]);
        assert_eq!(blessure_de_la_mere(1.0, 10.0), 6.0);
        assert_eq!(blessure_de_la_mere(1.0, 4.0), 3.0);
        assert_eq!(blessure_de_la_mere(2.0, 0.5), 0.0);
        assert_eq!([false, true].map(chance_de_jumeaux), [0.25, 0.5]);
    }

    #[test]
    fn la_fievre_laisse_un_jour_sur_trois() {
        let j = 24_000;
        let suite = |f: f32| (0..6).map(|k| fievre(k * j + 10, f)).collect::<Vec<_>>();
        assert_eq!(suite(1.0), [true, true, false, true, true, false]);
        assert_eq!(suite(1.5), [true, true, true, false, true, true]);
        assert!(haute_herbe("minecraft:tall_grass") && !haute_herbe("minecraft:short_grass"));
        assert!(fleur("minecraft:red_tulip") && !fleur("minecraft:potted_poppy") && !fleur("minecraft:cherry_leaves"));
        assert_eq!((prochain_eternuement(1.0, 0.0), prochain_eternuement(1.0, 1.0)), (400, 900));
        assert_eq!(prochain_eternuement(2.0, 0.0), 200);
    }

    #[test]
    fn une_source_se_note_et_se_relit() {
        assert_eq!(Source::du_lieu("minecraft:jagged_peaks", 151), Some(Source::Haute));
        assert_eq!(Source::du_lieu("minecraft:jagged_peaks", 150), None);
        assert_eq!(Source::du_lieu("minecraft:lush_caves", 20), Some(Source::Luxuriante));
        for s in Source::TOUTES {
            assert_eq!(Source::depuis_code(s.code()), Some(s));
        }
    }

    #[test]
    fn une_nuit_se_tient_du_coucher_au_lever() {
        let mut v = Veille::default();
        assert_eq!(v.seconde(3, 17.0, Some(true)), Pas::Rien);
        assert_eq!(v.seconde(3, 18.5, Some(true)), Pas::Commence);
        assert_eq!(v.seconde(3, 2.0, Some(true)), Pas::Rien);
        assert_eq!(v.seconde(4, 6.0, Some(true)), Pas::Gagnee);
        assert_eq!(v.seconde(4, 6.1, Some(true)), Pas::Rien);
        // Dormie d'un trait, la nuit compte ; éteint au matin, le feu perd tout.
        assert_eq!(v.seconde(4, 19.0, Some(true)), Pas::Commence);
        assert_eq!(v.seconde(5, 6.0, Some(false)), Pas::Rompue);
        // Commencée trop tard, ou rompue en route.
        assert_eq!(v.seconde(5, 21.0, Some(true)), Pas::Rien);
        assert_eq!(v.seconde(6, 18.1, Some(true)), Pas::Commence);
        assert_eq!(v.seconde(6, 23.0, None), Pas::Rien);
        assert_eq!(v.seconde(6, 23.1, Some(false)), Pas::Rompue);
        // Un saut du calendrier ne donne rien.
        assert_eq!(v.seconde(6, 18.1, Some(true)), Pas::Commence);
        assert_eq!(v.seconde(9, 6.0, Some(true)), Pas::Rompue);
    }

    #[test]
    fn la_mer_se_sonde_jusqu_a_deux_cents_blocs() {
        let l: Vec<_> = points_en_mer([10, -20]).collect();
        assert_eq!(l.len(), 24);
        assert!(l.contains(&[210, -20]) && l.contains(&[10, 180]));
        assert!((0..200).all(|i| (0.0..1.0).contains(&part_du_lieu([i, 64, -i]))));
    }
}
