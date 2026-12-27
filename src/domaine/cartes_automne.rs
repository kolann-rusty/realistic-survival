//! Les règles des cartes de l'automne (`docs/conception-cartes/`), sans dépendance au jeu : la raideur
//! d'un joueur mouillé, le compte des jours sans lumière, la densité de la brume, les dates des trois
//! grandes tempêtes, ce que mangent les rats et ce que gâte la moisissure, les arbres malades, les nuits
//! des pillards, les quatre faveurs. Les effets, les gestes et les défis sont dans `jeu::cartes_automne`.

use std::collections::{HashSet, VecDeque};

use super::conservation::{self, Famille as Vivre};
use super::meteo::Hasard;
use super::saisons::Famille;
use super::vent::Tempete;

/// Un nombre fini et positif, sinon 0.
fn sain(v: f32) -> f32 {
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

// ---------------------------------------------------------------- les rhumatismes

/// Au-dessus de cette part de mouillure, les articulations se raidissent.
pub const MOUILLURE_RAIDE: f32 = 0.40;
/// Part de la vitesse de minage perdue au rang I ; jamais plus que `RAIDEUR_MAX`.
pub const RAIDEUR: f32 = 0.20;
pub const RAIDEUR_MAX: f32 = 0.60;

/// La part de vitesse de minage que perd un joueur mouillé à `mouillure` (0 à 1) ; `None` : il est
/// assez sec.
pub fn raideur(mouillure: f32, force: f32) -> Option<f32> {
    (mouillure.is_finite() && mouillure > MOUILLURE_RAIDE).then(|| (RAIDEUR * sain(force)).min(RAIDEUR_MAX))
}

/// L'étuve : les secondes d'affilée passées au Nether sans coup de chaleur.
pub fn etuve(secondes: u32, au_nether: bool, coup_de_chaleur: bool) -> u32 {
    if au_nether && !coup_de_chaleur { secondes.saturating_add(1) } else { 0 }
}

// ---------------------------------------------------------------- le mal du noir

/// La lumière du ciel (0 à 15) à partir de laquelle on est au jour.
pub const LUMIERE_DU_JOUR: i32 = 12;
/// Secondes de jour qu'il faut dans une journée, au rang I.
pub const LUMIERE_PAR_JOUR: f32 = 120.0;
/// Jours sombres de suite avant que le mal ne prenne.
pub const JOURS_SOMBRES: u32 = 2;
/// Une journée où le joueur a passé moins de temps en jeu ne compte pas.
pub const PRESENCE_MIN: u32 = 240;

/// Secondes de jour à prendre dans une journée selon le rang : 2, 3 ou 4 min.
pub fn lumiere_voulue(force: f32) -> u32 {
    (LUMIERE_PAR_JOUR * sain(force).max(1.0)) as u32
}

/// Il fait jour à l'heure solaire `heure` (6 h au lever, 18 h au coucher).
pub fn plein_jour(heure: f32) -> bool {
    heure.is_finite() && (6.5..17.5).contains(&heure)
}

/// Ce que le jour a donné à un joueur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Noir {
    /// Le jour du calendrier compté.
    pub jour: i64,
    /// Secondes de lumière du jour reçues ce jour-là.
    pub lumiere: u32,
    /// Secondes passées en jeu ce jour-là.
    pub presence: u32,
    /// Jours sombres de suite, celui-ci non compris.
    pub sombres: u32,
    /// Le jour de la dernière aube vue de haut, et du dernier mât planté : une fois par jour, même après une
    /// reconnexion.
    pub aube: Option<i64>,
    pub mat: Option<i64>,
}

impl Noir {
    /// L'aube de ce jour compte-t-elle ? Une seule fois.
    pub fn compter_l_aube(&mut self, jour: i64) -> bool {
        self.aube.replace(jour) != Some(jour)
    }

    /// Le mât de ce jour, de même.
    pub fn compter_le_mat(&mut self, jour: i64) -> bool {
        self.mat.replace(jour) != Some(jour)
    }

    /// Une seconde de plus, le jour `jour`, à la lumière ou non.
    pub fn seconde(&mut self, jour: i64, a_la_lumiere: bool, voulue: u32) {
        if jour != self.jour {
            if self.presence >= PRESENCE_MIN {
                self.sombres = if self.lumiere < voulue { self.sombres.saturating_add(1) } else { 0 };
            }
            // Le calendrier a sauté : ces jours-là, on ne sait pas ce que le joueur a vu.
            if !(1..=2).contains(&jour.saturating_sub(self.jour)) {
                self.sombres = 0;
            }
            *self = Noir { jour, lumiere: 0, presence: 0, ..*self };
        }
        self.presence = self.presence.saturating_add(1);
        self.lumiere = self.lumiere.saturating_add(u32::from(a_la_lumiere));
    }

    /// Le mal tient-il ce joueur ? Il cède dès que la journée lui a donné sa part de lumière.
    pub fn atteint(&self, voulue: u32) -> bool {
        self.sombres >= JOURS_SOMBRES && self.lumiere < voulue
    }
}

/// La hauteur d'où l'on voit le soleil se lever au-dessus des nuages.
pub const HAUTEUR_DE_L_AUBE: i32 = 200;
/// Secondes à passer là-haut pendant le lever.
pub const SECONDES_D_AUBE: u32 = 8;

/// Les baies lumineuses éclairent la chambre jusqu'à tant de blocs du lit.
pub const BAIES_PRES_DU_LIT: i32 = 8;

/// Ce point est-il dans la chambre, autour du lit ?
pub fn dans_la_chambre(lit: [i32; 3], p: [i32; 3]) -> bool {
    super::lieux::distance(lit, p) <= BAIES_PRES_DU_LIT as f32 && (lit[1] - p[1]).abs() <= BAIES_PRES_DU_LIT
}

/// L'heure solaire `heure` est-elle celle du lever ? Une demi-heure, vingt-cinq secondes de jeu environ.
pub fn aube(heure: f32) -> bool {
    heure.is_finite() && (6.0..6.5).contains(&heure)
}

// ---------------------------------------------------------------- la brume

/// Ce que l'on voit dans la brume au rang I, en blocs.
pub const VUE_DANS_LA_BRUME: f32 = 32.0;
/// Sous ce vent, en km/h, la brume tient toute la journée ; à `VENT_QUI_DISSIPE`, elle n'est plus là.
pub const TEMPS_CALME: f32 = 10.0;
pub const VENT_QUI_DISSIPE: f32 = 25.0;
/// Une lanterne à moins de tant de blocs perce la brume : on voit deux fois plus loin.
pub const PORTEE_DES_LANTERNES: i32 = 8;

fn part(v: f32, bas: f32, haut: f32) -> f32 {
    ((v - bas) / (haut - bas)).clamp(0.0, 1.0)
}

/// L'épaisseur de la brume, de 0 à 1, à l'heure solaire `heure` par un vent de `vent` km/h : du soir au
/// matin, et toute la journée par temps calme ; le vent la chasse.
pub fn epaisseur(heure: f32, vent: f32) -> f32 {
    if !heure.is_finite() || !vent.is_finite() {
        return 0.0;
    }
    let h = heure.rem_euclid(24.0);
    let nuit = if h >= 12.0 { part(h, 17.0, 18.5) } else { 1.0 - part(h, 6.5, 8.0) };
    let calme = 1.0 - part(vent, TEMPS_CALME, TEMPS_CALME + 4.0);
    nuit.max(calme) * (1.0 - part(vent, VENT_QUI_DISSIPE - 7.0, VENT_QUI_DISSIPE))
}

/// Jusqu'où l'on voit, en blocs, selon le rang et une lanterne proche.
pub fn vue_dans_la_brume(force: f32, lanterne: bool) -> f32 {
    VUE_DANS_LA_BRUME / sain(force).max(1.0) * if lanterne { 2.0 } else { 1.0 }
}

/// Une distance de brouillard du jeu, `fin`, ramenée à `vue` selon l'épaisseur : jamais plus loin
/// qu'avant, et sans saut quand la brume tombe.
pub fn fin_du_brouillard(fin: f32, vue: f32, epaisseur: f32) -> f32 {
    if !fin.is_finite() || fin <= vue || vue <= 0.0 || !epaisseur.is_finite() {
        return fin;
    }
    fin * (vue / fin).powf(epaisseur.clamp(0.0, 1.0))
}

/// Un phare : son feu brûle au-dessus de cette hauteur, et d'au moins `AU_DESSUS_DES_TOITS` blocs plus
/// haut que le sol de la maison.
pub const HAUTEUR_DU_PHARE: i32 = 100;
pub const AU_DESSUS_DES_TOITS: i32 = 10;
/// Au-delà, en blocs à plat, on ne le voit plus de chez soi.
pub const PORTEE_DU_PHARE: f32 = 160.0;

/// Ce qui manque à un feu pour faire un phare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phare {
    Bon,
    TropBas,
    TropLoin,
    Cache,
}

/// Juge un feu : sa hauteur, le sol de la maison, la distance à plat, et si la vue est libre.
pub fn phare(y: i32, sol: i32, distance: f32, vue_libre: bool) -> Phare {
    if y <= HAUTEUR_DU_PHARE || y < sol.saturating_add(AU_DESSUS_DES_TOITS) {
        Phare::TropBas
    } else if !distance.is_finite() || distance > PORTEE_DU_PHARE {
        Phare::TropLoin
    } else if vue_libre {
        Phare::Bon
    } else {
        Phare::Cache
    }
}

// ---------------------------------------------------------------- les grandes tempêtes

pub const TEMPETES: usize = 3;
/// Le vent le plus faible d'une grande tempête à son plus fort, en km/h, et l'écart entre deux tirages.
pub const VENT_DES_TEMPETES: f32 = 130.0;
const ECART_DE_VENT: f32 = 30.0;
/// Une grande tempête souffle six heures de jour.
const DUREE: f32 = 0.25;
/// Le stress d'une bête laissée dehors, par tempête, au rang I.
pub const STRESS_D_UNE_TEMPETE: f32 = 20.0;
/// Elles s'annoncent tant de jours avant.
pub const ANNONCE: i64 = 2;
/// La bannière du mât : au-dessus de cette hauteur, par ce vent au moins.
pub const HAUTEUR_DU_MAT: i32 = 160;
pub const VENT_DU_MAT: f32 = 60.0;

/// Les trois dates, du premier jour d'effet `debut` à la fin de la carte `fin` (non comprise), les mêmes
/// pour la même graine : des jours de pluie d'abord (`pluvieux`), pour que le ciel aille avec le vent, le
/// plus espacés possible.
pub fn dates_des_tempetes(graine: u64, debut: i64, fin: i64, pluvieux: &dyn Fn(i64) -> bool) -> Vec<i64> {
    let mut h = Hasard::new(graine ^ (debut as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x0047_414C_4553);
    let n = fin.saturating_sub(debut).clamp(0, 400);
    let mut jours: Vec<i64> = (0..n).map(|k| debut + k).collect();
    for i in (1..jours.len()).rev() {
        jours.swap(i, (h.suivant() % (i as u64 + 1)) as usize);
    }
    let large = n / 6 + 1;
    // Les jours de pluie bien espacés, puis moins ; les jours secs seulement s'il en manque.
    let tours = (2..=large).rev().map(|e| (true, e)).chain((1..=large).rev().map(|e| (false, e)));
    let mut choisis: Vec<i64> = Vec::new();
    for (de_pluie, ecart) in tours {
        for &j in jours.iter().filter(|j| !de_pluie || pluvieux(**j)) {
            if choisis.len() < TEMPETES && choisis.iter().all(|c| (c - j).abs() >= ecart) {
                choisis.push(j);
            }
        }
    }
    choisis.sort_unstable();
    choisis
}

/// La grande tempête d'un jour tiré : elle se lève dans la matinée, jamais sous 130 km/h.
pub fn grande_tempete(graine: u64, jour: i64, force: f32) -> Tempete {
    let mut h = Hasard::new(graine ^ (jour as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ 0x4D41_5453);
    h.suivant();
    let pic = VENT_DES_TEMPETES + ECART_DE_VENT * (sain(force).clamp(1.0, 2.0) - 1.0) + ECART_DE_VENT * h.fraction();
    let debut = h.entre(0.05, 0.20);
    Tempete { pic: pic.min(super::vent::TEMPETE_MAX_KMH), debut, fin: debut + DUREE }
}

// ---------------------------------------------------------------- réserves : la moisissure et les rats

/// Ce qu'un rangement voit d'une case voisine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// L'air libre : la pièce est ouverte.
    Ciel,
    Air,
    /// Une grille d'aération.
    Grille,
    Paroi,
}

/// La pièce où se tient un coffre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Dehors, dans une grotte, ou sans porte fermée.
    Ouverte,
    /// Close ; `grille` : elle a une grille d'aération.
    Close { grille: bool },
}

pub const AUTOUR: [[i32; 3]; 6] = [[0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0]];

fn pas(p: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    [p[0].saturating_add(d[0]), p[1].saturating_add(d[1]), p[2].saturating_add(d[2])]
}

/// La pièce autour du coffre en `coffre`, par remplissage d'air sur `limite` cases au plus ; au-delà,
/// c'est un lieu ouvert.
pub fn piece_du_coffre(coffre: [i32; 3], limite: usize, lire: &mut dyn FnMut([i32; 3]) -> Case) -> Piece {
    let mut vus = HashSet::from([coffre]);
    let mut file = VecDeque::from([coffre]);
    let mut grille = false;
    while let Some(p) = file.pop_front() {
        for d in AUTOUR {
            let q = pas(p, d);
            if !vus.insert(q) {
                continue;
            }
            match lire(q) {
                Case::Ciel => return Piece::Ouverte,
                Case::Grille => grille = true,
                Case::Paroi => {}
                Case::Air => file.push_back(q),
            }
        }
        if vus.len() > limite {
            return Piece::Ouverte;
        }
    }
    Piece::Close { grille }
}

/// Le pain, le grain et la farine : ce que la moisissure et les rats prennent.
pub fn est_du_grain(id: &str) -> bool {
    matches!(conservation::duree(id), Some((Vivre::Grain | Vivre::Pain, _)))
}

/// Sous cet air (%), une pièce est mal aérée même avec sa grille.
pub const AIR_SAIN: f32 = 90.0;

/// La moisissure prend-elle dans cette pièce ? `air` : sa qualité, si elle est connue.
pub fn mal_aeree(piece: Piece, air: Option<f32>) -> bool {
    match piece {
        Piece::Ouverte => false,
        Piece::Close { grille } => !grille || air.is_some_and(|a| a < AIR_SAIN),
    }
}

/// Combien de fois plus vite le grain s'y gâte : 2, 2,5 ou 3 selon le rang.
pub fn vitesse_de_la_moisissure(force: f32) -> f32 {
    1.0 + sain(force).max(1.0)
}

/// La part du grain que les rats mangent par nuit dans un coffre exposé.
pub const PART_DES_RATS: f32 = 0.05;
/// Un chat apprivoisé à moins de tant de blocs garde un coffre.
pub const GARDE_DU_CHAT: f64 = 16.0;

/// Le sol où les rats passent : la terre et ce qui y ressemble. La pierre, le bois et le reste les
/// arrêtent.
pub fn sol_de_terre(bloc: &str) -> bool {
    let nom = bloc.rsplit(':').next().unwrap_or(bloc);
    matches!(
        nom,
        "dirt" | "grass_block" | "coarse_dirt" | "rooted_dirt" | "podzol" | "mycelium" | "mud" | "farmland" | "dirt_path"
            | "sand" | "red_sand" | "gravel" | "clay" | "moss_block" | "pale_moss_block" | "mulch" | "manure" | "snow_block"
            | "soul_soil" | "soul_sand"
    )
}

/// Pourquoi un coffre est exposé aux rats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expose {
    SolDeTerre,
    SansPorte,
}

pub fn expose_aux_rats(sol: &str, piece: Piece) -> Option<Expose> {
    if sol_de_terre(sol) {
        Some(Expose::SolDeTerre)
    } else {
        (piece == Piece::Ouverte).then_some(Expose::SansPorte)
    }
}

/// Ce que les rats mangent en une nuit sur `n` grains et pains : 5 % au rang I, arrondis ; un au moins dès
/// huit.
pub fn part_des_rats(n: u32, force: f32) -> u32 {
    let part = (n as f32 * PART_DES_RATS * sain(force).max(1.0)).round() as u32;
    part.max(u32::from(n >= 8)).min(n)
}

// ---------------------------------------------------------------- le mal du bois


/// Le champignon ronge les arbres du pays : climats tempéré et froid, et les rives, plages et îles qu'Horizon range
/// avec l'océan. Ceux des pays chauds restent sains.
pub fn climat_malade(famille: Famille) -> bool {
    matches!(famille, Famille::Temperee | Famille::Froide | Famille::Ocean)
}

/// Ce qu'un arbre laisse voir d'une case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tronc {
    Buche,
    /// Un feuillage qui a poussé, et non posé par un joueur.
    Feuille,
    /// Une bûche malade coupée à l'instant était là.
    Coupee,
    Autre,
}

/// Bûches lues au plus, et feuilles qu'il faut voir, pour dire qu'un tronc est celui d'un arbre.
const BUCHES_LUES: usize = 160;
const FEUILLES: u32 = 4;

/// La bûche qui était en `depart` tenait-elle à un arbre qui a poussé là ? Elle touche, de bûche en bûche,
/// un feuillage naturel, ou une bûche du même arbre coupée juste avant.
pub fn arbre_du_pays(depart: [i32; 3], lire: &mut dyn FnMut([i32; 3]) -> Tronc) -> bool {
    let mut vus = HashSet::from([depart]);
    let mut file = VecDeque::from([depart]);
    let (mut buches, mut feuilles) = (0, 0);
    while let Some(p) = file.pop_front() {
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let q = pas(p, [dx, dy, dz]);
                    if !vus.insert(q) {
                        continue;
                    }
                    match lire(q) {
                        Tronc::Coupee => return true,
                        Tronc::Feuille => {
                            feuilles += 1;
                            if feuilles >= FEUILLES {
                                return true;
                            }
                        }
                        Tronc::Buche if buches < BUCHES_LUES => {
                            buches += 1;
                            file.push_back(q);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    false
}

/// Pendant que la souche mère brûle : des araignées toutes les tant de secondes, tant à la fois.
pub const ENTRE_ARAIGNEES: u32 = 25;
pub const ARAIGNEES_MAX: usize = 5;
/// Le joueur garde le feu s'il en est à moins de tant de blocs.
pub const GARDE_DU_FEU: f64 = 24.0;

/// Les araignées qui sortent à la seconde `s` du feu, `presentes` rôdant déjà.
pub fn araignees(s: u32, presentes: usize) -> usize {
    if s % ENTRE_ARAIGNEES != 5 { 0 } else { ARAIGNEES_MAX.saturating_sub(presentes).min(2) }
}

// ---------------------------------------------------------------- les pillards

/// Tous les cinq jours, une patrouille.
pub const ENTRE_PATROUILLES: i64 = 5;
/// Les heures solaires du cor (la veille) et du départ de la patrouille.
pub const HEURE_DU_COR: f32 = 16.0;
pub const HEURE_DES_PILLARDS: f32 = 18.0;
/// Le joueur est « présent » à moins de tant de blocs de chez lui.
pub const REGION: f32 = 96.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soir {
    Calme,
    /// Le cor sonne : ils viendront demain.
    Cor,
    Patrouille,
}

/// Le soir du jour `jour`, la carte ayant commencé le jour `debut` : le cor sonne ce premier jour, la
/// patrouille vient le lendemain, puis tous les cinq jours.
pub fn soir_des_pillards(jour: i64, debut: i64) -> Soir {
    if jour < debut {
        return Soir::Calme;
    }
    match (jour - debut).rem_euclid(ENTRE_PATROUILLES) {
        0 => Soir::Cor,
        1 => Soir::Patrouille,
        _ => Soir::Calme,
    }
}

/// Jours avant la prochaine patrouille ; 0 : ce soir.
pub fn prochaine_patrouille(jour: i64, debut: i64) -> i64 {
    if jour <= debut { debut + 1 - jour } else { (1 - (jour - debut)).rem_euclid(ENTRE_PATROUILLES) }
}

/// Combien ils sont, et combien de vivres ils prennent, selon le rang.
pub fn effectif(force: f32) -> usize {
    (3.0 * sain(force).max(1.0)).round() as usize
}

pub fn vivres_pilles(force: f32) -> u32 {
    (8.0 * sain(force).max(1.0)).round() as u32
}

/// Une case, vue d'une bête qui cherche à sortir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pas {
    Vide,
    /// Un bloc d'un bloc de haut : on monte dessus.
    Marche,
    /// Une clôture, un mur, une porte fermée : on ne passe pas.
    Barriere,
}

const PAS_LUS: usize = 700;
/// À tant de blocs de son enclos, elle est sortie.
const LOIN: i32 = 14;
const CHUTE: i32 = 3;

/// La bête en `depart` est-elle bien enfermée ? On la fait marcher, monter d'un bloc et descendre : si elle
/// arrive à `LOIN` blocs, l'enclos est ouvert.
pub fn enclos_ferme(depart: [i32; 3], lire: &mut dyn FnMut([i32; 3]) -> Pas) -> bool {
    let mut vus = HashSet::from([depart]);
    let mut file = VecDeque::from([depart]);
    while let Some(p) = file.pop_front() {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = pas(p, [dx, 0, dz]);
            let haut = pas(q, [0, 1, 0]);
            let arrivee = match lire(q) {
                Pas::Vide => (0..=CHUTE).map(|k| pas(q, [0, -k, 0])).find(|c| lire(pas(*c, [0, -1, 0])) != Pas::Vide),
                Pas::Marche if lire(haut) == Pas::Vide && lire(pas(p, [0, 1, 0])) == Pas::Vide => Some(haut),
                _ => None,
            };
            let Some(a) = arrivee else { continue };
            // Au-dessus d'une clôture, on ne tient pas : elle fait un bloc et demi.
            if lire(pas(a, [0, -1, 0])) == Pas::Barriere || !vus.insert(a) {
                continue;
            }
            if (a[0] - depart[0]).abs().max((a[2] - depart[2]).abs()) >= LOIN || vus.len() > PAS_LUS {
                return false;
            }
            file.push_back(a);
        }
    }
    true
}

// ---------------------------------------------------------------- les faveurs

/// Viandes et fourrures de plus par bête (« Les bêtes grasses »).
pub fn pieces_de_plus(doublee: bool) -> u32 {
    if doublee { 2 } else { 1 }
}

/// La viande d'une bête, crue.
pub fn viande_de_la_bete(bete: &str) -> Option<&'static str> {
    Some(match bete.strip_prefix("minecraft:")? {
        "cow" | "mooshroom" => "minecraft:beef",
        "pig" => "minecraft:porkchop",
        "sheep" => "minecraft:mutton",
        "chicken" => "minecraft:chicken",
        "rabbit" => "minecraft:rabbit",
        "goat" => "realistic_survival:goat_meat",
        _ => return None,
    })
}

/// L'objet est-il la viande `crue`, crue ou cuite (la bête brûlait) ?
pub fn meme_viande(objet: &str, crue: &str) -> bool {
    let (espace, nom) = crue.split_once(':').unwrap_or(("minecraft", crue));
    objet == crue || objet.strip_prefix(espace).and_then(|r| r.strip_prefix(":cooked_")) == Some(nom)
}

/// Par combien se multiplient pommes, baies et champignons (« La forêt généreuse »).
pub fn abondance(doublee: bool) -> u32 {
    if doublee { 3 } else { 2 }
}

/// Ce que la forêt donne, d'après la table de butin du bloc : la pomme d'un feuillage, les baies, les
/// champignons.
pub fn don_de_la_foret(table: &str, objet: &str) -> bool {
    let bloc = table.rsplit('/').next().unwrap_or(table);
    match objet {
        "minecraft:apple" => bloc.ends_with("_leaves"),
        "minecraft:sweet_berries" => bloc.contains("sweet_berry"),
        "minecraft:glow_berries" => bloc.contains("cave_vine"),
        "minecraft:red_mushroom" | "minecraft:brown_mushroom" => bloc.contains("mushroom"),
        _ => false,
    }
}

/// Un champignon posé par un joueur ne se multiplie pas : on le repose et le reprend sans fin.
pub fn est_un_champignon(bloc: &str) -> bool {
    matches!(bloc, "minecraft:red_mushroom" | "minecraft:brown_mushroom")
}

/// Combien de fois plus longtemps se garde ce qui est salé, séché ou fumé cette saison.
pub fn garde_du_bon_sel(doublee: bool) -> f32 {
    if doublee { 2.0 } else { 1.5 }
}

/// Ce que le bon sel conserve : le salé, le séché, le fumé.
pub const SALE_SECHE_FUME: [&str; 6] = [
    "realistic_survival:salted_meat",
    "realistic_survival:salted_fish",
    "realistic_survival:jerky",
    "realistic_survival:dried_fruit",
    "realistic_survival:smoked_meat",
    "realistic_survival:smoked_fish",
];

/// Un facteur lu sur un objet, ramené à ce que la faveur peut donner.
pub fn facteur_lu(f: f32) -> f32 {
    if f.is_finite() { f.clamp(1.0, 2.0) } else { 1.0 }
}

/// Les constructions que « Le bon cap » peut révéler.
pub const A_REVELER: [&str; 12] = [
    "#minecraft:village",
    "minecraft:pillager_outpost",
    "minecraft:desert_pyramid",
    "minecraft:jungle_pyramid",
    "minecraft:igloo",
    "minecraft:swamp_hut",
    "#minecraft:shipwreck",
    "#minecraft:mineshaft",
    "#minecraft:ruined_portal",
    "minecraft:trial_chambers",
    "minecraft:ancient_city",
    "minecraft:monument",
];

/// L'ordre dans lequel les chercher, tiré de la graine et de la saison.
pub fn ordre_des_constructions(graine: u64, saison: i64) -> Vec<usize> {
    let mut h = Hasard::new(graine ^ (saison as u64).wrapping_mul(0xA076_1D64_78BD_642F) ^ 0x4341_50);
    let mut l: Vec<usize> = (0..A_REVELER.len()).collect();
    for i in (1..l.len()).rev() {
        l.swap(i, (h.suivant() % (i as u64 + 1)) as usize);
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domaine::vent;

    #[test]
    fn une_aube_et_un_mat_ne_comptent_qu_une_fois_par_jour() {
        let mut n = Noir::default();
        assert!(n.compter_l_aube(40) && !n.compter_l_aube(40));
        assert!(n.compter_le_mat(40) && !n.compter_le_mat(40));
        // Le jour suivant s'ouvre sans oublier la date.
        n.seconde(40, true, 60);
        n.seconde(41, true, 60);
        assert_eq!((n.aube, n.mat), (Some(40), Some(40)));
        assert!(n.compter_l_aube(41) && n.compter_le_mat(41));
    }

    #[test]
    fn mouille_au_dela_de_quarante_pour_cent_on_mine_moins_vite() {
        assert_eq!(raideur(0.40, 1.0), None);
        assert_eq!(raideur(0.41, 1.0), Some(0.20));
        assert!((raideur(0.9, 1.5).unwrap() - 0.30).abs() < 1e-6);
        assert!((raideur(1.0, 2.0).unwrap() - 0.40).abs() < 1e-6);
        assert_eq!((raideur(f32::NAN, 1.0), raideur(1.0, 99.0)), (None, Some(RAIDEUR_MAX)));
    }

    #[test]
    fn l_etuve_se_tient_d_affilee() {
        let s = (0..600).fold(0, |s, _| etuve(s, true, false));
        assert_eq!(s, 600);
        assert_eq!(etuve(s, true, true), 0, "un coup de chaleur");
        assert_eq!(etuve(s, false, false), 0, "sorti du Nether");
    }

    fn journee(n: &mut Noir, jour: i64, presence: u32, lumiere: u32) {
        for s in 0..presence {
            n.seconde(jour, s < lumiere, 120);
        }
    }

    #[test]
    fn la_chambre_va_jusqu_a_huit_blocs_du_lit() {
        assert!(dans_la_chambre([0, 64, 0], [8, 72, 0]));
        assert!(!dans_la_chambre([0, 64, 0], [9, 64, 0]) && !dans_la_chambre([0, 64, 0], [0, 73, 0]));
    }

    #[test]
    fn deux_jours_sombres_de_suite_donnent_le_mal_du_noir() {
        let mut n = Noir::default();
        journee(&mut n, 60, 600, 30);
        assert!(!n.atteint(120));
        journee(&mut n, 61, 600, 119);
        assert!(!n.atteint(120), "le second jour n'est pas fini");
        journee(&mut n, 62, 10, 0);
        assert!(n.atteint(120) && n.sombres == 2);
        // Sortir deux minutes à midi suffit, le jour même.
        journee(&mut n, 62, 120, 120);
        assert!(!n.atteint(120));
        journee(&mut n, 63, 10, 0);
        assert_eq!(n.sombres, 2, "journée trop courte en jeu : ni en bien ni en mal");
    }

    #[test]
    fn un_jour_au_soleil_un_saut_du_calendrier_ou_une_absence_remettent_a_zero() {
        let mut n = Noir::default();
        journee(&mut n, 60, 600, 0);
        journee(&mut n, 61, 600, 200);
        journee(&mut n, 62, 1, 0);
        assert_eq!(n.sombres, 0);
        journee(&mut n, 62, 600, 0);
        journee(&mut n, 90, 1, 0);
        assert_eq!(n.sombres, 0, "le calendrier a sauté");
        journee(&mut n, 5, 1, 0);
        assert_eq!((n.sombres, n.jour), (0, 5));
        assert_eq!((lumiere_voulue(1.0), lumiere_voulue(1.5), lumiere_voulue(2.0)), (120, 180, 240));
        assert!(plein_jour(12.0) && !plein_jour(18.0) && !plein_jour(f32::NAN));
        assert!(aube(6.0) && aube(6.4) && !aube(6.6) && !aube(18.0));
    }

    #[test]
    fn la_brume_tient_du_soir_au_matin_et_tout_le_jour_par_temps_calme() {
        assert_eq!(epaisseur(0.0, 15.0), 1.0);
        assert_eq!(epaisseur(21.0, 15.0), 1.0);
        assert_eq!(epaisseur(6.0, 15.0), 1.0);
        assert_eq!(epaisseur(12.0, 15.0), 0.0, "de jour, il y a un peu de vent");
        assert_eq!(epaisseur(12.0, 5.0), 1.0, "temps calme");
        assert_eq!(epaisseur(0.0, 25.0), 0.0, "le vent la chasse");
        assert_eq!(epaisseur(f32::NAN, 0.0), 0.0);
        // Sans saut d'un instant à l'autre.
        let mut avant = epaisseur(0.0, 15.0);
        for k in 1..=2400 {
            let e = epaisseur(k as f32 / 100.0, 15.0);
            assert!((e - avant).abs() < 0.02, "{k}");
            avant = e;
        }
    }

    #[test]
    fn la_vue_se_ferme_a_trente_deux_blocs() {
        assert_eq!(vue_dans_la_brume(1.0, false), 32.0);
        assert_eq!(vue_dans_la_brume(2.0, false), 16.0);
        assert_eq!(vue_dans_la_brume(1.0, true), 64.0);
        assert!((fin_du_brouillard(192.0, 32.0, 1.0) - 32.0).abs() < 1e-3);
        assert_eq!(fin_du_brouillard(192.0, 32.0, 0.0), 192.0);
        assert_eq!(fin_du_brouillard(20.0, 32.0, 1.0), 20.0, "sous l'eau ou dans la lave, on voit moins loin");
        assert!(fin_du_brouillard(192.0, 32.0, 0.5) > 32.0);
        assert!(fin_du_brouillard(f32::INFINITY, 32.0, 1.0).is_infinite());
    }

    #[test]
    fn un_phare_se_voit_de_la_maison() {
        assert_eq!(phare(101, 70, 40.0, true), Phare::Bon);
        assert_eq!(phare(100, 70, 40.0, true), Phare::TropBas);
        assert_eq!(phare(105, 104, 40.0, true), Phare::TropBas, "une maison d'altitude : au-dessus des toits");
        assert_eq!(phare(130, 70, 200.0, true), Phare::TropLoin);
        assert_eq!(phare(130, 70, 40.0, false), Phare::Cache);
    }

    #[test]
    fn trois_dates_dans_la_saison_les_memes_pour_la_meme_graine() {
        for graine in 0..200u64 {
            let d = dates_des_tempetes(graine, 63, 84, &|j| j % 3 == 0);
            assert_eq!(d, dates_des_tempetes(graine, 63, 84, &|j| j % 3 == 0));
            assert_eq!(d.len(), TEMPETES);
            assert!(d.iter().all(|j| (63..84).contains(j) && j % 3 == 0), "des jours de pluie : {d:?}");
            assert!(d.windows(2).all(|w| w[1] - w[0] >= 2), "{d:?}");
        }
        // Un automne sec : trois tempêtes quand même.
        assert_eq!(dates_des_tempetes(7, 63, 84, &|_| false).len(), 3);
        // Une saison de trois jours, une saison vide.
        assert_eq!(dates_des_tempetes(7, 8, 11, &|_| false), [8, 9, 10]);
        assert_eq!(dates_des_tempetes(7, 8, 9, &|_| true), [8]);
        assert!(dates_des_tempetes(7, 8, 8, &|_| true).is_empty());
    }

    #[test]
    fn une_grande_tempete_atteint_cent_trente() {
        for jour in 0..500 {
            for force in [1.0, 1.5, 2.0] {
                let t = grande_tempete(42, jour, force);
                assert!((130.0..=200.0).contains(&t.pic) && t.debut > 0.0 && t.fin < 0.5, "{t:?}");
                let milieu = (t.debut + t.fin) / 2.0;
                assert!(vent::vent_de_tempete(&t, milieu) >= 130.0);
            }
        }
        assert!(grande_tempete(42, 3, 2.0).pic > grande_tempete(42, 3, 1.0).pic);
    }

    /// Une réserve de 5 × 3 × 5 autour du coffre en 0, avec un trou ou une grille dans un mur.
    fn reserve(trou: Option<Case>) -> Piece {
        piece_du_coffre([0, 0, 0], 800, &mut |p| {
            if p == [3, 1, 0] {
                return trou.unwrap_or(Case::Paroi);
            }
            let dedans = p[0].abs() <= 2 && p[2].abs() <= 2 && (0..3).contains(&p[1]);
            let bord = p[0].abs() <= 3 && p[2].abs() <= 3 && (-1..=3).contains(&p[1]);
            if dedans { Case::Air } else if bord { Case::Paroi } else { Case::Ciel }
        })
    }

    #[test]
    fn une_reserve_close_sans_grille_moisit() {
        assert_eq!(reserve(None), Piece::Close { grille: false });
        assert_eq!(reserve(Some(Case::Grille)), Piece::Close { grille: true });
        assert_eq!(reserve(Some(Case::Air)), Piece::Ouverte, "une porte ouverte");
        assert!(mal_aeree(reserve(None), None) && mal_aeree(reserve(None), Some(100.0)));
        assert!(!mal_aeree(reserve(Some(Case::Grille)), Some(100.0)));
        assert!(mal_aeree(reserve(Some(Case::Grille)), Some(89.0)), "air sous 90 %");
        assert!(!mal_aeree(Piece::Ouverte, Some(50.0)));
        // Une grotte sans fin est un lieu ouvert ; un coffre muré est clos.
        assert_eq!(piece_du_coffre([0; 3], 800, &mut |_| Case::Air), Piece::Ouverte);
        assert_eq!(piece_du_coffre([0; 3], 800, &mut |_| Case::Paroi), Piece::Close { grille: false });
        assert_eq!([1.0, 1.5, 2.0].map(vitesse_de_la_moisissure), [2.0, 2.5, 3.0]);
    }

    #[test]
    fn les_rats_ne_prennent_que_le_grain_mal_range() {
        for id in ["minecraft:bread", "minecraft:wheat", "realistic_survival:flour", "realistic_survival:rye"] {
            assert!(est_du_grain(id), "{id}");
        }
        assert!(!est_du_grain("minecraft:beef") && !est_du_grain("minecraft:carrot") && !est_du_grain("minecraft:stone"));
        let close = Piece::Close { grille: false };
        assert_eq!(expose_aux_rats("minecraft:grass_block", close), Some(Expose::SolDeTerre));
        assert_eq!(expose_aux_rats("minecraft:cobblestone", Piece::Ouverte), Some(Expose::SansPorte));
        assert_eq!(expose_aux_rats("minecraft:cobblestone", close), None);
        assert_eq!(expose_aux_rats("minecraft:oak_planks", close), None);
        assert_eq!(part_des_rats(200, 1.0), 10);
        assert_eq!(part_des_rats(200, 2.0), 20);
        assert_eq!((part_des_rats(8, 1.0), part_des_rats(7, 1.0), part_des_rats(0, 1.0)), (1, 0, 0));
    }

    /// Un chêne : un tronc de cinq blocs, un feuillage en haut.
    fn chene(p: [i32; 3], coupees: &[[i32; 3]]) -> Tronc {
        if coupees.contains(&p) {
            Tronc::Coupee
        } else if p[0] == 0 && p[2] == 0 && (0..5).contains(&p[1]) {
            Tronc::Buche
        } else if p[0].abs() <= 2 && p[2].abs() <= 2 && (3..=5).contains(&p[1]) {
            Tronc::Feuille
        } else {
            Tronc::Autre
        }
    }

    #[test]
    fn un_arbre_se_reconnait_a_son_feuillage() {
        assert!(arbre_du_pays([0, 0, 0], &mut |p| chene(p, &[])));
        assert!(arbre_du_pays([0, 4, 0], &mut |p| chene(p, &[])));
        // Le haut coupé d'abord : le bas du tronc reste malade.
        let sans_haut = |p: [i32; 3]| if p[1] >= 3 && p != [0, 3, 0] { Tronc::Autre } else { chene(p, &[[0, 3, 0]]) };
        assert!(arbre_du_pays([0, 1, 0], &mut { sans_haut }));
        // Un mur de bûches, sans feuillage : une construction.
        assert!(!arbre_du_pays([0, 0, 0], &mut |p| if p[2] == 0 && p[0].abs() < 40 { Tronc::Buche } else { Tronc::Autre }));

        assert!(climat_malade(Famille::Temperee) && climat_malade(Famille::Froide) && climat_malade(Famille::Ocean));
        assert!(!climat_malade(Famille::Tropicale) && !climat_malade(Famille::Savane) && !climat_malade(Famille::Nether));
    }

    #[test]
    fn les_araignees_viennent_par_deux_sans_deborder() {
        let mut presentes = 0;
        for s in 0..180 {
            presentes += araignees(s, presentes);
            assert!(presentes <= ARAIGNEES_MAX);
        }
        assert_eq!(presentes, ARAIGNEES_MAX);
        assert_eq!(araignees(0, 0), 0, "le temps de souffler");
    }

    #[test]
    fn le_cor_sonne_la_veille_de_chaque_patrouille() {
        let soirs: Vec<Soir> = (60..80).map(|j| soir_des_pillards(j, 63)).collect();
        let quand = |s: Soir| (60..80).zip(&soirs).filter(|(_, x)| **x == s).map(|(j, _)| j).collect::<Vec<i64>>();
        assert_eq!(quand(Soir::Cor), [63, 68, 73, 78]);
        assert_eq!(quand(Soir::Patrouille), [64, 69, 74, 79]);
        for j in 60..80 {
            let n = prochaine_patrouille(j, 63);
            assert!((0..=5).contains(&n) && soir_des_pillards(j + n, 63) == Soir::Patrouille, "{j} : {n}");
        }
        assert_eq!((effectif(1.0), effectif(2.0), vivres_pilles(1.0), vivres_pilles(1.5)), (3, 6, 8, 12));
    }

    /// Un enclos de clôtures de 7 × 7 sur un sol plat ; `trou` : une case de la clôture.
    fn enclos(p: [i32; 3], trou: Pas) -> Pas {
        if p[1] < 0 {
            Pas::Marche
        } else if p == [3, 0, 0] {
            trou
        } else if p[1] == 0 && p[0].abs().max(p[2].abs()) == 3 {
            Pas::Barriere
        } else {
            Pas::Vide
        }
    }

    #[test]
    fn un_enclos_ferme_garde_la_bete() {
        assert!(enclos_ferme([0, 0, 0], &mut |p| enclos(p, Pas::Barriere)));
        assert!(!enclos_ferme([0, 0, 0], &mut |p| enclos(p, Pas::Vide)), "le portillon est ouvert");
        assert!(!enclos_ferme([0, 0, 0], &mut |p| enclos(p, Pas::Marche)), "un bloc plein se franchit");
        assert!(!enclos_ferme([0, 0, 0], &mut |p| if p[1] < 0 { Pas::Marche } else { Pas::Vide }), "un pré");
        // Un trou d'un bloc : elle en sort ; une fosse de deux : non.
        let fosse = |fond: i32| move |p: [i32; 3]| if p[1] >= 0 || (p[1] >= fond && p[0].abs() < 3 && p[2].abs() < 3) { Pas::Vide } else { Pas::Marche };
        assert!(!enclos_ferme([0, -1, 0], &mut { fosse(-1) }));
        assert!(enclos_ferme([0, -2, 0], &mut { fosse(-2) }));
    }

    #[test]
    fn les_faveurs_donnent_ce_que_dit_la_carte() {
        assert_eq!((pieces_de_plus(false), pieces_de_plus(true)), (1, 2));
        assert_eq!((abondance(false), abondance(true)), (2, 3));
        assert_eq!((garde_du_bon_sel(false), garde_du_bon_sel(true)), (1.5, 2.0));
        let porc = viande_de_la_bete("minecraft:pig").unwrap();
        assert!(meme_viande("minecraft:cooked_porkchop", porc) && meme_viande("minecraft:porkchop", porc));
        assert!(!meme_viande("minecraft:beef", porc) && viande_de_la_bete("minecraft:zombie").is_none());
        assert!(meme_viande("realistic_survival:cooked_goat_meat", viande_de_la_bete("minecraft:goat").unwrap()));
        assert!(don_de_la_foret("minecraft:blocks/oak_leaves", "minecraft:apple"));
        assert!(don_de_la_foret("minecraft:harvest/sweet_berry_bush", "minecraft:sweet_berries"));
        assert!(don_de_la_foret("minecraft:blocks/brown_mushroom_block", "minecraft:brown_mushroom"));
        assert!(!don_de_la_foret("minecraft:blocks/chest", "minecraft:apple"));
        assert!(!don_de_la_foret("minecraft:blocks/oak_leaves", "minecraft:oak_sapling"));
        for id in SALE_SECHE_FUME {
            assert!(matches!(conservation::duree(id), Some((Vivre::Reserve, _))), "{id}");
        }
        assert_eq!([0.5, 1.5, 9.0, f32::NAN].map(facteur_lu), [1.0, 1.5, 2.0, 1.0]);
    }

    #[test]
    fn l_ordre_des_constructions_est_un_melange() {
        let mut l = ordre_des_constructions(5, 2);
        assert_eq!(l, ordre_des_constructions(5, 2));
        l.sort_unstable();
        assert_eq!(l, (0..A_REVELER.len()).collect::<Vec<_>>());
        assert!((0..20).any(|g| ordre_des_constructions(g, 2)[0] != ordre_des_constructions(g + 1, 2)[0]));
    }
}
