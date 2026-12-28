//! Les effets et les défis des cartes du printemps. Mode d'emploi : `docs/lots/cartes-socle.md`, bilan :
//! `docs/lots/cartes-printemps.md`. Les règles sont dans `domaine::cartes_printemps`.
//!
//! `EFFETS` et `TEMPS` sont recalculés une fois par seconde au tic de l'Overworld ; les crochets appelés
//! souvent (pousse d'une culture, tempête) ne lisent qu'eux.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock, RwLock};

use mod_api::{
    AttributeModifier, AttributeOperation, BiomeSearch, BlockKey, BlockState, BlockUpdateFlags, Compound, EntityRef, EquipmentSlot,
    Flow, Hand, Heightmap, Holder, Host, ItemKey, ItemStack, LeashHolder, LevelHost, LevelRef, LevelWriteHost, LightLayer, LivingRef,
    MobCategory, ModifierLifetime, ParticleKey, ParticleOptions, PlayerRef, ServerHost, SpawnReason, Tag, Text,
};

use crate::domaine::ambiance::ticks_vers_heure;
use crate::domaine::cartes::{CarteEnJeu, Evenement, Voie, objets};
use crate::domaine::cartes_printemps::{self as regles, Champ, Effets, Pas, Sort, Source, Temps, Veille};
use crate::domaine::cultures::Plage;
use crate::domaine::maladie::Provenance;
use crate::domaine::meteo::{Hasard, MeteoJour};
use crate::domaine::{elevage, lieux as geo};
use crate::jeu::bouilloire::{etat_texte, poser, proprietes};
use crate::jeu::etat::{self, ContexteMonde, PRINTEMPS_JOUEUR, PRINTEMPS_MONDE, PrintempsJoueur, verrou};
use crate::jeu::file::FileParDimension;
use crate::jeu::format::nombre_texte;
use crate::jeu::lecture::{self, OVERWORLD};
use crate::jeu::{air, betes, cartes, cultures, eau, gourde, lieux, reserves, serveur, thermique};

/// Le champ et l'étable d'un joueur : plus loin que son seuil (`cartes::RAYON_DE_LA_MAISON`).
const RAYON_DU_DOMAINE: f32 = 64.0;
/// « Un village situé à plus de 800 blocs », « une ruche prise à plus de 800 blocs ».
const LOIN: f32 = 800.0;
/// Plus loin que tant de blocs, on n'est plus au pays : le miel, les épis et les abeilles comptent.
const HORS_DU_PAYS: f32 = 300.0;

const ABEILLE: &str = "minecraft:bee";
const BOUTEILLE: &str = "minecraft:glass_bottle";
const MIEL: &str = "minecraft:honey_bottle";
const BAIES_LUMINEUSES: &str = "minecraft:glow_berries";
/// L'étiquette d'une abeille prise dans une cerisaie, et la marque d'une ruche prise au loin.
const ETIQUETTE_CERISAIE: &str = "realistic_survival.cerisaie";
const CLE_RUCHE: &str = "realistic_survival:ruche_d_ailleurs";

// ---------------------------------------------------------------- état en mémoire

static EFFETS: RwLock<Effets> = RwLock::new(Effets {
    rouille: None,
    crue: None,
    ruches: false,
    mises_bas: None,
    portees: None,
    seve: None,
    etape: None,
    pluie_douce: None,
});
/// Le ciel demandé aujourd'hui et demain, tel que la météo du monde l'a reçu.
static TEMPS: Mutex<(Temps, Temps)> =
    Mutex::new((Temps { crue: None, douce: None, gelee: 0.0 }, Temps { crue: None, douce: None, gelee: 0.0 }));
/// Le dernier tic où il pleuvait sur la Surface.
static DERNIERE_PLUIE: AtomicI64 = AtomicI64::new(i64::MIN / 2);
/// Les places semées du grain ancien ; la pièce jointe a été relue ; elle est à écrire.
static GRAIN_ANCIEN: RwLock<Vec<[i32; 3]>> = RwLock::new(Vec::new());
static GRAIN_LU: AtomicBool = AtomicBool::new(false);
static GRAIN_A_ECRIRE: AtomicBool = AtomicBool::new(false);
const MAX_GRAIN_ANCIEN: usize = 64;

/// Les petits en plus, qui naissent au tic du niveau : espèce, position, robe des parents.
static JUMEAUX: FileParDimension<(String, [f64; 3], Compound)> = FileParDimension::new(64);
/// Les pousses d'arbre que la sève presse.
static A_GRANDIR: FileParDimension<[i32; 3]> = FileParDimension::new(256);
/// Les plantes restées sans fruit faute d'abeilles : place et message.
static SANS_FRUIT: FileParDimension<([i32; 3], &'static str)> = FileParDimension::new(64);

/// Un sondage de la mer autour d'un navire.
#[derive(Clone, Copy, Debug, Default)]
struct Sondage {
    centre: [i32; 2],
    faits: usize,
    terre: bool,
    /// Le sondage d'avant n'avait pas vu de terre : il vaut tant que celui-ci n'est pas fini.
    large: bool,
}

#[derive(Default)]
struct Memoire {
    etat: Option<PrintempsJoueur>,
    /// Le jour des messages déjà dits, et ces messages.
    dits: (i64, HashSet<&'static str>),
    pollen: bool,
    eternue_a: i64,
    coup_rate_jusqu_a: i64,
    /// Où il était à la seconde d'avant, et s'il a marché depuis.
    dernier_lieu: Option<[f64; 3]>,
    marche: bool,
    fievre: Option<bool>,
    /// L'allure posée sur le joueur, puis sur sa monture : entité et modificateur.
    allure: Option<(u32, f32)>,
    monture: Option<(u32, f32)>,
    veille_du_feu: Veille,
    /// Le feu de veille, et s'il brûle à nu : la pluie éteint celui-là, le mod le ranime.
    feu: Option<([i32; 3], bool)>,
    veille_en_mer: Veille,
    mer: Option<Sondage>,
    /// Un nid sauvage dont le miel est en train d'être pris.
    nid: Option<([i32; 3], i64)>,
    maison: Option<[i32; 3]>,
}

static JOUEURS: LazyLock<Mutex<HashMap<u128, Memoire>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Jamais d'appel au jeu dans `f` : le verrou est tenu.
fn memoire<T>(uuid: u128, f: impl FnOnce(&mut Memoire) -> T) -> T {
    f(verrou(&JOUEURS).entry(uuid).or_default())
}

pub fn effets() -> Effets {
    *EFFETS.read().unwrap_or_else(|e| e.into_inner())
}

struct Cles {
    pomme: ItemKey,
    ruches: [BlockKey; 2],
    chaudrons: [BlockKey; 2],
    eclaboussure: ParticleKey,
}

static CLES: OnceLock<Cles> = OnceLock::new();

/// Les pousses d'arbre du jeu ; l'azalée est une plante des grottes, elle n'en est pas.
const POUSSES: [&str; 10] = [
    "minecraft:oak_sapling",
    "minecraft:spruce_sapling",
    "minecraft:birch_sapling",
    "minecraft:jungle_sapling",
    "minecraft:acacia_sapling",
    "minecraft:dark_oak_sapling",
    "minecraft:pale_oak_sapling",
    "minecraft:cherry_sapling",
    "minecraft:poplar_sapling",
    "minecraft:mangrove_propagule",
];

pub fn retenir(registrar: &mut dyn mod_api::Registrar) {
    let _ = CLES.set(Cles {
        pomme: registrar.item_key("minecraft:apple"),
        ruches: ["minecraft:bee_nest", "minecraft:beehive"].map(|n| registrar.block_key(n)),
        chaudrons: ["minecraft:cauldron", "minecraft:water_cauldron"].map(|n| registrar.block_key(n)),
        eclaboussure: registrar.particle_key("minecraft:splash"),
    });
    for nom in POUSSES {
        let k = registrar.block_key(nom);
        registrar.block_part(k, PousseDArbre);
    }
}

/// L'état gardé d'un joueur, relu une fois ; les comptes d'un printemps passé s'effacent.
fn etat_de(h: &mut dyn ServerHost, uuid: u128) -> Option<PrintempsJoueur> {
    let connu = memoire(uuid, |m| m.etat.clone());
    let mut e = match connu {
        Some(e) => e,
        None => serveur::lire_garde(h, &PRINTEMPS_JOUEUR, Holder::Player(uuid))?,
    };
    if let Some(s) = saison_de_la_main()
        && e.saison != s
    {
        e = PrintempsJoueur { saison: s, miel: 0, epis: 0, piqure: None, ..e };
    }
    memoire(uuid, |m| m.etat = Some(e.clone()));
    Some(e)
}

fn changer_l_etat(h: &mut dyn ServerHost, uuid: u128, f: impl FnOnce(&mut PrintempsJoueur)) {
    let Some(mut e) = etat_de(h, uuid) else { return };
    let avant = e.clone();
    f(&mut e);
    if e != avant {
        memoire(uuid, |m| m.etat = Some(e.clone()));
        serveur::ecrire_garde(h, &PRINTEMPS_JOUEUR, Holder::Player(uuid), e);
    }
}

/// La saison absolue de la main de printemps en jeu.
fn saison_de_la_main() -> Option<i64> {
    let m = cartes::monde()?;
    ["foins", "tiques", "gelees"].iter().filter_map(|id| m.trouver(id)).map(|c| c.saison).max()
}

// ---------------------------------------------------------------- petites lectures

/// Le défi de cette carte est-il ouvert à ce joueur ?
fn ouverte(uuid: u128, id: &str) -> bool {
    cartes::monde().is_some_and(|m| m.trouver(id).is_some_and(CarteEnJeu::ouverte)) && !cartes::suivi(uuid, id).is_some_and(|s| s.conjuree)
}

fn en_surface(h: &dyn Host, joueur: PlayerRef) -> bool {
    joueur.dimension(h).is_some_and(|d| d.to_string() == OVERWORLD)
}

/// À quelle distance de chez lui, à plat ? `None` hors de la Surface.
fn de_chez_lui(h: &dyn Host, joueur: PlayerRef, pos: [i32; 3]) -> Option<f32> {
    if !en_surface(h, joueur) {
        return None;
    }
    cartes::maison(h, joueur).map(|m| geo::distance(m, pos))
}

fn chez_lui(h: &dyn Host, joueur: PlayerRef, pos: [i32; 3], rayon: f32) -> bool {
    de_chez_lui(h, joueur, pos).is_some_and(|d| d <= rayon)
}

/// Dit dans la discussion, une fois par jour du calendrier.
fn dire_une_fois(h: &mut dyn ServerHost, joueur: PlayerRef, cle: &'static str, args: Vec<Text>) {
    let jour = etat::monde().jour();
    let neuf = memoire(joueur.uuid(), |m| {
        if m.dits.0 != jour {
            m.dits = (jour, HashSet::new());
        }
        m.dits.1.insert(cle)
    });
    if neuf {
        eau::ecrire(h, joueur, cle, args);
    }
}

fn tirage(sel: u64) -> f32 {
    let mut h = Hasard::new((etat::game_time() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ sel);
    h.suivant();
    h.fraction()
}

fn en_main(h: &dyn Host, pile: Option<&ItemStack>, id: &str) -> bool {
    pile.is_some_and(|s| s.item().id(h) == id)
}

fn prendre_un(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pile: &ItemStack) {
    if !joueur.is_creative(h).unwrap_or(false) {
        let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, pile.clone().shrink(1));
    }
}

fn n(v: u32) -> Text {
    Text::literal(v.to_string())
}

// ---------------------------------------------------------------- ciel

fn temps_voulu(m: &ContexteMonde) -> (Temps, Temps) {
    let Some(c) = cartes::monde() else { return Default::default() };
    let jour = m.jour();
    let nuit = !crate::domaine::climat::de_jour(ticks_vers_heure(m.day_time));
    (regles::temps(&c, m.graine, jour, nuit), regles::temps(&c, m.graine, jour.saturating_add(1), false))
}

/// La météo d'aujourd'hui et de demain, changée par les cartes : la seule règle, appelée quand
/// `serveur::tick_niveau` tire la météo.
pub fn meteo(m: &ContexteMonde, aujourd_hui: MeteoJour, demain: MeteoJour) -> (MeteoJour, MeteoJour) {
    let t = temps_voulu(m);
    *verrou(&TEMPS) = t;
    (t.0.appliquer(aujourd_hui), t.1.appliquer(demain))
}

/// La pluie douce ne lève pas de tempête.
pub fn sans_tempete() -> bool {
    verrou(&TEMPS).0.douce.is_some()
}

// ---------------------------------------------------------------- cultures

fn champ(dimension: &str, pos: [i32; 3], nom: &str, pl: &Plage, age: Option<u8>, lumiere_ciel: i32) -> Champ {
    let fruit = match nom {
        "minecraft:pumpkin_stem" | "minecraft:melon_stem" => age == Some(7),
        "minecraft:sweet_berry_bush" => age.is_some_and(|a| a >= 1),
        _ => false,
    };
    Champ {
        cave: pl.cave,
        laboure: pl.terre_labouree,
        ciel: lumiere_ciel > 0 && dimension == OVERWORLD,
        y_sol: pos[1] - 1,
        ancien: GRAIN_ANCIEN.read().unwrap_or_else(|e| e.into_inner()).contains(&pos),
        fruit,
        place: regles::part_du_lieu(pos),
    }
}

/// Ce que les cartes font d'une culture à un tic. Sans carte de culture en jeu, rien n'est lu.
pub fn sort(dimension: &str, pos: [i32; 3], nom: &str, pl: &Plage, age: Option<u8>, lumiere_ciel: i32, tirage: f32) -> Sort {
    let e = effets();
    if e.rouille.is_none() && e.crue.is_none() && !e.ruches && e.seve.is_none() {
        return Sort::Pousse(1.0);
    }
    regles::culture(&e, &champ(dimension, pos, nom, pl, age, lumiere_ciel), tirage)
}

/// Une tige ou un buisson n'a pas donné son fruit : les joueurs proches l'apprennent.
pub fn sans_fruit(dimension: &str, pos: [i32; 3]) {
    SANS_FRUIT.pousser_une_fois(dimension, (pos, "printemps_sans_abeilles"));
}

/// Pourquoi une carte arrête cette culture, pour qui l'examine ou lui donne de la poudre d'os.
pub fn arret(dimension: &str, pos: [i32; 3], nom: &str, pl: &Plage, age: Option<u8>, lumiere_ciel: i32) -> Option<&'static str> {
    match sort(dimension, pos, nom, pl, age, lumiere_ciel, 1.0) {
        Sort::Pousse(_) => None,
        Sort::SansAbeille => Some("printemps_etat_abeilles"),
        Sort::Meurt(regles::Perte::Rouille) => Some("printemps_etat_rouille"),
        Sort::Meurt(regles::Perte::Crue) => Some("printemps_etat_crue"),
        Sort::Refuse if effets().rouille.is_some() && !champ(dimension, pos, nom, pl, age, lumiere_ciel).ancien => Some("printemps_etat_rouille"),
        Sort::Refuse => Some("printemps_etat_crue"),
    }
}

/// La sève montante : un tic aléatoire de plus, de temps en temps, pour une pousse d'arbre.
struct PousseDArbre;

#[mod_api::horizon_part]
impl mod_api::BlockPart for PousseDArbre {
    fn random_tick(&self, _level: &mut dyn LevelWriteHost, event: &mut mod_api::RandomTickEvent) -> Flow {
        let chance = regles::coup_de_seve(effets().seve);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if chance > 0.0 && tirage((pos[0] as u32 as u64) << 32 | pos[2] as u32 as u64) < chance {
            A_GRANDIR.pousser_une_fois(&cultures::nom_dimension(event.dimension), pos);
        }
        Flow::Continue
    }
}

// ---------------------------------------------------------------- secondes

/// Une carte s'expose, commence, finit ou est conjurée.
pub fn evenement(_h: &mut dyn ServerHost, e: &Evenement) {
    if let Evenement::Commencee(id) = e
        && id == "gelees"
        && let Some(c) = cartes::monde().as_ref().and_then(|m| m.trouver("gelees"))
    {
        let nuits = regles::nuits_de_gelee(etat::monde().graine, c.debut, c.fin);
        serveur::journal(&format!("cartes : gelées tardives, nuits des jours {:?}", nuits.iter().map(|j| j + 1).collect::<Vec<_>>()));
    }
    // Le grain ancien n'est épargné que le temps de sa rouille.
    if let Evenement::Finie { id, .. } = e
        && id == "rouille"
    {
        GRAIN_ANCIEN.write().unwrap_or_else(|e| e.into_inner()).clear();
        GRAIN_A_ECRIRE.store(true, Ordering::Relaxed);
    }
}

/// Une fois par seconde et par niveau chargé.
pub fn seconde_du_monde(h: &mut dyn ServerHost, ici: LevelRef) {
    let surface = h.level(OVERWORLD) == Some(ici);
    if surface {
        regler(h, ici);
    }
    if !cartes::actif() {
        return;
    }
    for (espece, pos, robe) in JUMEAUX.prendre_pour(h, ici) {
        naitre(h, ici, &espece, pos, robe);
    }
    for pos in A_GRANDIR.prendre_pour(h, ici) {
        let dessus = [pos[0], pos[1] + 1, pos[2]];
        let clair = [LightLayer::Sky, LightLayer::Block].iter().any(|l| ici.brightness(h, *l, dessus).unwrap_or(0) >= 9);
        let pousse = lecture::bloc_a(h, ici, pos).is_some_and(|b| POUSSES.contains(&&*b.nom));
        if clair && pousse {
            ici.bone_meal(h, pos);
        }
    }
    let muettes = SANS_FRUIT.prendre_pour(h, ici);
    if !muettes.is_empty() {
        for j in ici.online_players(h).unwrap_or_default() {
            let Some(p) = j.entity().block_position(h) else { continue };
            for (_, cle) in muettes.iter().filter(|(pos, _)| geo::distance(p, *pos) <= 48.0) {
                dire_une_fois(h, j, cle, vec![]);
            }
        }
    }
    if surface {
        chaudrons(h, ici);
    }
}

/// Au tic de l'Overworld : les effets du moment, le ciel, le grain ancien.
fn regler(h: &mut dyn ServerHost, ici: LevelRef) {
    let m = etat::monde();
    let voulus = cartes::monde().map_or_else(Effets::default, |c| Effets::de(&c, m.jour() as f64 + f64::from(m.fraction_jour())));
    if effets() != voulus {
        *EFFETS.write().unwrap_or_else(|e| e.into_inner()) = voulus;
    }
    // Une carte commence, finit ou est conjurée, le jour ou la nuit tombe : la météo se tire de nouveau.
    let temps = temps_voulu(&m);
    if m.pret && *verrou(&TEMPS) != temps {
        verrou(&etat::PARTAGE.monde).jour_meteo = i64::MIN;
    }
    if ici.is_raining(h).unwrap_or(false) {
        DERNIERE_PLUIE.store(etat::game_time(), Ordering::Relaxed);
    }
    if !GRAIN_LU.load(Ordering::Relaxed)
        && let Some(g) = serveur::lire_garde(h, &PRINTEMPS_MONDE, Holder::Level)
    {
        *GRAIN_ANCIEN.write().unwrap_or_else(|e| e.into_inner()) = g.grain_ancien;
        GRAIN_LU.store(true, Ordering::Relaxed);
    }
    if GRAIN_LU.load(Ordering::Relaxed) && GRAIN_A_ECRIRE.swap(false, Ordering::Relaxed) {
        let grain_ancien = GRAIN_ANCIEN.read().unwrap_or_else(|e| e.into_inner()).clone();
        serveur::ecrire_garde(h, &PRINTEMPS_MONDE, Holder::Level, etat::PrintempsMonde { grain_ancien });
    }
}

/// Une fois par seconde et par joueur.
pub fn seconde(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    if serveur::en_arrivee(uuid) {
        return;
    }
    if cartes::actif()
        && let Some(p) = joueur.entity().position(h)
    {
        memoire(uuid, |m| m.marche = m.dernier_lieu.replace(p).is_some_and(|a| (a[0] - p[0]).hypot(a[2] - p[2]) > 0.5));
    }
    marcher(h, joueur, &effets());
    let Some(m) = cartes::monde() else { return };
    if joueur.is_spectator(h).unwrap_or(false) || !joueur.entity().is_alive(h).unwrap_or(false) {
        return;
    }
    let en_jeu = |id: &str| m.trouver(id).is_some_and(|c| c.exposee);
    if en_jeu("gelees") {
        annoncer_la_gelee(h, joueur);
        if ouverte(uuid, "gelees") {
            veiller_au_feu(h, joueur);
        }
    }
    if en_jeu("foins") {
        noter_le_pays(h, joueur);
        rhume(h, joueur);
        if ouverte(uuid, "foins") {
            prendre_le_miel(h, joueur);
            nuit_en_mer(h, joueur);
        }
    }
    if en_jeu("tiques") {
        tiques(h, joueur);
    }
    if en_jeu("ruches") {
        let maison = if ouverte(uuid, "ruches") { cartes::maison(h, joueur) } else { None };
        memoire(uuid, |m| m.maison = maison);
        if maison.is_some() {
            abeilles_en_laisse(h, joueur);
        }
    }
}

/// Le joueur renaît : son allure est à reposer (le jeu garde son numéro d'entité, pas ses modificateurs), la
/// nuit en cours est perdue.
pub fn renaissance(uuid: u128) {
    memoire(uuid, |m| {
        (m.allure, m.monture) = (None, None);
        (m.veille_du_feu, m.feu) = (Veille::default(), None);
        m.veille_en_mer = Veille::default();
    });
}

/// Un joueur s'en va.
pub fn oublier(uuid: u128) {
    verrou(&JOUEURS).remove(&uuid);
}

/// Le monde se ferme.
pub fn oublier_le_monde() {
    *EFFETS.write().unwrap_or_else(|e| e.into_inner()) = Effets::default();
    *verrou(&TEMPS) = Default::default();
    DERNIERE_PLUIE.store(i64::MIN / 2, Ordering::Relaxed);
    GRAIN_ANCIEN.write().unwrap_or_else(|e| e.into_inner()).clear();
    GRAIN_LU.store(false, Ordering::Relaxed);
    GRAIN_A_ECRIRE.store(false, Ordering::Relaxed);
    JUMEAUX.vider();
    A_GRANDIR.vider();
    SANS_FRUIT.vider();
    verrou(&JOUEURS).clear();
    *verrou(&CHAUDRONS) = Chaudrons::default();
}

// ---------------------------------------------------------------- allure : chemins et boue

/// Le bloc qui porte des pieds à `p`, un chemin plus bas qu'un bloc entier compris.
fn sol(h: &dyn Host, level: LevelRef, p: [f64; 3]) -> Option<([i32; 3], std::sync::Arc<str>)> {
    let y = (p[1] - 0.06).floor() as i32;
    [y, y - 1].into_iter().find_map(|y| {
        let pos = [p[0].floor() as i32, y, p[2].floor() as i32];
        lecture::bloc_a(h, level, pos).filter(|b| !b.passable).map(|b| (pos, b.nom))
    })
}

/// La crue a-t-elle fait de ce sol de la boue ?
fn en_boue(h: &dyn Host, level: LevelRef, pos: [i32; 3], nom: &str) -> bool {
    pos[1] < regles::NIVEAU_DE_LA_CRUE
        && regles::devient_boue(nom)
        && level.brightness(h, LightLayer::Sky, [pos[0], pos[1] + 1, pos[2]]).unwrap_or(0) >= 8
}

fn marcher(h: &mut dyn ServerHost, joueur: PlayerRef, e: &Effets) {
    let uuid = joueur.uuid();
    let (allure, monture) = memoire(uuid, |m| (m.allure, m.monture));
    if e.etape.is_none() && e.crue.is_none() && allure.is_none() && monture.is_none() {
        return;
    }
    let entite = joueur.entity();
    let monte = entite.vehicle(h);
    let porteur = monte.unwrap_or(entite);
    let (Some(level), Some(p)) = (joueur.level(h), porteur.position(h)) else { return };
    let surface = en_surface(h, joueur);
    let ici = sol(h, level, p);
    let boue = surface && e.crue.is_some() && ici.as_ref().is_some_and(|(pos, nom)| en_boue(h, level, *pos, nom));
    let chemin = ici.as_ref().is_some_and(|(_, nom)| &**nom == "minecraft:dirt_path");
    let volant = joueur.is_spectator(h).unwrap_or(false) || (ici.is_none() && porteur.is_in_water(h).unwrap_or(false));
    // En l'air le temps d'un saut, l'allure d'avant reste.
    let allure_ici = |avant: Option<(u32, f32)>, sur_chemin: bool| {
        if volant {
            0.0
        } else if ici.is_none() {
            avant.map_or(0.0, |a| a.1)
        } else if let Some(m) = e.crue.filter(|_| boue) {
            regles::lenteur_de_la_boue(&m)
        } else if sur_chemin && chemin {
            regles::VITESSE_DU_CHEMIN
        } else {
            0.0
        }
    };
    let pour_lui = if monte.is_none() { allure_ici(allure, e.etape.is_some()) } else { 0.0 };
    let posee = poser_l_allure(h, Some(entite), allure, pour_lui);
    // Une barque n'est pas vivante : la crue ne la gêne pas.
    let bete = monte.filter(|v| h.living(*v).is_some());
    let pour_elle = if bete.is_some() { allure_ici(monture, e.etape == Some(true)) } else { 0.0 };
    let sur_elle = poser_l_allure(h, bete, monture, pour_elle);
    let avance = memoire(uuid, |m| {
        (m.allure, m.monture) = (posee, sur_elle);
        m.marche
    });
    if boue && monte.is_none_or(|_| bete.is_some()) {
        dire_une_fois(h, joueur, "printemps_boue", vec![]);
        if avance {
            let _ = porteur.play_sound(h, "minecraft:block.mud.step", 0.6, 0.8);
            if let Some(c) = CLES.get() {
                let _ = level.send_particles(h, &ParticleOptions::simple(c.eclaboussure), None, [p[0], p[1] + 0.1, p[2]], [0.3, 0.05, 0.3], 0.05, 8);
            }
        }
    }
}

const ALLURE: &str = "minecraft:movement_speed";

/// Pose `valeur` sur la vitesse d'une entité, seulement si elle change ; l'ôte de l'entité d'avant si ce
/// n'est plus la même. Rend ce qui est posé.
fn poser_l_allure(h: &mut dyn ServerHost, entite: Option<EntityRef>, avant: Option<(u32, f32)>, valeur: f32) -> Option<(u32, f32)> {
    let id = mod_api::Identifier::from_parts(crate::MOD_ID, "allure_du_printemps").ok()?;
    let numero = entite.map(|e| e.id());
    if let Some((v, _)) = avant.filter(|(v, _)| Some(*v) != numero)
        && let Some(l) = h.entity(v).and_then(|e| h.living(e))
    {
        let _ = l.remove_attribute_modifier(h, ALLURE, &id);
    }
    let deja = avant.filter(|(v, _)| Some(*v) == numero).map_or(0.0, |a| a.1);
    let (entite, numero) = (entite?, numero?);
    if valeur == 0.0 {
        if deja != 0.0 {
            let _ = LivingRef::new(entite).remove_attribute_modifier(h, ALLURE, &id);
        }
        return None;
    }
    if (valeur - deja).abs() > 0.004 {
        let m = AttributeModifier::new(id, f64::from(valeur), AttributeOperation::AddMultipliedTotal);
        let _ = LivingRef::new(entite).replace_attribute_modifier(h, ALLURE, m, ModifierLifetime::Transient);
        return Some((numero, valeur));
    }
    Some((numero, deja))
}

// ---------------------------------------------------------------- gelées tardives

/// La veille, puis l'après-midi même : couvrir ses semis.
fn annoncer_la_gelee(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let (ce_soir, demain) = *verrou(&TEMPS);
    if demain.gelee > 0.0 {
        dire_une_fois(h, joueur, "printemps_gelee_demain", vec![nombre_texte(demain.gelee, 0)]);
    }
    let heure = ticks_vers_heure(etat::monde().day_time);
    if ce_soir.gelee > 0.0 && (15.0..19.0).contains(&heure) {
        dire_une_fois(h, joueur, "printemps_gelee_ce_soir", vec![nombre_texte(ce_soir.gelee, 0)]);
    }
}

/// Une orge ou un seigle mûr cassé dans un pays froid : un épi à ressemer chez soi.
pub fn moisson(h: &mut dyn ServerHost, joueur: Option<PlayerRef>, pos: [i32; 3], etat_du_bloc: BlockState) {
    let Some(joueur) = joueur.filter(|j| ouverte(j.uuid(), "gelees")) else { return };
    let texte = h.block_state_string(etat_du_bloc).unwrap_or_default();
    if !cereale_du_nord(&texte) || proprietes(&texte).get("age") != Some(&"7") {
        return;
    }
    let froid = joueur.level(h).is_some_and(|l| lecture::froid_pour_les_graines(h, l, pos));
    if !froid || de_chez_lui(h, joueur, pos).is_none_or(|d| d < HORS_DU_PAYS) {
        dire_une_fois(h, joueur, "printemps_epi_d_ici", vec![]);
        return;
    }
    let uuid = joueur.uuid();
    changer_l_etat(h, uuid, |e| e.epis = (e.epis + 1).min(64));
    let epis = etat_de(h, uuid).map_or(0, |e| e.epis);
    eau::dire(h, joueur, "printemps_epi", vec![n(epis)]);
}

fn cereale_du_nord(etat_du_bloc: &str) -> bool {
    matches!(etat_du_bloc.split('[').next(), Some(cultures::ORGE | cultures::SEIGLE))
}

/// Au-dessus de Y 160, un feu allumé au coucher et gardé jusqu'au lever, le joueur auprès.
fn veiller_au_feu(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let m = etat::monde();
    let (jour, heure) = (m.jour(), ticks_vers_heure(m.day_time));
    let Some(pos) = joueur.entity().block_position(h) else { return };
    let (mut feu, en_cours) = memoire(uuid, |m| (m.feu, m.veille_du_feu.en_cours()));
    if feu.is_none() && !en_cours {
        let soir = (17.0..20.0).contains(&heure);
        if !soir || pos[1] < regles::HAUTEUR_DE_VEILLE - 4 || !en_surface(h, joueur) || etat::game_time() / 20 % 3 != 0 {
            return;
        }
        feu = feu_allume_autour(h, joueur, pos);
    }
    let Some((f, nu)) = feu else { return };
    let pres = en_surface(h, joueur) && geo::distance(f, pos) <= regles::PRES_DU_FEU;
    let brule = joueur.level(h).filter(|_| pres).is_some_and(|l| {
        lecture::bloc_a(h, l, f).is_some_and(|b| feu_de_veille(&b)) || (nu && ranimer_le_feu(h, l, f))
    });
    let pas = memoire(uuid, |m| {
        let pas = m.veille_du_feu.seconde(jour, heure, Some(brule));
        m.feu = (brule && pas != Pas::Gagnee).then_some((f, nu));
        pas
    });
    match pas {
        Pas::Commence => eau::ecrire(h, joueur, "printemps_feu_commence", vec![]),
        Pas::Rompue if !pres => eau::ecrire(h, joueur, "printemps_feu_quitte", vec![]),
        Pas::Rompue => eau::ecrire(h, joueur, "printemps_feu_rompu", vec![]),
        Pas::Gagnee => cartes::avancer(h, joueur, "gelees", Voie::B, 1),
        Pas::Rien => {}
    }
}

/// Un feu qui se garde : feu de camp, cheminée ou poêle allumés, feu nu.
fn feu_de_veille(b: &lecture::InfoBloc) -> bool {
    match &*b.nom {
        "minecraft:fire" => true,
        "minecraft:campfire" | "minecraft:soul_campfire" => b.allume,
        nom => b.allume && nom.starts_with("realistic_survival:") && (nom.contains("fireplace") || nom.contains("stove")),
    }
}

/// Un feu nu soufflé par la pluie, couvert de neige ou à bout de souffle sur la pierre reprend à sa place ; l'eau, elle,
/// l'éteint pour de bon.
fn ranimer_le_feu(h: &mut dyn ServerHost, level: LevelRef, f: [i32; 3]) -> bool {
    let libre = lecture::bloc_a(h, level, f).is_some_and(|b| b.air || &*b.nom == "minecraft:snow");
    let porte = lecture::bloc_a(h, level, [f[0], f[1] - 1, f[2]]).is_some_and(|b| !b.passable);
    libre && porte && crate::jeu::bouilloire::poser(h, level, f, "minecraft:fire")
}

/// Un feu de veille près du joueur, et s'il brûle à nu.
fn feu_allume_autour(h: &dyn Host, joueur: PlayerRef, pos: [i32; 3]) -> Option<([i32; 3], bool)> {
    let level = joueur.level(h)?;
    for dy in -3..=3 {
        for dx in -8..=8 {
            for dz in -8..=8 {
                let p = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                if p[1] < regles::HAUTEUR_DE_VEILLE {
                    continue;
                }
                if let Some(b) = lecture::bloc_a(h, level, p).filter(feu_de_veille) {
                    return Some((p, &*b.nom == "minecraft:fire"));
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------- rhume des foins

/// Les pays où le joueur dort ou habite : leur miel ne lui apprend rien.
fn noter_le_pays(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let Some(pos) = joueur.entity().block_position(h).filter(|_| en_surface(h, joueur)) else { return };
    let dort = LivingRef::new(joueur.entity()).is_sleeping(h).unwrap_or(false);
    if !dort && !chez_lui(h, joueur, pos, cartes::RAYON_DE_LA_MAISON) {
        return;
    }
    let Some(biome) = joueur.level(h).and_then(|l| l.biome_at(h, pos)) else { return };
    let uuid = joueur.uuid();
    if etat_de(h, uuid).is_some_and(|e| !e.pays_dormis.contains(&biome)) {
        changer_l_etat(h, uuid, |e| e.noter_un_pays(biome));
    }
}

/// Le masque filtrant du mod, pas encore usé.
fn masque(h: &dyn Host, vivant: LivingRef) -> bool {
    vivant
        .equipment(h, EquipmentSlot::Head)
        .is_some_and(|s| s.item().id(h) == air::MASQUE && s.damage() < crate::domaine::air::USURE_MASQUE)
}

fn rhume(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    if !cartes::active_pour(uuid, "foins") || joueur.is_creative(h).unwrap_or(false) {
        memoire(uuid, |m| m.pollen = false);
        return;
    }
    let maintenant = etat::game_time();
    if (maintenant / 20 + (uuid % 3) as i64) % 3 == 0 {
        let pollen = respire_du_pollen(h, joueur, maintenant);
        memoire(uuid, |m| {
            if pollen && !m.pollen {
                // Le nez pique avant le premier éternuement.
                m.eternue_a = m.eternue_a.max(maintenant + 100);
            }
            m.pollen = pollen;
        });
    }
    let force = cartes::force("foins");
    let suivant = maintenant + regles::prochain_eternuement(force, tirage(uuid as u64));
    let eternue = memoire(uuid, |m| {
        let oui = m.pollen && maintenant >= m.eternue_a;
        if oui {
            m.eternue_a = suivant;
            m.coup_rate_jusqu_a = maintenant + regles::COUP_RATE;
        }
        oui
    });
    if eternue {
        let _ = joueur.entity().play_sound(h, "minecraft:entity.panda.sneeze", 1.0, 1.3);
        dire_une_fois(h, joueur, "printemps_eternue", vec![]);
        alerter_les_monstres(h, joueur);
    }
}

fn respire_du_pollen(h: &dyn Host, joueur: PlayerRef, maintenant: i64) -> bool {
    if maintenant - DERNIERE_PLUIE.load(Ordering::Relaxed) < regles::APRES_LA_PLUIE || masque(h, LivingRef::new(joueur.entity())) {
        return false;
    }
    let (Some(level), Some(pos)) = (joueur.level(h), joueur.entity().block_position(h)) else { return false };
    if !en_surface(h, joueur) || !level.can_see_sky(h, [pos[0], pos[1] + 1, pos[2]]).unwrap_or(false) {
        return false;
    }
    let r = regles::RAYON_DES_FLEURS;
    for dy in -3..=3 {
        for dx in -r..=r {
            for dz in -r..=r {
                if dx * dx + dz * dz <= r * r && lecture::bloc_a(h, level, [pos[0] + dx, pos[1] + dy, pos[2] + dz]).is_some_and(|b| regles::fleur(&b.nom)) {
                    return true;
                }
            }
        }
    }
    false
}

/// Les monstres proches et sans proie se tournent vers le bruit. Un enderman ou un piglin n'attaque pas pour
/// si peu.
fn alerter_les_monstres(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let (Some(level), Some(p)) = (joueur.level(h), joueur.entity().position(h)) else { return };
    let d = regles::PORTEE_D_UN_ETERNUEMENT;
    let proches = level.entities_in(h, p.map(|v| v - d), p.map(|v| v + d)).unwrap_or_default();
    let mut alertes = 0;
    for e in proches {
        if alertes >= 8 || e.classification(h) != Some(MobCategory::Monster) {
            continue;
        }
        let calme = e.kind(h).is_some_and(|k| ["enderman", "piglin"].iter().any(|n| k.id(h).contains(n)));
        let Some(mob) = h.mob(e).filter(|m| !calme && m.target(h).is_none()) else { continue };
        if mob.set_target(h, Some(LivingRef::new(joueur.entity()))) {
            alertes += 1;
        }
    }
}

/// Le joueur frappe : le coup part de travers s'il vient d'éternuer.
pub fn coup_rate(h: &mut dyn ServerHost) -> bool {
    if !cartes::actif() {
        return false;
    }
    let Some(joueur) = h.players().acting_player() else { return false };
    let rate = verrou(&JOUEURS).get(&joueur.uuid()).is_some_and(|m| etat::game_time() < m.coup_rate_jusqu_a);
    if rate {
        eau::dire(h, joueur, "printemps_coup_rate", vec![]);
    }
    rate
}

/// Une bouteille tendue à un nid plein : le miel compte s'il vient d'un pays où l'on n'a jamais dormi.
fn viser_un_nid(h: &mut dyn ServerHost, joueur: PlayerRef, pos: [i32; 3], pile: Option<&ItemStack>) {
    let uuid = joueur.uuid();
    if !en_main(h, pile, BOUTEILLE) || !ouverte(uuid, "foins") {
        return;
    }
    let Some(level) = joueur.level(h) else { return };
    if !nid_plein(h, level, pos) {
        return;
    }
    let Some(biome) = level.biome_at(h, pos) else { return };
    let connu = etat_de(h, uuid).is_none_or(|e| e.pays_dormis.contains(&biome));
    if connu || de_chez_lui(h, joueur, pos).is_none_or(|d| d < HORS_DU_PAYS) {
        dire_une_fois(h, joueur, "printemps_miel_d_ici", vec![]);
        return;
    }
    memoire(uuid, |m| m.nid = Some((pos, etat::game_time())));
}

fn nid_plein(h: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    etat_texte(h, level, pos)
        .is_some_and(|t| t.split('[').next() == Some("minecraft:bee_nest") && proprietes(&t).get("honey_level") == Some(&"5"))
}

/// La seconde d'après : le nid s'est vidé, la bouteille est pleine.
fn prendre_le_miel(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let Some((pos, depuis)) = memoire(uuid, |m| m.nid) else { return };
    let Some(level) = joueur.level(h) else { return };
    let pris = etat_texte(h, level, pos)
        .is_some_and(|t| t.split('[').next() == Some("minecraft:bee_nest") && proprietes(&t).get("honey_level") != Some(&"5"));
    if pris {
        changer_l_etat(h, uuid, |e| e.miel = (e.miel + 1).min(16));
        eau::ecrire(h, joueur, "printemps_miel_pris", vec![]);
    }
    if pris || etat::game_time() - depuis > 60 {
        memoire(uuid, |m| m.nid = None);
    }
}

fn nuit_en_mer(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let m = etat::monde();
    let (jour, heure) = (m.jour(), ticks_vers_heure(m.day_time));
    if !memoire(uuid, |m| m.veille_en_mer.en_cours()) && !(17.0..20.0).contains(&heure) {
        return;
    }
    let tient = au_large(h, joueur);
    match memoire(uuid, |m| m.veille_en_mer.seconde(jour, heure, tient)) {
        Pas::Commence => eau::ecrire(h, joueur, "printemps_mer_commence", vec![]),
        Pas::Rompue => eau::ecrire(h, joueur, "printemps_mer_rompue", vec![]),
        Pas::Gagnee => cartes::avancer(h, joueur, "foins", Voie::B, 1),
        Pas::Rien => {}
    }
}

/// Le joueur est-il en mer, sans terre à 200 blocs ? Deux points sondés par seconde, dans le tirage des
/// biomes du monde : aucun chunk ne se charge. `None` : pas encore su.
fn au_large(h: &dyn Host, joueur: PlayerRef) -> Option<bool> {
    let (Some(level), Some(pos)) = (joueur.level(h), joueur.entity().block_position(h)) else { return Some(false) };
    if !en_surface(h, joueur) || pos[1] < 55 || !level.biome_at(h, pos).is_some_and(|b| b.ends_with("ocean")) {
        memoire(joueur.uuid(), |m| m.mer = None);
        return Some(false);
    }
    let ici = [pos[0], pos[2]];
    let mut s = match memoire(joueur.uuid(), |m| m.mer) {
        Some(s) if (s.centre[0] - ici[0]).abs().max((s.centre[1] - ici[1]).abs()) <= 32 => s,
        avant => Sondage { centre: ici, large: avant.is_some_and(|s| s.large || s.faits >= 24) && !avant.is_some_and(|s| s.terre), ..Sondage::default() },
    };
    for [x, z] in regles::points_en_mer(s.centre).skip(s.faits).take(2) {
        s.terre |= level.find_closest_biome(h, "#minecraft:is_ocean", BiomeSearch::new([x, 62, z], 0, 1, 4096)).is_none();
        s.faits += 1;
    }
    memoire(joueur.uuid(), |m| m.mer = Some(s));
    if s.terre {
        Some(false)
    } else {
        (s.large || s.faits >= 24).then_some(true)
    }
}

// ---------------------------------------------------------------- fièvre des tiques

fn tiques(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let (Some(e), Some(calendrier)) = (etat_de(h, uuid), etat::calendrier()) else { return };
    if !cartes::active_pour(uuid, "tiques") {
        if e.piqure.is_some() {
            changer_l_etat(h, uuid, |e| e.piqure = None);
        }
        return;
    }
    if joueur.is_creative(h).unwrap_or(false) {
        return;
    }
    let vivant = LivingRef::new(joueur.entity());
    let force = cartes::force("tiques");
    let Some(piqure) = e.piqure else {
        if tirage(uuid as u64 ^ 0x5449) < regles::chance_de_piqure(force) && jambes_dans_l_herbe(h, joueur, vivant) {
            changer_l_etat(h, uuid, |e| e.piqure = Some(calendrier));
            eau::ecrire(h, joueur, "printemps_piqure", vec![]);
        }
        return;
    };
    let malade = regles::fievre(calendrier.saturating_sub(piqure), force);
    if malade {
        serveur::effet_visible(h, vivant, "minecraft:weakness", 0, 60);
    }
    match memoire(uuid, |m| m.fievre.replace(malade)) {
        Some(avant) if avant != malade => {
            eau::ecrire(h, joueur, if malade { "printemps_fievre_revient" } else { "printemps_fievre_repit" }, vec![]);
        }
        _ => {}
    }
}

/// Ce joueur est-il atteint de cette épreuve du corps ? `None` : elle n'a pas d'état.
pub fn atteint(uuid: u128, id: &str) -> Option<bool> {
    (id == "tiques").then(|| memoire(uuid, |m| m.etat.as_ref().is_some_and(|e| e.piqure.is_some())))
}

/// Marche-t-il dans les hautes herbes, sans rien sur les jambes ?
fn jambes_dans_l_herbe(h: &dyn Host, joueur: PlayerRef, vivant: LivingRef) -> bool {
    let entite = joueur.entity();
    let (Some(level), Some(pos)) = (joueur.level(h), entite.block_position(h)) else { return false };
    memoire(joueur.uuid(), |m| m.marche)
        && !entite.is_passenger(h).unwrap_or(false)
        && vivant.equipment(h, EquipmentSlot::Legs).is_none()
        && lecture::bloc_a(h, level, pos).is_some_and(|b| regles::haute_herbe(&b.nom))
}

// ---------------------------------------------------------------- eaux troubles, source haute

/// Le risque d'une eau bue : la fonte l'aggrave ; l'eau d'une source notée est restée claire.
pub fn risque_de_l_eau(uuid: u128, pile: &ItemStack, p: Provenance, risque: f32) -> f32 {
    if !cartes::active_pour(uuid, "troubles") {
        return risque;
    }
    if gourde::source_notee(pile).is_some() {
        return risque.min(RISQUE_DE_SOURCE);
    }
    p.risque_en_eaux_troubles(risque, 0.25 * cartes::force("troubles"))
}

/// Celui d'une eau souterraine.
const RISQUE_DE_SOURCE: f32 = 0.05;

/// Une gourde vient de se remplir à une source visée : le lieu se note si elle était vide.
pub fn gourde_remplie(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, etait_vide: bool, p: Provenance) {
    let uuid = joueur.uuid();
    if !ouverte(uuid, "troubles") || matches!(p, Provenance::Pure | Provenance::Mer) {
        return;
    }
    let source = joueur
        .entity()
        .block_position(h)
        .filter(|_| en_surface(h, joueur))
        .and_then(|pos| Source::du_lieu(&joueur.level(h)?.biome_at(h, pos)?, pos[1]));
    let vivant = LivingRef::new(joueur.entity());
    if source.is_some() && !etait_vide {
        // Une gourde complétée n'a pas l'eau d'une seule source : elle ne comptera pas, autant le dire ici.
        eau::dire(h, joueur, "printemps_gourde_pas_vide", vec![]);
        return;
    }
    if let Some(s) = source
        && let Some(g) = vivant.hand_item(h, main).and_then(|g| gourde::avec_source(&g, s))
    {
        let _ = vivant.set_hand_item(h, main, Some(g));
        eau::dire(h, joueur, "printemps_source_prise", vec![]);
    } else if cartes::active_pour(uuid, "troubles") && p != Provenance::Souterraine {
        dire_une_fois(h, joueur, "printemps_eau_trouble", vec![]);
    }
}

/// Le joueur a fini de boire ou de manger : le miel d'ailleurs, la dernière gorgée d'une gourde de source.
pub fn consomme(h: &mut dyn ServerHost, joueur: PlayerRef, objet: &str, pile: &ItemStack) {
    if !cartes::actif() {
        return;
    }
    let uuid = joueur.uuid();
    if objet == MIEL && ouverte(uuid, "foins") && etat_de(h, uuid).is_some_and(|e| e.miel > 0) {
        changer_l_etat(h, uuid, |e| e.miel -= 1);
        cartes::avancer(h, joueur, "foins", Voie::A, 1);
        return;
    }
    let Some(source) = gourde::source_notee(pile).filter(|_| ouverte(uuid, "troubles")) else { return };
    let gorgees = gourde::gourde_lue(h, pile).map_or(0, |g| g.gorgees);
    let chez = joueur.entity().block_position(h).is_some_and(|p| chez_lui(h, joueur, p, cartes::RAYON_DE_LA_MAISON));
    let derniere = gorgees <= 1 || joueur.is_creative(h).unwrap_or(false);
    match (chez, derniere) {
        (true, true) => cartes::avancer(h, joueur, "troubles", source.voie(), 1),
        (true, false) => eau::dire(h, joueur, "printemps_source_encore", vec![n(u32::from(gorgees) - 1)]),
        (false, _) => eau::dire(h, joueur, "printemps_source_pas_chez_soi", vec![]),
    }
}

// ---------------------------------------------------------------- naissances

/// Une naissance peut-elle aboutir ? Sous « Les mises bas difficiles », une sur deux échoue hors d'une étable
/// à 10 °C avec litière, et la mère est blessée.
pub fn naissance_permise(h: &mut dyn ServerHost, mere: u32, espece: &str, eleveur: Option<u128>) -> bool {
    let Some(force) = effets().mises_bas else { return true };
    if !elevage::est_du_betail(espece) {
        return true;
    }
    let Some(ent) = h.entity(mere).filter(|e| !betes::epargnee(h, *e)) else { return true };
    let (Some(level), Some(pos)) = (ent.level(h), ent.block_position(h)) else { return true };
    if bonne_etable(h, level, pos) || tirage(u64::from(mere) << 20 ^ 0x4D42) >= regles::chance_d_echec(force) {
        return true;
    }
    if let Some(l) = h.living(ent) {
        let blessure = regles::blessure_de_la_mere(force, l.health(h).unwrap_or(0.0));
        if blessure > 0.0 {
            let _ = ent.hurt(h, "minecraft:generic", blessure, None, None);
        }
    }
    if let Some(j) = eleveur.and_then(|u| h.player(u)) {
        eau::ecrire(h, j, "printemps_mise_bas", vec![nombre_texte(regles::ETABLE_TIEDE, 0)]);
    }
    false
}

fn bonne_etable(h: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(dimension) = level.dimension().id(h).map(|d| d.to_string()) else { return false };
    let piece = thermique::piece_suivie(&dimension, pos);
    // Loin de toute zone de chaleur, un toit suffit à faire l'étable, à l'air du dehors.
    let toit = piece.is_some() || !level.can_see_sky(h, [pos[0], pos[1] + 1, pos[2]]).unwrap_or(true);
    let ciel = lecture::lumiere_ciel(h, level, pos);
    let t = piece.or_else(|| lecture::temperature_au_point(&dimension, pos, ciel, false).map(|(t, _)| t));
    toit && t.is_some_and(|t| t >= regles::ETABLE_TIEDE) && (reserves::sur_litiere(h, level, pos) || reserves::litiere_proche(level, pos))
}

/// Les portées doubles : un second petit, qui naît au tic du niveau.
pub fn jumeaux(h: &mut dyn ServerHost, mere: u32, espece: &str, eleveur: Option<u128>) {
    let Some(doublee) = effets().portees.filter(|_| elevage::espece(espece).is_some()) else { return };
    if tirage(u64::from(mere) << 20 ^ 0x4A55) >= regles::chance_de_jumeaux(doublee) {
        return;
    }
    let Some(ent) = h.entity(mere) else { return };
    let (Some(p), Some(dimension)) = (ent.position(h), ent.level(h).and_then(|l| l.dimension().id(h))) else { return };
    let meme_espece = ent.kind(h).is_some_and(|k| k.id(h) == espece);
    let mut robe = Compound::new();
    if let Some(nbt) = ent.nbt(h).filter(|_| meme_espece) {
        for cle in ["variant", "Variant", "Color", "Type", "RabbitType", "MainGene", "HiddenGene"] {
            if let Some(t) = nbt.get(&cle.into()) {
                robe.insert(cle.into(), t.clone());
            }
        }
    }
    if JUMEAUX.pousser(&dimension.to_string(), (espece.to_string(), p, robe))
        && let Some(j) = eleveur.and_then(|u| h.player(u))
    {
        eau::dire(h, j, "printemps_jumeaux", vec![]);
    }
}

fn naitre(h: &mut dyn ServerHost, level: LevelRef, espece: &str, pos: [f64; 3], robe: Compound) {
    let Some(petit) = level.spawn_mob(h, espece, pos, SpawnReason::Breeding) else { return };
    if !robe.is_empty() {
        let _ = petit.merge_nbt(h, robe);
    }
    if let Some(m) = h.mob(petit) {
        let _ = m.set_baby(h, true);
        let _ = m.set_persistence_required(h);
    }
}

/// Des baies lumineuses tendues à une mère, au domaine. Vrai si le clic s'arrête là.
pub fn nourrir_la_mere(h: &mut dyn ServerHost, joueur: PlayerRef, id: i32, espece: &str, main: Hand, pile: Option<&ItemStack>) -> bool {
    if main != Hand::Main || !en_main(h, pile, BAIES_LUMINEUSES) || !elevage::est_du_betail(espece) || joueur.is_spectator(h).unwrap_or(false) {
        return false;
    }
    let uuid = joueur.uuid();
    if !ouverte(uuid, "misesbas") {
        return false;
    }
    let Some(ent) = u32::try_from(id).ok().and_then(|i| h.entity(i)) else { return false };
    if LivingRef::new(ent).baby(h).unwrap_or(true) {
        return false;
    }
    if !cartes::suivi(uuid, "misesbas").is_some_and(|s| s.visite[Voie::B.index()]) {
        eau::dire(h, joueur, "printemps_baies_d_ici", vec![]);
        return true;
    }
    if !ent.block_position(h).is_some_and(|p| chez_lui(h, joueur, p, RAYON_DU_DOMAINE)) {
        eau::dire(h, joueur, "printemps_mere_au_loin", vec![]);
        return true;
    }
    if let Some(p) = pile {
        prendre_un(h, joueur, main, p);
    }
    let _ = ent.play_sound(h, "minecraft:entity.generic.eat", 0.8, 1.0);
    eau::dire(h, joueur, "printemps_mere_nourrie", vec![]);
    cartes::avancer(h, joueur, "misesbas", Voie::B, 1);
    true
}

/// Un échange avec un villageois : un berger, dans un village éloigné, montre le geste.
pub fn echange(h: &mut dyn ServerHost, marchand: u32) {
    let Some(joueur) = h.players().acting_player().filter(|j| ouverte(j.uuid(), "misesbas")) else { return };
    let berger = h
        .entity(marchand)
        .and_then(|e| h.merchant(e))
        .and_then(|m| m.profession(h))
        .is_some_and(|p| p.rsplit(':').next() == Some("shepherd"));
    if !berger {
        return;
    }
    let Some(pos) = joueur.entity().block_position(h) else { return };
    if de_chez_lui(h, joueur, pos).is_some_and(|d| d >= LOIN) {
        cartes::avancer(h, joueur, "misesbas", Voie::A, 1);
    } else {
        eau::dire(h, joueur, "printemps_berger_voisin", vec![n(LOIN as u32)]);
    }
}

// ---------------------------------------------------------------- ruches

/// Hook `block_drops` : sans abeilles, un feuillage ne lâche pas de pomme ; une ruche habitée prise au loin
/// est marquée.
pub fn butin(level: &dyn LevelHost, event: &mut mod_api::BlockDropsEvent<'_>) {
    let Some(c) = CLES.get() else { return };
    let bloc = event.state.block();
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    if effets().ruches && level.state_block(event.state).is_some_and(|b| b.ends_with("_leaves")) {
        let avant = event.drops.len();
        event.drops.retain(|d| d.stack.item() != c.pomme);
        if event.drops.len() < avant {
            SANS_FRUIT.pousser_une_fois(&cultures::nom_dimension(event.dimension), (pos, "printemps_sans_pommes"));
        }
        return;
    }
    if !c.ruches.contains(&bloc) || cultures::nom_dimension(event.dimension) != OVERWORLD {
        return;
    }
    let maison = event.breaker.and_then(|u| verrou(&JOUEURS).get(&u).and_then(|m| m.maison));
    if maison.is_none_or(|m| geo::distance(m, pos) < LOIN) {
        return;
    }
    for d in event.drops.iter_mut().filter(|d| habitee(&d.stack)) {
        if let Some(s) = eau::donnees_changees(&d.stack, |c| {
            c.insert(CLE_RUCHE.into(), Tag::Byte(1));
        }) {
            d.stack = s;
        }
    }
}

/// Une ruche en objet qui a encore ses abeilles.
fn habitee(pile: &ItemStack) -> bool {
    matches!(eau::composant(pile, "minecraft:bees"), Some(Tag::List(l)) if !l.is_empty())
}

fn venue_de_loin(pile: &ItemStack) -> bool {
    habitee(pile) && matches!(eau::composant(pile, "minecraft:custom_data"), Some(Tag::Compound(c)) if c.contains_key(&CLE_RUCHE.into()))
}

/// Les abeilles que le joueur mène en laisse : marquées dans une cerisaie, comptées à la maison.
fn abeilles_en_laisse(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let Some(pos) = joueur.entity().block_position(h).filter(|_| en_surface(h, joueur)) else { return };
    let chez = chez_lui(h, joueur, pos, cartes::RAYON_DE_LA_MAISON);
    let cerisaie = !chez
        && de_chez_lui(h, joueur, pos).is_some_and(|d| d >= HORS_DU_PAYS)
        && lieux::pres_du_lieu(h, joueur, "ruches", Voie::B) == Some(0.0);
    if !chez && !cerisaie {
        return;
    }
    let Some(level) = joueur.level(h) else { return };
    let (min, max) = (pos.map(|v| f64::from(v) - 12.0), pos.map(|v| f64::from(v) + 12.0));
    let tenues: Vec<EntityRef> = level
        .entities_in(h, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind(h).is_some_and(|k| k.id(h) == ABEILLE))
        .filter(|e| matches!(e.leash_holder(h), Some(LeashHolder::Entity(t)) if t.id() == joueur.entity().id()))
        .collect();
    for a in tenues {
        let marquee = a.tags(h).is_some_and(|t| t.iter().any(|t| t == ETIQUETTE_CERISAIE));
        if cerisaie && !marquee && a.add_tag(h, ETIQUETTE_CERISAIE) {
            if let Some(m) = h.mob(a) {
                let _ = m.set_persistence_required(h);
            }
            eau::dire(h, joueur, "printemps_abeille_prise", vec![]);
        } else if chez && marquee && a.remove_tag(h, ETIQUETTE_CERISAIE) {
            cartes::avancer(h, joueur, "ruches", Voie::B, 1);
        }
    }
}

/// Un bloc se pose (`entity_place`) : une ruche venue de loin, un épi du nord ressemé. Faux si la pose est
/// refusée.
pub fn pose(h: &mut dyn ServerHost, event: &mod_api::EntityPlaceEvent) -> bool {
    if !cartes::actif() {
        return true;
    }
    let ruche = CLES.get().is_some_and(|c| c.ruches.contains(&event.state.block()));
    let semis = !ruche && h.block_state_string(event.state).is_some_and(|t| cereale_du_nord(&t));
    if !ruche && !semis {
        return true;
    }
    let Some(placeur) = event.placer else { return true };
    let Some(joueur) = placeur.uuid(h).and_then(|u| h.player(u)) else { return true };
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let uuid = joueur.uuid();
    if semis {
        if ouverte(uuid, "gelees") && chez_lui(h, joueur, pos, RAYON_DU_DOMAINE) && etat_de(h, uuid).is_some_and(|e| e.epis > 0) {
            changer_l_etat(h, uuid, |e| e.epis -= 1);
            cartes::avancer(h, joueur, "gelees", Voie::A, 1);
        }
        return true;
    }
    let vivant = LivingRef::new(placeur);
    let de_loin = Hand::BOTH.into_iter().filter_map(|m| vivant.hand_item(h, m)).any(|s| venue_de_loin(&s));
    if !de_loin || !ouverte(uuid, "ruches") {
        return true;
    }
    if !chez_lui(h, joueur, pos, RAYON_DU_DOMAINE) {
        // Posée en route, elle perdrait sa marque.
        eau::dire(h, joueur, "printemps_ruche_en_route", vec![]);
        return false;
    }
    cartes::avancer(h, joueur, "ruches", Voie::A, 1);
    true
}

// ---------------------------------------------------------------- rouille : le grain des anciens

/// Un clic droit sur un bloc, côté serveur : semer la jarre, prendre le miel d'un nid. Vrai si le clic
/// s'arrête là.
pub fn clic_bloc(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pos: [i32; 3], pile: Option<&ItemStack>) -> bool {
    if !cartes::actif() || joueur.is_spectator(h).unwrap_or(false) {
        return false;
    }
    viser_un_nid(h, joueur, pos, pile);
    match pile {
        Some(p) if jarre(h, p) => semer_la_jarre(h, joueur, main, pos, p),
        _ => false,
    }
}

/// La jarre de la saison, tant que la rouille est à vaincre.
fn jarre(h: &dyn Host, pile: &ItemStack) -> bool {
    cartes::monde()
        .is_some_and(|m| m.trouver("rouille").is_some_and(|c| c.ouverte() && lieux::objet_vaut(h, pile, objets::JARRE, c.saison)))
}

/// La jarre en main, sans terre visée : dire où elle se sème. Vrai si c'est elle.
pub fn clic_objet(h: &mut dyn ServerHost, joueur: PlayerRef, pile: &ItemStack) -> bool {
    let a_semer = jarre(h, pile);
    if a_semer {
        eau::dire(h, joueur, "printemps_jarre_terre", vec![]);
    }
    a_semer
}

fn semer_la_jarre(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pos: [i32; 3], pile: &ItemStack) -> bool {
    let Some(level) = joueur.level(h) else { return false };
    let terre = |h: &dyn Host, p: [i32; 3]| {
        lecture::bloc_a(h, level, p).is_some_and(|b| matches!(&*b.nom, "minecraft:farmland" | cultures::PAILLAGE))
            && lecture::bloc_a(h, level, [p[0], p[1] + 1, p[2]]).is_some_and(|b| b.air)
    };
    let places: Vec<[i32; 3]> = (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dz| [pos[0] + dx, pos[1], pos[2] + dz]))
        .filter(|p| terre(h, *p))
        .map(|p| [p[0], p[1] + 1, p[2]])
        .collect();
    if places.is_empty() {
        eau::dire(h, joueur, "printemps_jarre_terre", vec![]);
        return true;
    }
    if !chez_lui(h, joueur, pos, RAYON_DU_DOMAINE) {
        eau::dire(h, joueur, "cartes_pas_chez_soi", vec![]);
        return true;
    }
    let Some(ble) = h.block_state_id("minecraft:wheat[age=0]") else { return false };
    let mut semees = Vec::new();
    for p in places {
        if level.set_block(h, p, ble, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) == Ok(true) {
            semees.push(p);
        }
    }
    if semees.is_empty() {
        return false;
    }
    {
        let mut g = GRAIN_ANCIEN.write().unwrap_or_else(|e| e.into_inner());
        g.retain(|p| !semees.contains(p));
        g.extend(semees);
        let trop = g.len().saturating_sub(MAX_GRAIN_ANCIEN);
        g.drain(..trop);
    }
    GRAIN_A_ECRIRE.store(true, Ordering::Relaxed);
    prendre_un(h, joueur, main, pile);
    eau::son(h, joueur, "minecraft:item.crop.plant");
    eau::ecrire(h, joueur, "printemps_jarre_semee", vec![]);
    // La même jarre sert les deux voies : la première encore ouverte compte.
    let a_faite = cartes::monde().is_some_and(|m| m.trouver("rouille").is_some_and(|c| c.progres.voies[Voie::A.index()]));
    cartes::avancer(h, joueur, "rouille", if a_faite { Voie::B } else { Voie::A }, 1);
    true
}

// ---------------------------------------------------------------- crue et pluie douce

/// La pêche donne le double pendant la crue.
pub fn peche(prises: &mut Vec<ItemStack>) {
    if effets().crue.is_some() {
        let doubles = prises.clone();
        prises.extend(doubles);
    }
}

/// Les chaudrons à ciel ouvert repérés autour des joueurs, pour la pluie douce doublée.
#[derive(Default)]
struct Chaudrons {
    tour: usize,
    vus: HashSet<[i32; 3]>,
    jour: Option<i64>,
}

static CHAUDRONS: LazyLock<Mutex<Chaudrons>> = LazyLock::new(|| Mutex::new(Chaudrons::default()));
/// Chunks relus autour d'un joueur : un par seconde, tout le carré en 49 s.
const COTE: i32 = 7;
const MAX_CHAUDRONS: usize = 512;

/// Le haut de chaque colonne d'un chunk par seconde : un chaudron dehors y est toujours. Au lever, tous ceux
/// qu'on connaît sont pleins d'eau de pluie.
fn chaudrons(h: &mut dyn ServerHost, ici: LevelRef) {
    if effets().pluie_douce != Some(true) {
        if verrou(&CHAUDRONS).jour.is_some() {
            *verrou(&CHAUDRONS) = Chaudrons::default();
        }
        return;
    }
    let Some(cles) = CLES.get() else { return };
    let jour = etat::monde().jour();
    let (tour, avant) = {
        let mut c = verrou(&CHAUDRONS);
        c.tour = c.tour.wrapping_add(1);
        (c.tour as i32, c.jour.replace(jour))
    };
    let k = tour.rem_euclid(COTE * COTE);
    let mut trouves = Vec::new();
    for j in ici.online_players(h).unwrap_or_default() {
        let Some(p) = j.entity().block_position(h) else { continue };
        let chunk = [(p[0] >> 4) + k % COTE - COTE / 2, (p[2] >> 4) + k / COTE - COTE / 2];
        let Some(hauteurs) = ici.chunk_ref(h, chunk).and_then(|c| c.heightmap(h, Heightmap::MotionBlocking)) else { continue };
        for (i, y) in hauteurs.iter().enumerate() {
            let pos = [chunk[0] * 16 + (i as i32 & 15), i32::from(*y) - 1, chunk[1] * 16 + (i as i32 >> 4)];
            if ici.block(h, pos).is_some_and(|b| cles.chaudrons.contains(&b)) {
                trouves.push(pos);
            }
        }
    }
    let a_remplir: Vec<[i32; 3]> = {
        let mut c = verrou(&CHAUDRONS);
        for p in trouves {
            if c.vus.len() < MAX_CHAUDRONS {
                c.vus.insert(p);
            }
        }
        if avant.is_some_and(|a| a + 1 == jour) { c.vus.iter().copied().collect() } else { Vec::new() }
    };
    for pos in a_remplir {
        remplir_de_pluie(h, ici, pos);
    }
}

fn remplir_de_pluie(h: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    if !level.is_loaded(h, pos) {
        return;
    }
    let texte = etat_texte(h, level, pos).unwrap_or_default();
    let niveau = match texte.split('[').next() {
        Some("minecraft:cauldron") => 0,
        Some("minecraft:water_cauldron") => proprietes(&texte).get("level").and_then(|n| n.parse::<i32>().ok()).unwrap_or(0),
        _ => {
            verrou(&CHAUDRONS).vus.remove(&pos);
            return;
        }
    };
    let dehors = level.can_see_sky(h, [pos[0], pos[1] + 1, pos[2]]).unwrap_or(false);
    let pleut = level.biome_at(h, pos).and_then(|b| level.biome_properties(h, &b)).is_none_or(|p| p.has_precipitation);
    if niveau < 3 && dehors && pleut && poser(h, level, pos, "minecraft:water_cauldron[level=3]") {
        // Notée comme la pluie du jeu : une eau pure, qui croupira.
        crate::jeu::bouilloire::niveau_change(OVERWORLD, pos, niveau, 3, "rain");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_message_du_printemps_a_son_texte() {
        for langue in ["fr_fr", "en_us"] {
            let t = crate::jeu::langue::essais::table(langue);
            let codes = [include_str!("cartes_printemps.rs"), include_str!("eau.rs"), include_str!("../domaine/cartes_printemps.rs")];
            let mut vus = 0;
            for code in codes {
                for s in code.split('"').skip(1).step_by(2).filter(|s| s.starts_with("printemps_") && s.len() > 10) {
                    assert!(t.contains_key(&format!("message.realistic_survival.{s}")), "{langue} : {s}");
                    vus += 1;
                }
            }
            assert!(vus > 30, "{vus}");
        }
    }

    #[test]
    fn sans_carte_en_jeu_rien_ne_change() {
        let ble = crate::domaine::cultures::plage("minecraft:wheat").unwrap();
        assert_eq!(sort(OVERWORLD, [0, 60, 0], "minecraft:wheat", &ble, Some(3), 15, 0.0), Sort::Pousse(1.0));
        assert_eq!(arret(OVERWORLD, [0, 60, 0], "minecraft:wheat", &ble, Some(3), 15), None);
        let m = MeteoJour { vent_moyen: 31.0, vague: -4.0, ..MeteoJour::default() };
        assert_eq!(meteo(&ContexteMonde::default(), m, m), (m, m));
        assert!(!sans_tempete());
    }

    #[test]
    fn une_tige_mure_et_un_buisson_forme_attendent_les_abeilles() {
        let c = |nom: &str, age| champ(OVERWORLD, [0, 70, 0], nom, &crate::domaine::cultures::plage(nom).unwrap(), Some(age), 15).fruit;
        assert!(c("minecraft:melon_stem", 7) && !c("minecraft:melon_stem", 6));
        assert!(c("minecraft:sweet_berry_bush", 1) && !c("minecraft:sweet_berry_bush", 0));
        assert!(!c("minecraft:wheat", 7));
        assert!(cereale_du_nord("realistic_survival:rye[age=7]") && !cereale_du_nord("minecraft:wheat[age=7]"));
    }
}
