//! Les effets et les défis des cartes de l'été. Mode d'emploi : `docs/lots/cartes-socle.md` ; règles et
//! chiffres : `domaine::cartes_ete` ; essais : `docs/lots/cartes-ete.md`.
//!
//! Ce qui se lit sans hôte ni attente (`decalage_de_l_air`, `vents_du_midi`, `portee_de_l_irrigation`,
//! les feux de pierre) est relevé une fois par seconde par `seconde_du_monde` ; sans carte de l'été en
//! jeu, il ne reste que ces lectures.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::{
    BlockUpdateFlags, EntityRef, EquipmentSlot, ExplosionInteraction, ExplosionSettings, Hand, Heightmap, Holder, Host,
    HurtSource, ItemStack, LeashHolder, LevelDimension, LevelHost, LevelRef, LightLayer, LivingRef, LootDrops, ParticleKey, ParticleOptions,
    PlayerRef, ServerHost, SoundSource, Tag, Text, ToolAbility,
};

use crate::domaine::cartes::{CarteEnJeu, Evenement, Voie, objets};
use crate::domaine::cartes_ete::{self as regles, AvisSoleil, EteJoueur, EteMonde, FeuDePierre, Fonte, JOUR, MalDeBete, Sort};
use crate::domaine::conservation::{self, Lieu, Vieilli};
use crate::domaine::corps::EtatCorps;
use crate::domaine::elevage;
use crate::domaine::lieux as geo;
use crate::domaine::maladie::{Provenance, Symptomes};
use crate::domaine::meteo::{Hasard, MeteoJour};
use crate::domaine::vent::Tempete;
use crate::jeu::bouilloire::{niveau_du_chaudron, poser, proprietes};
use crate::jeu::eau::{self, dire, ecrire};
use crate::jeu::etat::{self, ContexteMonde, ETE_BETE, ETE_JOUEUR, ETE_MONDE, EtatJoueur, JOUEUR, verrou};
use crate::jeu::lecture::{OVERWORLD, bloc_a, info};
use crate::jeu::{betes, cartes, gourde, lieux, reserves, serveur, thermique};

/// Le bloc laissé au fond d'un cratère, et le bâton planté au sommet de la maison.
pub const METEORITE: &str = "realistic_survival:meteorite";
pub const BATON_PLANTE: &str = "realistic_survival:planted_breeze_rod";
const BATON: &str = "minecraft:breeze_rod";
const MEMBRANE: &str = "minecraft:phantom_membrane";
const GLACE_BLEUE: &str = "minecraft:blue_ice";
const FEU: &str = "minecraft:fire";
const TERRE_LABOUREE: &str = "minecraft:farmland";
const SOUFRE: &str = "minecraft:sulfur";
/// L'enclos d'un joueur : plus loin que son seuil (`cartes::RAYON_DE_LA_MAISON`).
const RAYON_DE_L_ELEVAGE: f32 = 64.0;
/// La marque d'une bête prise au loin, gardée avec elle.
const SANG_NEUF: &str = "realistic_survival.sang_neuf";
/// La marque de l'eau d'une grotte luxuriante, dans les données de la gourde.
const EAU_D_EN_DESSOUS: &str = "realistic_survival:eau_d_en_dessous";

const CARTES_DE_L_ETE: [&str; 13] = [
    "meteores", "vents", "canicule", "insolation", "marais", "reves", "secheresse", "mouches", "troupeau", "soirees", "moisson",
    "sources", "belleetoile",
];

// ---------------------------------------------------------------- ce qui se retient

struct Particules {
    flamme: ParticleKey,
    fumee: ParticleKey,
    nuage: ParticleKey,
    mal: ParticleKey,
}

static PARTICULES: OnceLock<Particules> = OnceLock::new();

/// Au démarrage : les particules, et la terre labourée que la sécheresse n'irrigue plus de loin.
pub fn retenir(registrar: &mut dyn mod_api::Registrar) {
    let _ = PARTICULES.set(Particules {
        flamme: registrar.particle_key("minecraft:flame"),
        fumee: registrar.particle_key("minecraft:large_smoke"),
        nuage: registrar.particle_key("minecraft:cloud"),
        mal: registrar.particle_key("minecraft:sneeze"),
    });
    let k = registrar.block_key(TERRE_LABOUREE);
    registrar.block_part(k, TerreSeche);
}

/// Les blocs de l'été : l'éclat au fond d'un cratère, qui luit encore, et le bâton de Breeze planté.
pub fn blocs() -> Vec<mod_api::Block> {
    use mod_api::{Block, BlockProperties, BlockShapes};
    let mut eclat = Block::new(METEORITE, "minecraft:stone");
    eclat.properties = BlockProperties {
        hardness: Some(1.5),
        explosion_resistance: Some(6.0),
        light: Some(7),
        requires_tool: Some(false),
        ..BlockProperties::default()
    };
    let mut baton = Block::new(BATON_PLANTE, "minecraft:stone");
    baton.properties = BlockProperties {
        hardness: Some(0.3),
        light: Some(4),
        requires_tool: Some(false),
        occludes: Some(false),
        sounds: Some("minecraft:copper_block".into()),
        ..BlockProperties::default()
    };
    baton.item = false;
    let tige = [7.0 / 16.0, 0.0, 7.0 / 16.0, 9.0 / 16.0, 1.0, 9.0 / 16.0];
    baton.shapes = Some(BlockShapes { properties: Vec::new(), values: Default::default(), default: Some(vec![tige]) });
    vec![eclat, baton]
}

/// L'été du monde ; `None` tant que sa pièce jointe n'est pas lue.
static MONDE: Mutex<Option<EteMonde>> = Mutex::new(None);
static A_ECRIRE: AtomicBool = AtomicBool::new(false);
static JOUEURS: LazyLock<Mutex<HashMap<u128, EteJoueur>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Relevés de la seconde, lus sans hôte.
static ECART: AtomicU32 = AtomicU32::new(0);
/// 0 : l'irrigation du jeu ; sinon, la portée de l'eau.
static IRRIGATION: AtomicI32 = AtomicI32::new(0);
/// Le ciel : 0 celui du jour, 1 sec, 2 la pluie rappelée.
static CIEL: AtomicU8 = AtomicU8::new(0);
static VENTS: Mutex<Option<(i64, Vec<Tempete>)>> = Mutex::new(None);
/// Le défi de l'écorce est ouvert : les bûches écorcées se comptent.
static ECORCE: AtomicBool = AtomicBool::new(false);
static FEUX_ACTIFS: AtomicBool = AtomicBool::new(false);
static FEUX: Mutex<Vec<FeuDePierre>> = Mutex::new(Vec::new());

/// Ce qui ne sert qu'un moment, oublié à la fermeture du monde.
#[derive(Default)]
struct Passager {
    /// Une pierre visée, qui frappe à la seconde suivante.
    chutes: Vec<([i32; 3], u64)>,
    /// La tranche déjà éteinte de chaque feu fini.
    tranches: HashMap<[i32; 3], i32>,
    /// La nuit des pierres déjà annoncée.
    annoncee: Option<i64>,
    /// Bûches écorcées à vérifier.
    ecorces: regles::Ecorces,
    /// Bûches déjà comptées, et quand : le client et le serveur disent le même coup de hache.
    comptees: Vec<([i32; 3], i64)>,
    /// L'obsidienne d'un portail du Nether que l'on casse.
    portail: Option<[i32; 3]>,
    /// Les feux qu'un joueur vient d'allumer pendant « Le maître du vent », à juger à la seconde qui vient.
    feux_poses: Vec<(u128, [i32; 3])>,
    /// La dernière température lue dans la glacière.
    glaciere: Option<f32>,
    /// Dernier passage auprès des bêtes, en tics du calendrier.
    betes: Option<i64>,
    /// Les nouvelles du troupeau à dire par lot : malades, guéries, mortes.
    avis: [regles::Avis<Nouvelle>; 3],
    joueurs: HashMap<u128, Instants>,
}

/// Une bête dont on parle, et où elle était.
#[derive(Clone, Debug)]
struct Nouvelle {
    tete: betes::Tete,
    p: [f64; 3],
}

/// D'une seconde à l'autre, pour un joueur.
#[derive(Clone, Copy, Debug, Default)]
struct Instants {
    pos: Option<[f64; 3]>,
    nether: u32,
    mine: bool,
    epuisement: Option<f32>,
    /// Le tic où les moustiques ont été annoncés ce soir, et ce soir-là.
    moustiques: Option<(i64, i64)>,
    lit_dit: Option<i64>,
    nuit_volee: bool,
    /// L'accès de fièvre dit : le jour de la fièvre.
    fievre_dite: Option<i64>,
}

static PASSAGER: LazyLock<Mutex<Passager>> = LazyLock::new(|| Mutex::new(Passager::default()));

fn passager<T>(f: impl FnOnce(&mut Passager) -> T) -> T {
    f(&mut verrou(&PASSAGER))
}

fn instants<T>(uuid: u128, f: impl FnOnce(&mut Instants) -> T) -> T {
    passager(|p| f(p.joueurs.entry(uuid).or_default()))
}

/// L'été du monde, lu une fois, au tic de l'Overworld (`Holder::Level` y est ce niveau).
fn charger(h: &mut dyn ServerHost) -> bool {
    if verrou(&MONDE).is_some() {
        return true;
    }
    let ici = h.level(OVERWORLD).is_some_and(|l| l.in_place(h));
    let Some(m) = ici.then(|| serveur::lire_garde(h, &ETE_MONDE, Holder::Level)).flatten() else { return false };
    *verrou(&FEUX) = m.feux_de_pierre.clone();
    FEUX_ACTIFS.store(!m.feux_de_pierre.is_empty(), Relaxed);
    *verrou(&MONDE) = Some(m);
    true
}

/// Change l'été du monde ; il s'écrit au prochain tic de l'Overworld.
fn monde<T>(f: impl FnOnce(&mut EteMonde) -> T) -> Option<T> {
    let mut g = verrou(&MONDE);
    let m = g.as_mut()?;
    let avant = m.clone();
    let r = f(m);
    if *m != avant {
        A_ECRIRE.store(true, Relaxed);
    }
    Some(r)
}

fn joueur_lu(h: &mut dyn ServerHost, uuid: u128) -> EteJoueur {
    if let Some(e) = verrou(&JOUEURS).get(&uuid) {
        return e.clone();
    }
    let e = serveur::lire_garde(h, &ETE_JOUEUR, Holder::Player(uuid)).unwrap_or_default();
    verrou(&JOUEURS).insert(uuid, e.clone());
    e
}

fn modifier_joueur<T>(h: &mut dyn ServerHost, uuid: u128, f: impl FnOnce(&mut EteJoueur) -> T) -> T {
    let mut e = joueur_lu(h, uuid);
    let avant = e.clone();
    let r = f(&mut e);
    if e != avant {
        verrou(&JOUEURS).insert(uuid, e.clone());
        serveur::ecrire_garde(h, &ETE_JOUEUR, Holder::Player(uuid), e);
    }
    r
}

/// Le défi de cette carte peut-il encore se relever, dans le monde ?
fn ouverte(id: &str) -> bool {
    cartes::monde().is_some_and(|m| m.trouver(id).is_some_and(CarteEnJeu::ouverte))
}

/// Et par ce joueur ?
fn ouverte_pour(uuid: u128, id: &str) -> bool {
    ouverte(id) && !cartes::joueur_connu(uuid).is_some_and(|j| j.conjuree(id))
}

/// Ce joueur est-il déjà passé au lieu de cette voie ?
fn a_visite(uuid: u128, id: &str, voie: Voie) -> bool {
    cartes::joueur_connu(uuid).is_some_and(|j| j.suivi(id).is_some_and(|s| s.visite[voie.index()]))
}

fn objectif(id: &str, voie: Voie) -> Option<u32> {
    let m = cartes::monde()?;
    let c = m.trouver(id)?;
    Some(c.carte()?.defi(voie)?.objectif(c.rang()))
}


fn nombre(v: impl ToString) -> Text {
    Text::literal(v.to_string())
}

fn chez_soi(h: &dyn Host, joueur: PlayerRef, pos: [i32; 3], rayon: f32) -> bool {
    joueur.dimension(h).is_some_and(|d| d.to_string() == OVERWORLD)
        && cartes::maison(h, joueur).is_some_and(|m| geo::distance(m, pos) <= rayon)
}

fn nom_du_bloc(h: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    bloc_a(h, level, pos).map(|b| b.nom.to_string())
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|v| f64::from(v) + 0.5)
}

/// Un tirage qui n'a pas à se rejouer.
fn alea(sel: u64) -> Hasard {
    static TIRAGES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let mut h = Hasard::new(etat::monde().graine ^ (etat::game_time() as u64).rotate_left(20) ^ sel ^ TIRAGES.fetch_add(0x9E37_79B9, Relaxed));
    h.suivant();
    h
}

// ---------------------------------------------------------------- évènements des cartes

/// Une carte s'expose, commence, finit ou est conjurée.
pub fn evenement(h: &mut dyn ServerHost, e: &Evenement) {
    let id = match e {
        Evenement::Exposee(id) | Evenement::Commencee(id) => id,
        Evenement::Finie { id, .. } | Evenement::Conjuree { id, .. } => id,
    };
    if !CARTES_DE_L_ETE.contains(&id.as_str()) {
        return;
    }
    charger(h);
    match (e, id.as_str()) {
        // Un nouveau défi repart de rien.
        (Evenement::Exposee(_), "meteores") => drop(monde(|m| m.eclats = 0)),
        (Evenement::Exposee(_), "vents") => drop(monde(|m| (m.breeze, m.feux) = Default::default())),
        (Evenement::Exposee(_), "mouches") => drop(monde(|m| m.glaciere = Default::default())),
        (Evenement::Commencee(_), "troupeau") => drop(monde(|m| m.derniere_malade = None)),
        // L'eau profonde, versée au grand air, rappelle la pluie.
        (Evenement::Conjuree { .. }, "secheresse") => {
            let jour = etat::monde().jour();
            monde(|m| m.pluie = Some(jour));
        }
        (Evenement::Conjuree { joueur: Some(u), .. }, "insolation") => modifier_joueur(h, *u, |j| j.soleil = Default::default()),
        (Evenement::Conjuree { joueur: Some(u), .. }, "marais") => modifier_joueur(h, *u, |j| j.fievre = None),
        _ => {}
    }
}

// ---------------------------------------------------------------- seconde du monde

/// Une fois par seconde et par niveau chargé : seulement l'Overworld.
pub fn seconde_du_monde(h: &mut dyn ServerHost, ici: LevelRef) {
    if h.level(OVERWORLD) != Some(ici) {
        return;
    }
    if !cartes::actif() {
        relacher();
        return;
    }
    let Some(maintenant) = etat::calendrier() else { return };
    if !charger(h) {
        return;
    }
    let m = etat::monde();
    chauffer(h, ici, &m, maintenant);
    regler_la_pluie(&m);
    lever_les_vents(&m);
    ECORCE.store(ouverte("marais"), Relaxed);
    // Les pierres visées à la seconde d'avant : leur sifflement les précède.
    frapper_les_pierres(h, ici);
    if cartes::active("meteores") {
        pluie_d_etoiles(h, ici, &m);
    }
    eteindre_les_feux(h, ici);
    fondre_les_glaces(h, ici);
    if etat::game_time() % 200 < 20 {
        if cartes::active("troupeau") {
            mal_du_troupeau(h, ici, maintenant);
        }
        relever_la_glaciere(h, ici, maintenant);
    }
    if A_ECRIRE.swap(false, Relaxed) {
        let ete = verrou(&MONDE).clone();
        if let Some(e) = ete {
            serveur::ecrire_garde(h, &ETE_MONDE, Holder::Level, e);
        }
    }
}

/// Cartes coupées : plus rien n'agit. L'état gardé reste.
fn relacher() {
    ECART.store(0, Relaxed);
    IRRIGATION.store(0, Relaxed);
    ECORCE.store(false, Relaxed);
    *verrou(&VENTS) = None;
    if CIEL.swap(0, Relaxed) != 0 {
        verrou(&etat::PARTAGE.monde).jour_meteo = i64::MIN;
    }
}

// ---------------------------------------------------------------- la canicule

/// Ce que les cartes de l'été ajoutent à l'air de l'Overworld, en °C : la seule valeur, que `climat`
/// ajoute partout (`MeteoJour::cartes`).
pub fn decalage_de_l_air() -> f32 {
    f32::from_bits(ECART.load(Relaxed))
}

fn chauffer(h: &mut dyn ServerHost, ici: LevelRef, m: &ContexteMonde, maintenant: i64) {
    let (active, force) = (cartes::active("canicule"), cartes::force("canicule"));
    let Some((ecart, part)) = monde(|e| {
        if active { e.chaleur.commencer(maintenant, force) } else { e.chaleur.lever(maintenant) }
        (e.chaleur.ecart_a(maintenant), e.chaleur.part(maintenant))
    }) else {
        return;
    };
    ECART.store(ecart.to_bits(), Relaxed);
    if active && regles::asseche_les_mares(part, m.ciel_du_jour().heure_horloge(m.day_time)) {
        for j in ici.online_players(h).unwrap_or_default() {
            assecher_les_mares(h, ici, j);
        }
    } else if !active && part <= 0.0 {
        remplir_les_mares(h, ici);
    }
}

const VOISINS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0], [0, 1, 0]];

fn voisin(p: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

/// Chaque seconde, quelques colonnes autour du joueur, pour un coût fixe : le tour de ses environs prend moins de trois
/// minutes.
fn assecher_les_mares(h: &mut dyn ServerHost, ici: LevelRef, joueur: PlayerRef) {
    let Some(p) = joueur.entity().block_position(h) else { return };
    let colonnes: Vec<(i32, i32)> = regles::colonnes_des_mares(etat::game_time() / 20, [p[0], p[2]]).collect();
    let Ok(hauteurs) = h.surface_heights(OVERWORLD, &colonnes, Heightmap::MotionBlocking) else { return };
    let mut eaux = 0;
    for (c, y) in colonnes.into_iter().zip(hauteurs) {
        let Some(depart) = y.map(|y| [c.0, y - 1, c.1]) else { continue };
        if nom_du_bloc(h, ici, depart).as_deref() == Some("minecraft:water") {
            assecher_une_mare(h, ici, depart);
            eaux += 1;
            if eaux >= regles::EAUX_PAR_SECONDE {
                return;
            }
        }
    }
}

/// L'eau en `depart` : si c'est une mare, une vraie, elle part d'un seul coup (une eau laissée se referait aussitôt).
/// Ni rivière, ni mer, ni marais, ni bassin bâti, ni rigole d'un champ.
fn assecher_une_mare(h: &mut dyn ServerHost, ici: LevelRef, depart: [i32; 3]) {
    let biome = ici.biome_at(h, depart).unwrap_or_default();
    if !regles::eau_dormante(&biome) || biome.contains("swamp") {
        return;
    }
    let mut mare = vec![depart];
    let mut k = 0;
    while k < mare.len() {
        for d in VOISINS {
            let q = voisin(mare[k], d);
            if mare.contains(&q) {
                continue;
            }
            // Un chunk pas chargé : on ne sait pas où l'eau s'arrête.
            let Some(b) = bloc_a(h, ici, q) else { return };
            if &*b.nom == "minecraft:water" {
                mare.push(q);
            } else if !(b.air || regles::terrain_naturel(&b.nom) || regles::vegetation(&b.nom)) {
                return;
            }
        }
        if mare.len() > regles::MARE_MAX {
            return;
        }
        k += 1;
    }
    let sources: Vec<[i32; 3]> = mare.iter().copied().filter(|q| ici.fluid_state(h, *q).is_some_and(|f| f.is_source())).collect();
    let place = monde(|m| {
        let tient = m.mares.len() + sources.len() <= regles::MARES_RETENUES;
        if tient {
            m.mares.extend(&sources);
        }
        tient
    });
    let Some(air) = h.block_state_id("minecraft:air").filter(|_| place == Some(true)) else { return };
    for q in &mare {
        let _ = ici.set_block(h, *q, air, BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE);
    }
    if let Some(c) = PARTICULES.get() {
        let _ = ici.send_particles(h, &ParticleOptions::simple(c.nuage), None, centre(depart), [1.5, 0.3, 1.5], 0.01, 12);
    }
}

/// Les mares regardées par seconde, à leur retour.
const MARES_PAR_SECONDE: usize = 2;

/// La fraîcheur revenue, les mares se remplissent, deux par seconde. Celle dont le creux a été bâti ou couvert
/// est abandonnée : l'eau ne revient pas dans une maison.
fn remplir_les_mares(h: &mut dyn ServerHost, ici: LevelRef) {
    let a_remplir: Vec<[i32; 3]> = match &*verrou(&MONDE) {
        Some(m) if !m.mares.is_empty() => m.mares.clone(),
        _ => return,
    };
    // Le creux et son bord chargés ; sinon, la mare attend.
    let chargee = |m: &Vec<[i32; 3]>| m.iter().all(|p| VOISINS[..4].iter().all(|d| ici.is_loaded(h, voisin(*p, *d))));
    let proches = regles::mares_distinctes(&a_remplir).into_iter().filter(chargee);
    let choisies: Vec<Vec<[i32; 3]>> = proches.take(MARES_PAR_SECONDE).collect();
    for mare in choisies {
        let colonnes: Vec<(i32, i32)> = mare.iter().map(|p| (p[0], p[2])).collect();
        let Ok(hauteurs) = h.surface_heights(OVERWORLD, &colonnes, Heightmap::MotionBlockingNoLeaves) else { return };
        let libre = |x, z| colonnes.iter().position(|c| *c == (x, z)).and_then(|i| hauteurs.get(i).copied().flatten());
        let intacte = regles::mare_intacte(&mare, &mut |p| nom_du_bloc(h, ici, p), &mut { libre });
        let Some(intacte) = intacte else { continue };
        if intacte {
            for p in &mare {
                if bloc_a(h, ici, *p).is_some_and(|b| b.air) {
                    poser(h, ici, *p, "minecraft:water");
                }
            }
        }
        monde(|m| m.mares.retain(|p| !mare.contains(p)));
    }
}

/// Les glaces des défis fondent : les bleues dans la rivière, pour « L'iceberg » ; les autres au bord d'un
/// champ, pour « L'eau d'en dessous », sans laisser une eau qui emporterait les semis.
fn fondre_les_glaces(h: &mut dyn ServerHost, ici: LevelRef) {
    let maintenant = etat::game_time();
    let mures: Vec<Fonte> = match &*verrou(&MONDE) {
        Some(m) if !m.fontes.is_empty() => m.fontes.iter().filter(|f| maintenant >= f.quand).copied().collect(),
        _ => return,
    };
    for f in mures {
        // Le poseur parti ou le chunk déchargé : la glace attend.
        let Some(joueur) = h.player(f.joueur).filter(|_| ici.is_loaded(h, f.pos)) else { continue };
        monde(|m| m.fontes.retain(|x| x != &f));
        let (id, voie, reste) = match nom_du_bloc(h, ici, f.pos).as_deref() {
            Some(GLACE_BLEUE) => ("canicule", Voie::A, "minecraft:water"),
            Some(n) if glace_ordinaire(n) => ("secheresse", Voie::B, "minecraft:air"),
            _ => continue,
        };
        poser(h, ici, f.pos, reste);
        let _ = ici.play_sound(h, "minecraft:block.fire.extinguish", centre(f.pos), SoundSource::Blocks, 0.6, 1.6);
        if let Some(c) = PARTICULES.get() {
            let _ = ici.send_particles(h, &ParticleOptions::simple(c.nuage), None, centre(f.pos), [0.4, 0.4, 0.4], 0.02, 10);
        }
        cartes::avancer(h, joueur, id, voie, 1);
    }
}

/// La glace et la glace compactée : celle d'un biome froid.
fn glace_ordinaire(nom: &str) -> bool {
    matches!(nom, "minecraft:ice" | "minecraft:packed_ice")
}

/// Un champ à portée de cette glace : une terre labourée, paillée ou non.
fn pres_d_un_champ(h: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let r = regles::GLACE_PRES_DU_CHAMP;
    (-3..=3).any(|dy| {
        (-r..=r).any(|dx| {
            (-r..=r).any(|dz| {
                dx * dx + dz * dz <= r * r
                    && bloc_a(h, level, voisin(pos, [dx, dy, dz]))
                        .is_some_and(|b| matches!(&*b.nom, TERRE_LABOUREE | crate::jeu::cultures::PAILLAGE))
            })
        })
    })
}

// ---------------------------------------------------------------- la sécheresse

/// Au changement de jour, et quand la sécheresse commence ou finit : le ciel du jour et du lendemain.
pub fn regler_le_ciel(aujourd_hui: &mut MeteoJour, demain: &mut MeteoJour) {
    match CIEL.load(Relaxed) {
        1 => (*aujourd_hui, *demain) = (regles::ciel_sec(*aujourd_hui), regles::ciel_sec(*demain)),
        2 => *aujourd_hui = regles::ciel_de_pluie(*aujourd_hui),
        _ => {}
    }
}

fn regler_la_pluie(m: &ContexteMonde) {
    let sec = cartes::active("secheresse");
    IRRIGATION.store(if sec { regles::portee_de_l_irrigation(cartes::force("secheresse")) } else { 0 }, Relaxed);
    let rappelee = monde(|e| e.pluie == Some(m.jour())).unwrap_or(false);
    let ciel = if rappelee { 2 } else { u8::from(sec) };
    if CIEL.swap(ciel, Relaxed) != ciel {
        // La météo du jour se retire au tic suivant.
        verrou(&etat::PARTAGE.monde).jour_meteo = i64::MIN;
    }
}

/// La terre labourée demande quelle eau l'irrigue : la sécheresse n'en laisse que la plus proche. La terre
/// paillée garde la portée du jeu : c'est la parade.
struct TerreSeche;

#[mod_api::horizon_part]
impl mod_api::BlockPart for TerreSeche {
    fn can_be_hydrated(&self, _level: &dyn LevelHost, event: &mut mod_api::CanBeHydratedEvent) -> Option<bool> {
        let portee = IRRIGATION.load(Relaxed);
        let (terre, eau) = ([event.pos.x, event.pos.y, event.pos.z], [event.fluid_pos.x, event.fluid_pos.y, event.fluid_pos.z]);
        (portee > 0 && regles::eau_trop_loin(terre, eau, portee)).then_some(false)
    }
}

/// Un chaudron sous le ciel ne se remplit plus tout seul, ni de pluie, ni d'une stalactite.
pub fn chaudron_reste_vide(avant: i32, apres: i32, raison: &str) -> bool {
    let r = raison.to_ascii_lowercase();
    IRRIGATION.load(Relaxed) > 0 && apres > avant && ["rain", "precipitation", "weather", "drip", "stalactite", "natural"].iter().any(|m| r.contains(m))
}

/// Une gourde vient d'être remplie : dans une grotte luxuriante, son eau garde sa marque ; ailleurs, elle la
/// perd.
pub fn gourde_remplie(h: &mut dyn ServerHost, joueur: PlayerRef, gourde: ItemStack) -> ItemStack {
    let profonde = ouverte("secheresse") && lieux::pres_du_lieu(h, joueur, "secheresse", Voie::A).is_some_and(|d| d < 1.0);
    if !profonde && !est_profonde(&gourde) {
        return gourde;
    }
    let neuve = eau::donnees_changees(&gourde, |d| {
        d.remove(&EAU_D_EN_DESSOUS.into());
        if profonde {
            d.insert(EAU_D_EN_DESSOUS.into(), Tag::Byte(1));
        }
    });
    if profonde {
        ecrire(h, joueur, "ete_eau_profonde", vec![]);
    }
    neuve.unwrap_or(gourde)
}

fn est_profonde(pile: &ItemStack) -> bool {
    matches!(eau::composant(pile, "minecraft:custom_data"), Some(Tag::Compound(d)) if d.contains_key(&EAU_D_EN_DESSOUS.into()))
}

/// L'eau d'en dessous est-elle tendue vers un chaudron ? La même réponse des deux côtés.
fn verse_l_eau_profonde(h: &dyn Host, level: LevelRef, pos: [i32; 3], pile: &ItemStack) -> bool {
    est_profonde(pile) && gourde::eau_de_la_gourde(h, pile).is_some() && niveau_du_chaudron(h, level, pos).is_some()
}

fn vider_la_gourde(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, main: Hand, pos: [i32; 3], pile: &ItemStack) {
    if !ouverte("secheresse") {
        dire(h, joueur, "ete_eau_sans_effet", vec![]);
        return;
    }
    if !chez_soi(h, joueur, pos, cartes::RAYON_DE_LA_MAISON) {
        dire(h, joueur, "cartes_pas_chez_soi", vec![]);
        return;
    }
    let (Some(g), Some(niveau)) = (gourde::gourde_lue(h, pile), niveau_du_chaudron(h, level, pos)) else { return };
    let plein = niveau.saturating_add(g.gorgees).min(3);
    if !poser(h, level, pos, &format!("minecraft:water_cauldron[level={plein}]")) {
        return;
    }
    let vide = gourde::avec_gourde(pile, g.moins(g.gorgees))
        .and_then(|s| eau::donnees_changees(&s, |d| drop(d.remove(&EAU_D_EN_DESSOUS.into()))));
    if vide.is_some() {
        let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, vide);
    }
    eau::son(h, joueur, "minecraft:item.bucket.empty");
    cartes::avancer(h, joueur, "secheresse", Voie::A, 1);
}

// ---------------------------------------------------------------- les vents du midi

fn lever_les_vents(m: &ContexteMonde) {
    if !cartes::active("vents") {
        *verrou(&VENTS) = None;
        return;
    }
    let jour = m.jour();
    if verrou(&VENTS).as_ref().is_some_and(|(j, _)| *j == jour) {
        return;
    }
    let ciel = m.ciel_du_jour();
    let horloge = |f: f32| ciel.heure_horloge((f * 24_000.0) as i64);
    let [debut, fin] = [regles::HEURES_DES_VENTS.0, regles::HEURES_DES_VENTS.1].map(|h| regles::fraction_a(h, &horloge));
    let l = regles::tempetes_du_midi(m.graine, jour, debut, fin, cartes::force("vents"));
    *verrou(&VENTS) = Some((jour, l));
}

/// La tempête que la carte donne aujourd'hui, celle du moment ; `None` si la carte n'agit pas ou l'épargne.
pub fn vents_du_midi(m: &ContexteMonde) -> Option<Tempete> {
    let g = verrou(&VENTS);
    let (jour, l) = g.as_ref()?;
    if *jour == m.jour() { regles::tempete_du_moment(l, m.fraction_jour()) } else { None }
}

/// Hook `living_death` : le Breeze d'une chambre d'épreuve.
pub fn mort(h: &mut dyn ServerHost, kind: &str, source: &HurtSource<'_>) {
    if kind != "minecraft:breeze" || !ouverte("vents") {
        return;
    }
    let joueurs = h.level(OVERWORLD).and_then(|l| l.online_players(h)).unwrap_or_default();
    let Some(j) = joueurs.into_iter().find(|j| i64::from(j.entity().id()) == i64::from(source.causing)) else { return };
    if lieux::pres_du_lieu(h, j, "vents", Voie::A).is_some_and(|d| d <= 96.0) && monde(|m| !std::mem::replace(&mut m.breeze, true)) == Some(true) {
        ecrire(h, j, "ete_breeze_vaincu", vec![]);
    }
}

/// Le bâton du Breeze planté sur le dessus d'un bloc : au plus haut de sa maison, il tient les vents.
fn planter_le_baton(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, main: Hand, pos: [i32; 3], pile: &ItemStack) {
    let place = voisin(pos, [0, 1, 0]);
    if !monde(|m| m.breeze).unwrap_or(false) {
        dire(h, joueur, "ete_baton_sans_maitre", vec![]);
        return;
    }
    let colonnes: Vec<(i32, i32)> = (-3..=3).flat_map(|x| (-3..=3).map(move |z| (pos[0] + 2 * x, pos[2] + 2 * z))).collect();
    let plus_haut = match h.surface_heights(OVERWORLD, &colonnes, Heightmap::MotionBlocking) {
        Ok(v) => v.into_iter().flatten().all(|y| y <= place[1]),
        // La carte des hauteurs ne se lit que pendant le tic du niveau : à défaut, le ciel suffit.
        Err(_) => level.can_see_sky(h, place).unwrap_or(false),
    };
    if !plus_haut || !bloc_a(h, level, place).is_some_and(|b| b.air) {
        dire(h, joueur, "ete_baton_plus_haut", vec![]);
        return;
    }
    if poser(h, level, place, BATON_PLANTE) {
        user_un(h, joueur, main, pile, 1);
        let _ = level.play_sound(h, "minecraft:entity.breeze.whirl", centre(place), SoundSource::Blocks, 1.0, 0.8);
        cartes::avancer(h, joueur, "vents", Voie::A, 1);
    }
}

fn user_un(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pile: &ItemStack, n: u32) {
    if !joueur.is_creative(h).unwrap_or(false) {
        let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, pile.clone().shrink(n));
    }
}

fn au_sommet(h: &mut dyn ServerHost, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    let Ok(autour) = h.surface_heights(OVERWORLD, &regles::couronne(x, z), Heightmap::MotionBlockingNoLeaves) else { return false };
    let mer = level.sea_level(h).unwrap_or(63);
    regles::au_sommet_d_une_colline(y, &autour, mer)
}

fn feu_allume(h: &dyn Host, level: LevelRef, p: [i32; 3]) -> bool {
    bloc_a(h, level, p).is_some_and(|b| &*b.nom == FEU || (b.allume && matches!(&*b.nom, "minecraft:campfire" | "minecraft:soul_campfire")))
}

/// Retient un feu que ce joueur vient d'allumer : `feux_des_collines` dira s'il compte.
fn noter_un_feu(uuid: u128, p: [i32; 3]) {
    passager(|t| {
        if t.feux_poses.len() < 64 && !t.feux_poses.contains(&(uuid, p)) {
            t.feux_poses.push((uuid, p));
        }
    });
}

/// Un feu allumé près du joueur, au sommet d'une colline : le premier trouvé.
fn feu_au_sommet(h: &mut dyn ServerHost, ici: &Ici) -> Option<[i32; 3]> {
    let [x, _, z] = ici.pos;
    if !au_sommet(h, ici.level, ici.pos) {
        return None;
    }
    let mut trouve = None;
    for dx in -3..=3 {
        for dz in -3..=3 {
            for dy in -2..=2 {
                let p = [x + dx, ici.pos[1] + dy, z + dz];
                if feu_allume(h, ici.level, p) && ici.level.can_see_sky(h, voisin(p, [0, 1, 0])).unwrap_or(false) {
                    trouve = Some(p);
                }
            }
        }
    }
    trouve
}

fn feux_des_collines(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici) {
    let jour = etat::monde().jour();
    // Un autre jour : les feux de la veille ne comptent plus.
    let deja = monde(|m| {
        if m.feux.jour != jour && !m.feux.collines.is_empty() {
            m.feux = regles::Feux { jour, collines: Vec::new() };
            return None;
        }
        Some(m.feux.collines.len())
    })
    .flatten();
    if deja.is_none() {
        cartes::poser_le_progres(h, joueur, "vents", Voie::B, 0);
    }
    // Ceux qu'il vient d'allumer, même s'il s'en est éloigné ; puis celui près duquel il se tient.
    let poses: Vec<[i32; 3]> = passager(|t| t.feux_poses.extract_if(.., |(u, _)| *u == ici.uuid).map(|(_, p)| p).collect());
    for p in poses {
        if !feu_allume(h, ici.level, p) {
            continue;
        }
        let bon = au_sommet(h, ici.level, p) && ici.level.can_see_sky(h, voisin(p, [0, 1, 0])).unwrap_or(false);
        // Un second feu au même endroit n'est pas un refus : la colline compte déjà.
        let deja = monde(|m| m.feux.collines.iter().any(|c| geo::distance(*c, p) <= 8.0)).unwrap_or(false);
        if !(bon && compter_la_colline(h, joueur, jour, p)) && !deja {
            dire(h, joueur, "ete_feu_refuse", vec![nombre(regles::ENTRE_COLLINES)]);
        }
    }
    if let Some(p) = feu_au_sommet(h, ici) {
        compter_la_colline(h, joueur, jour, p);
    }
}

/// Une colline de plus éclairée aujourd'hui ? Faux si une autre, trop proche, l'est déjà.
fn compter_la_colline(h: &mut dyn ServerHost, joueur: PlayerRef, jour: i64, p: [i32; 3]) -> bool {
    let Some(Some(n)) = monde(|m| m.feux.allumer(jour, p).then_some(m.feux.collines.len() as u32)) else { return false };
    cartes::poser_le_progres(h, joueur, "vents", Voie::B, n);
    let o = objectif("vents", Voie::B).unwrap_or(3);
    if n < o {
        ecrire(h, joueur, "ete_feu_de_colline", vec![nombre(n), nombre(o)]);
    }
    true
}

// ---------------------------------------------------------------- la pluie d'étoiles

fn pluie_d_etoiles(h: &mut dyn ServerHost, ici: LevelRef, m: &ContexteMonde) {
    let Some(debut) = cartes::monde().and_then(|c| c.trouver("meteores").map(|c| c.debut)) else { return };
    let (jour, tic) = (m.jour(), m.day_time.rem_euclid(JOUR));
    let joueurs = ici.online_players(h).unwrap_or_default();
    if regles::COUCHER.contains(&tic)
        && regles::nuit_des_pierres(jour, debut)
        && passager(|p| p.annoncee.replace(jour) != Some(jour))
    {
        for j in &joueurs {
            ecrire(h, *j, "ete_pierres_annonce", vec![]);
        }
    }
    // Au matin d'une nuit dormie, les pierres qui restaient tombent encore : le lit n'en protège pas.
    let matin = tic < 2_000;
    let (nuit, heure) = if matin { (jour - 1, JOUR - 1) } else { (jour, tic) };
    if !regles::nuit_des_pierres(nuit, debut) || (!matin && tic < regles::COUCHER.start) {
        return;
    }
    let dues = regles::pierres_dues(heure, regles::pierres_par_joueur(cartes::force("meteores")));
    for j in joueurs {
        if j.is_spectator(h).unwrap_or(true) || serveur::en_arrivee(j.uuid()) {
            continue;
        }
        let tombe = modifier_joueur(h, j.uuid(), |e| {
            if e.pierres.0 != nuit {
                // Arrivé au matin, il n'était pas là de la nuit : rien ne lui est dû.
                e.pierres = (nuit, if matin { dues } else { 0 });
            }
            let due = e.pierres.1 < dues;
            e.pierres.1 += u32::from(due);
            due
        });
        if tombe {
            viser(h, ici, j);
            // Une pierre par seconde au plus, pour tout le monde.
            return;
        }
    }
}

/// Cherche où une pierre peut tomber près de ce joueur ; rien de sûr après quelques essais, elle se perd
/// au loin.
fn viser(h: &mut dyn ServerHost, ici: LevelRef, joueur: PlayerRef) {
    let Some(p) = joueur.entity().block_position(h) else { return };
    let mut a = alea(joueur.uuid() as u64);
    let mut releves = 0;
    for _ in 0..12 {
        let angle = a.entre(0.0, std::f32::consts::TAU);
        let d = a.entre(regles::CHUTE_AU_LOIN.0, regles::CHUTE_AU_LOIN.1);
        let (x, z) = (p[0] + (angle.cos() * d) as i32, p[2] + (angle.sin() * d) as i32);
        let Some(sol) = sol_naturel(h, ici, x, z) else { continue };
        releves += 1;
        if loin_de_tout(h, ici, sol) {
            passager(|t| t.chutes.push((sol, a.suivant())));
            let _ = ici.play_sound(h, "minecraft:entity.firework_rocket.launch", centre(sol), SoundSource::Weather, 6.0, 0.5);
            return;
        }
        if releves >= 3 {
            break;
        }
    }
    serveur::journal("cartes : une pierre n'a trouvé aucun terrain loin des maisons, elle est tombée ailleurs");
}

/// Le bloc du sol, naturel, sous la végétation de cette colonne.
fn sol_naturel(h: &dyn ServerHost, ici: LevelRef, x: i32, z: i32) -> Option<[i32; 3]> {
    let r = regles::LOIN_DES_MAISONS;
    for (dx, dz) in [(-r, -r), (-r, r), (r, -r), (r, r), (0, 0)] {
        if !ici.is_loaded(h, [x + dx, 64, z + dz]) {
            return None;
        }
    }
    let y = h.surface_heights(OVERWORLD, &[(x, z)], Heightmap::MotionBlocking).ok()?.first().copied().flatten()?;
    for k in 1..=24 {
        let b = bloc_a(h, ici, [x, y - k, z])?;
        if regles::terrain_naturel(&b.nom) {
            return Some([x, y - k, z]);
        }
        if !(b.air || regles::vegetation(&b.nom)) {
            return None;
        }
    }
    None
}

/// Ni lit, ni maison, ni joueur, ni rien de bâti à 32 blocs : les blocs à contenu d'abord, puis le dessus
/// d'une colonne sur trois.
fn loin_de_tout(h: &mut dyn ServerHost, ici: LevelRef, sol: [i32; 3]) -> bool {
    let r = regles::LOIN_DES_MAISONS;
    for j in ici.online_players(h).unwrap_or_default() {
        let lit = crate::jeu::nuit::lit_du_joueur(h, j);
        let maison = cartes::maison(h, j);
        let lui = j.entity().block_position(h);
        if [lit, maison, lui].into_iter().flatten().any(|p| geo::distance(p, sol) <= r as f32 + 4.0) {
            return false;
        }
    }
    let naturel = |id: &str| ["beehive", "spawner", "brushable", "sculk"].iter().any(|n| id.contains(n));
    let (bas, haut) = ([sol[0] - r, sol[1] - 12, sol[2] - r], [sol[0] + r, sol[1] + 48, sol[2] + r]);
    if ici.block_entities(h, bas, haut).unwrap_or_default().iter().any(|b| !naturel(&b.id)) {
        return false;
    }
    let colonnes: Vec<(i32, i32)> =
        (-r..=r).step_by(3).flat_map(|dx| (-r..=r).step_by(3).map(move |dz| (sol[0] + dx, sol[2] + dz))).collect();
    let Ok(hauteurs) = h.surface_heights(OVERWORLD, &colonnes, Heightmap::WorldSurface) else { return false };
    colonnes.iter().zip(hauteurs).all(|((x, z), y)| {
        y.is_some_and(|y| ici.block_state(h, [*x, y - 1, *z]).is_some_and(|s| !regles::trace_d_une_maison(&info(h, s).nom)))
    })
}

fn frapper_les_pierres(h: &mut dyn ServerHost, ici: LevelRef) {
    for (sol, graine) in passager(|p| std::mem::take(&mut p.chutes)) {
        frapper(h, ici, sol, graine);
    }
}

/// L'impact : un petit cratère dans le terrain naturel, l'éclat au fond, quelques flammes au bord.
fn frapper(h: &mut dyn ServerHost, ici: LevelRef, sol: [i32; 3], graine: u64) {
    let creux: Vec<[i32; 3]> = regles::cratere().into_iter().map(|d| voisin(sol, d)).collect();
    let fond = voisin(sol, [0, regles::FOND_DU_CRATERE, 0]);
    // Le terrain a pu changer ; une grotte ou une cave juste dessous n'est pas crevée.
    let plein = (0..=regles::PLEIN_SOUS_LE_FOND).all(|k| bloc_a(h, ici, voisin(fond, [0, -k, 0])).is_some_and(|b| !b.passable));
    let naturel = creux.iter().all(|p| {
        bloc_a(h, ici, *p).is_some_and(|b| b.air || regles::terrain_naturel(&b.nom) || regles::vegetation(&b.nom) || b.nom.contains("_ore"))
    });
    if !plein || !naturel {
        return;
    }
    let au_centre = centre(sol);
    if let Some(c) = PARTICULES.get() {
        // La traînée, en biais depuis le ciel.
        let trainee: Vec<[f64; 3]> =
            (0..40).map(|k| f64::from(k)).map(|k| [au_centre[0] + k * 0.8, au_centre[1] + k * 1.6, au_centre[2] + k * 0.4]).collect();
        // À plus de 32 blocs, le jeu n'envoie une particule que si on l'y force.
        for (k, p) in trainee.into_iter().enumerate() {
            let cle = if k % 2 == 0 { c.flamme } else { c.fumee };
            let _ = ici.send_particles_forced(h, &ParticleOptions::simple(cle), None, p, [0.3, 0.3, 0.3], 0.01, 6);
        }
    }
    // L'éclat et le souffle du jeu, sans casser un bloc : la pierre ne creuse que ce que la règle dit.
    let _ = ici.explode(h, None, [au_centre[0], au_centre[1] + 1.0, au_centre[2]], 2.5, false, ExplosionInteraction::None, ExplosionSettings::default());
    let (Some(air), Some(feu)) = (h.block_state_id("minecraft:air"), h.block_state_id(FEU)) else { return };
    let drapeaux = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    for p in creux.iter().filter(|p| p[1] == sol[1]) {
        for k in (1..=3).rev() {
            let q = voisin(*p, [0, k, 0]);
            if bloc_a(h, ici, q).is_some_and(|b| regles::vegetation(&b.nom)) {
                let _ = ici.set_block(h, q, air, drapeaux);
            }
        }
    }
    for p in &creux {
        let _ = ici.set_block(h, *p, air, drapeaux);
    }
    poser(h, ici, fond, METEORITE);
    // Un feu loin de tout joueur attend, chunk déchargé, d'être éteint : il garde sa place jusque-là.
    let suivi = verrou(&FEUX).len() < regles::FEUX_SUIVIS;
    let flammes = if suivi { regles::flammes(graine) } else { Default::default() };
    for (dx, dz) in flammes {
        let place = (-2..=3).rev().map(|dy| voisin(sol, [dx, dy, dz])).find(|p| {
            bloc_a(h, ici, voisin(*p, [0, -1, 0])).is_some_and(|b| regles::terrain_naturel(&b.nom))
                && bloc_a(h, ici, *p).is_some_and(|b| b.air || (regles::vegetation(&b.nom) && b.passable))
        });
        if let Some(p) = place {
            let _ = ici.set_block(h, p, feu, drapeaux);
        }
    }
    if suivi {
        let f = FeuDePierre { centre: sol, fin: etat::game_time() + regles::DUREE_DU_FEU };
        verrou(&FEUX).push(f);
        FEUX_ACTIFS.store(true, Relaxed);
        monde(|m| m.feux_de_pierre.push(f));
    }
    for j in ici.online_players(h).unwrap_or_default() {
        let Some(p) = j.entity().block_position(h).filter(|p| geo::distance(*p, sol) <= 160.0) else { continue };
        let vers = lieux::au_nord(p, sol);
        ecrire(h, j, "ete_pierre_tombee", vec![vers, nombre(geo::distance(p, sol).round() as i32)]);
    }
    serveur::journal(&format!("cartes : une pierre tombe en {sol:?}"));
}

/// Hook `block_spread` et `block_burn` : le feu d'une pierre reste dans son rayon, ne dure pas, et ne
/// brûle rien de bâti ; `feu_des_meteores = false` l'empêche de gagner quoi que ce soit.
pub fn feu_retenu(level: &dyn LevelHost, dimension: LevelDimension, de: [i32; 3], vers: [i32; 3]) -> bool {
    if !FEUX_ACTIFS.load(Relaxed) || crate::jeu::cultures::nom_dimension(dimension) != OVERWORLD {
        return false;
    }
    let Some(f) = verrou(&FEUX).iter().find(|f| regles::dans_le_feu(f.centre, de)).copied() else { return false };
    !etat::reglages().cartes_feu_des_meteores
        || !regles::feu_permis(f.centre, vers, f.fin, etat::game_time())
        || level.block_state(vers).and_then(|s| level.state_block(s)).is_some_and(regles::trace_d_une_maison)
}

/// Le feu fini s'éteint, par tranches ; son chunk déchargé, il attend.
fn eteindre_les_feux(h: &mut dyn ServerHost, ici: LevelRef) {
    if !FEUX_ACTIFS.load(Relaxed) {
        return;
    }
    let maintenant = etat::game_time();
    let r = regles::RAYON_DU_FEU;
    let finis: Vec<FeuDePierre> = verrou(&FEUX).iter().filter(|f| maintenant >= f.fin).copied().collect();
    let Some(f) = finis.into_iter().find(|f| ici.is_loaded(h, f.centre)) else { return };
    let Some(air) = h.block_state_id("minecraft:air") else { return };
    let tranche = passager(|p| *p.tranches.get(&f.centre).unwrap_or(&-r));
    for dx in tranche..(tranche + 7).min(r + 1) {
        for dz in -r..=r {
            for dy in -2 * r..=2 * r {
                let p = voisin(f.centre, [dx, dy, dz]);
                if bloc_a(h, ici, p).is_some_and(|b| &*b.nom == FEU) {
                    let _ = ici.set_block(h, p, air, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
                }
            }
        }
    }
    if tranche + 7 <= r {
        passager(|p| p.tranches.insert(f.centre, tranche + 7));
        return;
    }
    passager(|p| p.tranches.remove(&f.centre));
    let reste = {
        let mut g = verrou(&FEUX);
        g.retain(|x| *x != f);
        !g.is_empty()
    };
    FEUX_ACTIFS.store(reste, Relaxed);
    monde(|m| m.feux_de_pierre.retain(|x| *x != f));
}

fn est_du_cadre(nom: &str) -> bool {
    matches!(nom, "minecraft:obsidian" | "minecraft:crying_obsidian")
}

/// Un éclat remis au portail en ruine.
fn remettre_un_eclat(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pile: &ItemStack) {
    let voulu = regles::ECLATS_DU_PORTAIL;
    let Some(avant) = monde(|m| m.eclats) else { return };
    if avant >= voulu {
        dire(h, joueur, "ete_portail_briser", vec![]);
        return;
    }
    monde(|m| m.eclats = avant + 1);
    user_un(h, joueur, main, pile, 1);
    eau::son(h, joueur, "minecraft:block.respawn_anchor.charge");
    if avant + 1 >= voulu {
        ecrire(h, joueur, "ete_portail_briser", vec![]);
    } else {
        dire(h, joueur, "ete_portail_eclats", vec![nombre(avant + 1), nombre(voulu)]);
    }
}

fn pres_du_portail(h: &dyn Host, joueur: PlayerRef) -> bool {
    lieux::pres_du_lieu(h, joueur, "meteores", Voie::A).is_some_and(|d| d <= 24.0)
}

/// Avant la casse : une obsidienne du Nether touche-t-elle un portail allumé ? Après, il n'y en a plus.
pub fn avant_la_casse(h: &dyn ServerHost, pos: [i32; 3], etat_du_bloc: mod_api::BlockState) {
    if !cartes::actif() || !est_du_cadre(&info(h, etat_du_bloc).nom) || !ouverte("meteores") {
        return;
    }
    let Some(level) = h.players().acting_player().and_then(|j| j.level(h)) else { return };
    let allume = VOISINS.iter().any(|d| nom_du_bloc(h, level, voisin(pos, *d)).as_deref() == Some("minecraft:nether_portal"));
    passager(|p| p.portail = allume.then_some(pos));
}

/// Un joueur a cassé un bloc : l'effort des longues soirées, et le cadre d'un portail.
pub fn bloc_casse(h: &mut dyn ServerHost, joueur: Option<PlayerRef>, pos: [i32; 3], nom: &str) {
    let Some(joueur) = joueur.filter(|_| cartes::actif()) else { return };
    if cartes::faveur("soirees").is_some() {
        instants(joueur.uuid(), |i| i.mine = true);
    }
    if !est_du_cadre(nom) || !ouverte("meteores") {
        return;
    }
    let allume = passager(|p| p.portail.take()) == Some(pos);
    let dimension = joueur.dimension(h).map(|d| d.to_string()).unwrap_or_default();
    if dimension == lieux::NETHER {
        let en_ruine = joueur
            .level(h)
            .and_then(|l| l.structures_at(h, pos))
            .is_some_and(|l| l.iter().any(|s| s.structure == "minecraft:ruined_portal_nether"));
        if allume || en_ruine {
            cartes::avancer(h, joueur, "meteores", Voie::B, 1);
        }
    } else if dimension == OVERWORLD && pres_du_portail(h, joueur) {
        let eclats = monde(|m| m.eclats).unwrap_or(0);
        if eclats >= regles::ECLATS_DU_PORTAIL {
            cartes::avancer(h, joueur, "meteores", Voie::A, 1);
        } else {
            dire(h, joueur, "ete_portail_sans_eclats", vec![nombre(regles::ECLATS_DU_PORTAIL - eclats)]);
        }
    }
}

// ---------------------------------------------------------------- clics et poses

/// Clic droit sur un bloc, côté serveur, avec l'objet d'un défi. Vrai si le clic s'arrête là.
pub fn clic(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pos: [i32; 3], face: [i32; 3], pile: Option<&ItemStack>) -> bool {
    let Some(pile) = pile.filter(|_| cartes::actif()) else { return false };
    let Some(level) = joueur.level(h) else { return false };
    if joueur.is_spectator(h).unwrap_or(false) {
        return false;
    }
    if verse_l_eau_profonde(h, level, pos, pile) {
        vider_la_gourde(h, joueur, level, main, pos, pile);
        return true;
    }
    let id = pile.item().id(h);
    match id.as_str() {
        objets::FER_CELESTE => {
            let cadre = nom_du_bloc(h, level, pos).is_some_and(|n| est_du_cadre(&n));
            if !cadre || !ouverte("meteores") || !pres_du_portail(h, joueur) {
                return false;
            }
            remettre_un_eclat(h, joueur, main, pile);
            true
        }
        BATON if face == [0, 1, 0] && ouverte("vents") && chez_soi(h, joueur, pos, cartes::RAYON_DE_LA_MAISON) => {
            planter_le_baton(h, joueur, level, main, pos, pile);
            true
        }
        MEMBRANE if ouverte_pour(joueur.uuid(), "reves") && nom_du_bloc(h, level, pos).is_some_and(|n| est_un_lit(&n)) => {
            doubler_l_oreiller(h, joueur, main, pos, pile);
            true
        }
        // Le jeu allume lui-même le feu ; ici, on retient où.
        "minecraft:flint_and_steel" | "minecraft:fire_charge" if ouverte("vents") => {
            noter_un_feu(joueur.uuid(), pos);
            noter_un_feu(joueur.uuid(), voisin(pos, face));
            false
        }
        _ => false,
    }
}

/// Le même tri côté client, pour le seul objet que le client boirait à la place.
pub fn clic_client(h: &dyn Host, level: LevelRef, pos: [i32; 3], pile: Option<&ItemStack>) -> bool {
    pile.is_some_and(|p| verse_l_eau_profonde(h, level, pos, p))
}

fn est_un_lit(nom: &str) -> bool {
    nom.ends_with("_bed") || matches!(nom, "realistic_survival:straw_mattress" | "realistic_survival:sleeping_bag")
}

/// Pas plus de glaces qu'une sauvegarde n'en rend : la plus vieille cède sa place.
fn noter_une_fonte(fontes: &mut Vec<Fonte>, neuve: Fonte) {
    fontes.retain(|f| f.pos != neuve.pos);
    if fontes.len() >= etat::MAX_FEUX_LUS {
        fontes.remove(0);
    }
    fontes.push(neuve);
}

/// Hook `entity_place` : la glace d'un défi, posée au bon endroit.
pub fn pose(h: &mut dyn ServerHost, event: &mod_api::EntityPlaceEvent) {
    if !cartes::actif() {
        return;
    }
    let bleue = ouverte("canicule");
    let glaciere = ouverte("mouches");
    let champ = ouverte("secheresse");
    let collines = ouverte("vents");
    if !bleue && !glaciere && !champ && !collines {
        return;
    }
    let nom = info(h, event.state).nom;
    let Some(joueur) = event.placer.and_then(|p| p.uuid(h)).and_then(|u| h.player(u)) else { return };
    let (uuid, pos) = (joueur.uuid(), [event.pos.x, event.pos.y, event.pos.z]);
    let Some(level) = joueur.level(h).filter(|l| h.level(OVERWORLD) == Some(*l)) else { return };
    if collines && matches!(&*nom, FEU | "minecraft:campfire" | "minecraft:soul_campfire") {
        noter_un_feu(uuid, pos);
        return;
    }
    if bleue && &*nom == GLACE_BLEUE {
        let riviere = level.biome_at(h, pos).is_some_and(|b| regles::est_une_riviere(&b)) && chez_soi(h, joueur, pos, regles::RIVIERE_PROCHE);
        let dans_l_eau = VOISINS.iter().any(|d| {
            level.fluid_state(h, voisin(pos, *d)).is_some_and(|f| !f.is_empty() && f.fluid.id(h).ends_with("water"))
        });
        if !a_visite(uuid, "canicule", Voie::A) {
            dire(h, joueur, "ete_glace_sans_iceberg", vec![]);
        } else if !riviere || !dans_l_eau {
            dire(h, joueur, "ete_glace_hors_riviere", vec![]);
        } else {
            monde(|m| {
                noter_une_fonte(&mut m.fontes, Fonte { pos, joueur: uuid, quand: etat::game_time() + regles::FONTE_DE_LA_GLACE });
            });
            dire(h, joueur, "ete_glace_fond", vec![]);
        }
    } else if champ && glace_ordinaire(&nom) && pres_d_un_champ(h, level, pos) {
        monde(|m| {
            noter_une_fonte(&mut m.fontes, Fonte { pos, joueur: uuid, quand: etat::game_time() + regles::FONTE_DE_LA_GLACE });
        });
        dire(h, joueur, "ete_glace_au_champ", vec![]);
    } else if glaciere
        && matches!(&*nom, "minecraft:ice" | "minecraft:packed_ice" | GLACE_BLEUE)
        && chez_soi(h, joueur, pos, cartes::RAYON_DE_LA_MAISON)
    {
        if !a_visite(uuid, "mouches", Voie::A) {
            dire(h, joueur, "ete_glace_sans_sommet", vec![]);
            return;
        }
        let n = monde(|m| {
            m.glaciere.poser(pos);
            m.glaciere.glaces.len()
        });
        let voulu = regles::GLACES_DE_LA_GLACIERE;
        match n {
            Some(n) if n < voulu => dire(h, joueur, "ete_glaciere_glaces", vec![nombre(n), nombre(voulu)]),
            _ => dire(h, joueur, "ete_glaciere_prete", vec![nombre(objectif("mouches", Voie::A).unwrap_or(2))]),
        }
    } else if champ && glace_ordinaire(&nom) {
        dire(h, joueur, "ete_glace_loin_du_champ", vec![nombre(regles::GLACE_PRES_DU_CHAMP)]);
    }
}

// ---------------------------------------------------------------- les mouches

/// Hook de la fraîcheur, des deux côtés : l'âge d'un aliment, mouches comprises. `avant` : ce qu'il était en `vu`.
pub fn avec_les_mouches(id: &str, avant: Vieilli, vu: i64, maintenant: i64, apres: Vieilli, lieu: Lieu) -> Vieilli {
    // En solo, le serveur et le client sont ici tous les deux ; à distance, chacun a sa réponse.
    let (force, debut) = if cartes::active("mouches") {
        (cartes::force("mouches"), cartes::monde().and_then(|m| m.trouver("mouches").map(|c| c.debut)))
    } else if cartes::active_client("mouches") {
        let vue = cartes::vue_client();
        let c = vue.0.trouver("mouches");
        (c.map_or(1.0, |c| crate::domaine::cartes::Rang::de(c.conjurations).force()), c.map(|c| c.debut))
    } else {
        return apres;
    };
    let au_debut = conservation::age_au_debut(id, avant, vu, maintenant, debut.unwrap_or(0).saturating_mul(JOUR), lieu);
    Vieilli { age: regles::age_avec_les_mouches(id, au_debut, apres.age, lieu.t, force), ..apres }
}

/// Toutes les dix secondes : la pièce des quatre glaces tient-elle sous 8 °C ?
fn relever_la_glaciere(h: &mut dyn ServerHost, ici: LevelRef, maintenant: i64) {
    let Some(glaces) = monde(|m| m.glaciere.glaces.clone()).filter(|g| g.len() == regles::GLACES_DE_LA_GLACIERE) else { return };
    if !ouverte("mouches") {
        return;
    }
    let present = ici.online_players(h).unwrap_or_default().into_iter().find(|j| {
        j.entity().block_position(h).is_some_and(|p| geo::distance(p, glaces[0]) <= 48.0)
    });
    // Une glace partie (fondue, cassée) se remplace ; les autres gardent le froid.
    let restantes: Vec<[i32; 3]> = glaces
        .iter()
        .copied()
        .filter(|p| nom_du_bloc(h, ici, *p).is_none_or(|n| n.ends_with("ice")))
        .collect();
    if restantes.len() < glaces.len() {
        let n = restantes.len();
        monde(|m| (m.glaciere.glaces, m.glaciere.vu) = (restantes, None));
        passager(|p| p.glaciere = None);
        if let Some(j) = present {
            ecrire(h, j, "ete_glaciere_glace_perdue", vec![nombre(n), nombre(regles::GLACES_DE_LA_GLACIERE)]);
        }
        return;
    }
    // La chaleur ne suit une pièce qu'à une douzaine de blocs du joueur : ailleurs dans la maison, la
    // dernière lecture vaut encore, la glace étant toujours là.
    let lue = present.and_then(|_| glaces.iter().find_map(|p| thermique::rangement_suivi(OVERWORLD, *p)));
    let t = present.and_then(|_| passager(|p| {
        p.glaciere = lue.or(p.glaciere);
        p.glaciere
    }));
    let Some(jours) = monde(|m| m.glaciere.relever(maintenant, t)) else { return };
    let Some(j) = present else { return };
    match jours {
        Some(n) => cartes::poser_le_progres(h, j, "mouches", Voie::A, n),
        None => {
            cartes::poser_le_progres(h, j, "mouches", Voie::A, 0);
            ecrire(h, j, "ete_glaciere_perdue", vec![]);
        }
    }
}

// ---------------------------------------------------------------- le mal du troupeau

struct Bete {
    ent: EntityRef,
    kind: String,
    p: [f64; 3],
    mal: MalDeBete,
}

/// Le bétail autour des joueurs, au plus 160 têtes : ni chat, ni chien, ni perroquet, ni une bête que le joueur a équipée,
/// chargée ou nommée (`betes::epargnee`).
fn betes_d_elevage(h: &mut dyn ServerHost, ici: LevelRef) -> Vec<Bete> {
    let mut vues = std::collections::HashSet::new();
    let mut l = Vec::new();
    for j in ici.online_players(h).unwrap_or_default() {
        let Some(p) = j.entity().position(h) else { continue };
        let (bas, haut) = ([p[0] - 40.0, p[1] - 16.0, p[2] - 40.0], [p[0] + 40.0, p[1] + 16.0, p[2] + 40.0]);
        for ent in ici.entities_in(h, bas, haut).unwrap_or_default() {
            if l.len() >= 160 || !vues.insert(ent.id()) {
                continue;
            }
            let Some(kind) = ent.kind(h).map(|k| k.id(h)) else { continue };
            if !elevage::est_du_betail(&kind) {
                continue;
            }
            let (Some(p), Some(b)) = (ent.position(h), ent.block_position(h)) else { continue };
            if !serveur::est_d_elevage(h, ent, ici, b) {
                continue;
            }
            let mal: MalDeBete = serveur::lire_garde(h, &ETE_BETE, Holder::Entity(ent.id())).unwrap_or_default();
            if betes::epargnee(h, ent) {
                if mal.malade() {
                    serveur::ecrire_garde(h, &ETE_BETE, Holder::Entity(ent.id()), MalDeBete::default());
                }
                continue;
            }
            l.push(Bete { ent, kind, p, mal });
        }
    }
    l
}

fn proches(a: &Bete, b: &Bete, portee: f64) -> bool {
    let d = [a.p[0] - b.p[0], a.p[1] - b.p[1], a.p[2] - b.p[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= portee * portee
}


/// Dit les nouvelles du troupeau à ceux qui sont à 48 blocs des bêtes, une ligne par sorte pour tout un lot.
fn dire_les_nouvelles(h: &mut dyn ServerHost, ici: LevelRef, neuves: [Vec<Nouvelle>; 3]) {
    let tic = etat::game_time();
    let a_dire = passager(|p| {
        let mut neuves = neuves.into_iter();
        p.avis.each_mut().map(|a| a.passer(neuves.next().unwrap_or_default(), tic))
    });
    for (l, cle) in a_dire.into_iter().zip(["ete_bete_malade", "ete_bete_guerie", "ete_bete_morte"]) {
        if l.is_empty() {
            continue;
        }
        for j in ici.online_players(h).unwrap_or_default() {
            let Some(p) = j.entity().position(h) else { continue };
            let pres: Vec<betes::Tete> =
                l.iter().filter(|n| (p[0] - n.p[0]).hypot(p[2] - n.p[2]) <= 48.0).map(|n| n.tete.clone()).collect();
            if pres.is_empty() {
                continue;
            }
            // « 1 vache malade », « 4 vaches malades ».
            let cle = if cle == "ete_bete_malade" { reserves::accorde(cle, pres.len() as i64) } else { cle.to_string() };
            ecrire(h, j, &cle, vec![betes::lot(&pres)]);
        }
    }
}

/// Toutes les dix secondes : la contagion, les soins pris au râtelier, les guérisons, les morts, et une
/// nouvelle malade tous les trois jours dans un enclos trop plein.
fn mal_du_troupeau(h: &mut dyn ServerHost, ici: LevelRef, maintenant: i64) {
    let r = etat::reglages();
    if !r.modules.elevage {
        return;
    }
    let force = cartes::force("troupeau");
    let ecoule = passager(|p| p.betes.replace(maintenant)).map_or(0, |v| maintenant.saturating_sub(v));
    let mut betes = betes_d_elevage(h, ici);
    let debut = cartes::monde().and_then(|m| m.trouver("troupeau").map(|c| c.debut)).unwrap_or(0).saturating_mul(JOUR);
    let mut a = alea(0x7207);
    let avant: Vec<MalDeBete> = betes.iter().map(|b| b.mal).collect();
    for b in betes.iter_mut().filter(|b| b.mal.depuis.is_some_and(|d| d < debut)) {
        // Un mal d'une autre année, jamais soigné parce que la carte était partie.
        b.mal = MalDeBete::default();
    }
    let chance = regles::chance_de_contagion(ecoule, force);
    let malades: Vec<usize> = (0..betes.len()).filter(|i| betes[*i].mal.malade()).collect();
    let mut nouvelles = Vec::new();
    for &i in &malades {
        for k in 0..betes.len() {
            if !betes[k].mal.malade() && proches(&betes[i], &betes[k], regles::PORTEE_CONTAGION) && a.fraction() < chance {
                betes[k].mal.tomber(maintenant);
                nouvelles.push(k);
            }
        }
    }
    // Une bête de l'enclos le plus serré, si rien n'y couve déjà.
    if monde(|m| regles::nouvelle_malade(m.derniere_malade, maintenant)) == Some(true) {
        let serrees: Vec<usize> = (0..betes.len())
            .filter(|&i| {
                let voisines: Vec<&Bete> = betes.iter().filter(|b| proches(&betes[i], b, regles::RAYON_DE_L_ENCLOS)).collect();
                voisines.len() > regles::BETES_SEREINES && voisines.iter().all(|b| !b.mal.malade())
            })
            .collect();
        if !serrees.is_empty() {
            let i = serrees[(a.suivant() % serrees.len() as u64) as usize];
            betes[i].mal.tomber(maintenant);
            nouvelles.push(i);
            monde(|m| m.derniere_malade = Some(maintenant));
        }
    }
    let nouvelle = |h: &dyn Host, b: &Bete| Nouvelle { tete: betes::tete(h, b.ent), p: b.p };
    let malades: Vec<Nouvelle> = nouvelles.into_iter().map(|i| nouvelle(h, &betes[i])).collect();
    let (mut gueries, mut mortes) = (Vec::new(), Vec::new());
    for (b, avant) in betes.iter_mut().zip(avant) {
        if b.mal.malade() && maintenant >= b.mal.soignee_jusqua && b.mal.soins < regles::SOINS_POUR_GUERIR {
            manger_au_ratelier(h, ici, b, maintenant, r.roles_des_betes);
        }
        match b.mal.sort(maintenant, force) {
            Sort::Saine => {}
            Sort::Malade => {
                if let Some(c) = PARTICULES.get() {
                    let au_dessus = [b.p[0], b.p[1] + 1.2, b.p[2]];
                    let _ = ici.send_particles(h, &ParticleOptions::simple(c.mal), None, au_dessus, [0.3, 0.3, 0.3], 0.02, 6);
                }
            }
            Sort::Guerie => {
                b.mal = MalDeBete::default();
                gueries.push(nouvelle(h, b));
            }
            Sort::Morte => {
                mortes.push(nouvelle(h, b));
                if b.ent.hurt(h, "minecraft:generic", 1_000.0, None, None) == Some(true) {
                    cartes::bete_perdue();
                }
                continue;
            }
        }
        if b.mal != avant {
            serveur::ecrire_garde(h, &ETE_BETE, Holder::Entity(b.ent.id()), b.mal);
        }
    }
    dire_les_nouvelles(h, ici, [malades, gueries, mortes]);
}

fn manger_au_ratelier(h: &mut dyn ServerHost, ici: LevelRef, b: &mut Bete, maintenant: i64, roles: bool) {
    let (Some(e), Some(p)) = (elevage::espece_selon(&b.kind, roles), b.ent.block_position(h)) else { return };
    let yeux = b.ent.eye_position(h).unwrap_or([b.p[0], b.p[1] + 1.0, b.p[2]]);
    let ration = if roles { elevage::ration(&b.kind) } else { 1.0 };
    if reserves::nourrir(h, ici, p, yeux, e.fourrage, ration) {
        b.mal.soigner(maintenant);
    }
}

/// Clic droit sur une bête malade : sa nourriture la soigne pour la journée ; accroupi, main vide, son
/// état. Vrai si le clic s'arrête là.
pub fn soigner(h: &mut dyn ServerHost, joueur: PlayerRef, id: i32, kind: &str, main: Hand, pile: Option<&ItemStack>) -> bool {
    if main != Hand::Main || !cartes::active("troupeau") || joueur.is_spectator(h).unwrap_or(false) || !elevage::est_du_betail(kind) {
        return false;
    }
    let (Ok(id), Some(maintenant)) = (u32::try_from(id), etat::calendrier()) else { return false };
    let Some(mut mal) = serveur::lire_garde(h, &ETE_BETE, Holder::Entity(id)).filter(MalDeBete::malade) else { return false };
    let soins = |m: &MalDeBete| vec![nombre(m.jour(maintenant)), nombre(m.soins), nombre(regles::SOINS_POUR_GUERIR)];
    let Some(pile) = pile else {
        let accroupi = joueur.entity().is_shift_key_down(h).unwrap_or(false);
        if accroupi {
            dire(h, joueur, "ete_bete_etat", soins(&mal));
        }
        return accroupi;
    };
    if !elevage::nourriture_a_la_main(kind, &pile.item().id(h)) {
        return false;
    }
    if !mal.soigner(maintenant) {
        dire(h, joueur, "ete_bete_deja_soignee", vec![]);
        return true;
    }
    user_un(h, joueur, main, pile, 1);
    serveur::ecrire_garde(h, &ETE_BETE, Holder::Entity(id), mal);
    if let Some(e) = h.entity(id) {
        let _ = e.play_sound(h, "minecraft:entity.generic.eat", 0.8, 1.0);
    }
    dire(h, joueur, "ete_bete_soignee", soins(&mal));
    true
}

/// « Le sang neuf », l'autre voie : un bloc de soufre passé sur une bête de son enclos. Vrai si le clic s'arrête
/// là.
pub fn soufrer(h: &mut dyn ServerHost, joueur: PlayerRef, id: i32, kind: &str, main: Hand, pile: Option<&ItemStack>) -> bool {
    let Some(pile) = pile.filter(|p| main == Hand::Main && ouverte("troupeau") && p.item().id(h) == SOUFRE) else { return false };
    if joueur.is_spectator(h).unwrap_or(false) || !elevage::est_du_betail(kind) {
        return false;
    }
    let Some(bete) = u32::try_from(id).ok().and_then(|id| h.entity(id)) else { return false };
    if !bete.block_position(h).is_some_and(|p| chez_soi(h, joueur, p, RAYON_DE_L_ELEVAGE)) {
        dire(h, joueur, "ete_soufre_au_loin", vec![]);
        return true;
    }
    user_un(h, joueur, main, pile, 1);
    let _ = bete.play_sound(h, "minecraft:item.brush.brushing.generic", 0.8, 1.0);
    if let (Some(c), Some(p)) = (PARTICULES.get(), bete.position(h))
        && let Some(level) = joueur.level(h)
    {
        let _ = level.send_particles(h, &ParticleOptions::simple(c.nuage), None, [p[0], p[1] + 0.8, p[2]], [0.3, 0.3, 0.3], 0.01, 6);
    }
    cartes::avancer(h, joueur, "troupeau", Voie::B, 1);
    if ouverte("troupeau")
        && let Some((fait, objectif)) = cartes::progres("troupeau", Voie::B)
    {
        dire(h, joueur, "ete_soufre_passe", vec![nombre(fait), nombre(objectif)]);
    }
    true
}

/// « Le sang neuf » : loin de chez soi, une bête menée à la laisse, montée ou prise à bord est marquée ;
/// ramenées chez soi, deux de la même espèce suffisent.
fn sang_neuf(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici) {
    let Some(distance) = cartes::maison(h, joueur).map(|m| geo::distance(m, ici.pos)) else { return };
    let loin = distance >= regles::SANG_NEUF;
    if !loin && distance > cartes::RAYON_DE_LA_MAISON {
        return;
    }
    let rayon = if loin { 12.0 } else { 24.0 };
    let (bas, haut) = (ici.p.map(|v| v - rayon), ici.p.map(|v| v + rayon));
    let monture = joueur.entity().vehicle(h).map(|v| v.id());
    let mut ramenees = Vec::new();
    for e in ici.level.entities_in(h, bas, haut).unwrap_or_default() {
        let Some(kind) = e.kind(h).map(|k| k.id(h)).filter(|k| elevage::est_du_betail(k)) else { continue };
        let marquee = e.tags(h).is_some_and(|t| t.iter().any(|t| t == SANG_NEUF));
        if !loin {
            if marquee && e.is_alive(h).unwrap_or(true) {
                ramenees.push(kind);
            }
            continue;
        }
        let menee = matches!(e.leash_holder(h), Some(LeashHolder::Entity(x)) if x.id() == joueur.entity().id())
            || monture == Some(e.id())
            || e.vehicle(h).is_some();
        if menee && !marquee && e.add_tag(h, SANG_NEUF) {
            dire(h, joueur, "ete_sang_neuf", vec![]);
        }
    }
    if !loin {
        cartes::poser_le_progres(h, joueur, "troupeau", Voie::A, regles::meme_espece(&ramenees));
    }
}

// ---------------------------------------------------------------- seconde d'un joueur

/// Ce que les règles de l'été lisent du joueur, une fois par seconde.
struct Ici {
    uuid: u128,
    level: LevelRef,
    p: [f64; 3],
    pos: [i32; 3],
    surface: bool,
    nether: bool,
    /// Heure de l'horloge et tic du jour.
    horloge: f32,
    tic: i64,
    jour: i64,
    e: EtatJoueur,
}

impl Ici {
    fn lire(h: &mut dyn ServerHost, joueur: PlayerRef) -> Option<Ici> {
        let p = joueur.entity().position(h).filter(|p| p.iter().all(|v| v.is_finite()))?;
        let dimension = joueur.dimension(h)?.to_string();
        let m = etat::monde();
        Some(Ici {
            uuid: joueur.uuid(),
            level: joueur.level(h)?,
            p,
            // Arrondi : sur un chemin ou une dalle, le bloc où l'on se tient.
            pos: [p[0].floor() as i32, (p[1] + 0.5).floor() as i32, p[2].floor() as i32],
            surface: dimension == OVERWORLD,
            nether: dimension == lieux::NETHER,
            horloge: m.ciel_du_jour().heure_horloge(m.day_time),
            tic: m.day_time.rem_euclid(JOUR),
            jour: m.jour(),
            e: serveur::lire(h, &JOUEUR, Holder::Player(joueur.uuid()))?,
        })
    }

    fn coup_de_chaleur(&self) -> bool {
        self.e.etat_corps(&etat::reglages()) >= EtatCorps::CoupDeChaleur
    }
}

/// Une fois par seconde et par joueur.
pub fn seconde(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let Some(m) = cartes::monde() else { return };
    if serveur::en_arrivee(uuid) || !m.en_jeu.iter().any(|c| CARTES_DE_L_ETE.contains(&c.id.as_str())) {
        return;
    }
    if joueur.is_spectator(h).unwrap_or(true) || !joueur.entity().is_alive(h).unwrap_or(false) {
        return;
    }
    let Some(ici) = Ici::lire(h, joueur) else { return };
    let avant = instants(uuid, |i| i.pos.replace(ici.p));
    let creatif = joueur.is_creative(h).unwrap_or(false);
    insolation(h, joueur, &ici, creatif);
    marais(h, joueur, &ici, creatif);
    prevenir_du_reve(h, joueur, &ici);
    // La nuit qui compte (`[nuit] compte`) dit le mauvais rêve ; coupée, il se dit ici.
    if instants(uuid, |i| std::mem::take(&mut i.nuit_volee)) {
        ecrire(h, joueur, "ete_mauvais_reve", vec![]);
    }
    longues_soirees(h, joueur, &ici);
    if ouverte_pour(uuid, "insolation") {
        traverser(h, joueur, &ici, avant);
    }
    if ouverte_pour(uuid, "marais") {
        compter_les_ecorces(h, joueur, &ici);
    }
    if ici.surface && ouverte("vents") && etat::game_time() / 20 % 2 == 0 {
        feux_des_collines(h, joueur, &ici);
    }
    if ici.surface && ouverte("troupeau") && etat::game_time() / 20 % 5 == 0 {
        sang_neuf(h, joueur, &ici);
    }
}

// ---------------------------------------------------------------- l'insolation

fn insolation(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici, creatif: bool) {
    let active = !creatif && cartes::active_pour(ici.uuid, "insolation");
    if !active {
        if joueur_lu(h, ici.uuid).soleil != Default::default() {
            modifier_joueur(h, ici.uuid, |e| e.soleil = Default::default());
        }
        return;
    }
    let tete = voisin(ici.pos, [0, 1, 0]);
    let nue = LivingRef::new(joueur.entity()).equipment(h, EquipmentSlot::Head).is_none();
    let au_soleil = ici.surface
        && (0..12_000).contains(&ici.tic)
        && !ici.level.is_raining_at(h, tete).unwrap_or(false)
        && ici.level.can_see_sky(h, tete).unwrap_or(false);
    let tape = au_soleil && nue && regles::soleil_dangereux(ici.horloge, ici.e.t_amb);
    let force = cartes::force("insolation");
    let avis = modifier_joueur(h, ici.uuid, |e| e.soleil.seconde(tape, !au_soleil, force));
    match avis {
        AvisSoleil::Rien => {}
        AvisSoleil::Attention => dire(h, joueur, "ete_soleil_attention", vec![]),
        AvisSoleil::Frappe => ecrire(h, joueur, "ete_insolation", vec![nombre((regles::SECONDES_D_OMBRE * force / 60.0).round())]),
        AvisSoleil::Boire => dire(h, joueur, "ete_insolation_boire", vec![]),
        AvisSoleil::Remis => ecrire(h, joueur, "ete_insolation_finie", vec![]),
    }
}

/// « La traversée » : 800 blocs de désert dans la journée, ou dix minutes de Nether d'affilée.
fn traverser(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici, avant: Option<[f64; 3]>) {
    let coup = ici.coup_de_chaleur();
    let pas = avant.map_or(0.0, |a| (ici.p[0] - a[0]).hypot(ici.p[2] - a[2])) as f32;
    let desert = ici.surface
        && (0..12_000).contains(&ici.tic)
        && ici.level.biome_at(h, ici.pos).is_some_and(|b| b == "minecraft:desert");
    let (perdue, a_dire) = modifier_joueur(h, ici.uuid, |e| {
        let deja = (e.traversee.blocs / 10.0) as u32;
        let perdue = e.traversee.seconde(ici.jour, pas, desert, coup);
        // Le carnet suit par dizaines de blocs.
        let n = e.traversee.blocs;
        (perdue, ((n / 10.0) as u32 != deja).then_some(n as u32))
    });
    if let Some(n) = a_dire {
        cartes::poser_le_progres(h, joueur, "insolation", Voie::A, n);
    }
    let (nether, rompue) = instants(ici.uuid, |i| {
        let deja = i.nether;
        i.nether = if ici.nether && !coup { deja + 1 } else { 0 };
        (i.nether, deja > 0 && i.nether == 0)
    });
    if rompue || (nether > 0 && nether % 5 == 0) {
        cartes::poser_le_progres(h, joueur, "insolation", Voie::B, nether);
    }
    if perdue || (rompue && coup) {
        ecrire(h, joueur, "ete_traversee_perdue", vec![]);
    }
}

// ---------------------------------------------------------------- la fièvre des marais

fn marais(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici, creatif: bool) {
    let Some(maintenant) = etat::calendrier() else { return };
    let fievre = joueur_lu(h, ici.uuid).fievre;
    if creatif || !cartes::active_pour(ici.uuid, "marais") {
        if fievre.is_some() {
            modifier_joueur(h, ici.uuid, |e| e.fievre = None);
        }
        return;
    }
    let force = cartes::force("marais");
    if let Some(debut) = fievre {
        let Some(jour) = regles::jour_de_fievre(debut, maintenant, force) else {
            modifier_joueur(h, ici.uuid, |e| e.fievre = None);
            ecrire(h, joueur, "ete_fievre_finie", vec![]);
            return;
        };
        // Chaque nouvel accès se dit, le premier avec la piqûre.
        let nouveau = instants(ici.uuid, |i| i.fievre_dite.replace(jour)).is_some_and(|d| d != jour);
        if nouveau {
            dire(h, joueur, if regles::acces_de_fievre(jour) { "ete_fievre_monte" } else { "ete_fievre_tombe" }, vec![]);
        }
        return;
    }
    if !ici.surface || !regles::CREPUSCULE.contains(&ici.tic) || !regles::climat_a_moustiques(etat::famille_depuis(ici.e.famille), ici.e.t_amb) {
        return;
    }
    let tete = voisin(ici.pos, [0, 1, 0]);
    let vivant = LivingRef::new(joueur.entity());
    let a_l_abri = ici.e.abri
        || ici.level.brightness(h, LightLayer::Block, tete).unwrap_or(0) >= regles::LUMIERE_QUI_CHASSE
        || crate::jeu::lecture::pieces_portees(h, vivant).len() >= 4;
    if a_l_abri || !eau_dormante_proche(h, ici) {
        return;
    }
    let tic = etat::game_time();
    let annonce = instants(ici.uuid, |i| match i.moustiques {
        Some((jour, depuis)) if jour == ici.jour => Some(depuis),
        _ => {
            i.moustiques = Some((ici.jour, tic));
            None
        }
    });
    match annonce {
        None => dire(h, joueur, "ete_moustiques", vec![]),
        Some(depuis) if tic - depuis >= regles::SECONDES_DE_GRACE * 20 && alea(ici.uuid as u64).fraction() < regles::chance_de_piqure(force) => {
            modifier_joueur(h, ici.uuid, |e| (e.fievre, e.fievre_coupee) = (Some(maintenant), 0));
            instants(ici.uuid, |i| i.fievre_dite = Some(0));
            ecrire(h, joueur, "ete_piqure", vec![nombre((regles::JOURS_DE_FIEVRE * force).round())]);
        }
        _ => {}
    }
}

/// Une douzaine de colonnes au hasard : l'une d'elles est-elle une eau qui dort ?
fn eau_dormante_proche(h: &mut dyn ServerHost, ici: &Ici) -> bool {
    let mut a = alea(ici.uuid as u64 ^ 0xEA0);
    let r = regles::PORTEE_DES_MOUSTIQUES as f32 + 0.99;
    let colonnes: Vec<(i32, i32)> =
        (0..12).map(|_| (ici.pos[0] + a.entre(-r, r) as i32, ici.pos[2] + a.entre(-r, r) as i32)).collect();
    let Ok(hauteurs) = h.surface_heights(OVERWORLD, &colonnes, Heightmap::MotionBlocking) else { return false };
    colonnes.iter().zip(hauteurs).any(|((x, z), y)| {
        let Some(p) = y.map(|y| [*x, y - 1, *z]).filter(|p| (p[1] - ici.pos[1]).abs() <= 8) else { return false };
        ici.level.fluid_state(h, p).is_some_and(|f| f.is_source() && f.fluid.id(h) == "minecraft:water")
            && ici.level.biome_at(h, p).is_some_and(|b| regles::eau_dormante(&b))
    })
}

/// Ce joueur est-il atteint de cette épreuve du corps ? `None` : elle n'a pas d'état.
pub fn atteint(uuid: u128, id: &str) -> Option<bool> {
    let lu = |f: fn(&EteJoueur) -> bool| Some(verrou(&JOUEURS).get(&uuid).is_some_and(f));
    match id {
        "insolation" => lu(|e| e.soleil.malade),
        "marais" => lu(|e| e.fievre.is_some()),
        _ => None,
    }
}

/// Les symptômes d'un joueur, ceux de l'été compris (`serveur::tick_joueur`).
pub fn alourdir(uuid: u128, seconde: i64, s: Symptomes) -> Symptomes {
    let Some((malade, fievre, coupee)) = verrou(&JOUEURS).get(&uuid).map(|e| (e.soleil.malade, e.fievre, e.fievre_coupee)) else {
        return s;
    };
    if !malade && fievre.is_none() || !cartes::actif() {
        return s;
    }
    let insolation = (malade && cartes::active_pour(uuid, "insolation")).then(|| cartes::force("insolation"));
    let acces = fievre.zip(etat::calendrier()).is_some_and(|(debut, maintenant)| {
        maintenant >= coupee
            && cartes::active_pour(uuid, "marais")
            && regles::jour_de_fievre(debut, maintenant, cartes::force("marais")).is_some_and(regles::acces_de_fievre)
    });
    regles::alourdir(s, seconde, insolation, acces)
}

/// Hook `block_tool_modification` : une hache va écorcer une bûche. Le jeu le demande avant de changer le
/// bloc, et peut-être des deux côtés : la seconde du joueur vérifie.
pub fn coup_de_hache(event: &mod_api::BlockToolModificationEvent<'_>) {
    if event.tool.ability != ToolAbility::AxeStrip || event.tool.simulated || !ECORCE.load(Relaxed) || event.final_state.is_none() {
        return;
    }
    let Some(qui) = event.tool.player else { return };
    let tic = etat::game_time();
    passager(|p| p.ecorces.noter(qui, event.tool.pos, tic));
}

/// La voie de l'écorce où se tient le joueur : la jungle, ou la mangrove.
fn voie_de_l_ecorce(h: &dyn Host, ici: LevelRef, pos: [i32; 3]) -> Option<Voie> {
    ici.biome_at(h, pos).and_then(|b| regles::foret_a_ecorce(&b)).map(|mangrove| if mangrove { Voie::B } else { Voie::A })
}

fn compter_les_ecorces(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici) {
    let qui = joueur.entity().id();
    let tic = etat::game_time();
    let miennes: Vec<[i32; 3]> = passager(|p| {
        p.comptees.retain(|(_, t)| tic - t < 200);
        p.ecorces.purger(tic);
        let miens = p.ecorces.prendre(qui);
        miens.into_iter().filter(|pos| !p.comptees.iter().any(|(q, _)| q == pos)).collect()
    });
    for pos in miennes {
        let ecorcee = nom_du_bloc(h, ici.level, pos).is_some_and(|n| n.contains(":stripped_"));
        let Some(voie) = voie_de_l_ecorce(h, ici.level, pos).filter(|_| ecorcee && ici.surface) else { continue };
        passager(|p| p.comptees.push((pos, tic)));
        if let Some(pile) = lieux::pile(objets::ECORCE) {
            let _ = ici.level.pop_resource(h, pos, pile);
        }
        // La dernière unité est la décoction bue sur place.
        let mut presque = false;
        cartes::progresser(h, joueur, "marais", voie, |p, o| {
            let n = p.fait[voie.index()] + 1;
            presque = n + 1 == o;
            p.montrer(voie, n.min(o - 1), o);
            false
        });
        if presque {
            ecrire(h, joueur, "ete_ecorce_assez", vec![]);
        }
    }
}

/// Hook `living_entity_use_item_finish` : ce qui a été bu remet d'une insolation ; la décoction amère fait
/// tomber la fièvre.
pub fn consomme(h: &mut dyn ServerHost, entite: Option<i32>, pile: &ItemStack) {
    if entite.is_some() || !cartes::actif() {
        return;
    }
    let Some(joueur) = h.players().acting_player() else { return };
    let uuid = joueur.uuid();
    if pile.item().id(h) == objets::DECOCTION {
        boire_la_decoction(h, joueur);
    } else if joueur_lu(h, uuid).soleil.malade
        && gourde::ce_qui_est_bu(h, pile, etat::game_time()).is_some_and(|(_, b)| b.hydratation > 0.0)
    {
        modifier_joueur(h, uuid, |e| e.soleil.bu = true);
    }
}

fn boire_la_decoction(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let lieu = joueur.level(h).zip(joueur.entity().block_position(h));
    if ouverte_pour(uuid, "marais") {
        let Some(voie) = lieu.and_then(|(l, p)| voie_de_l_ecorce(h, l, p)) else {
            dire(h, joueur, "ete_decoction_ailleurs", vec![]);
            couper_la_fievre(h, uuid);
            return;
        };
        let fait = cartes::joueur_connu(uuid).and_then(|j| j.suivi("marais").map(|s| s.progres.fait[voie.index()])).unwrap_or(0);
        let manque = objectif("marais", voie).unwrap_or(1).saturating_sub(fait + 1);
        if manque == 0 {
            cartes::avancer(h, joueur, "marais", voie, 1);
        } else {
            dire(h, joueur, "ete_ecorce_encore", vec![nombre(manque)]);
        }
    }
    couper_la_fievre(h, uuid);
}

/// Une décoction donne un jour de répit.
fn couper_la_fievre(h: &mut dyn ServerHost, uuid: u128) {
    if let Some(maintenant) = etat::calendrier() {
        modifier_joueur(h, uuid, |e| {
            if e.fievre.is_some() {
                e.fievre_coupee = maintenant + JOUR;
            }
        });
    }
}

// ---------------------------------------------------------------- les mauvais rêves

/// Couché pour la deuxième nuit au même endroit : le joueur apprend ce qu'il risque.
fn prevenir_du_reve(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici) {
    if !ici.surface || !cartes::active_pour(ici.uuid, "reves") {
        return;
    }
    let Some(lit) = LivingRef::new(joueur.entity()).sleeping_pos(h) else { return };
    let deuxieme = joueur_lu(h, ici.uuid).chambre.is_some_and(|(c, j)| j == ici.jour - 1 && regles::meme_chambre(c, lit));
    if deuxieme && !dehors(h, ici.level, lit) && instants(ici.uuid, |i| i.lit_dit.replace(ici.jour)) != Some(ici.jour) {
        ecrire(h, joueur, "ete_reve_risque", vec![]);
    }
}

fn dehors(h: &dyn Host, level: LevelRef, lit: [i32; 3]) -> bool {
    level.can_see_sky(h, voisin(lit, [0, 1, 0])).unwrap_or(false)
}

/// `sleep_finished_time` : note la chambre de chaque dormeur, et rend l'heure du jeu où un mauvais rêve
/// réveille le premier (minuit). Une seule horloge pour tous : le rêve d'un joueur coupe la nuit des autres.
/// `froid` : l'heure où le froid réveille déjà quelqu'un ; avant minuit, il n'y a pas eu de rêve.
pub fn mauvais_reve(h: &mut dyn ServerHost, dimension: &str, maintenant: i64, matin: i64, froid: Option<i64>) -> Option<i64> {
    if dimension != OVERWORLD || !cartes::active("reves") {
        return None;
    }
    let level = h.level(dimension)?;
    let m = etat::monde();
    let jour = m.jour_a(maintenant);
    let minuit = maintenant - maintenant.rem_euclid(JOUR) + regles::MINUIT;
    let force = cartes::force("reves");
    let mut reveil = None;
    for j in level.online_players(h)? {
        let uuid = j.uuid();
        let Some(lit) = LivingRef::new(j.entity()).sleeping_pos(h) else { continue };
        let ciel = dehors(h, level, lit);
        let avant = modifier_joueur(h, uuid, |e| {
            let avant = e.chambre;
            e.chambre = (!ciel).then_some((lit, jour));
            avant
        });
        let deuxieme = avant.is_some_and(|(c, d)| d == jour - 1 && regles::meme_chambre(c, lit));
        if deuxieme
            && !ciel
            && maintenant < minuit
            && minuit < matin
            && cartes::active_pour(uuid, "reves")
            && regles::reve_retenu(minuit, froid)
            && regles::mauvais_reve(m.graine, jour, uuid, force)
        {
            instants(uuid, |i| i.nuit_volee = true);
            reveil = Some(minuit);
        }
    }
    reveil
}

/// Le mauvais rêve noté ne se dira pas : le froid a réveillé ce joueur.
pub fn oublier_le_reve(uuid: u128) {
    instants(uuid, |i| i.nuit_volee = false);
}

/// Ce qu'une nuit vaut pour les cartes de l'été.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nuit {
    Ordinaire,
    /// Un mauvais rêve : aucun repos.
    Volee,
    /// Dehors, sous la belle étoile : comme une chambre chaude.
    BelleEtoile,
}

/// Au réveil d'un joueur (`nuit::reveiller`), avant l'effet de sa chambre ; dit son message.
pub fn nuit_du_dormeur(h: &mut dyn ServerHost, joueur: PlayerRef, piece: bool) -> Nuit {
    if !cartes::actif() {
        return Nuit::Ordinaire;
    }
    let uuid = joueur.uuid();
    if instants(uuid, |i| std::mem::take(&mut i.nuit_volee)) {
        ecrire(h, joueur, "ete_mauvais_reve", vec![]);
        eau::son(h, joueur, "minecraft:entity.phantom.ambient");
        return Nuit::Volee;
    }
    let Some(doublee) = cartes::faveur("belleetoile").filter(|_| !piece) else { return Nuit::Ordinaire };
    if !joueur.dimension(h).is_some_and(|d| d.to_string() == OVERWORLD) {
        return Nuit::Ordinaire;
    }
    let guerie = doublee
        && serveur::lire(h, &JOUEUR, Holder::Player(uuid)).is_some_and(|mut e| {
            let malade = e.maladie.gravite > 0.0;
            if malade {
                e.maladie.soigner(regles::UN_CRAN);
                serveur::ecrire_si_change(h, &JOUEUR, Holder::Player(uuid), e);
            }
            malade
        });
    ecrire(h, joueur, if guerie { "ete_belle_etoile_guerit" } else { "ete_belle_etoile" }, vec![]);
    Nuit::BelleEtoile
}

/// Quatre membranes cousues dans l'oreiller.
fn doubler_l_oreiller(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, lit: [i32; 3], pile: &ItemStack) {
    if !chez_soi(h, joueur, lit, cartes::RAYON_DE_LA_MAISON) {
        dire(h, joueur, "cartes_pas_chez_soi", vec![]);
        return;
    }
    let n = objectif("reves", Voie::B).unwrap_or(4);
    if pile.count() < n {
        dire(h, joueur, "ete_membranes", vec![nombre(n)]);
        return;
    }
    user_un(h, joueur, main, pile, n);
    eau::son(h, joueur, "minecraft:block.wool.place");
    cartes::avancer(h, joueur, "reves", Voie::B, n);
}

// ---------------------------------------------------------------- les faveurs

/// « Les longues soirées » : la moitié de l'épuisement d'une seconde de course ou de minage est rendue.
fn longues_soirees(h: &mut dyn ServerHost, joueur: PlayerRef, ici: &Ici) {
    let Some(doublee) = cartes::faveur("soirees") else { return };
    let Some(f) = joueur.food(h) else { return };
    let effort = joueur.entity().is_sprinting(h).unwrap_or(false);
    let (mine, avant) = instants(ici.uuid, |i| (std::mem::take(&mut i.mine), i.epuisement.replace(f.exhaustion)));
    let Some(avant) = avant.filter(|_| (effort || mine) && regles::longue_soiree(ici.horloge, ici.tic, doublee)) else { return };
    let rendu = regles::effort_rendu(avant, f.exhaustion);
    let apres = (f.exhaustion - rendu).max(0.0);
    if rendu > 0.0 && joueur.set_exhaustion(h, apres) {
        instants(ici.uuid, |i| i.epuisement = Some(apres));
    }
}

/// Hook `loot_drops` : « La moisson dorée », un grain ou un légume de plus par récolte mûre.
pub fn moisson(h: &mut dyn ServerHost, contexte: &LootDrops<'_>, chute: &mut Vec<ItemStack>) {
    let Some((_, s)) = contexte.block else { return };
    let Some(doublee) = cartes::faveur("moisson") else { return };
    let Some(texte) = h.block_state_string(s) else { return };
    let nom = texte.split('[').next().unwrap_or_default();
    let Some(recolte) = regles::recolte_de(nom) else { return };
    let age = proprietes(&texte).get("age").and_then(|a| a.parse::<u8>().ok());
    if age.is_none() || age != crate::jeu::cultures::age_mur(nom) {
        return;
    }
    if let Some(pile) = reserves::objet(h, recolte, regles::moisson_en_plus(doublee)) {
        chute.push(pile);
    }
}

/// « Les sources claires » : le risque d'une eau bue.
pub fn risque_de_l_eau(p: Provenance, risque: f32) -> f32 {
    regles::risque_de_l_eau(p, risque, cartes::faveur("sources"))
}

// ---------------------------------------------------------------- à lire

/// Les lignes de l'été dans `/survie meteo` : la chaleur ajoutée, la pluie qui ne vient pas.
pub fn lignes_meteo() -> Vec<Text> {
    let mut l = Vec::new();
    let ecart = decalage_de_l_air();
    if ecart >= 0.5 {
        l.push(eau::message("ete_meteo_canicule", vec![crate::jeu::format::nombre_texte(ecart, 0)]));
    }
    if CIEL.load(Relaxed) == 1 {
        l.push(eau::message("ete_meteo_secheresse", vec![]));
    }
    l
}

// ---------------------------------------------------------------- oublis

/// Un joueur renaît : ni insolation, ni fièvre ; ses défis restent.
pub fn renaissance(h: &mut dyn ServerHost, uuid: u128) {
    if cartes::actif() {
        modifier_joueur(h, uuid, |e| (e.soleil, e.fievre) = Default::default());
    }
}

/// Un joueur s'en va : son état est déjà écrit.
pub fn oublier(uuid: u128) {
    verrou(&JOUEURS).remove(&uuid);
    passager(|p| {
        p.joueurs.remove(&uuid);
        p.feux_poses.retain(|(u, _)| *u != uuid);
    });
}

/// Le monde se ferme.
pub fn oublier_le_monde() {
    verrou(&JOUEURS).clear();
    *verrou(&MONDE) = None;
    A_ECRIRE.store(false, Relaxed);
    ECART.store(0, Relaxed);
    IRRIGATION.store(0, Relaxed);
    CIEL.store(0, Relaxed);
    ECORCE.store(false, Relaxed);
    FEUX_ACTIFS.store(false, Relaxed);
    verrou(&FEUX).clear();
    *verrou(&VENTS) = None;
    passager(|p| *p = Passager::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_glaces_qui_fondent_restent_bornees() {
        let glace = |x: i32, quand: i64| Fonte { pos: [x, 60, 0], joueur: 1, quand };
        let mut fontes = Vec::new();
        for x in 0..etat::MAX_FEUX_LUS as i32 + 1 {
            noter_une_fonte(&mut fontes, glace(x, 10));
        }
        assert_eq!((fontes.len(), fontes[0].pos[0]), (etat::MAX_FEUX_LUS, 1), "la plus vieille cède sa place");
        noter_une_fonte(&mut fontes, glace(5, 99));
        assert_eq!(fontes.iter().filter(|f| f.pos[0] == 5).map(|f| f.quand).collect::<Vec<_>>(), [99], "reposée : une fois");
    }

    #[test]
    fn sans_carte_rien_ne_change() {
        assert_eq!(decalage_de_l_air(), 0.0);
        assert!(vents_du_midi(&ContexteMonde::default()).is_none());
        let s = Symptomes { soif: 1.0, ..Symptomes::default() };
        assert_eq!(alourdir(0xE7E, 0, s), s);
        assert_eq!(risque_de_l_eau(Provenance::Lac, 0.3), 0.3);
        let v = Vieilli { age: 2.0, gel: 0.0, degel: 0.0 };
        assert_eq!(avec_les_mouches("minecraft:beef", Vieilli { age: 1.0, ..v }, 0, JOUR, v, Lieu::conteneur(25.0)), v);
        assert!(!chaudron_reste_vide(0, 1, "RAIN"));
        let (mut a, mut b) = (MeteoJour::default(), MeteoJour::default());
        regler_le_ciel(&mut a, &mut b);
        assert_eq!((a, b), (MeteoJour::default(), MeteoJour::default()));
        assert!(lignes_meteo().is_empty());
    }

    #[test]
    fn chaque_message_de_l_ete_a_son_texte() {
        for langue in ["fr_fr", "en_us"] {
            let t = crate::jeu::langue::essais::table(langue);
            let code = include_str!("cartes_ete.rs").split("#[cfg(test)]").next().unwrap_or_default();
            let mut vues = 0;
            for s in code.split('"').skip(1).step_by(2).filter(|s| s.starts_with("ete_")) {
                assert!(t.contains_key(&format!("message.realistic_survival.{s}")), "{langue} : {s}");
                vues += 1;
            }
            assert!(vues > 40, "{vues}");
        }
    }

    #[test]
    fn l_etat_de_l_ete_traverse_la_sauvegarde() {
        let codec = ETE_MONDE.codec.as_ref().unwrap();
        let m = EteMonde {
            chaleur: regles::Chaleur { debut: Some(-5), fin: Some(12), ecart: 10.0 },
            mares: vec![[1, 62, -3], [2, 62, -3]],
            feux_de_pierre: vec![FeuDePierre { centre: [100, 70, -100], fin: 99 }],
            eclats: 2,
            breeze: true,
            feux: regles::Feux { jour: 40, collines: vec![[5, 90, 5]] },
            fontes: vec![Fonte { pos: [7, 60, 8], joueur: 0xABCD_EF01_2345_6789_ABCD_EF01_2345_6789, quand: 1234 }],
            glaciere: regles::Glaciere { glaces: vec![[0, 50, 0]], froid: 700, vu: Some(9) },
            derniere_malade: Some(77),
            pluie: Some(41),
        };
        let m = etat::Garde::de(m);
        assert_eq!((codec.decode)(&(codec.encode)(&m).unwrap()).unwrap(), m);
        assert_eq!((codec.decode)(&Default::default()).unwrap(), Default::default(), "un monde d'avant");
        let codec = ETE_JOUEUR.codec.as_ref().unwrap();
        let j = EteJoueur {
            soleil: regles::Soleil { expose: 12.0, malade: true, ombre: 30.0, bu: true },
            traversee: regles::Traversee { jour: 40, blocs: 321.5 },
            fievre: Some(5),
            fievre_coupee: 9,
            chambre: Some(([1, 64, 2], 39)),
            pierres: (40, 2),
        };
        let j = etat::Garde::de(j);
        assert_eq!((codec.decode)(&(codec.encode)(&j).unwrap()).unwrap(), j);
        assert_eq!((codec.decode)(&Default::default()).unwrap(), Default::default());
        let codec = ETE_BETE.codec.as_ref().unwrap();
        let b = MalDeBete { depuis: Some(3), soins: 1, soignee_jusqua: 24_003 };
        let b = etat::Garde::de(b);
        assert_eq!((codec.decode)(&(codec.encode)(&b).unwrap()).unwrap(), b);
        assert_eq!((codec.decode)(&Default::default()).unwrap(), Default::default());
    }
}
