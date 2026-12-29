//! Les cartes des saisons (lot « cartes ») : les 50 cartes et leurs défis en données, le tirage d'une
//! main, le calendrier d'une carte en jeu, les progrès, les rangs et la collection. Les textes sont
//! dans les fichiers de langue (`carte.realistic_survival.<id>.…`), écrits par `outils/contenu.py`
//! depuis `docs/conception-cartes/cartes.json`. Aucun appel au jeu : `jeu::cartes` branche.

use std::collections::BTreeMap;

use super::lieux::{But, Lieu};
use super::meteo::Hasard;
use super::reglages::{Difficulte, ModeleHabitat, Reglages};
use super::saisons::{Famille, Saison};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Genre {
    /// Prend la place de l'épreuve du domaine, une saison sur trois.
    Fleau,
    /// Touche le joueur : chacun la conjure pour soi.
    Corps,
    /// Touche les bêtes, les champs ou les réserves : un joueur la conjure pour tous.
    Domaine,
    Faveur,
}

impl Genre {
    /// Un mal (épreuve ou fléau), par opposition à une faveur.
    pub fn mal(self) -> bool {
        self != Genre::Faveur
    }

    /// Le mot de la clé de langue : `cartes_genre_<mot>`.
    pub fn cle(self) -> &'static str {
        match self {
            Genre::Fleau => "fleau",
            Genre::Corps => "corps",
            Genre::Domaine => "domaine",
            Genre::Faveur => "faveur",
        }
    }
}

/// Quand une carte s'en va.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fin {
    /// Avec sa saison.
    Saison,
    /// Avec la saison suivante (la rouille : la fin de l'été).
    SaisonSuivante,
    /// Un an après son départ (le mal du bois).
    UnAn,
}

/// L'une des deux façons de relever un défi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Voie {
    A,
    B,
}

impl Voie {
    pub const TOUTES: [Voie; 2] = [Voie::A, Voie::B];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn cle(self) -> &'static str {
        match self {
            Voie::A => "a",
            Voie::B => "b",
        }
    }
}

/// Où se sert un objet de défi (`Sorte::Utiliser`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ou {
    /// À moins de 32 blocs de la maison.
    Chez,
    /// Près du dernier lieu du défi.
    Lieu,
    /// Dans un biome dont le nom contient ce mot.
    Biome(&'static str),
    Partout,
}

/// Ce qu'il faut faire. Le suivi générique (`jeu::cartes`) mène seul toutes les sortes sauf `Action`,
/// que l'agent de la saison fait avancer par `jeu::cartes::avancer`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sorte {
    /// Rester au lieu : `n` secondes.
    Etre,
    /// Aller au lieu, puis revenir à moins de 32 blocs de la maison avec `n` de cet objet. Rien n'est
    /// consommé.
    Rapporter(&'static str),
    /// Avoir cet objet en main ou dans son sac.
    Prendre(&'static str),
    /// Vaincre `n` monstres de cette espèce près du lieu.
    Vaincre(&'static str),
    /// Clic droit avec l'objet, `n` fois ; consommé si `true`.
    Utiliser(&'static str, Ou, bool),
    /// Codé par la saison.
    Action,
}

/// Un défi : une voie d'une carte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Defi {
    pub but: But,
    /// Un second lieu, montré une fois la relique trouvée (« Les mauvais rêves » : l'épave, puis le
    /// temple). `But::Aucun` : pas de second lieu.
    pub suite: But,
    /// Distance minimale à la maison, en blocs ; 0 : la règle commune (400).
    pub min: i32,
    pub sorte: Sorte,
    /// Progrès à atteindre au rang I, puis aux rangs II et III.
    pub n: [u32; 2],
    /// La clé de l'unité du progrès (`cartes_unite_<mot>`).
    pub unite: &'static str,
    /// L'objet que le mod met dans un coffre du lieu, tant que la carte est en jeu ; pour `Vaincre`, ce que
    /// laisse chaque monstre vaincu au bon endroit.
    pub relique: Option<&'static str>,
}

impl Defi {
    /// Le progrès à atteindre à ce rang.
    pub fn objectif(&self, rang: Rang) -> u32 {
        self.n[usize::from(rang > Rang::I)].max(1)
    }

    /// Le défi se passe-t-il en deux lieux ?
    pub fn deux_lieux(&self) -> bool {
        self.suite != But::Aucun
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carte {
    pub id: &'static str,
    pub saison: Saison,
    pub genre: Genre,
    /// Jour de la saison où l'effet commence, à partir de 1.
    pub debut: u32,
    pub fin: Fin,
    /// Les climats de la maison où elle ne se tire pas.
    pub sauf: &'static [Famille],
    /// Les deux voies ; une faveur n'en a pas.
    pub defis: Option<[Defi; 2]>,
    /// La relique laissée par un fléau vaincu, à poser chez soi.
    pub souvenir: Option<&'static str>,
}

impl Carte {
    pub fn defi(&self, voie: Voie) -> Option<&Defi> {
        self.defis.as_ref().map(|d| &d[voie.index()])
    }

    pub fn permise(&self, climat: Famille) -> bool {
        !self.sauf.contains(&climat)
    }
}

// ---------------------------------------------------------------- objets et lieux nommés

/// Les objets que le mod ajoute pour les défis (`outils/contenu.py`, `OBJETS_CARTES`).
pub mod objets {
    pub const CARTE: &str = "realistic_survival:season_card";
    pub const JARRE: &str = "realistic_survival:ancient_grain_jar";
    pub const FIOLE: &str = "realistic_survival:witch_vial";
    pub const SOUCHE: &str = "realistic_survival:mother_stump";
    pub const REMEDE: &str = "realistic_survival:wood_remedy";
    pub const BANNIERE: &str = "realistic_survival:captain_banner";
    pub const LANTERNE: &str = "realistic_survival:captain_lantern";
    pub const LANTERNE_SOURDE: &str = "realistic_survival:dark_lantern";
    pub const AMULETTE: &str = "realistic_survival:temple_amulet";
    pub const JOURNAL: &str = "realistic_survival:ship_log";
    pub const GLACE: &str = "realistic_survival:igloo_ice";
    pub const LUNETTES: &str = "realistic_survival:bone_goggles";
    pub const BANDEAU: &str = "realistic_survival:stray_headband";
    pub const BAIES: &str = "realistic_survival:berry_cask";
    pub const BRAISE: &str = "realistic_survival:ember_pot";
    pub const FER_CELESTE: &str = "realistic_survival:sky_iron";
    pub const ECORCE: &str = "realistic_survival:bitter_bark";
    pub const DECOCTION: &str = "realistic_survival:bitter_brew";
    pub const COEUR_DE_LA_MER: &str = "minecraft:heart_of_the_sea";

    /// Toutes les reliques du mod, dans l'ordre de `outils/contenu.py`.
    pub const RELIQUES: [&str; 17] = [
        JARRE, FIOLE, SOUCHE, REMEDE, BANNIERE, LANTERNE, LANTERNE_SOURDE, AMULETTE, JOURNAL, GLACE, LUNETTES,
        BANDEAU, BAIES, BRAISE, FER_CELESTE, ECORCE, DECOCTION,
    ];
}
use objets::*;

const SOMMETS: But = But::Biome(&[
    "minecraft:stony_peaks",
    "minecraft:jagged_peaks",
    "minecraft:frozen_peaks",
    "minecraft:snowy_slopes",
]);
const SOMMETS_ENNEIGES: But =
    But::Biome(&["minecraft:jagged_peaks", "minecraft:frozen_peaks", "minecraft:snowy_slopes", "minecraft:grove"]);
const BIOMES_FROIDS: But = But::Biome(&[
    "minecraft:taiga",
    "minecraft:snowy_taiga",
    "minecraft:snowy_plains",
    "minecraft:old_growth_pine_taiga",
    "minecraft:old_growth_spruce_taiga",
    "minecraft:grove",
]);
const GRANDE_TAIGA: But = But::Biome(&["minecraft:old_growth_pine_taiga", "minecraft:old_growth_spruce_taiga"]);
const TAIGA: But = But::Biome(&["minecraft:taiga", "minecraft:old_growth_pine_taiga", "minecraft:old_growth_spruce_taiga"]);
const LUXURIANTE: But = But::Grotte(&["minecraft:lush_caves"]);
const SOUFRE: But = But::Grotte(&["minecraft:sulfur_caves"]);
const GROTTE_DE_GLACE: But = But::Grotte(&[super::climat::GROTTE_DE_GLACE]);
const JARDIN_PALE: But = But::Biome(&["minecraft:pale_garden"]);
const MER_GELEE: But = But::Biome(&["minecraft:frozen_ocean", "minecraft:deep_frozen_ocean"]);
const VILLAGE: But = But::Construction(&["#minecraft:village"]);
const EPAVE: But = But::Construction(&["#minecraft:shipwreck"]);
const CABANE: But = But::Construction(&["minecraft:swamp_hut"]);
const IGLOO: But = But::Construction(&["minecraft:igloo"]);

const CHAUDS: &[Famille] = &[Famille::Tropicale, Famille::Savane];
const CHAUDS_ET_SECS: &[Famille] = &[Famille::Tropicale, Famille::Savane, Famille::Aride];
const SECS: &[Famille] = &[Famille::Aride, Famille::Savane];
const FROIDS: &[Famille] = &[Famille::Froide];

// ---------------------------------------------------------------- écriture de la table

const fn defi(but: But, sorte: Sorte, n: [u32; 2], unite: &'static str) -> Defi {
    Defi { but, suite: But::Aucun, min: 0, sorte, n, unite, relique: None }
}

impl Defi {
    const fn relique(self, id: &'static str) -> Defi {
        Defi { relique: Some(id), ..self }
    }
    const fn a_plus_de(self, min: i32) -> Defi {
        Defi { min, ..self }
    }
    const fn puis(self, suite: But) -> Defi {
        Defi { suite, ..self }
    }
}

const fn mal(id: &'static str, saison: Saison, genre: Genre, a: Defi, b: Defi) -> Carte {
    let debut = if matches!(genre, Genre::Corps) { 1 } else { 8 };
    Carte { id, saison, genre, debut, fin: Fin::Saison, sauf: &[], defis: Some([a, b]), souvenir: None }
}

const fn faveur(id: &'static str, saison: Saison) -> Carte {
    Carte { id, saison, genre: Genre::Faveur, debut: 1, fin: Fin::Saison, sauf: &[], defis: None, souvenir: None }
}

impl Carte {
    const fn sauf(self, sauf: &'static [Famille]) -> Carte {
        Carte { sauf, ..self }
    }
    const fn des_le_jour(self, debut: u32) -> Carte {
        Carte { debut, ..self }
    }
    const fn jusqu_a(self, fin: Fin) -> Carte {
        Carte { fin, ..self }
    }
    const fn laisse(self, souvenir: &'static str) -> Carte {
        Carte { souvenir: Some(souvenir), ..self }
    }
}

use Genre::{Corps, Domaine, Fleau};
use Saison::{Automne, Ete, Hiver, Printemps};
use Sorte::{Action, Prendre, Rapporter, Utiliser, Vaincre};

/// Les 50 cartes, dans l'ordre de `cartes.json`. Une voie notée `Rapporter` se gagne au retour chez
/// soi ; quand la saison code le geste final (semer, brûler, garnir), elle passe la voie en `Action`.
pub static CARTES: [Carte; 50] = [
    // ------------------------------------------------ printemps
    mal(
        "rouille",
        Printemps,
        Fleau,
        // Le grain se sème : `jeu::cartes_printemps::semer_la_jarre`.
        defi(But::Construction(&["minecraft:desert_pyramid"]), Action, [1, 1], "jarre").relique(JARRE),
        defi(But::Construction(&["minecraft:village_savanna"]), Action, [1, 1], "jarre").relique(JARRE),
    )
    .jusqu_a(Fin::SaisonSuivante)
    .laisse(JARRE),
    mal(
        "crue",
        Printemps,
        Fleau,
        // Le cœur de la mer d'un trésor enfoui compte aussi : le coffre de l'épave en garde un.
        defi(EPAVE, Utiliser(COEUR_DE_LA_MER, Ou::Biome("ocean"), true), [1, 1], "coeur").relique(COEUR_DE_LA_MER),
        defi(But::Construction(&["minecraft:monument"]), Rapporter("minecraft:wet_sponge|minecraft:sponge"), [1, 2], "eponge"),
    )
    .sauf(SECS)
    .laisse(COEUR_DE_LA_MER),
    mal(
        "foins",
        Printemps,
        Corps,
        defi(
            But::Biome(&["minecraft:meadow", "minecraft:flower_forest", "minecraft:sunflower_plains", "minecraft:cherry_grove"]),
            Action,
            [1, 2],
            "miel",
        ),
        defi(
            But::Biome(&["minecraft:deep_ocean", "minecraft:deep_lukewarm_ocean", "minecraft:deep_cold_ocean", "minecraft:deep_frozen_ocean"]),
            Action,
            [1, 2],
            "nuit",
        ),
    ),
    mal(
        "troubles",
        Printemps,
        Corps,
        defi(SOMMETS, Action, [1, 2], "gourde"),
        defi(LUXURIANTE, Action, [1, 2], "gourde"),
    )
    .sauf(CHAUDS_ET_SECS),
    mal(
        "tiques",
        Printemps,
        Corps,
        defi(CABANE, Prendre(FIOLE), [1, 1], "fiole").relique(FIOLE),
        defi(JARDIN_PALE, Utiliser("minecraft:resin_clump", Ou::Partout, true), [4, 8], "resine"),
    ),
    mal(
        "gelees",
        Printemps,
        Domaine,
        defi(BIOMES_FROIDS, Action, [16, 32], "epi"),
        defi(SOMMETS, Action, [1, 2], "nuit"),
    )
    .sauf(CHAUDS),
    mal(
        "misesbas",
        Printemps,
        Domaine,
        defi(VILLAGE, Action, [1, 2], "echange").a_plus_de(800),
        // Les baies se donnent aux mères.
        defi(LUXURIANTE, Action, [8, 16], "baie"),
    ),
    mal(
        "ruches",
        Printemps,
        Domaine,
        defi(But::Loin(800), Action, [1, 2], "ruche"),
        defi(But::Biome(&["minecraft:cherry_grove"]), Action, [2, 4], "abeille"),
    )
    .des_le_jour(1),
    faveur("portees", Printemps),
    faveur("seve", Printemps),
    faveur("pluiedouce", Printemps).sauf(SECS),
    faveur("etape", Printemps),
    // ------------------------------------------------ été
    mal(
        "meteores",
        Ete,
        Fleau,
        defi(But::Construction(&["#minecraft:ruined_portal"]), Action, [1, 1], "portail"),
        defi(But::Nether, Action, [1, 1], "portail"),
    )
    .laisse(FER_CELESTE),
    mal(
        "vents",
        Ete,
        Fleau,
        defi(But::Construction(&["minecraft:trial_chambers"]), Action, [1, 1], "baton"),
        defi(But::Aucun, Action, [3, 3], "feu"),
    )
    .laisse("minecraft:breeze_rod"),
    mal(
        "canicule",
        Ete,
        Fleau,
        // La glace fond dans la rivière proche de la maison (`jeu::cartes_ete`).
        defi(MER_GELEE, Action, [8, 16], "glace"),
        defi(IGLOO, Rapporter(GLACE), [1, 1], "glace").relique(GLACE),
    )
    .laisse(GLACE),
    mal(
        "insolation",
        Ete,
        Corps,
        defi(But::Biome(&["minecraft:desert"]), Action, [800, 1600], "bloc"),
        defi(But::Nether, Action, [600, 1200], "seconde"),
    )
    .sauf(FROIDS),
    mal(
        "marais",
        Ete,
        Corps,
        defi(But::Biome(&["minecraft:jungle", "minecraft:sparse_jungle", "minecraft:bamboo_jungle"]), Action, [16, 32], "ecorce"),
        defi(But::Biome(&["minecraft:mangrove_swamp"]), Action, [16, 32], "ecorce"),
    )
    .sauf(FROIDS),
    mal(
        "reves",
        Ete,
        Corps,
        defi(EPAVE, Utiliser(AMULETTE, Ou::Lieu, true), [1, 1], "amulette")
            .relique(AMULETTE)
            .puis(But::Construction(&["minecraft:jungle_pyramid"])),
        // Les membranes doublent l'oreiller : un clic sur son lit (`jeu::cartes_ete`).
        defi(But::Aucun, Action, [4, 8], "membrane"),
    ),
    mal(
        "secheresse",
        Ete,
        Domaine,
        defi(LUXURIANTE, Action, [1, 2], "gourde"),
        // La glace fond, posée au bord d'un champ (`jeu::cartes_ete`).
        defi(BIOMES_FROIDS, Action, [8, 16], "glace"),
    )
    // Sous les tropiques, la pluie suit l'horloge et non le ciel du jour : rien à y assécher.
    .sauf(CHAUDS_ET_SECS),
    mal(
        "mouches",
        Ete,
        Domaine,
        defi(SOMMETS_ENNEIGES, Action, [2, 4], "jour"),
        // Le sel se met dans un tonneau, chez soi (`jeu::cartes_depots`).
        defi(But::Aucun, Action, [12, 24], "sel"),
    )
    .des_le_jour(1),
    mal(
        "troupeau",
        Ete,
        Domaine,
        defi(But::Loin(1000), Action, [2, 4], "bete"),
        // Le soufre se passe sur les bêtes de l'enclos (`jeu::cartes_ete::soufrer`).
        defi(SOUFRE, Action, [8, 16], "soufre"),
    ),
    faveur("soirees", Ete),
    faveur("moisson", Ete),
    faveur("sources", Ete),
    faveur("belleetoile", Ete),
    // ------------------------------------------------ automne
    mal(
        "bois",
        Automne,
        Fleau,
        defi(But::Construction(&["#minecraft:mineshaft"]), Action, [180, 180], "seconde").relique(SOUCHE),
        defi(CABANE, Action, [8, 16], "pousse").relique(REMEDE),
    )
    .jusqu_a(Fin::UnAn)
    .laisse(REMEDE),
    mal(
        "pillards",
        Automne,
        Fleau,
        defi(But::Construction(&["minecraft:pillager_outpost"]), Prendre(BANNIERE), [1, 1], "banniere").relique(BANNIERE),
        defi(VILLAGE, Action, [1, 1], "raid"),
    )
    .laisse(BANNIERE),
    mal(
        "rhumatismes",
        Automne,
        Corps,
        defi(But::Nether, Action, [600, 1200], "seconde"),
        defi(SOUFRE, Action, [180, 360], "seconde"),
    ),
    mal(
        "noir",
        Automne,
        Corps,
        defi(But::Aucun, Action, [1, 2], "aube"),
        // Les baies se plantent autour du lit (`jeu::cartes_automne::eclairer_la_chambre`).
        defi(LUXURIANTE, Action, [8, 16], "baie"),
    ),
    mal(
        "brume",
        Automne,
        Corps,
        defi(EPAVE, Utiliser(LANTERNE, Ou::Chez, false), [1, 1], "lanterne").relique(LANTERNE),
        defi(But::Aucun, Action, [1, 1], "phare"),
    ),
    mal(
        "moisissure",
        Automne,
        Domaine,
        // Le sel se range dans la réserve (`jeu::cartes_depots`), le soufre brûle chez soi (`jeu::cartes_hiver`).
        defi(But::Aucun, Action, [12, 24], "sel"),
        defi(SOUFRE, Action, [8, 16], "soufre"),
    ),
    mal(
        "tempetes",
        Automne,
        Domaine,
        defi(SOMMETS, Action, [1, 2], "banniere"),
        defi(EPAVE, Rapporter(JOURNAL), [1, 1], "journal").relique(JOURNAL),
    ),
    mal("rats", Automne, Domaine, defi(VILLAGE, Action, [1, 2], "chat"), defi(CABANE, Action, [1, 1], "chat")),
    faveur("betesgrasses", Automne),
    faveur("foret", Automne),
    faveur("bonsel", Automne),
    faveur("boncap", Automne),
    // ------------------------------------------------ hiver
    mal(
        "gel",
        Hiver,
        Fleau,
        defi(But::Biome(&["minecraft:dark_forest"]), Action, [1, 2], "nuit"),
        defi(But::Nether, Action, [1, 1], "braise"),
    )
    .sauf(CHAUDS)
    .laisse(BRAISE),
    mal(
        "nuit",
        Hiver,
        Fleau,
        defi(JARDIN_PALE, Action, [1, 2], "coeur"),
        defi(But::Construction(&["minecraft:ancient_city"]), Rapporter(LANTERNE_SOURDE), [1, 1], "lanterne").relique(LANTERNE_SOURDE),
    )
    .laisse(LANTERNE_SOURDE),
    mal(
        "grippe",
        Hiver,
        Corps,
        defi(GROTTE_DE_GLACE, Action, [1, 2], "nuit"),
        defi(SOMMETS_ENNEIGES, Action, [1, 2], "nuit"),
    )
    .sauf(CHAUDS),
    mal(
        "engelures",
        Hiver,
        Corps,
        defi(MER_GELEE, Action, [8, 16], "poisson"),
        defi(But::Biome(&["minecraft:snowy_taiga"]), Rapporter("realistic_survival:fur"), [6, 12], "fourrure"),
    )
    .sauf(CHAUDS),
    mal(
        "scorbut",
        Hiver,
        Corps,
        defi(But::Construction(&["minecraft:village_taiga"]), Rapporter(BAIES), [1, 1], "tonneau").relique(BAIES),
        defi(TAIGA, Action, [16, 32], "baie"),
    ),
    mal(
        "neigeaveugle",
        Hiver,
        Corps,
        defi(IGLOO, Prendre(LUNETTES), [1, 1], "lunettes").relique(LUNETTES),
        defi(But::Biome(&["minecraft:snowy_plains", "minecraft:ice_spikes"]), Vaincre("minecraft:stray"), [1, 3], "vagabond").relique(BANDEAU),
    )
    .sauf(CHAUDS_ET_SECS),
    mal("toux", Hiver, Domaine, defi(SOUFRE, Action, [8, 16], "soufre"), defi(But::Nether, Action, [4, 8], "poudre")),
    mal(
        "disette",
        Hiver,
        Domaine,
        defi(VILLAGE, Action, [3, 6], "echange").a_plus_de(800),
        defi(But::Loin(1000), Action, [2, 4], "bete"),
    ),
    mal(
        "loups",
        Hiver,
        Domaine,
        defi(GRANDE_TAIGA, Action, [1, 1], "louve"),
        defi(But::Loin(500), Action, [3, 6], "nuit"),
    ),
    faveur("boissec", Hiver),
    faveur("neigedouce", Hiver).sauf(CHAUDS_ET_SECS),
    faveur("cielcristal", Hiver),
    faveur("colporteur", Hiver),
];

/// La carte de cet identifiant.
pub fn carte(id: &str) -> Option<&'static Carte> {
    CARTES.iter().find(|c| c.id == id)
}

/// Sa place dans la table (la collection les range ainsi).
pub fn rang_de_table(id: &str) -> Option<usize> {
    CARTES.iter().position(|c| c.id == id)
}

/// Les cartes qui ne se tirent pas ensemble.
const INCOMPATIBLES: [[&str; 2]; 2] = [["engelures", "gel"], ["insolation", "canicule"]];

pub fn compatibles(a: &str, b: &str) -> bool {
    !INCOMPATIBLES.iter().any(|[x, y]| (a == *x && b == *y) || (a == *y && b == *x))
}

// ---------------------------------------------------------------- modules nécessaires

/// Ce qu'une carte demande aux réglages du serveur pour que son effet agisse, que sa parade existe et que
/// ses deux voies puissent se gagner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Besoin {
    Temperature,
    /// L'air des pièces, suivi bloc par bloc.
    Pieces,
    Meteo,
    /// Le vent qui souffle, et ses tempêtes.
    Vent,
    Hydratation,
    Cultures,
    Elevage,
    Conservation,
    /// Le jour des saisons : le mod règle le lever et le coucher.
    Jour,
    /// La nuit qui compte : sans elle, aucun réveil n'est noté.
    Nuit,
}

impl Besoin {
    pub fn tenu(self, r: &Reglages) -> bool {
        let m = &r.modules;
        match self {
            Besoin::Temperature => m.temperature,
            Besoin::Pieces => {
                m.habitat && r.modele_habitat == ModeleHabitat::Thermique && (m.temperature || m.hydratation || m.nutrition || m.air)
            }
            Besoin::Meteo => m.meteo,
            Besoin::Vent => r.vent_souffle(),
            Besoin::Hydratation => m.hydratation,
            Besoin::Cultures => m.cultures,
            Besoin::Elevage => m.elevage,
            Besoin::Conservation => m.conservation,
            Besoin::Jour => m.jour_des_saisons(),
            Besoin::Nuit => r.nuit_compte && m.temperature,
        }
    }
}

/// Les cartes qui dépendent d'un module ; les autres se tirent toujours.
const BESOINS: [(&str, &[Besoin]); 29] = [
    ("rouille", &[Besoin::Cultures]),
    ("crue", &[Besoin::Meteo]),
    ("troubles", &[Besoin::Hydratation]),
    ("gelees", &[Besoin::Cultures]),
    ("misesbas", &[Besoin::Elevage]),
    ("ruches", &[Besoin::Cultures]),
    ("seve", &[Besoin::Cultures]),
    ("pluiedouce", &[Besoin::Meteo]),
    ("vents", &[Besoin::Vent]),
    ("canicule", &[Besoin::Temperature]),
    // Nausée, soif, course coupée, lenteur : le module de l'eau les pose.
    ("insolation", &[Besoin::Hydratation]),
    ("marais", &[Besoin::Hydratation]),
    ("secheresse", &[Besoin::Meteo]),
    // La glacière se lit dans une pièce suivie.
    ("mouches", &[Besoin::Conservation, Besoin::Pieces]),
    ("troupeau", &[Besoin::Elevage]),
    ("sources", &[Besoin::Hydratation]),
    ("belleetoile", &[Besoin::Nuit]),
    ("rhumatismes", &[Besoin::Temperature]),
    // Sans vent, elle ne se lèverait plus de la saison.
    ("brume", &[Besoin::Meteo]),
    ("moisissure", &[Besoin::Conservation]),
    ("tempetes", &[Besoin::Vent]),
    ("bonsel", &[Besoin::Conservation]),
    ("gel", &[Besoin::Temperature]),
    ("nuit", &[Besoin::Jour]),
    ("grippe", &[Besoin::Temperature, Besoin::Nuit]),
    ("engelures", &[Besoin::Temperature, Besoin::Nuit]),
    ("toux", &[Besoin::Elevage, Besoin::Pieces]),
    ("neigedouce", &[Besoin::Temperature]),
    ("cielcristal", &[Besoin::Nuit]),
];

/// Les modules que cette carte demande.
pub fn besoins(id: &str) -> &'static [Besoin] {
    BESOINS.iter().find(|(c, _)| *c == id).map_or(&[], |(_, b)| b)
}

/// Cette carte a-t-elle un sens avec ces réglages ?
pub fn jouable(id: &str, r: &Reglages) -> bool {
    besoins(id).iter().all(|b| b.tenu(r))
}

/// Les cartes dont l'effet est fait de monstres, ou de loups qui attaquent.
const FAITES_DE_MONSTRES: [&str; 3] = ["pillards", "nuit", "loups"];
/// Celles dont une voie sur deux demande d'en vaincre : Breeze, Phantoms, vagabonds, Blazes.
const UNE_VOIE_DE_MONSTRES: [&str; 4] = ["vents", "reves", "neigeaveugle", "toux"];

/// En Paisible, cette carte perd-elle son effet ou son défi ? Elle ne se tire pas alors. Une seule voie perdue ne compte
/// qu'au rang où il faut les deux.
pub fn demande_des_monstres(id: &str, rang: Rang) -> bool {
    FAITES_DE_MONSTRES.contains(&id) || (rang.deux_voies() && UNE_VOIE_DE_MONSTRES.contains(&id))
}

// ---------------------------------------------------------------- rangs

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rang {
    I,
    II,
    III,
    /// Conjurée trois fois : elle quitte le jeu.
    Maitresse,
}

impl Rang {
    pub fn de(conjurations: u32) -> Rang {
        match conjurations {
            0 => Rang::I,
            1 => Rang::II,
            2 => Rang::III,
            _ => Rang::Maitresse,
        }
    }

    /// Ce qui multiplie les effets de la carte.
    pub fn force(self) -> f32 {
        match self {
            Rang::I => 1.0,
            Rang::II => 1.5,
            Rang::III | Rang::Maitresse => 2.0,
        }
    }

    /// Le rang III demande les deux voies dans la même saison.
    pub fn deux_voies(self) -> bool {
        self >= Rang::III
    }

    pub fn chiffre(self) -> &'static str {
        match self {
            Rang::I => "I",
            Rang::II => "II",
            Rang::III | Rang::Maitresse => "III",
        }
    }
}

/// Les épreuves qui valent pour tous, dès leur date ou à certaines heures : leur déclencheur n'est pas un risque.
const POUR_TOUS: [&str; 8] = ["troubles", "gelees", "ruches", "secheresse", "mouches", "brume", "tempetes", "disette"];

/// L'annonce du début d'une carte : une épreuve qui n'atteint que celui qui s'y expose dit d'abord son risque (texte
/// `declencheur`), pour ne pas se lire comme un mal déjà là.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Annonce {
    /// « Risque : … « Le mal du noir » est là : … »
    Risque,
    /// « La disette » est là : … »
    PourTous,
    /// « « La canicule » commence. … »
    Fleau,
    Faveur,
}

impl Annonce {
    /// La clé du message ; ses arguments sont le nom, l'effet, et le risque s'il y en a un.
    pub fn cle(self) -> &'static str {
        match self {
            Annonce::Risque => "cartes_risque",
            Annonce::PourTous => "cartes_est_la",
            Annonce::Fleau => "cartes_commence",
            Annonce::Faveur => "cartes_commence_faveur",
        }
    }
}

impl Carte {
    pub fn annonce(&self) -> Annonce {
        match self.genre {
            Genre::Faveur => Annonce::Faveur,
            Fleau => Annonce::Fleau,
            Corps | Domaine if POUR_TOUS.contains(&self.id) => Annonce::PourTous,
            Corps | Domaine => Annonce::Risque,
        }
    }
}

/// Les cartes dont l'effet reste le même aux rangs suivants ; leur défi seul s'allonge.
const EFFET_FIXE: [&str; 3] = ["ruches", "nuit", "bois"];

/// Ce que le rang d'une épreuve change à son effet, dont le texte donne les chiffres du rang I : la clé de la ligne qui
/// le dit, et ses nombres (l'écart à ce rang, puis celui du rang I) quand elle en a. Rien au rang I.
pub fn effet_du_rang(id: &str, rang: Rang) -> Option<(&'static str, Option<[f32; 2]>)> {
    use super::{cartes_ete as ete, cartes_hiver as hiver};
    if rang == Rang::I || !carte(id)?.genre.mal() {
        return None;
    }
    Some(match id {
        "gel" => ("cartes_effet_froid", Some([-hiver::GRAND_HIVER * rang.force(), -hiver::GRAND_HIVER])),
        "canicule" => ("cartes_effet_chaud", Some([(ete::CANICULE * rang.force()).min(ete::CANICULE_MAX), ete::CANICULE])),
        _ if EFFET_FIXE.contains(&id) => ("cartes_effet_fixe", None),
        _ if rang == Rang::II => ("cartes_effet_rang2", None),
        _ => ("cartes_effet_rang3", None),
    })
}

// ---------------------------------------------------------------- calendrier

/// Les durées du cahier sont données pour 28 jours : une saison plus courte les réduit d'autant, une
/// plus longue ne les allonge pas.
fn echelle(jours: i64, jps: u32) -> i64 {
    let jps = i64::from(jps.max(1));
    if jps >= 28 { jours } else { (jours * jps + 27) / 28 }
}

/// Le présage tombe tant de jours avant la saison.
pub fn jours_de_presage(fleau: bool, jps: u32) -> i64 {
    echelle(if fleau { 7 } else { 3 }, jps).max(1)
}

/// La main se tire (et ses lieux se cherchent) tant de jours avant la saison : le plus long présage.
pub fn jours_de_tirage(jps: u32) -> i64 {
    jours_de_presage(true, jps)
}

/// Les fléaux n'agissent jamais pendant les 28 premiers jours d'un monde.
pub const JOURS_SANS_FLEAU: i64 = 28;
/// Chance qu'une saison ait un fléau.
pub const CHANCE_DE_FLEAU: f32 = 1.0 / 3.0;

/// La saison absolue d'un jour du calendrier (0 : le premier printemps).
pub fn saison_absolue(jour: i64, jps: u32) -> i64 {
    jour.div_euclid(i64::from(jps.max(1)))
}

pub fn saison_de(absolue: i64) -> Saison {
    [Printemps, Ete, Automne, Hiver][absolue.rem_euclid(4) as usize]
}

pub fn annee_de(absolue: i64) -> i64 {
    absolue.div_euclid(4)
}

impl Carte {
    /// Les jours du calendrier où l'effet court : du premier, compris, au dernier, exclu.
    pub fn jours(&self, saison: i64, jps: u32) -> (i64, i64) {
        let l = i64::from(jps.max(1));
        let premier = saison * l;
        let debut = premier + echelle(i64::from(self.debut) - 1, jps).min(l - 1);
        let fin = match self.fin {
            Fin::Saison => premier + l,
            Fin::SaisonSuivante => premier + 2 * l,
            Fin::UnAn => debut + 4 * l,
        };
        (debut, fin)
    }
}

// ---------------------------------------------------------------- tirage

/// Combien d'épreuves par saison : le réglage, ou la difficulté (« auto »).
pub fn nombre_d_epreuves(r: &Reglages) -> u8 {
    r.cartes_epreuves.unwrap_or(if r.difficulte == Difficulte::Accessible { 1 } else { 2 })
}

/// Ce que le tirage doit savoir du monde.
#[derive(Clone, Copy, Debug)]
pub struct Contexte {
    pub graine: u64,
    /// Saison absolue de la main.
    pub saison: i64,
    pub jps: u32,
    /// Climat de la maison.
    pub climat: Famille,
    pub epreuves: u8,
    /// Les fléaux sont-ils permis (réglage, difficulté) ?
    pub fleaux: bool,
    /// Âge du monde, en jours, au premier jour de la saison (négatif : le monde est né pendant).
    pub age: i64,
    /// Un fléau est déjà venu cette année, ou un autre court encore.
    pub fleau_deja: bool,
}

impl Contexte {
    /// La première saison d'un monde ne tire qu'une faveur, le temps de bâtir.
    pub fn premiere_saison(&self) -> bool {
        self.age <= 0
    }
}

/// Les cartes possibles de chaque place, dans l'ordre où les essayer : une carte dont aucun lieu ne
/// convient cède la sienne à la suivante. Une place vide n'a pas de carte cette saison.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Candidats {
    pub corps: Vec<&'static Carte>,
    pub domaine: Vec<&'static Carte>,
    pub faveur: Vec<&'static Carte>,
}

fn hasard(c: &Contexte, usage: u64) -> Hasard {
    let mut h = Hasard::new(
        c.graine
            ^ (c.saison as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93)
            ^ (usage + 1).wrapping_mul(0xA076_1D64_78BD_642F)
            ^ 0xCA27_E5,
    );
    h.suivant();
    h
}

fn melanger(mut l: Vec<&'static Carte>, h: &mut Hasard) -> Vec<&'static Carte> {
    for i in (1..l.len()).rev() {
        l.swap(i, (h.suivant() % (i as u64 + 1)) as usize);
    }
    l
}

/// Tire la main d'une saison, la même pour la même graine. `ecartee` dit les cartes qui ne se tirent pas :
/// conjurées trois fois, ou dont un module est coupé (`jouable`).
pub fn tirer(c: &Contexte, ecartee: &dyn Fn(&str) -> bool) -> Candidats {
    let saison = saison_de(c.saison);
    let possibles = |genre: Genre| -> Vec<&'static Carte> {
        CARTES
            .iter()
            .filter(|x| x.saison == saison && x.genre == genre && x.permise(c.climat) && !ecartee(x.id))
            .collect()
    };
    let faveur = melanger(possibles(Genre::Faveur), &mut hasard(c, 0));
    if c.premiere_saison() || c.epreuves == 0 {
        return Candidats { faveur, ..Candidats::default() };
    }
    let mut corps = melanger(possibles(Corps), &mut hasard(c, 1));
    let mut domaine = melanger(possibles(Domaine), &mut hasard(c, 2));
    let fleaux = melanger(possibles(Fleau), &mut hasard(c, 3));
    // Le premier jour d'effet du fléau, et non son présage, sort des 28 premiers jours.
    let assez_vieux = |x: &Carte| c.age + x.jours(0, c.jps).0 >= JOURS_SANS_FLEAU;
    let fleau = c.fleaux && !c.fleau_deja && hasard(c, 4).fraction() < CHANCE_DE_FLEAU;
    if c.epreuves == 1 {
        // Une seule épreuve : le corps ou le domaine ; un fléau garde sa place au domaine.
        if fleau || hasard(c, 5).fraction() < 0.5 { corps.clear() } else { domaine.clear() }
    }
    if fleau {
        domaine.splice(0..0, fleaux.into_iter().filter(|x| assez_vieux(x)));
    }
    Candidats { corps, domaine, faveur }
}

// ---------------------------------------------------------------- état du monde

/// Une carte exposée : de son présage à sa fin.
#[derive(Clone, Debug, PartialEq)]
pub struct CarteEnJeu {
    pub id: String,
    /// Saison absolue où elle a été tirée : avec l'identifiant, ce qui la distingue d'une année à
    /// l'autre.
    pub saison: i64,
    pub debut: i64,
    pub fin: i64,
    /// Lieu de la voie A, sa suite, lieu de la voie B, sa suite.
    pub lieux: [Option<Lieu>; 4],
    /// Les conjurations d'avant cette main : son rang ne change pas en cours de saison.
    pub conjurations: u32,
    /// Progrès du monde (épreuve du domaine, fléau).
    pub progres: Progres,
    /// Le jour où elle a été conjurée ; une épreuve du corps, par le premier joueur.
    pub conjuree: Option<i64>,
    /// Le présage est tombé : la carte se montre, ses défis sont ouverts.
    pub exposee: bool,
    pub commencee: bool,
    /// La relique de chaque voie est déjà sortie d'un coffre ; pour une épreuve du corps, voir `SuiviJoueur::reliques`.
    pub reliques: [bool; 2],
}

impl CarteEnJeu {
    /// La relique de cette voie est-elle déjà sortie d'un coffre ? Une épreuve du corps est à chacun : elle sort une
    /// fois par joueur. Les autres cartes sont à tous : une fois pour le monde.
    pub fn relique_sortie(&self, voie: Voie, suivi: Option<&SuiviJoueur>) -> bool {
        if self.genre() != Some(Genre::Corps) {
            return self.reliques[voie.index()];
        }
        suivi.is_some_and(|s| s.id == self.id && s.saison == self.saison && s.reliques[voie.index()])
    }

    pub fn nouvelle(c: &Carte, saison: i64, jps: u32, conjurations: u32, lieux: [Option<Lieu>; 4]) -> CarteEnJeu {
        let (debut, fin) = c.jours(saison, jps);
        CarteEnJeu {
            id: c.id.into(),
            saison,
            debut,
            fin,
            lieux,
            conjurations,
            progres: Progres::default(),
            conjuree: None,
            exposee: false,
            commencee: false,
            reliques: [false; 2],
        }
    }

    pub fn carte(&self) -> Option<&'static Carte> {
        carte(&self.id)
    }

    pub fn genre(&self) -> Option<Genre> {
        self.carte().map(|c| c.genre)
    }

    pub fn rang(&self) -> Rang {
        Rang::de(self.conjurations)
    }

    /// Son défi peut-il encore se relever ? Exposée, et pas levée pour tous.
    pub fn ouverte(&self) -> bool {
        self.exposee && !self.levee() && self.genre().is_some_and(Genre::mal)
    }

    /// Le lieu d'une voie : le premier, ou la suite.
    pub fn lieu(&self, voie: Voie, suite: bool) -> Option<&Lieu> {
        self.lieux[voie.index() * 2 + usize::from(suite)].as_ref()
    }

    /// Conjurée pour tout le monde : une épreuve du corps ne l'est jamais que joueur par joueur.
    pub fn levee(&self) -> bool {
        self.conjuree.is_some() && self.genre() != Some(Corps)
    }

    /// L'effet court-il pour le monde ? Commencée, pas finie, pas levée.
    pub fn en_cours(&self) -> bool {
        self.commencee && !self.levee()
    }
}

/// Une carte partie, gardée un temps pour que chaque joueur la note dans sa collection, même absent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CartePassee {
    pub id: String,
    pub saison: i64,
    /// Levée pour tous (domaine, fléau).
    pub levee: bool,
    /// Elle avait commencé.
    pub subie: bool,
}

/// Les cartes passées gardées : deux ans de mains.
pub const PASSEES_MAX: usize = 32;

/// Le bilan d'une année, ouvert au printemps suivant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bilan {
    /// Année du calendrier (0 : la première).
    pub annee: i64,
    pub jours: u32,
    pub conjurees: u32,
    pub traversees: u32,
    /// Bêtes d'élevage perdues : à compter par le lot des animaux (`jeu::cartes::bete_perdue`).
    pub betes_perdues: u32,
}

/// Tout ce que le monde sait des cartes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CartesMonde {
    /// Dernière saison absolue dont la main a été tirée (ou passée, à l'ouverture d'un vieux monde).
    pub saison_tiree: Option<i64>,
    pub en_jeu: Vec<CarteEnJeu>,
    pub passees: Vec<CartePassee>,
    /// Combien de fois chaque carte a été conjurée.
    pub conjurations: BTreeMap<String, u32>,
    /// Année du dernier fléau tiré.
    pub annee_fleau: Option<i64>,
    /// Le climat de la maison, relevé quand elle était chargée (`Famille as u8`).
    pub climat: u8,
    pub bilan: Bilan,
    pub bilan_passe: Option<Bilan>,
}

/// Ce que les modules des saisons apprennent (`jeu::cartes::ABONNES`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evenement {
    /// La carte est exposée ; ses défis sont ouverts.
    Exposee(String),
    /// Son effet commence.
    Commencee(String),
    /// Elle s'en va ; `levee` : quelqu'un l'avait conjurée pour tous.
    Finie { id: String, levee: bool },
    /// Conjurée ; le joueur, pour une épreuve du corps (son effet ne s'éteint que pour lui).
    Conjuree { id: String, joueur: Option<u128> },
}

/// Ce que la journée demande au tirage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ATirer {
    Rien,
    /// Tirer la main de cette saison absolue.
    Saison(i64),
}

impl CartesMonde {
    pub fn rang(&self, id: &str) -> Rang {
        Rang::de(self.conjurations.get(id).copied().unwrap_or(0))
    }

    pub fn trouver(&self, id: &str) -> Option<&CarteEnJeu> {
        // Deux exemplaires ne se croisent que si une carte d'un an revient : le plus ancien commande.
        self.en_jeu.iter().find(|c| c.id == id)
    }

    fn trouver_mut(&mut self, id: &str) -> Option<&mut CarteEnJeu> {
        self.en_jeu.iter_mut().find(|c| c.id == id)
    }

    /// Un fléau court-il ou attend-il encore après cette saison ?
    pub fn fleau_deja(&self, saison: i64, jps: u32) -> bool {
        self.annee_fleau == Some(annee_de(saison))
            || self.en_jeu.iter().any(|c| c.genre() == Some(Fleau) && c.conjuree.is_none() && c.fin > saison * i64::from(jps))
    }

    /// La faveur en cours : doublée quand toutes les épreuves de sa main sont conjurées, ou un fléau.
    /// Une épreuve du corps compte dès qu'un joueur l'a conjurée.
    pub fn faveur(&self, id: &str) -> Option<bool> {
        let f = self.trouver(id).filter(|c| c.genre() == Some(Genre::Faveur) && c.commencee)?;
        Some(self.doublee(f.saison))
    }

    fn doublee(&self, saison: i64) -> bool {
        let maux: Vec<&CarteEnJeu> =
            self.en_jeu.iter().filter(|c| c.saison == saison && c.genre().is_some_and(Genre::mal)).collect();
        !maux.is_empty()
            && (maux.iter().all(|c| c.conjuree.is_some())
                || maux.iter().any(|c| c.genre() == Some(Fleau) && c.conjuree.is_some()))
    }

    /// Le calendrier avance : les cartes commencent, finissent ; rend ce qui s'est passé et la main à
    /// tirer. `naissance` : premier jour du monde sur ce calendrier.
    pub fn journee(&mut self, jour: i64, naissance: i64, jps: u32) -> (Vec<Evenement>, ATirer) {
        let mut ev = Vec::new();
        let actuelle = saison_absolue(jour, jps);
        let presages: BTreeMap<i64, i64> =
            self.en_jeu.iter().filter(|c| !c.exposee).map(|c| (c.saison, self.jour_du_presage(c.saison, jps))).collect();
        // Le calendrier a reculé (`/survie saison fixer`) : une main d'une saison lointaine s'en va.
        let mut reste = Vec::with_capacity(self.en_jeu.len());
        for mut c in std::mem::take(&mut self.en_jeu) {
            if c.saison > actuelle + 1 || carte(&c.id).is_none() {
                continue;
            }
            if jour >= c.fin {
                self.passer(&c, &mut ev);
                continue;
            }
            if !c.exposee && presages.get(&c.saison).is_none_or(|p| jour >= *p) {
                c.exposee = true;
                ev.push(Evenement::Exposee(c.id.clone()));
            }
            if c.exposee && !c.commencee && jour >= c.debut {
                c.commencee = true;
                ev.push(Evenement::Commencee(c.id.clone()));
            }
            reste.push(c);
        }
        self.en_jeu = reste;
        self.tenir_le_bilan(jour, naissance, jps);
        let Some(tiree) = self.saison_tiree else {
            // Premier regard sur ce monde. Tout neuf, il tire la faveur de sa première saison ; déjà
            // commencé (alpha.4), il attend le prochain changement de saison.
            if jour <= naissance.saturating_add(1) {
                return (ev, ATirer::Saison(actuelle));
            }
            self.saison_tiree = Some(actuelle);
            return (ev, ATirer::Rien);
        };
        // La main de la saison en cours manque : le calendrier a sauté.
        if tiree < actuelle || tiree > actuelle + 1 {
            return (ev, ATirer::Saison(actuelle));
        }
        let suivante = (actuelle + 1) * i64::from(jps.max(1));
        if tiree == actuelle && jour >= suivante - jours_de_tirage(jps) {
            return (ev, ATirer::Saison(actuelle + 1));
        }
        (ev, ATirer::Rien)
    }

    fn passer(&mut self, c: &CarteEnJeu, ev: &mut Vec<Evenement>) {
        self.passees.push(CartePassee { id: c.id.clone(), saison: c.saison, levee: c.levee(), subie: c.commencee });
        let trop = self.passees.len().saturating_sub(PASSEES_MAX);
        self.passees.drain(..trop);
        if c.genre().is_some_and(Genre::mal) && c.commencee && c.conjuree.is_none() {
            self.bilan.traversees += 1;
        }
        ev.push(Evenement::Finie { id: c.id.clone(), levee: c.levee() });
    }

    fn tenir_le_bilan(&mut self, jour: i64, naissance: i64, jps: u32) {
        let annee = annee_de(saison_absolue(jour, jps));
        if annee != self.bilan.annee {
            // L'année qui finit devient le bilan montré au printemps ; un saut du calendrier aussi.
            if annee > self.bilan.annee && self.bilan.jours > 0 {
                self.bilan_passe = Some(self.bilan);
            }
            self.bilan = Bilan { annee, ..Bilan::default() };
        }
        // Un monde né en fin d'été ne compte que les jours vécus.
        let premier = (annee * 4 * i64::from(jps.max(1))).max(naissance);
        self.bilan.jours = self.bilan.jours.max((jour - premier + 1).clamp(0, i64::from(u32::MAX)) as u32);
    }

    /// Range la main tirée pour `saison` ; elle s'exposera à son présage. Ce qui restait d'une main de
    /// la même saison s'en va.
    pub fn ranger(&mut self, saison: i64, main: Vec<CarteEnJeu>) {
        self.en_jeu.retain(|c| c.saison != saison);
        if main.iter().any(|c| c.genre() == Some(Fleau)) {
            self.annee_fleau = Some(annee_de(saison));
        }
        self.en_jeu.extend(main);
        self.saison_tiree = Some(saison);
    }

    /// Cette carte a-t-elle été conjurée dans la saison, pour tous ou par ce joueur ?
    pub fn deja_conjuree(&self, id: &str, saison: i64, joueur: Option<&CartesJoueur>) -> bool {
        self.en_jeu.iter().any(|c| c.id == id && c.saison == saison && c.levee())
            || joueur.is_some_and(|j| j.suivis.iter().any(|s| s.id == id && s.saison == saison && s.conjuree))
    }

    /// Le jour où une main se dit aux joueurs : trois jours avant la saison, sept avec un fléau.
    pub fn jour_du_presage(&self, saison: i64, jps: u32) -> i64 {
        let fleau = self.en_jeu.iter().any(|c| c.saison == saison && c.genre() == Some(Fleau));
        saison * i64::from(jps.max(1)) - jours_de_presage(fleau, jps)
    }

    /// Une carte levée pour tous. Vrai si elle ne l'était pas encore.
    pub fn conjurer(&mut self, id: &str, jour: i64) -> bool {
        let Some(c) = self.trouver_mut(id).filter(|c| c.conjuree.is_none() && c.genre().is_some_and(Genre::mal)) else {
            return false;
        };
        c.conjuree = Some(jour);
        *self.conjurations.entry(id.to_string()).or_default() += 1;
        self.bilan.conjurees += 1;
        true
    }
}

// ---------------------------------------------------------------- progrès

/// Les progrès d'un défi à deux voies, du monde ou d'un joueur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progres {
    pub fait: [u32; 2],
    pub voies: [bool; 2],
}

impl Progres {
    /// Avance une voie jusqu'à `valeur` (jamais en arrière quand `ajoute`) ; vrai si elle vient
    /// d'être réussie.
    fn poser(&mut self, voie: Voie, valeur: u32, objectif: u32) -> bool {
        let i = voie.index();
        if self.voies[i] {
            return false;
        }
        self.fait[i] = valeur.min(objectif);
        if self.fait[i] >= objectif {
            self.voies[i] = true;
            return true;
        }
        false
    }

    pub fn avancer(&mut self, voie: Voie, n: u32, objectif: u32) -> bool {
        self.poser(voie, self.fait[voie.index()].saturating_add(n), objectif)
    }

    /// Montre ce que le joueur a sur lui, sans réussir la voie (les objets à rapporter).
    pub fn montrer(&mut self, voie: Voie, valeur: u32, objectif: u32) {
        let i = voie.index();
        if !self.voies[i] {
            self.fait[i] = valeur.min(objectif);
        }
    }

    /// Le défi est-il gagné à ce rang ?
    pub fn gagne(&self, rang: Rang) -> bool {
        if rang.deux_voies() { self.voies == [true; 2] } else { self.voies.contains(&true) }
    }
}

/// Le progrès d'un défi où l'on range des objets, après un conteneur qui en gardait `avant` et en garde
/// `apres` : ce qu'on y met avance, ce qu'on en reprend recule. Le même sel, sorti et remis, ne compte
/// qu'une fois ; celui rangé avant le présage compte dès qu'on le sort pour le ranger de nouveau.
pub fn apres_un_depot(fait: u32, avant: u32, apres: u32, objectif: u32) -> u32 {
    (i64::from(fait) + i64::from(apres) - i64::from(avant)).clamp(0, i64::from(objectif)) as u32
}

// ---------------------------------------------------------------- état d'un joueur

/// Une carte en jeu, vue d'un joueur.
#[derive(Clone, Debug, PartialEq)]
pub struct SuiviJoueur {
    pub id: String,
    pub saison: i64,
    pub progres: Progres,
    /// Il est passé au lieu de chaque voie.
    pub visite: [bool; 2],
    /// Pour une épreuve du corps : la relique de chaque voie est déjà sortie d'un coffre pour lui.
    pub reliques: [bool; 2],
    /// L'épreuve du corps ne le touche plus.
    pub conjuree: bool,
    /// Il l'a vue agir.
    pub subie: bool,
}

/// Une carte dans la collection d'un joueur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Souvenir {
    pub traversees: u32,
    pub conjurees: u32,
    /// Année de la dernière victoire (à partir de 1) ; 0 : jamais.
    pub annee: u32,
}

/// Où est un lieu, comme le carnet le dit au joueur. Le serveur ne l'envoie que quand sa boussole
/// montre la maison.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LieuVu {
    /// Biome ou construction.
    pub id: String,
    pub construction: bool,
    /// Vu de la maison (`lieux::DIRECTIONS`).
    pub direction: u8,
    /// Jours de marche depuis la maison (`retour::jours_de_marche`), en centièmes.
    pub marche: u32,
    /// Distance exacte, en blocs, quand une carte la révèle ; 0 : non dite.
    pub blocs: u32,
    /// Le joueur en est à moins de 300 blocs.
    pub proche: bool,
    /// La nuit qui l'y attend en cette saison, en °C (`voyage::nuit_du_biome`) ; `None` : inconnue.
    pub nuit: Option<i32>,
}

/// Une carte telle que son joueur la voit au carnet.
#[derive(Clone, Debug, PartialEq)]
pub struct CarteVue {
    pub id: String,
    pub debut: i64,
    pub fin: i64,
    pub conjurations: u32,
    pub commencee: bool,
    /// Conjurée pour ce joueur.
    pub conjuree: bool,
    /// Pour une épreuve du corps en cours : en est-il atteint en ce moment ? `None` : elle n'a pas d'état à dire.
    pub atteint: Option<bool>,
    /// Une faveur doublée.
    pub doublee: bool,
    pub progres: Progres,
    pub lieux: [Option<LieuVu>; 2],
}

/// Ce que le client reçoit de la main en cours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VueCartes {
    /// Les cartes agissent sur ce serveur.
    pub actif: bool,
    /// La boussole du joueur montre la maison : les lieux sont dévoilés.
    pub boussole: bool,
    pub cartes: Vec<CarteVue>,
}

impl VueCartes {
    pub fn trouver(&self, id: &str) -> Option<&CarteVue> {
        self.cartes.iter().find(|c| c.id == id)
    }

    /// L'effet court-il pour ce joueur ?
    pub fn active(&self, id: &str) -> bool {
        self.actif && self.trouver(id).is_some_and(|c| c.commencee && !c.conjuree)
    }
}

/// La collection d'un joueur, par identifiant de carte.
pub type Collection = BTreeMap<String, Souvenir>;

/// Combien d'épreuves et de fléaux sont maîtres dans une collection.
pub fn maitrises(collection: &Collection) -> usize {
    CARTES
        .iter()
        .filter(|c| c.genre.mal() && collection.get(c.id).is_some_and(|s| Rang::de(s.conjurees) == Rang::Maitresse))
        .count()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CartesJoueur {
    pub suivis: Vec<SuiviJoueur>,
    /// Chaque carte déjà vue.
    pub collection: Collection,
    /// Dernière saison absolue dont le présage a été dit à ce joueur.
    pub presage_dit: Option<i64>,
    /// Dernière année dont le bilan lui a été dit.
    pub bilan_dit: Option<i64>,
    /// Cartes gagnées pendant qu'il était mort, avec l'année de la victoire : remises à son retour.
    pub a_remettre: Vec<(String, i64)>,
}

impl CartesJoueur {
    pub fn suivi(&self, id: &str) -> Option<&SuiviJoueur> {
        self.suivis.iter().find(|s| s.id == id)
    }

    pub fn suivi_mut(&mut self, id: &str) -> Option<&mut SuiviJoueur> {
        self.suivis.iter_mut().find(|s| s.id == id)
    }

    pub fn conjuree(&self, id: &str) -> bool {
        self.suivi(id).is_some_and(|s| s.conjuree)
    }

    /// Suit la main du monde : les cartes nouvelles entrent, celles parties vont à la collection.
    /// Vrai si quelque chose a changé.
    pub fn caler(&mut self, monde: &CartesMonde, annee: i64) -> bool {
        let avant = self.clone();
        let mut gardes = Vec::with_capacity(self.suivis.len());
        for mut s in std::mem::take(&mut self.suivis) {
            if let Some(c) = monde.en_jeu.iter().find(|c| c.id == s.id && c.saison == s.saison) {
                s.subie |= c.en_cours() && !s.conjuree;
                // Une épreuve levée pour tous l'est pour lui aussi.
                if c.levee() && !s.conjuree {
                    s.conjuree = true;
                    self.noter_victoire(&s.id, annee);
                }
                gardes.push(s);
                continue;
            }
            let passee = monde.passees.iter().find(|p| p.id == s.id && p.saison == s.saison);
            if passee.is_some_and(|p| p.levee) && !s.conjuree {
                self.noter_victoire(&s.id, annee);
            } else if s.subie && !s.conjuree {
                self.collection.entry(s.id.clone()).or_default().traversees += 1;
            }
        }
        self.suivis = gardes;
        for c in monde.en_jeu.iter().filter(|c| c.exposee) {
            if self.suivis.iter().any(|s| s.id == c.id && s.saison == c.saison) {
                continue;
            }
            self.collection.entry(c.id.clone()).or_default();
            self.suivis.push(SuiviJoueur {
                id: c.id.clone(),
                saison: c.saison,
                progres: Progres::default(),
                visite: [false; 2],
                reliques: [false; 2],
                conjuree: false,
                subie: c.en_cours(),
            });
        }
        *self != avant
    }

    pub fn noter_victoire(&mut self, id: &str, annee: i64) {
        let s = self.collection.entry(id.to_string()).or_default();
        s.conjurees += 1;
        s.annee = (annee + 1).clamp(1, i64::from(u32::MAX)) as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contexte(graine: u64, saison: i64) -> Contexte {
        Contexte {
            graine,
            saison,
            jps: 28,
            climat: Famille::Temperee,
            epreuves: 2,
            fleaux: true,
            age: 1000,
            fleau_deja: false,
        }
    }

    fn aucune(_: &str) -> bool {
        false
    }

    /// La table suit `cartes.json` : mêmes cartes, même ordre, même saison, même genre.
    #[test]
    fn la_table_suit_le_cahier() {
        let texte = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/conception-cartes/cartes.json")).unwrap();
        let champ = |bloc: &str, cle: &str| -> Option<String> {
            let debut = bloc.find(&format!("\"{cle}\": \""))? + cle.len() + 5;
            Some(bloc[debut..].split('"').next()?.to_string())
        };
        let blocs: Vec<&str> = texte.split("\n {").skip(1).collect();
        assert_eq!(blocs.len(), CARTES.len());
        for (bloc, c) in blocs.iter().zip(&CARTES) {
            assert_eq!(champ(bloc, "id").as_deref(), Some(c.id));
            let saison = ["printemps", "ete", "automne", "hiver"][c.saison.index()];
            assert_eq!(champ(bloc, "saison").as_deref(), Some(saison), "{}", c.id);
            assert_eq!(champ(bloc, "genre").as_deref(), Some(c.genre.cle()), "{}", c.id);
            assert_eq!(champ(bloc, "voie_a").is_some(), c.defis.is_some(), "{}", c.id);
        }
        let n = |g: Genre| CARTES.iter().filter(|c| c.genre == g).count();
        assert_eq!((n(Fleau), n(Corps) + n(Domaine), n(Genre::Faveur)), (9, 25, 16));
        // Seuls les fléaux laissent une relique, et tous.
        assert!(CARTES.iter().all(|c| c.souvenir.is_some() == (c.genre == Fleau)));
    }

    #[test]
    fn la_relique_d_une_epreuve_du_corps_sort_pour_chacun() {
        let en_jeu = |id: &str| CarteEnJeu { exposee: true, ..CarteEnJeu::nouvelle(carte(id).unwrap(), 3, 28, 0, [const { None }; 4]) };
        let mut m = CartesMonde { en_jeu: vec![en_jeu("tiques"), en_jeu("bois")], ..CartesMonde::default() };
        let (mut a, mut b) = (CartesJoueur::default(), CartesJoueur::default());
        a.caler(&m, 0);
        b.caler(&m, 0);
        a.suivi_mut("tiques").unwrap().reliques[0] = true;
        let tiques = &m.en_jeu[0];
        assert!(tiques.relique_sortie(Voie::A, a.suivi("tiques")));
        assert!(!tiques.relique_sortie(Voie::A, b.suivi("tiques")), "l'autre joueur trouve la sienne");
        assert!(!tiques.relique_sortie(Voie::B, a.suivi("tiques")));
        // Le domaine est à tous : une seule relique.
        m.en_jeu[1].reliques[0] = true;
        assert!(m.en_jeu[1].relique_sortie(Voie::A, b.suivi("bois")));
    }

    #[test]
    fn une_relique_ne_sort_que_d_une_construction_ou_d_un_monstre() {
        for c in &CARTES {
            for d in c.defis.iter().flatten() {
                assert!(d.relique.is_none() || matches!(d.but, But::Construction(_)) || matches!(d.sorte, Vaincre(_)), "{}", c.id);
                assert!(d.n[0] >= 1 && d.n[1] >= d.n[0], "{}", c.id);
                // Un objet du mod à prendre ou à servir vient bien d'un coffre du défi.
                if let Prendre(o) | Utiliser(o, _, _) | Rapporter(o) = d.sorte
                    && RELIQUES.contains(&o)
                {
                    assert_eq!(d.relique, Some(o), "{}", c.id);
                }
            }
        }
    }

    #[test]
    fn chaque_climat_garde_de_quoi_remplir_une_main() {
        for climat in [Famille::Temperee, Famille::Froide, Famille::Aride, Famille::Tropicale, Famille::Savane, Famille::Ocean] {
            for s in 0..4 {
                let t = tirer(&Contexte { climat, ..contexte(7, s) }, &aucune);
                assert!(t.corps.len() >= 1 && t.domaine.len() >= 2 && t.faveur.len() >= 2, "{climat:?} {s} {t:?}");
            }
        }
        // Pas de grand hiver dans la jungle.
        assert!(!carte("gel").unwrap().permise(Famille::Tropicale));
    }

    #[test]
    fn le_tirage_est_le_meme_pour_la_meme_graine() {
        for s in 0..8 {
            assert_eq!(tirer(&contexte(42, s), &aucune), tirer(&contexte(42, s), &aucune));
        }
        let mains: std::collections::HashSet<String> =
            (0..200).map(|g| tirer(&contexte(g, 3), &aucune)).map(|t| format!("{}{}{}", t.corps[0].id, t.domaine[0].id, t.faveur[0].id)).collect();
        assert!(mains.len() > 40, "{} mains d'hiver", mains.len());
        // Les cartes viennent toutes de la bonne saison et du bon genre.
        for g in 0..50 {
            let t = tirer(&contexte(g, 2), &aucune);
            assert!(t.corps.iter().all(|c| c.saison == Automne && c.genre == Corps));
            assert!(t.domaine.iter().all(|c| c.saison == Automne && c.genre != Corps));
        }
    }

    #[test]
    fn un_fleau_vient_une_saison_sur_trois_et_un_an_sur_cinq_n_en_a_pas() {
        let (mut saisons, mut sans) = (0, 0);
        const ANS: i64 = 4000;
        for a in 0..ANS {
            let mut deja = false;
            for s in 0..4 {
                let c = Contexte { fleau_deja: deja, ..contexte(99, a * 4 + s) };
                let fleau = tirer(&c, &aucune).domaine[0].genre == Fleau;
                assert!(!(fleau && deja), "un seul par an");
                saisons += i64::from(tirer(&Contexte { fleau_deja: false, ..c }, &aucune).domaine[0].genre == Fleau);
                deja |= fleau;
            }
            sans += i64::from(!deja);
        }
        let part = saisons as f32 / (ANS * 4) as f32;
        assert!((part - 1.0 / 3.0).abs() < 0.02, "{part}");
        let part = sans as f32 / ANS as f32;
        assert!((part - 0.2).abs() < 0.03, "{part}");
    }

    #[test]
    fn un_jeune_monde_est_menage() {
        for g in 0..300 {
            // Né pendant la saison : une faveur seule.
            let t = tirer(&Contexte { age: -5, ..contexte(g, 1) }, &aucune);
            assert!(t.corps.is_empty() && t.domaine.is_empty() && !t.faveur.is_empty());
            let t = tirer(&Contexte { age: 0, ..contexte(g, 0) }, &aucune);
            assert!(t.corps.is_empty());
            // Départ en fin d'été : l'automne vient au sixième jour, son fléau au treizième, trop tôt.
            let t = tirer(&Contexte { age: 6, ..contexte(g, 2) }, &aucune);
            assert!(!t.corps.is_empty() && t.domaine.iter().all(|c| c.genre == Domaine));
        }
        // Au 21e jour, le fléau du huitième jour tombe au 28e : permis.
        assert!((0..300).any(|g| tirer(&Contexte { age: 21, ..contexte(g, 2) }, &aucune).domaine[0].genre == Fleau));
        assert!(!(0..300).any(|g| tirer(&Contexte { age: 20, ..contexte(g, 2) }, &aucune).domaine[0].genre == Fleau));
    }

    #[test]
    fn la_difficulte_et_les_reglages_bornent_la_main() {
        let mut r = Reglages::default();
        assert_eq!(nombre_d_epreuves(&r), 2);
        r.difficulte = Difficulte::Accessible;
        assert_eq!(nombre_d_epreuves(&r), 1);
        r.cartes_epreuves = Some(0);
        assert_eq!(nombre_d_epreuves(&r), 0);
        let (mut corps, mut domaine) = (0, 0);
        for g in 0..200 {
            let t = tirer(&Contexte { epreuves: 1, fleaux: false, ..contexte(g, 3) }, &aucune);
            assert!(t.corps.is_empty() != t.domaine.is_empty(), "une seule épreuve");
            corps += usize::from(!t.corps.is_empty());
            domaine += usize::from(!t.domaine.is_empty());
            assert!(t.domaine.iter().all(|c| c.genre == Domaine), "aucun fléau");
            let t = tirer(&Contexte { epreuves: 0, ..contexte(g, 3) }, &aucune);
            assert!(t.corps.is_empty() && t.domaine.is_empty());
        }
        assert!(corps > 60 && domaine > 60);
    }

    #[test]
    fn une_carte_maitresse_ne_revient_plus() {
        for g in 0..50 {
            let t = tirer(&contexte(g, 3), &|id| id == "grippe" || id == "gel");
            assert!(t.corps.iter().chain(&t.domaine).all(|c| c.id != "grippe" && c.id != "gel"));
        }
    }

    #[test]
    fn un_module_coupe_ecarte_ses_cartes() {
        let r = Reglages::default();
        assert!(CARTES.iter().all(|c| jouable(c.id, &r)), "tout allumé, tout se tire");
        // Chaque ligne de la table nomme une carte, une seule fois.
        for (i, (id, b)) in BESOINS.iter().enumerate() {
            assert!(carte(id).is_some() && !b.is_empty() && !BESOINS[..i].iter().any(|(autre, _)| autre == id), "{id}");
        }
        let mut sans = Reglages { nuit_compte: false, ..Reglages::default() };
        assert!(!jouable("grippe", &sans) && !jouable("engelures", &sans) && jouable("scorbut", &sans));
        sans.nuit_compte = true;
        sans.vent_actif = false;
        assert!(!jouable("tempetes", &sans) && !jouable("vents", &sans) && jouable("brume", &sans));
        sans.modules.elevage = false;
        sans.modules.conservation = false;
        for g in 0..60 {
            for s in 0..4 {
                let t = tirer(&contexte(g, s), &|id| !jouable(id, &sans));
                assert!(t.corps.iter().chain(&t.domaine).chain(&t.faveur).all(|c| jouable(c.id, &sans)));
            }
        }
        assert!(!jouable("troupeau", &sans) && !jouable("mouches", &sans) && !jouable("toux", &sans));
        let simple = Reglages { modele_habitat: ModeleHabitat::Simple, ..Reglages::default() };
        assert!(!jouable("toux", &simple) && jouable("gel", &simple));
    }

    #[test]
    fn les_cartes_incompatibles_se_reconnaissent() {
        assert!(!compatibles("engelures", "gel") && !compatibles("gel", "engelures"));
        assert!(!compatibles("canicule", "insolation"));
        assert!(compatibles("grippe", "gel"));
        for paire in INCOMPATIBLES.iter().flatten() {
            assert!(carte(paire).is_some());
        }
    }

    #[test]
    fn les_jours_suivent_le_cahier() {
        // Hiver de la première année : jours 84 à 111.
        assert_eq!(carte("grippe").unwrap().jours(3, 28), (84, 112));
        assert_eq!(carte("gel").unwrap().jours(3, 28), (91, 112));
        // La rouille dure jusqu'à la fin de l'été, le mal du bois un an.
        assert_eq!(carte("rouille").unwrap().jours(0, 28), (7, 56));
        assert_eq!(carte("bois").unwrap().jours(2, 28), (63, 63 + 112));
        assert_eq!(carte("ruches").unwrap().jours(0, 28), (0, 28));
        // Une saison plus courte rapproche tout, une plus longue ne change rien.
        assert_eq!(carte("gel").unwrap().jours(3, 14), (46, 56));
        assert_eq!(carte("gel").unwrap().jours(0, 1), (0, 1));
        assert_eq!(carte("gel").unwrap().jours(0, 56), (7, 56));
        assert_eq!((jours_de_presage(false, 28), jours_de_presage(true, 28)), (3, 7));
        assert_eq!((jours_de_presage(false, 14), jours_de_presage(true, 14)), (2, 4));
        assert_eq!(jours_de_presage(false, 1), 1);
    }

    fn en_jeu(id: &str, saison: i64) -> CarteEnJeu {
        CarteEnJeu::nouvelle(carte(id).unwrap(), saison, 28, 0, [None, None, None, None])
    }

    #[test]
    fn un_monde_de_l_alpha_4_attend_la_saison_suivante() {
        let mut m = CartesMonde::default();
        // Jour 40 d'un monde né au jour 0 : en plein été, rien ne tombe.
        assert_eq!(m.journee(40, 0, 28), (vec![], ATirer::Rien));
        assert_eq!(m.journee(48, 0, 28).1, ATirer::Rien);
        // Sept jours avant l'automne, la main se tire.
        assert_eq!(m.journee(49, 0, 28).1, ATirer::Saison(2));
        // Déjà commencé depuis deux jours, dans sa première saison : il attend aussi.
        assert_eq!(CartesMonde::default().journee(2, 0, 28).1, ATirer::Rien);
        // Un monde neuf tire tout de suite sa faveur.
        assert_eq!(CartesMonde::default().journee(0, 0, 28).1, ATirer::Saison(0));
        // Départ en fin d'été.
        assert_eq!(CartesMonde::default().journee(50, 50, 28).1, ATirer::Saison(1));
    }

    #[test]
    fn une_carte_commence_finit_et_laisse_sa_trace() {
        let mut m = CartesMonde { saison_tiree: Some(2), ..CartesMonde::default() };
        assert_eq!(m.journee(77, 0, 28).1, ATirer::Saison(3));
        m.ranger(3, vec![en_jeu("grippe", 3), en_jeu("gel", 3), en_jeu("boissec", 3)]);
        assert_eq!(m.annee_fleau, Some(0));
        assert!(m.fleau_deja(3, 28));
        assert_eq!(m.jour_du_presage(3, 28), 77, "sept jours avec un fléau");
        // Le présage tombe : les trois cartes s'exposent, une fois.
        assert_eq!(m.journee(77, 0, 28).0.len(), 3);
        assert!(m.trouver("gel").unwrap().ouverte(), "le défi est ouvert dès le présage");
        assert_eq!(m.journee(78, 0, 28), (vec![], ATirer::Rien));
        assert!(m.faveur("boissec").is_none());
        let ev = m.journee(84, 0, 28).0;
        assert_eq!(ev, vec![Evenement::Commencee("grippe".into()), Evenement::Commencee("boissec".into())]);
        assert!(!m.trouver("gel").unwrap().en_cours());
        assert_eq!(m.journee(91, 0, 28).0, vec![Evenement::Commencee("gel".into())]);
        assert_eq!(m.faveur("boissec"), Some(false));
        // Vaincre le fléau double aussitôt la faveur.
        assert!(m.conjurer("gel", 95));
        assert!(!m.conjurer("gel", 96), "une seule fois");
        assert!(!m.conjurer("boissec", 96), "une faveur ne se conjure pas");
        assert_eq!(m.faveur("boissec"), Some(true));
        assert_eq!((m.rang("gel"), m.trouver("gel").unwrap().rang()), (Rang::II, Rang::I), "le rang de la main ne bouge pas");
        assert!(m.trouver("gel").unwrap().levee());
        // Le printemps emporte tout, et ouvre le bilan de l'année.
        let (ev, tirage) = m.journee(112, 0, 28);
        assert_eq!(ev.len(), 3);
        assert!(ev.contains(&Evenement::Finie { id: "gel".into(), levee: true }));
        assert_eq!(tirage, ATirer::Saison(4), "aucune main n'avait été tirée");
        let b = m.bilan_passe.unwrap();
        assert_eq!((b.annee, b.conjurees, b.traversees), (0, 1, 1));
        assert_eq!(m.bilan.annee, 1);
        assert_eq!(m.passees.len(), 3);
    }

    #[test]
    fn sans_fleau_le_presage_attend_trois_jours() {
        let mut m = CartesMonde { saison_tiree: Some(2), ..CartesMonde::default() };
        m.ranger(3, vec![en_jeu("grippe", 3), en_jeu("toux", 3), en_jeu("boissec", 3)]);
        assert!(m.journee(80, 0, 28).0.is_empty());
        assert!(!m.trouver("toux").unwrap().ouverte());
        let mut j = CartesJoueur::default();
        assert!(!j.caler(&m, 0), "rien n'est montré avant le présage");
        assert_eq!(m.journee(81, 0, 28).0.len(), 3);
        assert!(j.caler(&m, 0));
        assert!(!m.trouver("boissec").unwrap().ouverte(), "une faveur n'a pas de défi");
    }

    #[test]
    fn une_carte_conjuree_dans_la_saison_se_reconnait() {
        let mut m = CartesMonde { saison_tiree: Some(3), ..CartesMonde::default() };
        m.ranger(3, vec![en_jeu("toux", 3), en_jeu("grippe", 3)]);
        m.journee(84, 0, 28);
        let mut j = CartesJoueur::default();
        j.caler(&m, 0);
        assert!(!m.deja_conjuree("toux", 3, Some(&j)) && !m.deja_conjuree("grippe", 3, Some(&j)));
        m.conjurer("toux", 85);
        j.suivi_mut("grippe").unwrap().conjuree = true;
        assert!(m.deja_conjuree("toux", 3, None) && !m.deja_conjuree("grippe", 3, None) && m.deja_conjuree("grippe", 3, Some(&j)));
        assert!(!m.deja_conjuree("toux", 7, Some(&j)), "l'hiver suivant, elle se rejoue");
    }

    #[test]
    fn la_vue_du_client_dit_ce_qui_agit() {
        let c = CarteVue {
            id: "grippe".into(),
            debut: 0,
            fin: 28,
            conjurations: 0,
            commencee: true,
            conjuree: false,
            atteint: None,
            doublee: false,
            progres: Progres::default(),
            lieux: [None, None],
        };
        let mut v = VueCartes { actif: true, boussole: false, cartes: vec![c] };
        assert!(v.active("grippe") && !v.active("toux"));
        v.cartes[0].conjuree = true;
        assert!(!v.active("grippe"));
        v.cartes[0].conjuree = false;
        v.actif = false;
        assert!(!v.active("grippe"));
    }

    #[test]
    fn deux_epreuves_conjurees_doublent_la_faveur() {
        let mut m = CartesMonde::default();
        m.ranger(3, vec![en_jeu("grippe", 3), en_jeu("toux", 3), en_jeu("boissec", 3)]);
        m.journee(100, 0, 28);
        m.conjurer("toux", 100);
        assert_eq!(m.faveur("boissec"), Some(false));
        m.conjurer("grippe", 100);
        assert_eq!(m.faveur("boissec"), Some(true));
        assert!(m.trouver("grippe").unwrap().en_cours(), "le corps ne se lève que joueur par joueur");
        // Une faveur seule n'est pas doublée.
        let mut m = CartesMonde::default();
        m.ranger(3, vec![en_jeu("boissec", 3)]);
        m.journee(100, 0, 28);
        assert_eq!(m.faveur("boissec"), Some(false));
    }

    #[test]
    fn le_mal_du_bois_passe_les_saisons() {
        let mut m = CartesMonde { saison_tiree: Some(1), ..CartesMonde::default() };
        m.ranger(2, vec![en_jeu("bois", 2)]);
        m.journee(63, 0, 28);
        m.ranger(3, vec![en_jeu("grippe", 3)]);
        m.journee(84, 0, 28);
        assert_eq!(m.en_jeu.len(), 2);
        assert!(m.fleau_deja(5, 28), "il court encore au deuxième été");
        assert!(m.trouver("bois").unwrap().en_cours());
        m.saison_tiree = Some(6);
        assert!(m.journee(174, 0, 28).0.iter().all(|e| *e != Evenement::Finie { id: "bois".into(), levee: false }));
        assert!(m.journee(175, 0, 28).0.contains(&Evenement::Finie { id: "bois".into(), levee: false }));
    }

    #[test]
    fn un_calendrier_deplace_ne_bloque_pas_les_cartes() {
        let mut m = CartesMonde { saison_tiree: Some(7), ..CartesMonde::default() };
        m.ranger(7, vec![en_jeu("grippe", 7)]);
        // Retour en arrière : la main lointaine s'en va, celle de la saison se tire.
        let (_, t) = m.journee(30, 0, 28);
        assert!(m.en_jeu.is_empty());
        assert_eq!(t, ATirer::Saison(1));
        // Saut en avant de plusieurs saisons.
        m.ranger(1, vec![en_jeu("insolation", 1)]);
        let (ev, t) = m.journee(28 * 9 + 3, 0, 28);
        assert_eq!(ev, vec![Evenement::Finie { id: "insolation".into(), levee: false }]);
        assert_eq!(t, ATirer::Saison(9));
    }

    #[test]
    fn les_cartes_a_monstres_ne_vont_pas_en_paisible() {
        assert!(FAITES_DE_MONSTRES.iter().chain(&UNE_VOIE_DE_MONSTRES).all(|id| carte(id).is_some()));
        assert!(demande_des_monstres("pillards", Rang::I) && demande_des_monstres("loups", Rang::I));
        assert!(!demande_des_monstres("toux", Rang::II) && demande_des_monstres("toux", Rang::III));
        // Un vagabond à vaincre est un monstre : toute voie `Vaincre` est dans la liste.
        for c in CARTES.iter().filter(|c| c.defis.iter().flatten().any(|d| matches!(d.sorte, Sorte::Vaincre(_)))) {
            assert!(demande_des_monstres(c.id, Rang::III), "{}", c.id);
        }
        // Il reste des fléaux et des épreuves à chaque saison.
        for saison in [Printemps, Ete, Automne, Hiver] {
            for genre in [Genre::Fleau, Genre::Corps, Genre::Domaine] {
                assert!(CARTES.iter().any(|c| c.saison == saison && c.genre == genre && !demande_des_monstres(c.id, Rang::III)), "{saison:?} {genre:?}");
            }
        }
    }

    #[test]
    fn le_rang_dit_ce_qu_il_change_a_l_effet() {
        assert_eq!(effet_du_rang("gel", Rang::I), None);
        assert_eq!(effet_du_rang("gel", Rang::II), Some(("cartes_effet_froid", Some([22.5, 15.0]))));
        assert_eq!(effet_du_rang("canicule", Rang::III), Some(("cartes_effet_chaud", Some([15.0, 10.0]))), "bornée à 15 °C");
        assert_eq!(effet_du_rang("rats", Rang::II), Some(("cartes_effet_rang2", None)));
        assert_eq!(effet_du_rang("rats", Rang::III), Some(("cartes_effet_rang3", None)));
        assert!(EFFET_FIXE.iter().all(|id| effet_du_rang(id, Rang::III) == Some(("cartes_effet_fixe", None))));
        assert_eq!(effet_du_rang("boissec", Rang::III), None);
    }

    #[test]
    fn les_rangs_montent_et_durcissent_le_defi() {
        assert_eq!([0, 1, 2, 3, 9].map(Rang::de), [Rang::I, Rang::II, Rang::III, Rang::Maitresse, Rang::Maitresse]);
        assert_eq!([Rang::I, Rang::II, Rang::III].map(Rang::force), [1.0, 1.5, 2.0]);
        let toux = carte("toux").unwrap().defi(Voie::A).unwrap();
        assert_eq!((toux.objectif(Rang::I), toux.objectif(Rang::II), toux.objectif(Rang::III)), (8, 16, 16));
        let mut p = Progres::default();
        assert!(!p.avancer(Voie::A, 5, 8));
        assert!(p.avancer(Voie::A, 5, 8) && !p.avancer(Voie::A, 5, 8), "réussie une seule fois");
        assert_eq!(p.fait, [8, 0]);
        assert!(p.gagne(Rang::I) && p.gagne(Rang::II) && !p.gagne(Rang::III));
        p.avancer(Voie::B, u32::MAX, 4);
        assert!(p.gagne(Rang::III));
        let mut p = Progres::default();
        p.montrer(Voie::B, 99, 8);
        assert_eq!((p.fait[1], p.voies[1]), (8, false), "montrer ne fait pas gagner");
        p.montrer(Voie::B, 2, 8);
        assert_eq!(p.fait[1], 2);
    }

    #[test]
    fn le_sel_range_compte_une_fois() {
        assert_eq!(apres_un_depot(0, 0, 12, 12), 12);
        assert_eq!(apres_un_depot(5, 30, 34, 12), 9, "ce qui était déjà là ne compte pas");
        // Un sel sorti et remis douze fois reste un sel.
        let mut fait = 0;
        for _ in 0..12 {
            fait = apres_un_depot(fait, 0, 1, 12);
            fait = apres_un_depot(fait, 1, 0, 12);
        }
        assert_eq!(fait, 0);
        // Une réserve déjà garnie : sortir les douze, puis les ranger.
        assert_eq!(apres_un_depot(apres_un_depot(0, 12, 0, 12), 0, 12, 12), 12);
        assert_eq!(apres_un_depot(10, 0, 64, 12), 12);
    }

    #[test]
    fn la_collection_note_chaque_carte_une_fois() {
        let mut m = CartesMonde::default();
        m.ranger(3, vec![en_jeu("grippe", 3), en_jeu("toux", 3), en_jeu("boissec", 3)]);
        let mut j = CartesJoueur::default();
        m.journee(81, 0, 28);
        assert!(j.caler(&m, 0));
        assert!(!j.caler(&m, 0), "rien de neuf");
        assert_eq!(j.collection.len(), 3);
        m.journee(100, 0, 28);
        j.caler(&m, 0);
        // La toux est levée par un autre joueur : elle entre conjurée dans sa collection.
        m.conjurer("toux", 100);
        j.caler(&m, 0);
        j.caler(&m, 0);
        assert_eq!(j.collection["toux"], Souvenir { traversees: 0, conjurees: 1, annee: 1 });
        // Il était parti à la fin de la saison : il l'apprend à son retour.
        m.journee(112, 0, 28);
        j.caler(&m, 1);
        assert_eq!(j.collection["grippe"].traversees, 1);
        assert_eq!(j.collection["boissec"].traversees, 1);
        assert_eq!(j.collection["toux"].conjurees, 1);
        assert!(j.suivis.is_empty());
        for _ in 0..3 {
            j.noter_victoire("grippe", 2);
        }
        assert_eq!(maitrises(&j.collection), 1);
    }
}
