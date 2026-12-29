//! Les effets et les défis des cartes de l'hiver. Mode d'emploi : `docs/lots/cartes-socle.md`.
//!
//! Les règles chiffrées sont dans `domaine::cartes_hiver`. Ici : ce qui se lit du jeu et s'y écrit. Une
//! carte inactive ne coûte qu'une lecture de son état ; les regards au monde se font toutes les cinq ou dix
//! secondes, dans des boîtes de taille fixe autour des joueurs, sans jamais charger de chunk.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::{
    BlockState, ClientHost, Compound, DrawContext, EntityRef, EquipmentSlot, Hand, Holder, Host, HurtSource, ItemCost, ItemDrop,
    ItemEntityRef, ItemKey, ItemStack, LeashHolder, LevelHost, LevelRef, LightLayer, LivingRef, MerchantOffer,
    MobSpawnPlacementCheckEvent, MobSpawnPositionCheckEvent, PlayerRef, ServerHost, SpawnCheck, SpawnReason, Tag, Text,
};

use crate::domaine::cartes::{CarteEnJeu, Evenement, Voie, objets};
use crate::domaine::cartes_hiver::{
    self as regles, AvisScorbut, Baie, BeteHiver, Bucher, CorpsHiver, EtatGrippe, MondeHiver, NuitBleue, Source, SuiteDuBucher,
};
use crate::domaine::chauffage::{self, Foyer};
use crate::domaine::climat::{self, DetailRessenti};
use crate::domaine::couchage::Sorte;
use crate::domaine::elevage;
use crate::domaine::lieux as geo;
use crate::domaine::maladie::Symptomes;
use crate::domaine::meteo::{Ciel, Hasard, MeteoJour};
use crate::domaine::nutrition;
use crate::domaine::voyage::RAYON_SANS_FEU;
use crate::jeu::etat::{self, Garde, HIVER_BETE, HIVER_JOUEUR, HIVER_MONDE, HIVER_VOILE, JOUEUR};
use crate::jeu::cartes::progres;
use crate::jeu::lecture::bloc_a;
use crate::jeu::{betes, bouilloire, cartes, cartes_automne, eau, foyer, gourde, lieux, nuit, serveur, thermique};

// ---------------------------------------------------------------- objets

const SOUFRE: &str = "minecraft:sulfur";
const POUDRE: &str = "minecraft:blaze_powder";
const COEUR: &str = "minecraft:creaking_heart";
const POT: &str = "minecraft:flower_pot";
const EMERAUDE: &str = "minecraft:emerald";
const FOURRURE: &str = "realistic_survival:fur";
const CARGAISON: [(&str, u32, u32, i32); 6] = [
    // Ce que vend le colporteur : objet, nombre, prix en émeraudes, fois.
    ("minecraft:bread", 4, 1, 8),
    ("minecraft:baked_potato", 6, 1, 8),
    ("realistic_survival:salted_meat", 4, 2, 6),
    ("realistic_survival:preserves", 3, 2, 6),
    ("minecraft:carrot", 6, 1, 8),
    (FOURRURE, 2, 3, 6),
];
/// Il prend trois fourrures pour une émeraude, et une relique pour six.
const FOURRURES_REPRISES: u32 = 3;
const PRIX_D_UNE_RELIQUE: u32 = 6;

static CLES: OnceLock<HashMap<&'static str, ItemKey>> = OnceLock::new();

/// Au démarrage : les objets que l'hiver donne, retenus une fois.
pub fn retenir(registrar: &mut dyn mod_api::Registrar) {
    let ids = [COEUR, POT, EMERAUDE].into_iter().chain(CARGAISON.map(|(id, ..)| id)).chain(objets::RELIQUES);
    let _ = CLES.set(ids.map(|id| (id, registrar.item_key(id))).collect());
}

fn pile(id: &str, n: u32) -> Option<ItemStack> {
    let mut p = ItemStack::of(*CLES.get()?.get(id)?);
    p.set_count(n).ok()?;
    Some(p)
}

// ---------------------------------------------------------------- états

/// Ce que l'hiver sait d'un joueur connecté ; `corps` est la copie de sa pièce jointe.
#[derive(Clone, Copy, Debug, Default)]
struct Suivi {
    corps: CorpsHiver,
    /// Tic du dernier réveil compté.
    reveil: i64,
    /// Secondes d'éblouissement sur la neige, et la fin de l'aveuglement (tic de jeu).
    neige: f32,
    noir: i64,
    /// Le voile déjà envoyé au client.
    voile: u8,
    /// Le modificateur de vie posé, en cœurs.
    coeurs: u8,
    /// Fin de la braise qu'il porte, et la minute déjà dite.
    braise: Option<(i64, i64)>,
    /// Le pas de la neige douce est posé.
    pas: bool,
    /// Tic de jeu de la dernière piste de la louve.
    piste: i64,
    /// Il sait comment prendre une braise.
    conseil: bool,
}

static JOUEURS: LazyLock<Mutex<HashMap<u128, Suivi>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// Les joueurs au scorbut : numéro d'entité, et le compte de leurs soins naturels.
static SCORBUT: LazyLock<Mutex<HashMap<u32, (u128, u32)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static MONDE: Mutex<Option<Garde<MondeHiver>>> = Mutex::new(None);
/// Le dernier état du monde écrit : rien ne se réécrit sans changement.
static ECRIT: Mutex<Option<MondeHiver>> = Mutex::new(None);
/// L'écart de l'air du grand hiver, en bits de `f32`.
static AIR: AtomicU32 = AtomicU32::new(0);
/// Les bûches du bûcher allumé : le feu ne les mange pas avant l'aube.
static BUCHES: LazyLock<Mutex<HashSet<[i32; 3]>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
/// Où brûlent ses flammes, avec l'état de feu à y remettre : la pluie et la neige les éteignent.
static FLAMMES: Mutex<Vec<([i32; 3], String)>> = Mutex::new(Vec::new());

fn suivi(uuid: u128) -> Option<Suivi> {
    etat::verrou(&JOUEURS).get(&uuid).copied()
}

fn modifier_suivi<T>(uuid: u128, f: impl FnOnce(&mut Suivi) -> T) -> Option<T> {
    etat::verrou(&JOUEURS).get_mut(&uuid).map(f)
}

/// Le suivi d'un joueur, sa pièce jointe relue une fois ; `None` si elle ne se lit pas.
fn charger(h: &mut dyn ServerHost, uuid: u128) -> Option<Suivi> {
    if let Some(s) = suivi(uuid) {
        return Some(s);
    }
    let corps = serveur::lire_garde(h, &HIVER_JOUEUR, Holder::Player(uuid))?;
    let s = Suivi { corps, reveil: nuit::dernier_reveil(uuid).map_or(0, |r| r.tic), ..Suivi::default() };
    etat::verrou(&JOUEURS).insert(uuid, s);
    Some(s)
}

/// Change l'état gardé du corps d'un joueur, et l'écrit s'il a changé.
fn modifier_corps<T>(h: &mut dyn ServerHost, uuid: u128, f: impl FnOnce(&mut CorpsHiver) -> T) -> Option<T> {
    let avant = charger(h, uuid)?.corps;
    let mut apres = avant;
    let r = f(&mut apres);
    if apres != avant {
        modifier_suivi(uuid, |s| s.corps = apres);
        serveur::ecrire_garde(h, &HIVER_JOUEUR, Holder::Player(uuid), apres);
    }
    Some(r)
}

/// L'état du monde ; `None` avant sa lecture, ou s'il vient d'une version plus récente du mod.
fn monde() -> Option<MondeHiver> {
    etat::verrou(&MONDE).as_ref().filter(|g| g.inconnu.is_none()).map(|g| g.val)
}

/// Il s'écrit à la prochaine seconde de l'Overworld, où sa pièce jointe vit.
fn modifier_monde<T>(f: impl FnOnce(&mut MondeHiver) -> T) -> Option<T> {
    etat::verrou(&MONDE).as_mut().filter(|g| g.inconnu.is_none()).map(|g| f(&mut g.val))
}

/// Les défis de cette carte sont-ils ouverts : exposée, pas levée pour tous ?
fn ouverte(id: &str) -> bool {
    cartes::monde().is_some_and(|m| m.trouver(id).is_some_and(CarteEnJeu::ouverte))
}

/// Et ce joueur ne l'a pas déjà conjurée pour lui.
fn ouverte_pour(uuid: u128, id: &str) -> bool {
    ouverte(id) && (!cartes::active(id) || cartes::active_pour(uuid, id))
}

fn nombre(n: impl ToString) -> Text {
    Text::literal(n.to_string())
}

fn secondes() -> i64 {
    etat::game_time() / 20
}

/// La distance à plat du joueur à sa maison, dans la Surface.
fn loin_de_chez_soi(h: &dyn Host, joueur: PlayerRef) -> Option<f32> {
    if joueur.dimension(h)?.to_string() != lieux::SURFACE {
        return None;
    }
    Some(geo::distance(joueur.entity().block_position(h)?, cartes::maison(h, joueur)?))
}

fn chez_soi(h: &dyn Host, joueur: PlayerRef) -> bool {
    loin_de_chez_soi(h, joueur).is_some_and(|d| d <= cartes::RAYON_DE_LA_MAISON)
}

fn au_lieu(h: &dyn Host, joueur: PlayerRef, id: &str, voie: Voie) -> bool {
    lieux::pres_du_lieu(h, joueur, id, voie) == Some(0.0)
}

/// « au nord-est », « à l'est », vu du joueur.
fn direction(h: &dyn Host, joueur: PlayerRef, vers: [i32; 3]) -> Text {
    let ici = joueur.entity().block_position(h).unwrap_or(vers);
    lieux::au_nord(ici, vers)
}

/// Les entités à `r` blocs à plat et `dy` en hauteur de `centre`, chunks chargés seulement.
fn autour(h: &dyn Host, level: LevelRef, centre: [i32; 3], r: f64, dy: f64) -> Vec<EntityRef> {
    let c = centre.map(f64::from);
    level.entities_in(h, [c[0] - r, c[1] - dy, c[2] - r], [c[0] + r, c[1] + dy, c[2] + r]).unwrap_or_default()
}

fn sorte(h: &dyn Host, e: EntityRef) -> String {
    e.kind(h).map(|k| k.id(h)).unwrap_or_default()
}


fn a_l_etiquette(h: &dyn Host, e: EntityRef, etiquette: &str) -> bool {
    e.tags(h).is_some_and(|t| t.iter().any(|t| t == etiquette))
}


fn hasard(sel: u64) -> Hasard {
    let mut r = Hasard::new(etat::monde().graine ^ (etat::game_time() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ sel);
    r.suivant();
    r
}

fn consommer_un(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, tenu: &ItemStack) {
    if !joueur.is_creative(h).unwrap_or(false) {
        let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, tenu.clone().shrink(1));
    }
}

/// Un modificateur d'attribut du mod, posé ou retiré (`None`).
fn modificateur(h: &mut dyn ServerHost, joueur: PlayerRef, attribut: &str, nom: &str, valeur: Option<f64>) {
    let Ok(id) = mod_api::Identifier::from_parts(crate::MOD_ID, nom) else { return };
    let l = LivingRef::new(joueur.entity());
    match valeur {
        Some(v) => {
            let m = mod_api::AttributeModifier::new(id, v, mod_api::AttributeOperation::AddValue);
            let _ = l.replace_attribute_modifier(h, attribut, m, mod_api::ModifierLifetime::Transient);
        }
        None => {
            let _ = l.remove_attribute_modifier(h, attribut, &id);
        }
    }
}

// ---------------------------------------------------------------- évènements et boucles

/// Une carte s'expose, commence, finit ou est conjurée.
pub fn evenement(h: &mut dyn ServerHost, e: &Evenement) {
    let (id, commence) = match e {
        Evenement::Exposee(id) => {
            modifier_monde(|m| match id.as_str() {
                "disette" => m.convoi = false,
                "loups" => m.offrandes = Default::default(),
                "gel" => m.bucher = None,
                "colporteur" => m.colporteur = None,
                _ => {}
            });
            return;
        }
        Evenement::Commencee(id) => (id, true),
        Evenement::Finie { id, .. } | Evenement::Conjuree { id, .. } => (id, false),
    };
    match id.as_str() {
        // La météo du jour se retire, avec ou sans orage.
        "cielcristal" => etat::verrou(&etat::PARTAGE.monde).jour_meteo = i64::MIN,
        "neigedouce" => thermique::tout_relire(),
        "gel" if !commence && monde().is_some_and(|m| m.froid.part > 0.0) => {
            if let Some(level) = h.level(lieux::SURFACE) {
                for j in level.online_players(h).unwrap_or_default() {
                    eau::ecrire(h, j, "hiver_gel_recule", vec![]);
                }
            }
        }
        _ => {}
    }
}

/// Une fois par seconde et par joueur.
pub fn seconde(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    if serveur::en_arrivee(uuid) {
        return;
    }
    if !cartes::actif() {
        // Module coupé en cours de partie : plus rien ne reste sur le joueur.
        let suivi = etat::verrou(&JOUEURS).remove(&uuid);
        if let Some(s) = suivi {
            liberer(h, joueur, &s);
        }
        return;
    }
    if joueur.is_spectator(h).unwrap_or(false) || !joueur.entity().is_alive(h).unwrap_or(true) {
        return;
    }
    if charger(h, uuid).is_none() {
        return;
    }
    corps(h, joueur);
    pas_dans_la_neige(h, joueur);
    porter_la_braise(h, joueur);
    // Les regards au monde : décalés d'un joueur à l'autre.
    let s = secondes() + (uuid % 10) as i64;
    if s % 5 == 0 {
        if ouverte("loups") {
            louve(h, joueur);
            offrande(h, joueur);
        }
        if ouverte("disette") {
            convoi_rentre(h, joueur);
        }
        if cartes::active("disette") {
            surveiller_le_marchand(h, joueur);
        }
        if ouverte("gel")
            && joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::NETHER)
            && modifier_suivi(uuid, |s| !std::mem::replace(&mut s.conseil, true)) == Some(true)
        {
            eau::ecrire(h, joueur, "hiver_braise_conseil", vec![]);
        }
    }
    if s % 2 == 0 && ouverte("disette") {
        betes_de_loin(h, joueur);
    }
    if s % 10 == 0 && cartes::active("toux") {
        etable(h, joueur);
    }
}

/// Une fois par seconde et par niveau chargé.
pub fn seconde_du_monde(h: &mut dyn ServerHost, ici: LevelRef) {
    if !cartes::actif() || h.level(lieux::SURFACE) != Some(ici) {
        return;
    }
    if etat::verrou(&MONDE).is_none() {
        let Some(g) = serveur::lire(h, &HIVER_MONDE, Holder::Level) else { return };
        *etat::verrou(&ECRIT) = Some(g.val);
        *etat::verrou(&MONDE) = Some(g);
    }
    if let Some(t) = etat::calendrier() {
        let force = cartes::active("gel").then(|| cartes::force("gel"));
        let ecart = modifier_monde(|m| {
            // Rien à suivre tant que le froid n'est ni venu ni en train de partir.
            if force.is_some() || m.froid.part > 0.0 {
                m.froid.avancer(t, force);
            } else {
                m.froid.vu = None;
            }
            m.froid.ecart()
        });
        AIR.store(ecart.unwrap_or(0.0).to_bits(), Ordering::Relaxed);
    }
    bucher(h, ici);
    meute(h, ici);
    colporteur(h, ici);
    if let Some(m) = monde() {
        let ecrit = etat::verrou(&ECRIT).replace(m);
        if ecrit != Some(m) {
            serveur::ecrire(h, &HIVER_MONDE, Holder::Level, Garde { val: m, inconnu: None });
        }
    }
}

/// Un joueur s'en va.
pub fn oublier(uuid: u128) {
    etat::verrou(&JOUEURS).remove(&uuid);
    etat::verrou(&SCORBUT).retain(|_, (u, _)| *u != uuid);
}

/// Le monde se ferme.
pub fn oublier_le_monde() {
    etat::verrou(&JOUEURS).clear();
    etat::verrou(&SCORBUT).clear();
    oublier_le_bucher();
    *etat::verrou(&MONDE) = None;
    *etat::verrou(&ECRIT) = None;
    *etat::verrou(&MEUTE) = None;
    *etat::verrou(&COUP) = None;
    etat::verrou(&LOUVES).clear();
    *etat::verrou(&MARCHAND) = None;
    AIR.store(0, Ordering::Relaxed);
}

// ---------------------------------------------------------------- ce que lisent les autres modules

/// « Le grand hiver » : ce qui s'ajoute à l'air de la Surface, en °C (`MeteoJour::carte`).
pub fn ecart_de_l_air() -> f32 {
    if cartes::actif() { f32::from_bits(AIR.load(Ordering::Relaxed)) } else { 0.0 }
}

/// « La longue nuit » court-elle ?
pub fn longue_nuit() -> bool {
    cartes::active("nuit")
}

/// « Le ciel de cristal » : aucune tempête.
pub fn ciel_calme() -> bool {
    cartes::faveur("cielcristal").is_some()
}

/// Un orage tiré pour aujourd'hui laisse place au beau temps.
pub fn calmer_le_ciel(m: &mut MeteoJour) {
    if m.ciel == Ciel::Orage && ciel_calme() {
        m.ciel = Ciel::Anticyclone;
    }
}

/// Les points dorés d'une nuit au chaud.
pub fn coeurs_dores() -> f32 {
    regles::coeurs_dores(cartes::faveur("cielcristal"))
}

/// « La neige douce » : le vent froid mord deux fois moins.
pub fn adoucir_le_vent(d: DetailRessenti) -> DetailRessenti {
    if d.vent < 0.0 && cartes::faveur("neigedouce").is_some() {
        return DetailRessenti { vent: d.vent * regles::PART_DU_VENT, ..d };
    }
    d
}

/// « La neige douce » : cette neige est-elle sur un toit, avec du vide sous le bloc qui la porte ?
pub fn toit_enneige(h: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    if cartes::faveur("neigedouce").is_none() {
        return false;
    }
    let sous = |n: i32| bloc_a(h, level, [pos[0], pos[1] - n, pos[2]]);
    // Un toit d'un ou deux blocs d'épaisseur ; un sol naturel, plus épais, garde sa neige légère.
    sous(1).is_some_and(|b| !b.passable) && (sous(2).is_some_and(|b| b.passable) || sous(3).is_some_and(|b| b.passable))
}

/// « Le bois sec » : ce qui multiplie la durée du combustible de ce foyer. Le réchaud brûle du charbon : rien n'y
/// change.
pub fn duree_du_bois(foyer: Foyer) -> f32 {
    if foyer == Foyer::Rechaud { 1.0 } else { regles::duree_du_bois(cartes::faveur("boissec")) }
}

pub fn secondes_de_bois(foyer: Foyer, debut: i64, n: u32) -> u32 {
    regles::secondes_de_bois(debut, n, duree_du_bois(foyer))
}

/// La fièvre de la grippe de ce joueur, en °C.
pub fn fievre(uuid: u128) -> f32 {
    let Some(s) = suivi(uuid) else { return 0.0 };
    if s.corps.grippe.prise.is_none() || !cartes::active_pour(uuid, "grippe") {
        return 0.0;
    }
    let malade = etat::calendrier().is_some_and(|t| s.corps.grippe.etat(t, cartes::force("grippe")) == EtatGrippe::Fievre);
    if malade { regles::GRIPPE_FIEVRE } else { 0.0 }
}

/// La grippe s'ajoute à la maladie de l'eau : la fièvre et la soif.
pub fn ajouter_la_grippe(uuid: u128, s: &mut Symptomes) {
    let f = fievre(uuid);
    if f > 0.0 {
        s.fievre = s.fievre.max(f);
        s.soif *= regles::soif_de_la_grippe(cartes::force("grippe"));
    }
}

/// Ce joueur est-il atteint de cette épreuve du corps ? `None` : elle n'a pas d'état.
pub fn atteint(uuid: u128, id: &str) -> Option<bool> {
    let s = suivi(uuid)?;
    match id {
        "grippe" => Some(fievre(uuid) > 0.0),
        "engelures" => Some(s.corps.engelures.coeurs > 0),
        "scorbut" => Some(s.corps.scorbut.malade),
        "neigeaveugle" => Some(s.voile > 0 || etat::game_time() < s.noir),
        _ => None,
    }
}

/// « Le scorbut » : ce soin naturel est-il refusé ? Un point de vie au plus à la fois, comme
/// `serveur::soin_refuse`.
pub fn soin_refuse(entite: u32, montant: f32) -> bool {
    if montant > 1.0 {
        return false;
    }
    let mut t = etat::verrou(&SCORBUT);
    let Some((_, n)) = t.get_mut(&entite) else { return false };
    let passe = regles::soin_passe(*n, cartes::force("scorbut"));
    *n = n.wrapping_add(1);
    !passe
}

/// Le stress par jour que la toux donne à cette bête ; 0 si elle est saine.
pub fn stress_de_la_toux(h: &mut dyn ServerHost, id: u32) -> f32 {
    if !cartes::active("toux") { 0.0 } else if tousse(h, id) { regles::stress_de_la_toux(cartes::force("toux")) } else { 0.0 }
}

// ---------------------------------------------------------------- le corps

/// Retire du joueur ce que l'hiver y a posé.
fn liberer(h: &mut dyn ServerHost, joueur: PlayerRef, s: &Suivi) {
    if s.coeurs > 0 {
        modificateur(h, joueur, VIE_MAX, "engelures", None);
    }
    if s.pas {
        modificateur(h, joueur, HAUTEUR_DE_PAS, "neige_douce", None);
    }
    if s.voile > 0 {
        serveur::ecrire(h, &HIVER_VOILE, Holder::Player(joueur.uuid()), 0);
    }
    etat::verrou(&SCORBUT).retain(|_, (u, _)| *u != joueur.uuid());
}

fn corps(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let creatif = joueur.is_creative(h).unwrap_or(false);
    let agit = |id: &str| !creatif && cartes::active_pour(uuid, id);
    let maux = [agit("grippe"), agit("engelures"), agit("scorbut"), agit("neigeaveugle")];
    let Some(s) = suivi(uuid) else { return };
    // Rien ne court et rien ne reste d'hier : la seconde s'arrête là, sauf un réveil à regarder.
    let reveil = nuit::dernier_reveil(uuid).filter(|r| r.tic != s.reveil);
    if maux == [false; 4] && s.corps == CorpsHiver::default() && s.coeurs == 0 && s.voile == 0 && reveil.is_none() {
        return;
    }
    let (Some(t), Some(e)) = (etat::calendrier(), serveur::lire(h, &JOUEUR, Holder::Player(uuid))) else { return };
    if let Some(r) = reveil {
        modifier_suivi(uuid, |s| s.reveil = r.tic);
        if !creatif {
            au_reveil(h, joueur, &r, t);
        }
    }
    grippe(h, joueur, maux[0], t, e.t_corps);
    engelures(h, joueur, maux[1], e.t_corps);
    scorbut(h, joueur, maux[2], t);
    neige_aveugle(h, joueur, maux[3], e.neige_sol);
}

/// Un malade à la fièvre, à quatre blocs au plus ?
fn malade_proche(h: &dyn Host, joueur: PlayerRef) -> bool {
    let uuid = joueur.uuid();
    let autres: Vec<u128> = etat::verrou(&JOUEURS).keys().copied().filter(|u| *u != uuid).collect();
    let (Some(ici), Some(niveau)) = (joueur.entity().position(h), joueur.level(h)) else { return false };
    autres.into_iter().any(|u| {
        h.player(u).filter(|p| p.level(h) == Some(niveau)).and_then(|p| p.entity().position(h)).is_some_and(|p| {
            let d2: f64 = (0..3).map(|a| (p[a] - ici[a]).powi(2)).sum();
            d2 <= regles::GRIPPE_DISTANCE * regles::GRIPPE_DISTANCE
        }) && fievre(u) > 0.0
    })
}

fn dire_la_grippe(h: &mut dyn ServerHost, joueur: PlayerRef, source: Source) {
    let cle = match source {
        Source::Froid => "hiver_grippe_froid",
        Source::Nuit => "hiver_grippe_chambre",
        Source::Contact => "hiver_grippe_contact",
    };
    eau::ecrire(h, joueur, cle, vec![]);
    serveur::journal(&format!("hiver : grippe prise ({source:?})"));
}

fn grippe(h: &mut dyn ServerHost, joueur: PlayerRef, agit: bool, t: i64, t_corps: f32) {
    let uuid = joueur.uuid();
    if !agit {
        // Conjurée ou finie : le mal s'éteint aussitôt.
        modifier_corps(h, uuid, |c| c.grippe = Default::default());
        return;
    }
    let force = cartes::force("grippe");
    let pres = malade_proche(h, joueur);
    if let Some(Some(source)) = modifier_corps(h, uuid, |c| c.grippe.seconde(t, t_corps, pres)) {
        dire_la_grippe(h, joueur, source);
    }
    let Some(g) = suivi(uuid).map(|s| s.corps.grippe) else { return };
    let fievre = g.etat(t, force) == EtatGrippe::Fievre;
    if fievre {
        serveur::effet_visible(h, LivingRef::new(joueur.entity()), "minecraft:weakness", 0, 50);
    }
    if fievre != g.dite {
        modifier_corps(h, uuid, |c| c.grippe.dite = fievre);
        eau::ecrire(h, joueur, if fievre { "hiver_grippe_fievre" } else { "hiver_grippe_guerie" }, vec![]);
    }
}

/// Le matin d'une nuit dormie : la nuit bleue, puis ce que la chambre fait à la grippe et aux engelures.
fn au_reveil(h: &mut dyn ServerHost, joueur: PlayerRef, r: &nuit::Reveil, t: i64) {
    let uuid = joueur.uuid();
    if !r.anticipe && r.secondes >= 240.0 {
        meute_pendant_le_sommeil(h, joueur, r.jour - 1);
    }
    let gagnee = nuit_bleue(h, joueur, r);
    if cartes::active_pour(uuid, "grippe") && !gagnee {
        let force = cartes::force("grippe");
        if let Some(Some(source)) = modifier_corps(h, uuid, |c| c.grippe.nuit(t, r.t_chambre, r.t_corps, force)) {
            dire_la_grippe(h, joueur, source);
        }
    }
    if cartes::active_pour(uuid, "engelures") && modifier_corps(h, uuid, |c| c.engelures.nuit(r.t_chambre)) == Some(true) {
        eau::ecrire(h, joueur, "hiver_engelure_rendue", vec![]);
    }
}

/// Le défi de la grippe : une nuit en grotte de glace, ou sur un sommet enneigé. Vrai si elle est réussie.
fn nuit_bleue(h: &mut dyn ServerHost, joueur: PlayerRef, r: &nuit::Reveil) -> bool {
    if r.dimension != lieux::SURFACE || !ouverte_pour(joueur.uuid(), "grippe") {
        return false;
    }
    let voie = if au_lieu(h, joueur, "grippe", Voie::A) {
        Voie::A
    } else if r.lieu[1] > regles::NUIT_BLEUE_Y && au_lieu(h, joueur, "grippe", Voie::B) {
        Voie::B
    } else {
        return false;
    };
    let sac = r.couchage.is_some_and(|c| c.sorte == Sorte::Sac);
    let feu = joueur.level(h).is_some_and(|l| crate::jeu::voyage::feu_proche(h, l, r.lieu, RAYON_SANS_FEU));
    let corps = crate::jeu::format::nombre_texte(r.t_corps, 1);
    let (cle, args) = match regles::nuit_bleue(sac, r.anticipe, r.secondes, r.t_corps, feu) {
        NuitBleue::Reussie => {
            eau::ecrire(h, joueur, "hiver_nuit_bleue", vec![corps]);
            cartes::avancer(h, joueur, "grippe", voie, 1);
            return true;
        }
        NuitBleue::SansSac => ("hiver_nuit_bleue_sac", vec![]),
        NuitBleue::Feu => ("hiver_nuit_bleue_feu", vec![]),
        NuitBleue::Ecourtee => ("hiver_nuit_bleue_ecourtee", vec![]),
        NuitBleue::CorpsFroid => ("hiver_nuit_bleue_corps", vec![corps]),
    };
    eau::ecrire(h, joueur, cle, args);
    false
}

const VIE_MAX: &str = "minecraft:max_health";
const HAUTEUR_DE_PAS: &str = "minecraft:step_height";

fn engelures(h: &mut dyn ServerHost, joueur: PlayerRef, agit: bool, t_corps: f32) {
    let uuid = joueur.uuid();
    if !agit {
        if modifier_corps(h, uuid, |c| std::mem::take(&mut c.engelures).coeurs > 0) == Some(true) {
            eau::ecrire(h, joueur, "hiver_engelures_finies", vec![]);
        }
    } else {
        let force = cartes::force("engelures");
        if modifier_corps(h, uuid, |c| c.engelures.seconde(t_corps, force)) == Some(true) {
            eau::ecrire(h, joueur, "hiver_engelure", vec![]);
        }
    }
    let Some(s) = suivi(uuid) else { return };
    let coeurs = s.corps.engelures.coeurs;
    // Reposé chaque seconde : un joueur réapparu a perdu le modificateur.
    if coeurs > 0 {
        modificateur(h, joueur, VIE_MAX, "engelures", Some(-2.0 * f64::from(coeurs)));
        let l = LivingRef::new(joueur.entity());
        if let (Some(vie), Some(max)) = (l.health(h), l.max_health(h))
            && vie > max
        {
            let _ = l.set_health(h, max);
        }
    } else if s.coeurs > 0 {
        modificateur(h, joueur, VIE_MAX, "engelures", None);
    }
    modifier_suivi(uuid, |s| s.coeurs = coeurs);
}

fn scorbut(h: &mut dyn ServerHost, joueur: PlayerRef, agit: bool, t: i64) {
    let uuid = joueur.uuid();
    if !agit {
        // Les baies cueillies avant le début de la carte restent comptées.
        let garde = ouverte_pour(uuid, "scorbut");
        modifier_corps(h, uuid, |c| {
            let s = c.scorbut;
            c.scorbut = Default::default();
            if garde {
                (c.scorbut.cueillies, c.scorbut.baies, c.scorbut.repas_de_baies) = (s.cueillies, s.baies, s.repas_de_baies);
            }
        });
        etat::verrou(&SCORBUT).retain(|_, (u, _)| *u != uuid);
        return;
    }
    let force = cartes::force("scorbut");
    match modifier_corps(h, uuid, |c| c.scorbut.seconde(t, force)).flatten() {
        Some(AvisScorbut::Bientot) => eau::ecrire(h, joueur, "hiver_scorbut_bientot", vec![]),
        Some(AvisScorbut::Malade) => {
            eau::ecrire(h, joueur, "hiver_scorbut", vec![nombre(regles::SCORBUT_REPAS)]);
            serveur::journal("hiver : scorbut");
        }
        None => {}
    }
    let malade = suivi(uuid).is_some_and(|s| s.corps.scorbut.malade);
    let entite = joueur.entity().id();
    let mut table = etat::verrou(&SCORBUT);
    table.retain(|e, (u, _)| *u != uuid || (malade && *e == entite));
    if malade {
        table.entry(entite).or_insert((uuid, 1));
    }
}

/// Le joueur a fini de manger ou de boire (hook `living_entity_use_item_finish`).
pub fn mange(h: &mut dyn ServerHost, entite: Option<i32>, pile: &ItemStack) {
    if entite.is_some() || !cartes::actif() {
        return;
    }
    let Some(joueur) = h.players().acting_player() else { return };
    let uuid = joueur.uuid();
    if joueur.is_creative(h).unwrap_or(false) || suivi(uuid).is_none() {
        return;
    }
    let Some(t) = etat::calendrier() else { return };
    let id = pile.item().id(h);
    if id == gourde::TISANE && fievre(uuid) > 0.0 && modifier_corps(h, uuid, |c| !std::mem::replace(&mut c.grippe.tisane, true)) == Some(true) {
        eau::ecrire(h, joueur, "hiver_grippe_tisane", vec![]);
    }
    let vegetal = nutrition::apport(id.as_str()).is_some_and(|a| a[2] > 0.0);
    if cartes::active_pour(uuid, "scorbut") {
        let malade = suivi(uuid).is_some_and(|s| s.corps.scorbut.malade);
        if malade && nutrition::apport(id.as_str()).is_some() {
            joueur.add_exhaustion(h, regles::epuisement_du_repas(cartes::force("scorbut")));
        }
        if vegetal {
            let avant = suivi(uuid).map_or(0, |s| s.corps.scorbut.repas);
            if modifier_corps(h, uuid, |c| c.scorbut.manger_un_vegetal(t)) == Some(true) {
                eau::ecrire(h, joueur, "hiver_scorbut_gueri", vec![]);
            } else if let Some(n) = suivi(uuid).map(|s| s.corps.scorbut.repas).filter(|n| malade && *n != avant) {
                eau::dire(h, joueur, "hiver_scorbut_repas", vec![nombre(n), nombre(regles::SCORBUT_REPAS)]);
            }
        }
    }
    if id == "minecraft:sweet_berries" && ouverte_pour(uuid, "scorbut") {
        let Some((_, objectif)) = progres("scorbut", Voie::B) else { return };
        match modifier_corps(h, uuid, |c| c.scorbut.manger_une_baie(t, objectif)) {
            Some(Baie::Comptee) => cartes::avancer(h, joueur, "scorbut", Voie::B, 1),
            Some(Baie::Assez) => eau::dire(h, joueur, "hiver_baies_assez", vec![]),
            _ => {}
        }
    }
}

/// Des baies cueillies à la main dans une taïga : elles comptent une fois mangées.
fn cueillir(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, pos: [i32; 3]) {
    let age: u32 = level.block_property(h, pos, "age").and_then(|a| a.parse().ok()).unwrap_or(0);
    if age < 2 || !ouverte_pour(joueur.uuid(), "scorbut") || !au_lieu(h, joueur, "scorbut", Voie::B) {
        return;
    }
    // Un buisson mûr en donne trois au plus, un plus jeune deux : le jeu ne dit pas combien sont tombées.
    let n = modifier_corps(h, joueur.uuid(), |c| {
        c.scorbut.cueillies = (c.scorbut.cueillies + age.min(3)).min(200);
        c.scorbut.cueillies
    });
    if let Some(n) = n {
        eau::dire(h, joueur, "hiver_baies_cueillies", vec![nombre(n)]);
    }
}

fn neige_aveugle(h: &mut dyn ServerHost, joueur: PlayerRef, agit: bool, neige_autour: u8) {
    let uuid = joueur.uuid();
    let Some(s) = suivi(uuid) else { return };
    let maintenant = etat::game_time();
    let force = cartes::force("neigeaveugle");
    let mut neige = 0.0;
    if agit && maintenant >= s.noir {
        let expose = ebloui(h, joueur, neige_autour);
        neige = regles::eblouir(s.neige, expose);
        if regles::voile(s.neige, force) == 0 && regles::voile(neige, force) > 0 {
            eau::dire(h, joueur, "hiver_neige_eblouit", vec![]);
        }
        if regles::aveugle(neige, force) {
            neige = 0.0;
            let tics = regles::NEIGE_AVEUGLE_NOIR * 20;
            serveur::effet_visible(h, LivingRef::new(joueur.entity()), "minecraft:blindness", 0, tics as i32);
            modifier_suivi(uuid, |s| s.noir = maintenant + tics);
            eau::ecrire(h, joueur, "hiver_neige_aveugle", vec![]);
        }
    }
    let voile = regles::voile(neige, force);
    modifier_suivi(uuid, |s| (s.neige, s.voile) = (neige, voile));
    if voile != s.voile {
        serveur::ecrire(h, &HIVER_VOILE, Holder::Player(uuid), voile);
    }
}

/// Tête nue, en plein soleil, sur la neige ou au milieu d'elle ?
fn ebloui(h: &dyn Host, joueur: PlayerRef, neige_autour: u8) -> bool {
    if joueur.dimension(h).is_none_or(|d| d.to_string() != lieux::SURFACE) {
        return false;
    }
    let (Some(level), Some(p)) = (joueur.level(h), joueur.entity().block_position(h)) else { return false };
    let m = etat::monde();
    let heure = crate::domaine::ambiance::ticks_vers_heure(m.day_time);
    let couvert = etat::reglages().modules.meteo && m.meteo.ciel.couvert();
    let tete = [p[0], p[1] + 1, p[2]];
    if couvert || !climat::soleil(level.can_see_sky(h, tete).unwrap_or(false), heure, level.is_raining(h).unwrap_or(false)) {
        return false;
    }
    if LivingRef::new(joueur.entity()).equipment(h, EquipmentSlot::Head).is_some() {
        return false;
    }
    let neige = |q: [i32; 3]| bloc_a(h, level, q).is_some_and(|b| b.nom.contains("snow"));
    neige_autour >= 50 || neige(p) || neige([p[0], p[1] - 1, p[2]])
}

/// « La neige douce » doublée : on passe d'une couche à l'autre sans s'arrêter.
fn pas_dans_la_neige(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let Some(s) = suivi(uuid) else { return };
    let double = cartes::faveur("neigedouce") == Some(true);
    if !double && !s.pas {
        return;
    }
    let sur_la_neige = double
        && joueur.level(h).zip(joueur.entity().block_position(h)).is_some_and(|(l, p)| {
            [p, [p[0], p[1] - 1, p[2]]].iter().any(|q| bloc_a(h, l, *q).is_some_and(|b| b.nom.contains("snow")))
        });
    if sur_la_neige {
        modificateur(h, joueur, HAUTEUR_DE_PAS, "neige_douce", Some(0.5));
    } else if s.pas {
        modificateur(h, joueur, HAUTEUR_DE_PAS, "neige_douce", None);
    }
    modifier_suivi(uuid, |s| s.pas = sur_la_neige);
}

// ---------------------------------------------------------------- clics sur les blocs

/// Un geste d'un défi : ce qu'on tient, et sur quoi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Geste {
    /// Un pot de fleurs sur le magma ou le feu du Nether : une braise.
    PrendreUneBraise,
    Bruler(Offrande),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Offrande {
    Soufre,
    Poudre,
    Coeur,
    Braise,
}

impl Geste {
    /// Les cartes que ce geste sert. Le soufre assainit l'étable, ou la réserve (« La moisissure », automne).
    fn cartes(self) -> &'static [&'static str] {
        match self {
            Geste::Bruler(Offrande::Soufre) => &["toux", "moisissure"],
            Geste::Bruler(Offrande::Poudre) => &["toux"],
            Geste::Bruler(Offrande::Coeur) => &["nuit"],
            Geste::PrendreUneBraise | Geste::Bruler(Offrande::Braise) => &["gel"],
        }
    }
}

/// Le geste que fait ce clic, le même au client et au serveur.
fn geste(h: &dyn Host, level: LevelRef, nether: bool, pos: [i32; 3], id: &str) -> Option<Geste> {
    let offrande = match id {
        POT => {
            let nom = |p: [i32; 3]| bloc_a(h, level, p).map(|b| b.nom.to_string()).unwrap_or_default();
            let braises = |n: String| matches!(n.as_str(), "minecraft:magma_block" | "minecraft:fire" | "minecraft:soul_fire");
            let feu = nether && (braises(nom(pos)) || braises(nom([pos[0], pos[1] + 1, pos[2]])));
            return feu.then_some(Geste::PrendreUneBraise);
        }
        SOUFRE => Offrande::Soufre,
        POUDRE => Offrande::Poudre,
        COEUR => Offrande::Coeur,
        objets::BRAISE => Offrande::Braise,
        _ => return None,
    };
    let feu_de_camp = bloc_a(h, level, pos).is_some_and(|b| &*b.nom == "minecraft:campfire");
    (feu_de_camp || foyer::foyer_a(h, level, pos).is_some()).then_some(Geste::Bruler(offrande))
}

/// Clic droit sur un bloc, côté serveur, là où le joueur peut construire. Vrai si le clic s'arrête là.
pub fn clic(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pos: [i32; 3], tenu: Option<&ItemStack>) -> bool {
    if !cartes::actif() || joueur.is_spectator(h).unwrap_or(false) {
        return false;
    }
    let Some(level) = joueur.level(h) else { return false };
    let bloc = bloc_a(h, level, pos).map(|b| b.nom.to_string()).unwrap_or_default();
    if main == Hand::Main && bloc == "minecraft:sweet_berry_bush" {
        cueillir(h, joueur, level, pos);
        return false;
    }
    let Some(tenu) = tenu else { return false };
    let id = tenu.item().id(h);
    if matches!(id.as_str(), "minecraft:flint_and_steel" | "minecraft:fire_charge") {
        // Le jeu pose le feu lui-même ; ici, on reconnaît le tas.
        dresser_le_bucher(h, joueur, level, pos, &bloc);
        return false;
    }
    let nether = joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::NETHER);
    let Some(g) = geste(h, level, nether, pos, &id).filter(|g| g.cartes().iter().any(|id| ouverte(id))) else { return false };
    match g {
        Geste::PrendreUneBraise => prendre_une_braise(h, joueur, main, tenu),
        Geste::Bruler(o) => bruler(h, joueur, main, level, pos, tenu, o),
    }
    true
}

/// Le même clic côté client : le bloc tenu ne se pose pas contre le foyer.
pub fn clic_client(h: &dyn ClientHost, joueur: PlayerRef, level: LevelRef, pos: [i32; 3], tenu: Option<&ItemStack>) -> bool {
    let Some(tenu) = tenu else { return false };
    let vue = cartes::vue_client();
    let ouverte = |id: &str| vue.0.actif && vue.0.trouver(id).is_some_and(|c| !c.conjuree);
    if !["toux", "moisissure", "nuit", "gel"].into_iter().any(ouverte) {
        return false;
    }
    let nether = joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::NETHER);
    geste(h, level, nether, pos, &tenu.item().id(h)).is_some_and(|g| g.cartes().iter().any(|id| ouverte(id)))
}

fn bruler(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, level: LevelRef, pos: [i32; 3], tenu: &ItemStack, o: Offrande) {
    let foyer = foyer::foyer_a(h, level, pos);
    if o == Offrande::Braise {
        poser_la_braise(h, joueur, main, level, pos, tenu, foyer.map(|(_, _, charge)| charge));
        return;
    }
    let allume = foyer.map_or_else(|| bloc_a(h, level, pos).is_some_and(|b| b.allume), |(_, lit, _)| lit);
    if !allume {
        eau::dire(h, joueur, "hiver_feu_eteint", vec![]);
        return;
    }
    let etable = autour(h, level, pos, regles::FOYER_DE_L_ETABLE, 4.0).into_iter().any(|e| elevage::est_du_betail(&sorte(h, e)));
    let (carte, voie) = match o {
        // Les deux cartes ouvertes ensemble : près des bêtes, l'étable d'abord.
        Offrande::Soufre if ouverte("moisissure") && !(etable && ouverte("toux")) => ("moisissure", Voie::B),
        Offrande::Soufre => ("toux", Voie::A),
        Offrande::Poudre => ("toux", Voie::B),
        _ => ("nuit", Voie::A),
    };
    if carte == "toux" {
        if !etable {
            eau::dire(h, joueur, "hiver_pas_une_etable", vec![]);
            return;
        }
    } else if !chez_soi(h, joueur) {
        eau::dire(h, joueur, "cartes_pas_chez_soi", vec![]);
        return;
    }
    consommer_un(h, joueur, main, tenu);
    eau::son(h, joueur, "minecraft:item.firecharge.use");
    cartes::avancer(h, joueur, carte, voie, 1);
    if ouverte(carte)
        && let Some((fait, objectif)) = progres(carte, voie)
    {
        let cle = match o {
            Offrande::Soufre => "hiver_brule_soufre",
            Offrande::Poudre => "hiver_brule_poudre",
            _ => "hiver_brule_coeur",
        };
        eau::dire(h, joueur, cle, vec![nombre(fait), nombre(objectif)]);
    }
}

// ---------------------------------------------------------------- la toux des étables

fn saison_de_la_toux() -> Option<i64> {
    cartes::monde()?.trouver("toux").map(|c| c.saison)
}

fn tousse(h: &mut dyn ServerHost, id: u32) -> bool {
    let b = etat_de_la_bete(h, id);
    b.toux.is_some() && b.toux == saison_de_la_toux()
}

fn etat_de_la_bete(h: &mut dyn ServerHost, id: u32) -> BeteHiver {
    HIVER_BETE.get_existing(h.attachments(), Holder::Entity(id)).ok().flatten().unwrap_or_default().val
}

/// Bêtes regardées au plus dans la zone d'un joueur.
const BETES_REGARDEES: usize = 96;

/// Toutes les dix secondes : les pièces closes autour du joueur, leur air, leurs bêtes, la contagion.
fn etable(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let (Some(level), Some(dimension)) = (joueur.level(h), joueur.dimension(h).map(|d| d.to_string())) else { return };
    let (Some((min, max)), Some(t), Some(saison)) = (thermique::boite(uuid, &dimension), etat::calendrier(), saison_de_la_toux()) else {
        return;
    };
    let mut pieces: HashMap<u32, (Option<f32>, Vec<EntityRef>)> = HashMap::new();
    for e in level.entities_in(h, min, max).unwrap_or_default().into_iter().filter(|e| elevage::est_du_betail(&sorte(h, *e))).take(BETES_REGARDEES) {
        let Some(p) = e.position(h) else { continue };
        let ici = [p[0].floor() as i32, (p[1] + 0.9).floor() as i32, p[2].floor() as i32];
        if let Some((k, air)) = thermique::piece_en(uuid, &dimension, ici) {
            let piece = pieces.entry(k).or_insert((air, Vec::new()));
            piece.1.push(e);
        }
    }
    let repos = regles::entre_deux_contagions(cartes::force("toux"));
    let mut gagnees = Vec::new();
    for (air, betes) in pieces.into_values() {
        let (malades, saines): (Vec<_>, Vec<_>) = betes.iter().copied().partition(|e| tousse(h, e.id()));
        let mut saines = saines.into_iter();
        if malades.is_empty() {
            if regles::etable_malsaine(air, betes.len())
                && let Some(e) = betes::prochaine_a_frapper(h, &mut saines)
            {
                tomber_malade(h, e, saison, t + repos);
                let nom = betes::nom(h, e);
                match air.filter(|a| regles::etable_malsaine(Some(*a), 1)) {
                    Some(a) => eau::ecrire(h, joueur, "hiver_toux_air", vec![nom, nombre(a.round() as i32)]),
                    None => eau::ecrire(h, joueur, "hiver_toux_nombre", vec![nom, nombre(betes.len())]),
                }
            }
            continue;
        }
        for m in malades {
            if hasard(u64::from(m.id())).fraction() < 0.3 {
                let _ = m.play_sound(h, "minecraft:entity.panda.sneeze", 0.7, 0.6);
            }
            let mut b = etat_de_la_bete(h, m.id());
            // Une date trop lointaine : le calendrier a reculé.
            if b.contagion > t && b.contagion <= t + repos {
                continue;
            }
            b.contagion = t + repos;
            serveur::ecrire_garde(h, &HIVER_BETE, Holder::Entity(m.id()), b);
            if let Some(e) = betes::prochaine_a_frapper(h, &mut saines) {
                tomber_malade(h, e, saison, t + repos);
                gagnees.push(betes::tete(h, e));
            }
        }
    }
    if !gagnees.is_empty() {
        eau::ecrire(h, joueur, "hiver_toux_contagion", vec![betes::lot(&gagnees)]);
    }
}

fn tomber_malade(h: &mut dyn ServerHost, e: EntityRef, saison: i64, contagion: i64) {
    let b = BeteHiver { toux: Some(saison), contagion, ..etat_de_la_bete(h, e.id()) };
    serveur::ecrire_garde(h, &HIVER_BETE, Holder::Entity(e.id()), b);
}

// ---------------------------------------------------------------- les loups affamés

/// La meute en chasse. En mémoire seulement : ses loups ne sont pas sauvegardés.
struct Meute {
    loups: Vec<EntityRef>,
    victime: EntityRef,
    kind: String,
    dehors: bool,
    joueur: u128,
    debut: i64,
    /// Elle a sa proie, ou renonce : le tic où elle disparaît.
    depart: Option<i64>,
}

static MEUTE: Mutex<Option<Meute>> = Mutex::new(None);
const LOUP: &str = "minecraft:wolf";
/// L'étiquette de la louve grise.
const LOUVE: &str = "realistic_survival.louve";
const RAYON_DE_LA_MEUTE: f64 = 40.0;

/// Une place debout près de `y` : un sol plein, deux cases d'air, sous le ciel.
fn place_dehors(h: &dyn Host, level: LevelRef, x: i32, z: i32, y: i32) -> Option<[i32; 3]> {
    let vide = |p: [i32; 3]| bloc_a(h, level, p).is_some_and(|b| b.passable && !b.nom.ends_with("water") && !b.nom.ends_with("lava"));
    (0..=10).flat_map(|d| [y + d, y - d]).map(|y| [x, y, z]).find(|p| {
        vide(*p)
            && vide([x, p[1] + 1, z])
            && bloc_a(h, level, [x, p[1] - 1, z]).is_some_and(|b| !b.passable && !b.nom.contains("leaves"))
            && level.can_see_sky(h, [x, p[1] + 1, z]).unwrap_or(false)
    })
}

/// Une place en cercle autour de `centre`, entre `min` et `max` blocs.
fn place_autour(h: &dyn Host, level: LevelRef, centre: [i32; 3], min: f32, max: f32, sel: u64) -> Option<[i32; 3]> {
    let mut r = hasard(sel);
    (0..16).find_map(|_| {
        let (a, d) = (r.entre(0.0, std::f32::consts::TAU), r.entre(min, max));
        place_dehors(h, level, centre[0] + (a.cos() * d) as i32, centre[2] + (a.sin() * d) as i32, centre[1])
    })
}

fn centre_de(p: [i32; 3]) -> [f64; 3] {
    [f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5]
}

fn meute(h: &mut dyn ServerHost, level: LevelRef) {
    let en_chasse = etat::verrou(&MEUTE).take();
    if let Some(m) = en_chasse {
        let reste = conduire(h, level, m);
        *etat::verrou(&MEUTE) = reste;
        return;
    }
    if !cartes::active("loups") || secondes() % 10 != 0 {
        return;
    }
    let (m, Some(hiver)) = (etat::monde(), monde()) else { return };
    let (jour, heure) = (m.jour(), m.day_time.rem_euclid(24_000));
    if cartes::paisible(h, level)
        || hiver.meute == Some(jour)
        || !regles::MEUTE_HEURES.contains(&heure)
        || !regles::nuit_de_meute(m.graine, jour, cartes::force("loups"))
    {
        return;
    }
    for joueur in level.online_players(h).unwrap_or_default() {
        if joueur.is_spectator(h).unwrap_or(false) {
            continue;
        }
        let Some((victime, kind, dehors)) = proie(h, level, joueur) else { continue };
        let Some(loups) = lacher(h, level, victime) else { continue };
        modifier_monde(|m| m.meute = Some(jour));
        serveur::journal(&format!("hiver : une meute de {} loups vise {kind}", loups.len()));
        prevenir_par_le_chien(h, level, joueur, loups[0]);
        *etat::verrou(&MEUTE) =
            Some(Meute { loups, victime, kind, dehors, joueur: joueur.uuid(), debut: etat::game_time(), depart: None });
        return;
    }
}

/// Le joueur a dormi la nuit de la meute : elle est venue sans témoin. Un chien l'a tenue à distance ;
/// sans lui, une bête manque au matin.
fn meute_pendant_le_sommeil(h: &mut dyn ServerHost, joueur: PlayerRef, nuit: i64) {
    let Some(hiver) = monde().filter(|_| cartes::active("loups")) else { return };
    if hiver.meute == Some(nuit) || !regles::nuit_de_meute(etat::monde().graine, nuit, cartes::force("loups")) {
        return;
    }
    let Some(level) = joueur.level(h).filter(|l| h.level(lieux::SURFACE) == Some(*l) && !cartes::paisible(h, *l)) else { return };
    let Some((victime, kind, dehors)) = proie(h, level, joueur) else { return };
    modifier_monde(|m| m.meute = Some(nuit));
    if chien_de_garde(h, level, joueur).is_some() {
        eau::ecrire(h, joueur, "hiver_loups_garde", vec![]);
        return;
    }
    if betes::emmener(h, level, victime) {
        prise(h, level, &kind, dehors, joueur.uuid());
    }
}

/// Un chien apprivoisé près du joueur.
fn chien_de_garde(h: &dyn Host, level: LevelRef, joueur: PlayerRef) -> Option<EntityRef> {
    let ici = joueur.entity().block_position(h)?;
    autour(h, level, ici, RAYON_DE_LA_MEUTE, 16.0)
        .into_iter()
        .find(|e| sorte(h, *e) == LOUP && LivingRef::new(*e).is_tamed(h) == Some(true))
}

/// Une bête d'élevage dehors ou dans le noir, près du joueur ; jamais une monture équipée ou chargée.
fn proie(h: &mut dyn ServerHost, level: LevelRef, joueur: PlayerRef) -> Option<(EntityRef, String, bool)> {
    let ici = joueur.entity().block_position(h)?;
    autour(h, level, ici, RAYON_DE_LA_MEUTE, 16.0).into_iter().take(256).find_map(|e| {
        let kind = sorte(h, e);
        let p = e.block_position(h).filter(|_| elevage::est_du_betail(&kind) && e.is_alive(h) == Some(true) && !e.is_vehicle(h).unwrap_or(false))?;
        let tete = [p[0], p[1] + 1, p[2]];
        let dehors = level.can_see_sky(h, tete).unwrap_or(false);
        let lumiere = level.brightness(h, LightLayer::Block, tete).unwrap_or(15);
        (regles::a_prendre(dehors, lumiere) && serveur::est_d_elevage(h, e, level, p) && !betes::epargnee(h, e)).then_some((e, kind, dehors))
    })
}

/// Trois à cinq loups à une vingtaine de blocs de la proie ; `None` sans place pour eux.
fn lacher(h: &mut dyn ServerHost, level: LevelRef, victime: EntityRef) -> Option<Vec<EntityRef>> {
    let centre = victime.block_position(h)?;
    let tete = place_autour(h, level, centre, 18.0, 28.0, 1)?;
    let n = regles::taille_de_la_meute(hasard(2).fraction());
    let mut loups = Vec::with_capacity(n);
    for i in 0..n {
        let p = place_autour(h, level, tete, 0.0, 4.0, 3 + i as u64).unwrap_or(tete);
        if let Some(e) = level.spawn_mob(h, LOUP, centre_de(p), SpawnReason::Event) {
            // Jamais gardés dans la sauvegarde : un arrêt en pleine nuit ne laisse pas de meute errante.
            let _ = e.set_saved(h, false);
            loups.push(e);
        }
    }
    if let Some(l) = loups.first() {
        let _ = l.play_sound(h, "minecraft:entity.wolf.howl", 2.0, 0.8);
        let _ = l.play_sound(h, "minecraft:entity.wolf.growl", 2.0, 0.6);
    }
    (!loups.is_empty()).then_some(loups)
}

/// Le chien apprivoisé sent la meute avant tout le monde.
fn prevenir_par_le_chien(h: &mut dyn ServerHost, level: LevelRef, joueur: PlayerRef, loup: EntityRef) {
    let (Some(chien), Some(la)) = (chien_de_garde(h, level, joueur), loup.block_position(h)) else { return };
    let _ = chien.play_sound(h, "minecraft:entity.wolf.growl", 1.5, 1.0);
    let maitre = LivingRef::new(chien).owner(h).and_then(|u| h.player(u)).unwrap_or(joueur);
    let cap = direction(h, maitre, la);
    eau::ecrire(h, maitre, "hiver_loups_chien", vec![cap]);
}

/// La seconde d'une meute ; rend ce qui reste à conduire.
fn conduire(h: &mut dyn ServerHost, level: LevelRef, mut m: Meute) -> Option<Meute> {
    let maintenant = etat::game_time();
    m.loups.retain(|l| l.is_alive(h) == Some(true));
    let ecoule = (maintenant - m.debut) / 20;
    if let Some(fin) = m.depart {
        if maintenant < fin {
            return Some(m);
        }
        for l in m.loups {
            let _ = l.discard(h);
        }
        return None;
    }
    let joueur = h.player(m.joueur);
    if m.loups.is_empty() {
        // Le chunk parti emporte aussi la proie : la meute n'a alors pas été battue.
        if let Some(j) = joueur.filter(|_| m.victime.is_alive(h) == Some(true)) {
            eau::ecrire(h, j, "hiver_loups_repousses", vec![]);
        }
        return None;
    }
    // Sellée, chargée ou nommée pendant la chasse, la bête n'est plus à prendre.
    let proie = m.victime.position(h).filter(|_| m.victime.is_alive(h) == Some(true) && !betes::epargnee(h, m.victime));
    let Some(proie) = proie.filter(|_| ecoule < regles::MEUTE_SECONDES && cartes::active("loups")) else {
        m.depart = Some(maintenant + 200);
        return Some(m);
    };
    let distance = |p: [f64; 3]| (0..3).map(|a| (p[a] - proie[a]).powi(2)).sum::<f64>().sqrt();
    if ecoule % 2 == 0 {
        for l in &m.loups {
            if let Some(mob) = h.mob(*l) {
                mob.set_target(h, Some(LivingRef::new(m.victime)));
                let _ = mob.move_to(h, proie, 1.3);
            }
        }
    }
    let proche = m.loups.iter().copied().filter_map(|l| Some((l, distance(l.position(h)?)))).min_by(|a, b| a.1.total_cmp(&b.1));
    let Some((loup, d)) = proche else { return Some(m) };
    if d > 2.5 && ecoule >= regles::MEUTE_PASSAGE && d <= 24.0 {
        // Une clôture ou un mur les arrête : ils finissent par trouver le passage.
        let _ = loup.teleport_to(h, [proie[0] + 0.8, proie[1] + 0.1, proie[2]], None);
    } else if d <= 2.5 && ecoule % 2 == 0 {
        // Le jeu mord peut-être déjà ; ce coup-ci assure la prise, et dit au jeu qui l'a tuée.
        *etat::verrou(&COUP) = Some((m.victime.id(), loup.id()));
        let _ = m.victime.hurt(h, "minecraft:mob_attack", 4.0, Some(loup), Some(loup));
        *etat::verrou(&COUP) = None;
        if m.victime.is_alive(h) != Some(true) {
            prise(h, level, &m.kind, m.dehors, m.joueur);
            m.depart = Some(maintenant + 200);
        }
    }
    Some(m)
}

/// La meute a sa bête : dite avec sa cause, et comptée au bilan.
fn prise(h: &mut dyn ServerHost, level: LevelRef, kind: &str, dehors: bool, joueur: u128) {
    cartes::bete_perdue();
    serveur::journal(&format!("hiver : la meute emporte {kind}"));
    let cle = if dehors { "hiver_loups_dehors" } else { "hiver_loups_noir" };
    let joueur = h.player(joueur).or_else(|| level.online_players(h).and_then(|l| l.first().copied()));
    if let Some(j) = joueur {
        eau::ecrire(h, j, cle, vec![betes::nom_de_l_espece(kind)]);
    }
}

/// La proie et le loup du coup que `conduire` porte : pendant sa seconde, la meute n'est pas à sa place.
static COUP: Mutex<Option<(u32, u32)>> = Mutex::new(None);

/// Ce coup est-il celui d'un loup de la meute sur sa proie ?
fn coup_de_la_meute(entite: u32, causant: i32) -> bool {
    let causant = u32::try_from(causant).ok();
    causant.is_some_and(|c| *etat::verrou(&COUP) == Some((entite, c)))
        || etat::verrou(&MEUTE)
            .as_ref()
            .is_some_and(|m| m.victime.id() == entite && m.loups.iter().any(|l| Some(l.id()) == causant))
}

/// Ce que laisse un mort (hook `living_drops`) : la proie d'une meute part avec elle, sauf ce qu'elle portait.
pub fn butin(h: &dyn Host, entite: u32, source: &HurtSource<'_>, chute: &mut Vec<ItemDrop>) {
    if source.causing != 0 && !chute.is_empty() && cartes::active("loups") && coup_de_la_meute(entite, source.causing) {
        chute.retain(|d| !elevage::est_sa_chair(&d.stack.item().id(h)));
    }
}

/// La louve de chaque joueur : numéro d'entité. Une seule à la fois, sans quoi courir dans une vieille taïga en
/// sèmerait une toutes les cinq secondes. Gardée à la déconnexion, pour la même raison.
static LOUVES: Mutex<Vec<(u128, u32)>> = Mutex::new(Vec::new());

/// L'ancienne louve d'un joueur s'en va quand une autre l'attend ailleurs, sauf apprivoisée ou devant un autre joueur.
fn congedier_l_ancienne(h: &mut dyn ServerHost, level: LevelRef, uuid: u128) {
    let anciennes: Vec<u32> = etat::verrou(&LOUVES).extract_if(.., |(u, _)| *u == uuid).map(|(_, id)| id).collect();
    for id in anciennes {
        let Some(e) = h.entity(id).filter(|e| a_l_etiquette(h, *e, LOUVE)) else { continue };
        let Some(p) = e.block_position(h) else { continue };
        let vue = level.online_players(h).unwrap_or_default().into_iter().any(|j| {
            j.uuid() != uuid && j.entity().block_position(h).is_some_and(|q| geo::distance(p, q) <= 64.0)
        });
        if !vue && !LivingRef::new(e).is_tamed(h).unwrap_or(false) {
            let _ = e.discard(h);
        }
    }
}

/// La louve grise : elle attend dans une vieille taïga, tant que le défi est ouvert.
fn louve(h: &mut dyn ServerHost, joueur: PlayerRef) {
    if !au_lieu(h, joueur, "loups", Voie::A) {
        return;
    }
    let (Some(level), Some(ici)) = (joueur.level(h), joueur.entity().block_position(h)) else { return };
    let la = autour(h, level, ici, 64.0, 48.0).into_iter().find(|e| sorte(h, *e) == LOUP && a_l_etiquette(h, *e, LOUVE));
    let maintenant = etat::game_time();
    let piste = suivi(joueur.uuid()).map_or(0, |s| s.piste);
    if let Some(l) = la {
        if maintenant - piste >= 400
            && let Some(p) = l.block_position(h)
        {
            modifier_suivi(joueur.uuid(), |s| s.piste = maintenant);
            let cap = direction(h, joueur, p);
            eau::dire(h, joueur, "hiver_louve_piste", vec![cap]);
        }
        return;
    }
    let Some(p) = place_autour(h, level, ici, 24.0, 40.0, 11) else { return };
    congedier_l_ancienne(h, level, joueur.uuid());
    let Some(e) = level.spawn_mob(h, LOUP, centre_de(p), SpawnReason::Event) else { return };
    etat::verrou(&LOUVES).push((joueur.uuid(), e.id()));
    // Une robe cendrée, puis ce qui en fait la louve ; elle n'est gardée qu'apprivoisée.
    let mut robe = Compound::new();
    robe.insert("variant".into(), Tag::String("minecraft:ashen".into()));
    let _ = e.merge_nbt(h, robe);
    let _ = e.add_tag(h, LOUVE);
    let _ = e.set_saved(h, false);
    let _ = e.set_custom_name(h, Some(eau::message("hiver_louve_nom", vec![])));
    let l = LivingRef::new(e);
    let _ = l.set_attribute_base(h, VIE_MAX, 30.0);
    let _ = l.set_health(h, 30.0);
    if let Some(mob) = h.mob(e) {
        let _ = mob.set_persistence_required(h);
    }
    modifier_suivi(joueur.uuid(), |s| s.piste = maintenant);
    let cap = direction(h, joueur, p);
    eau::ecrire(h, joueur, "hiver_louve_traces", vec![cap]);
    eau::son(h, joueur, "minecraft:entity.wolf.growl");
}

/// Hook `animal_tame` : la louve est apprivoisée.
pub fn apprivoisee(h: &mut dyn ServerHost, maitre: u128, entite: u32, kind: &str) {
    if kind != LOUP || !cartes::actif() {
        return;
    }
    let Some(e) = h.entity(entite).filter(|e| a_l_etiquette(h, *e, LOUVE)) else { return };
    let _ = e.set_saved(h, true);
    if let Some(j) = h.player(maitre) {
        cartes::avancer(h, j, "loups", Voie::A, 1);
    }
}

/// Hook `living_death` : la louve est vaincue, ou un loup de la meute prend sa proie de lui-même.
pub fn mort(h: &mut dyn ServerHost, entite: u32, kind: &str, source: &HurtSource<'_>) {
    let mordue = source.causing != 0
        && etat::verrou(&MEUTE).as_ref().is_some_and(|m| m.depart.is_none() && m.victime.id() == entite)
        && coup_de_la_meute(entite, source.causing);
    if mordue && let Some(level) = h.level(lieux::SURFACE) {
        let prise_de = {
            let mut g = etat::verrou(&MEUTE);
            g.as_mut().map(|m| {
                m.depart = Some(etat::game_time() + 200);
                (m.kind.clone(), m.dehors, m.joueur)
            })
        };
        if let Some((kind, dehors, joueur)) = prise_de {
            prise(h, level, &kind, dehors, joueur);
        }
        return;
    }
    if kind != LOUP || source.causing == 0 || !ouverte("loups") {
        return;
    }
    if !h.entity(entite).is_some_and(|e| a_l_etiquette(h, e, LOUVE)) {
        return;
    }
    let vainqueur = h
        .level(lieux::SURFACE)
        .and_then(|l| l.online_players(h))
        .and_then(|l| l.into_iter().find(|j| i64::from(j.entity().id()) == i64::from(source.causing)));
    if let Some(j) = vainqueur {
        cartes::avancer(h, j, "loups", Voie::A, 1);
    }
}

/// Seize viandes au sol, la nuit, loin de chez soi : la meute viendra les prendre.
fn offrande(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let m = etat::monde();
    let heure = m.day_time.rem_euclid(24_000);
    if !(13_000..23_000).contains(&heure) || !au_lieu(h, joueur, "loups", Voie::B) {
        return;
    }
    let (Some(level), Some(ici), Some(hiver)) = (joueur.level(h), joueur.entity().block_position(h), monde()) else { return };
    let nuit = m.jour();
    if hiver.offrandes.faite(nuit) {
        return;
    }
    let viandes: Vec<(ItemEntityRef, ItemStack)> = autour(h, level, ici, 8.0, 4.0)
        .into_iter()
        .filter(|e| sorte(h, *e) == "minecraft:item")
        .filter_map(|e| {
            let o = ItemEntityRef::new(e);
            o.stack(h).filter(|s| regles::est_une_viande(&s.item().id(h))).map(|s| (o, s))
        })
        .collect();
    let total: u32 = viandes.iter().map(|(_, s)| s.count()).sum();
    if total == 0 {
        return;
    }
    if total < regles::OFFRANDE {
        eau::dire(h, joueur, "hiver_offrande_peu", vec![nombre(total), nombre(regles::OFFRANDE)]);
        return;
    }
    let mut reste = regles::OFFRANDE;
    for (o, s) in viandes {
        let n = s.count().min(reste);
        reste -= n;
        match s.shrink(n) {
            Some(s) if n > 0 => {
                let _ = o.set_stack(h, s);
            }
            None => {
                let _ = o.entity().discard(h);
            }
            _ => {}
        }
        if reste == 0 {
            break;
        }
    }
    let suite = modifier_monde(|m| m.offrandes.deposer(nuit)).unwrap_or(1);
    let objectif = progres("loups", Voie::B).map_or(3, |p| p.1);
    eau::ecrire(h, joueur, "hiver_offrande", vec![nombre(suite), nombre(objectif)]);
    eau::son(h, joueur, "minecraft:entity.wolf.growl");
    if suite >= objectif {
        cartes::avancer(h, joueur, "loups", Voie::B, objectif);
    } else {
        cartes::progresser(h, joueur, "loups", Voie::B, |p, o| {
            p.montrer(Voie::B, suite, o);
            false
        });
    }
}

// ---------------------------------------------------------------- la disette

fn est_un_vivre(id: &str) -> bool {
    nutrition::apport(id).is_some()
}

/// Un villageois à moins de 800 blocs de la maison n'a plus de vivres à vendre : ses offres sont épuisées,
/// non effacées. Il s'en réapprovisionne quand la disette finit. Vrai si une offre vient de changer.
fn vider_les_vivres(h: &mut dyn ServerHost, joueur: PlayerRef, e: EntityRef) -> bool {
    let (Some(chez), Some(ici)) = (cartes::maison(h, joueur), e.block_position(h)) else { return false };
    if geo::distance(chez, ici) >= regles::DISETTE_VILLAGES {
        return false;
    }
    let Some(marchand) = h.merchant(e) else { return false };
    if marchand.offers(h).is_some_and(|o| o.is_empty()) {
        tirer_les_offres(h, e, marchand);
    }
    let mut change = false;
    for (i, o) in marchand.offers(h).unwrap_or_default().into_iter().enumerate() {
        if o.uses < o.max_uses && est_un_vivre(&o.result.item().id(h)) {
            let mut o = o;
            o.uses = o.max_uses;
            // Au réapprovisionnement, le jeu ajoute les ventes à la demande : on les retire d'avance, sans quoi
            // le prix monterait après la disette.
            o.demand = o.demand.saturating_sub(o.max_uses);
            change |= marchand.set_offer(h, i as u32, o) == Ok(true);
        }
    }
    change
}

/// Un villageois neuf ne tire ses offres qu'à l'ouverture de l'échange, trop tard pour les barrer avant que le joueur
/// les voie. En ajouter une les fait tirer tout de suite, comme à l'ouverture ; elle repart aussitôt.
fn tirer_les_offres(h: &mut dyn ServerHost, e: EntityRef, marchand: mod_api::MerchantRef) {
    let sans_metier = marchand.profession(h).is_none_or(|p| matches!(p.as_str(), "minecraft:none" | "minecraft:nitwit"));
    if sans_metier || LivingRef::new(e).baby(h).unwrap_or(true) {
        return;
    }
    let Some(emeraude) = pile(EMERAUDE, 1) else { return };
    let factice = MerchantOffer::new(ItemCost::new(emeraude.clone()), None, emeraude, 1, 0, 0.0);
    if marchand.add_offer(h, factice) == Ok(true)
        && let Some(n) = marchand.offers(h).map(|o| o.len() as u32).filter(|n| *n > 0)
    {
        marchand.remove_offer(h, n - 1);
    }
}

/// Clic sur un villageois : ses vivres partent avant que l'échange s'ouvre.
pub fn marchand(h: &mut dyn ServerHost, joueur: PlayerRef, entite: i32, kind: &str) {
    if kind != "minecraft:villager" || !cartes::active("disette") {
        return;
    }
    let Some(e) = u32::try_from(entite).ok().and_then(|id| h.entity(id)) else { return };
    if vider_les_vivres(h, joueur, e) {
        eau::dire(h, joueur, "hiver_disette_vivres", vec![]);
    }
}

/// Un villageois qui monte de niveau pendant l'échange tire d'autres offres : on y revient.
fn surveiller_le_marchand(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let (Some(level), Some(ici)) = (joueur.level(h), joueur.entity().block_position(h)) else { return };
    for e in autour(h, level, ici, 6.0, 4.0) {
        if sorte(h, e) == "minecraft:villager"
            && h.merchant(e).and_then(|m| m.trading_player(h)).is_some_and(|p| p.uuid() == joueur.uuid())
            && vider_les_vivres(h, joueur, e)
        {
            eau::dire(h, joueur, "hiver_disette_vivres", vec![]);
        }
    }
}

fn bete_de_bat_proche(h: &dyn Host, joueur: PlayerRef) -> bool {
    let (Some(level), Some(ici)) = (joueur.level(h), joueur.entity().block_position(h)) else { return false };
    autour(h, level, ici, 24.0, 12.0)
        .into_iter()
        .any(|e| regles::porte_un_bat(&sorte(h, e)) && LivingRef::new(e).is_tamed(h) == Some(true))
}

/// Hook `player_trade` : un échange du convoi. Le dernier ne se gagne qu'au retour, avec la bête.
pub fn echange(h: &mut dyn ServerHost, joueur: u128) {
    if !ouverte("disette") {
        return;
    }
    let Some(j) = h.player(joueur).filter(|j| au_lieu(h, *j, "disette", Voie::A)) else { return };
    if monde().is_some_and(|m| m.convoi) {
        return;
    }
    if !bete_de_bat_proche(h, j) {
        eau::dire(h, j, "hiver_convoi_sans_bete", vec![]);
        return;
    }
    let Some((fait, objectif)) = progres("disette", Voie::A) else { return };
    if fait + 1 < objectif {
        cartes::avancer(h, j, "disette", Voie::A, 1);
        eau::dire(h, j, "hiver_convoi_echange", vec![nombre(fait + 1), nombre(objectif)]);
    } else {
        modifier_monde(|m| m.convoi = true);
        eau::ecrire(h, j, "hiver_convoi_charge", vec![]);
    }
}

fn convoi_rentre(h: &mut dyn ServerHost, joueur: PlayerRef) {
    if monde().is_some_and(|m| m.convoi) && chez_soi(h, joueur) && bete_de_bat_proche(h, joueur) {
        modifier_monde(|m| m.convoi = false);
        cartes::avancer(h, joueur, "disette", Voie::A, 1);
    }
}

/// Les bêtes tenues en laisse, montées ou embarquées : la première fois, on note d'où elles viennent ; chez
/// soi, celles d'au moins mille blocs comptent, une fois chacune.
fn betes_de_loin(h: &mut dyn ServerHost, joueur: PlayerRef) {
    if joueur.dimension(h).is_none_or(|d| d.to_string() != lieux::SURFACE) {
        return;
    }
    let (Some(level), Some(ici), Some(chez)) =
        (joueur.level(h), joueur.entity().block_position(h), cartes::maison(h, joueur))
    else {
        return;
    };
    let moi = joueur.entity().id();
    let rentre = geo::distance(ici, chez) <= cartes::RAYON_DE_LA_MAISON;
    for e in autour(h, level, ici, 12.0, 8.0) {
        if !elevage::est_du_betail(&sorte(h, e)) {
            continue;
        }
        let mene = matches!(e.leash_holder(h), Some(LeashHolder::Entity(p)) if p.id() == moi)
            || e.is_passenger(h).unwrap_or(false)
            || joueur.entity().vehicle(h).is_some_and(|v| v.id() == e.id());
        let b = etat_de_la_bete(h, e.id());
        match b.origine {
            None if mene => {
                serveur::ecrire_garde(h, &HIVER_BETE, Holder::Entity(e.id()), BeteHiver { origine: Some(ici), ..b });
                let d = geo::distance(ici, chez);
                if d >= regles::BETE_DE_LOIN {
                    eau::dire(h, joueur, "hiver_bete_de_loin", vec![nombre(d.round() as i32)]);
                }
            }
            Some(o) if rentre && geo::distance(o, chez) >= regles::BETE_DE_LOIN => {
                serveur::ecrire_garde(h, &HIVER_BETE, Holder::Entity(e.id()), BeteHiver { origine: Some(chez), ..b });
                cartes::avancer(h, joueur, "disette", Voie::B, 1);
            }
            _ => {}
        }
    }
}

/// Hook `item_fished` : la disette rend la moitié des poissons à l'eau ; en mer gelée, dans un trou de la
/// glace, chacun compte contre les engelures.
pub fn peche(h: &mut dyn ServerHost, joueur: u128, bouchon: [f64; 3], prises: &mut Vec<ItemStack>) {
    let est_poisson = |h: &dyn ServerHost, s: &ItemStack| regles::est_un_poisson(&s.item().id(h));
    if !cartes::actif() || !prises.iter().any(|s| est_poisson(h, s)) {
        return;
    }
    let Some(j) = h.player(joueur) else { return };
    if cartes::active("disette") && !regles::poisson_passe(hasard(joueur as u64).fraction(), cartes::force("disette")) {
        prises.retain(|s| !est_poisson(h, s));
        eau::dire(h, j, "hiver_disette_peche", vec![]);
        return;
    }
    if !ouverte_pour(joueur, "engelures") {
        return;
    }
    let p = bouchon.map(|v| v.floor() as i32);
    let Some(level) = j.level(h) else { return };
    if !level.biome_at(h, p).is_some_and(|b| b.ends_with("frozen_ocean")) {
        return;
    }
    let glace = |q: [i32; 3]| bloc_a(h, level, q).is_some_and(|b| b.nom.ends_with("ice"));
    if !(-3..=3).any(|dx| (-3..=3).any(|dz| (-1..=1).any(|dy| glace([p[0] + dx, p[1] + dy, p[2] + dz])))) {
        eau::dire(h, j, "hiver_peche_sans_glace", vec![]);
        return;
    }
    let n: u32 = prises.iter().filter(|s| est_poisson(h, s)).map(ItemStack::count).sum();
    cartes::avancer(h, j, "engelures", Voie::A, n);
}

// ---------------------------------------------------------------- apparitions

/// « La longue nuit » : ce monstre sort-il ici, avant la vraie nuit ? À découvert et sans lumière.
fn penombre(h: &dyn Host, level: LevelRef, dimension: &str, kind: &str, pos: [i32; 3]) -> bool {
    longue_nuit()
        && dimension == lieux::SURFACE
        && regles::sort_dans_la_penombre(kind, etat::monde().day_time)
        && level.can_see_sky(h, pos).unwrap_or(false)
        && level.brightness(h, LightLayer::Block, pos) == Some(0)
        && !cartes::paisible(h, level)
        && bloc_a(h, level, pos).is_some_and(|b| b.passable && !b.nom.ends_with("water"))
}

/// Hook `mob_spawn_placement_check`, apparitions naturelles.
pub fn apparition(h: &dyn Host, e: &mut MobSpawnPlacementCheckEvent<'_>) {
    if !e.default_result && penombre(h, e.level, e.dimension, e.kind, [e.pos.x, e.pos.y, e.pos.z]) {
        *e.result = SpawnCheck::Succeed;
    }
}

/// Hook `mob_spawn_position_check` : la pénombre encore, et le gibier et le poisson que la disette retire,
/// chunks neufs compris.
pub fn place(h: &dyn Host, e: &mut MobSpawnPositionCheckEvent<'_>) {
    if e.spawner.is_some() || !matches!(e.reason, SpawnReason::Natural | SpawnReason::ChunkGeneration) || !cartes::actif() {
        return;
    }
    let pos = e.pos.map(|v| v.floor() as i32);
    if e.reason == SpawnReason::Natural && penombre(h, e.level, e.dimension, e.kind, pos) {
        *e.result = SpawnCheck::Succeed;
        return;
    }
    if e.dimension != lieux::SURFACE || !cartes::active("disette") {
        return;
    }
    let alea = regles::alea_du_point(etat::monde().graine, pos, etat::game_time());
    let force = cartes::force("disette");
    let refuse = (elevage::est_du_betail(e.kind) && !regles::gibier_passe(alea, force))
        || (regles::est_un_poisson(e.kind) && !regles::poisson_passe(alea, force));
    if refuse {
        *e.result = SpawnCheck::Fail;
    }
}

// ---------------------------------------------------------------- le grand hiver

/// Les bûches d'un seul tas posées par `qui`, de proche en proche depuis `depart`, `BUCHER_LU` au plus. Celles d'un
/// autre joueur, ou d'un arbre, n'en sont pas : à l'aube, le tas disparaît.
fn tas(h: &mut dyn ServerHost, level: LevelRef, depart: [i32; 3], qui: u128) -> HashSet<[i32; 3]> {
    let mut vues = HashSet::new();
    let mut posees: HashMap<[i32; 2], HashSet<[i32; 3]>> = HashMap::new();
    let mut file = vec![depart];
    while let Some(p) = file.pop() {
        let chunk = [p[0] >> 4, p[2] >> 4];
        let a_lui = posees.entry(chunk).or_insert_with(|| cartes_automne::poses_de(h, chunk, qui)).contains(&p);
        if vues.len() >= regles::BUCHER_LU || !a_lui || vues.contains(&p) || !bloc_a(h, level, p).is_some_and(|b| chauffage::est_une_buche(&b.nom)) {
            continue;
        }
        vues.insert(p);
        file.extend(regles::voisines(p));
    }
    vues
}

/// Ce qui touche le tas : ses flammes, les cases où en remettre (l'air, une couche de neige) et l'eau.
struct Tour {
    feux: Vec<[i32; 3]>,
    libres: Vec<[i32; 3]>,
    eau: u32,
}

fn est_du_feu(nom: &str) -> bool {
    matches!(nom, "minecraft:fire" | "minecraft:soul_fire")
}

fn tour_du_tas(h: &dyn Host, level: LevelRef, buches: &HashSet<[i32; 3]>) -> Tour {
    let mut t = Tour { feux: Vec::new(), libres: Vec::new(), eau: 0 };
    let autour: HashSet<[i32; 3]> = buches.iter().flat_map(|p| regles::voisines(*p)).filter(|p| !buches.contains(p)).collect();
    for p in autour {
        match bloc_a(h, level, p) {
            Some(b) if est_du_feu(&b.nom) => t.feux.push(p),
            Some(b) if b.air || &*b.nom == "minecraft:snow" => t.libres.push(p),
            // La glace compte avec l'eau : fondue par le feu, elle n'éteint rien.
            Some(b) if matches!(&*b.nom, "minecraft:water" | "minecraft:ice") => t.eau += 1,
            _ => {}
        }
    }
    t
}

/// Retient le tas et les flammes à y tenir.
fn retenir_le_bucher(buches: HashSet<[i32; 3]>, tour: &Tour) {
    let flammes = regles::flammes_du_bucher(&buches, &tour.feux, &tour.libres);
    *etat::verrou(&FLAMMES) = flammes.into_iter().map(|p| (p, regles::flamme(&buches, p))).collect();
    *etat::verrou(&BUCHES) = buches;
}

fn oublier_le_bucher() {
    etat::verrou(&BUCHES).clear();
    etat::verrou(&FLAMMES).clear();
}

/// Chaque seconde : une flamme soufflée par la pluie ou couverte de neige reprend.
fn ranimer_les_flammes(h: &mut dyn ServerHost, level: LevelRef) {
    let flammes = etat::verrou(&FLAMMES).clone();
    for (p, feu) in flammes {
        if bloc_a(h, level, p).is_some_and(|b| b.air || &*b.nom == "minecraft:snow") {
            bouilloire::poser(h, level, p, &feu);
        }
    }
}

/// Le bûcher est perdu : ses flammes s'éteignent avec lui, et ce qui reste de bûches n'y passe pas.
fn eteindre_le_bucher(h: &mut dyn ServerHost, level: LevelRef, tour: &Tour) {
    modifier_monde(|m| m.bucher = None);
    oublier_le_bucher();
    for p in &tour.feux {
        let _ = level.remove_block(h, *p, false);
    }
}

/// Un briquet sur une bûche, en forêt noire : est-ce un bûcher ?
fn dresser_le_bucher(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, pos: [i32; 3], bloc: &str) {
    if !chauffage::est_une_buche(bloc) || !ouverte("gel") || !au_lieu(h, joueur, "gel", Voie::A) {
        return;
    }
    // Le même tas, touché encore du briquet : il tient déjà.
    if let Some(b) = monde().and_then(|m| m.bucher)
        && tas(h, level, b.pos, b.qui).contains(&pos)
    {
        return;
    }
    let qui = joueur.uuid();
    let buches = tas(h, level, pos, qui);
    if buches.len() < regles::BUCHER {
        eau::ecrire(h, joueur, "hiver_bucher_petit", vec![nombre(buches.len()), nombre(regles::BUCHER)]);
        return;
    }
    let (heure, tic) = (etat::monde().day_time, etat::game_time());
    let tour = tour_du_tas(h, level, &buches);
    if modifier_monde(|m| m.bucher = Some(Bucher::nouveau(pos, qui, heure, tic, tour.eau))).is_some() {
        serveur::journal(&format!("hiver : bûcher de {} bûches en {pos:?}", buches.len()));
        eau::ecrire(h, joueur, "hiver_bucher_dresse", vec![nombre(buches.len())]);
        retenir_le_bucher(buches, &tour);
    }
}

/// Le bûcher dressé tient jusqu'à l'aube, malgré la pluie et la neige. Toutes les cinq secondes : ses bûches y sont-elles
/// encore, et l'eau ne l'a-t-elle pas gagné ? Une nuit perdue se dit toujours.
fn bucher(h: &mut dyn ServerHost, level: LevelRef) {
    let Some(b) = monde().and_then(|m| m.bucher) else { return };
    if !ouverte("gel") {
        modifier_monde(|m| m.bucher = None);
        oublier_le_bucher();
        return;
    }
    if secondes() % 5 != 0 {
        ranimer_les_flammes(h, level);
        return;
    }
    let (heure, tic) = (etat::monde().day_time, etat::game_time());
    // Un vivant d'abord : c'est lui qui reçoit la carte à l'aube.
    let presents = level.online_players(h).unwrap_or_default().into_iter().filter(|j| {
        level.is_loaded(h, b.pos) && j.entity().block_position(h).is_some_and(|p| geo::distance(p, b.pos) <= 128.0)
    });
    let temoin = presents.min_by_key(|j| !LivingRef::new(j.entity()).alive(h).unwrap_or(false));
    let Some(temoin) = temoin else {
        // Personne auprès : la nuit ne compte pas, et celui qui l'a dressé l'apprend à l'aube, où qu'il soit.
        if let Some(j) = h.player(b.qui).filter(|_| b.aube_passee(heure)) {
            modifier_monde(|m| m.bucher.as_mut().map(|b| b.regarder(heure, tic, false)));
            eau::ecrire(h, j, "hiver_bucher_court", vec![]);
        }
        return;
    };
    let buches = tas(h, level, b.pos, b.qui);
    let tour = tour_du_tas(h, level, &buches);
    if buches.len() < regles::BUCHER {
        serveur::journal(&format!("hiver : bûcher défait, {} bûches", buches.len()));
        eau::ecrire(h, temoin, "hiver_bucher_defait", vec![nombre(buches.len()), nombre(regles::BUCHER)]);
        eteindre_le_bucher(h, level, &tour);
        return;
    }
    if b.noye(tour.eau) {
        serveur::journal("hiver : bûcher éteint par l'eau");
        eau::ecrire(h, temoin, "hiver_bucher_noye", vec![]);
        eteindre_le_bucher(h, level, &tour);
        return;
    }
    let suite = modifier_monde(|m| m.bucher.as_mut().map(|b| b.regarder(heure, tic, true))).flatten();
    match suite {
        Some(SuiteDuBucher::NuitCommencee) => eau::ecrire(h, temoin, "hiver_bucher_nuit", vec![]),
        Some(SuiteDuBucher::NuitTropCourte) => eau::ecrire(h, temoin, "hiver_bucher_court", vec![]),
        Some(SuiteDuBucher::Brule) => {
            modifier_monde(|m| m.bucher = None);
            oublier_le_bucher();
            // Le bois a brûlé : la carte le dit, il n'en reste rien.
            for p in &buches {
                let _ = level.remove_block(h, *p, false);
            }
            eau::son(h, temoin, "minecraft:block.fire.extinguish");
            eau::ecrire(h, temoin, "hiver_bucher_brule", vec![]);
            cartes::avancer(h, temoin, "gel", Voie::A, 1);
            return;
        }
        _ => {}
    }
    retenir_le_bucher(buches, &tour);
    ranimer_les_flammes(h, level);
}

/// Hook `block_burn` : le feu ne mange pas les bûches du bûcher avant l'aube, ni les arbres qui le bordent.
pub fn epargne_par_le_feu(pos: [i32; 3]) -> bool {
    regles::pres_du_bucher(&etat::verrou(&BUCHES), pos)
}

/// Hook `block_spread` : le mod entretient ce feu toute une nuit, il ne gagne donc pas la forêt.
pub fn feu_retenu(de: [i32; 3], vers: [i32; 3]) -> bool {
    let buches = etat::verrou(&BUCHES);
    regles::pres_du_bucher(&buches, de) && !regles::touche_le_bucher(&buches, vers)
}

/// La clé de la braise dans `minecraft:custom_data` : le tic de jeu où elle s'éteint.
const FIN_DE_LA_BRAISE: &str = "realistic_survival:braise";

fn fin_de_la_braise(pile: &ItemStack) -> Option<i64> {
    match eau::composant(pile, "minecraft:custom_data") {
        Some(Tag::Compound(d)) => match d.get(&FIN_DE_LA_BRAISE.into()) {
            Some(Tag::Long(t)) => Some(*t),
            _ => None,
        },
        _ => None,
    }
}

fn prendre_une_braise(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, tenu: &ItemStack) {
    let fin = etat::game_time() + regles::BRAISE;
    let braise = lieux::pile(objets::BRAISE).and_then(|p| {
        eau::donnees_changees(&p, |d| {
            d.insert(FIN_DE_LA_BRAISE.into(), Tag::Long(fin));
        })
    });
    let Some(braise) = braise else { return };
    consommer_un(h, joueur, main, tenu);
    let _ = joueur.give_stack(h, braise);
    modifier_suivi(joueur.uuid(), |s| s.braise = Some((fin, 0)));
    eau::son(h, joueur, "minecraft:item.firecharge.use");
    eau::ecrire(h, joueur, "hiver_braise_prise", vec![]);
}

/// Le temps qui reste à la braise, dit chaque minute.
fn porter_la_braise(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let Some((fin, dite)) = suivi(uuid).and_then(|s| s.braise) else { return };
    match regles::minutes_de_braise(fin, etat::game_time()).filter(|_| ouverte("gel")) {
        Some(n) if n != dite => {
            modifier_suivi(uuid, |s| s.braise = Some((fin, n)));
            eau::dire(h, joueur, "hiver_braise_reste", vec![nombre(n)]);
        }
        Some(_) => {}
        None => {
            modifier_suivi(uuid, |s| s.braise = None);
            if ouverte("gel") {
                eau::ecrire(h, joueur, "hiver_braise_eteinte", vec![]);
            }
        }
    }
}

/// La braise dans la cheminée ou le poêle de la maison. `charge` : son bois ; `None` : un feu de camp.
fn poser_la_braise(
    h: &mut dyn ServerHost,
    joueur: PlayerRef,
    main: Hand,
    level: LevelRef,
    pos: [i32; 3],
    tenu: &ItemStack,
    charge: Option<u8>,
) {
    let saison = cartes::monde().and_then(|m| m.trouver("gel").map(|c| c.saison)).unwrap_or(0);
    let vive = lieux::objet_vaut(h, tenu, objets::BRAISE, saison)
        && fin_de_la_braise(tenu).is_none_or(|t| regles::minutes_de_braise(t, etat::game_time()).is_some());
    let refus = match charge {
        _ if !vive => "hiver_braise_eteinte",
        _ if !chez_soi(h, joueur) => "cartes_pas_chez_soi",
        None => "hiver_braise_foyer",
        Some(0) => "hiver_braise_sans_bois",
        Some(_) if !foyer::allumer(h, level, pos) => "foyer_trop_nombreux",
        Some(_) => {
            consommer_un(h, joueur, main, tenu);
            if let Some(pot) = pile(POT, 1) {
                let _ = joueur.give_stack(h, pot);
            }
            modifier_suivi(joueur.uuid(), |s| s.braise = None);
            eau::son(h, joueur, "minecraft:item.firecharge.use");
            cartes::avancer(h, joueur, "gel", Voie::B, 1);
            return;
        }
    };
    eau::dire(h, joueur, refus, vec![]);
}

// ---------------------------------------------------------------- la longue nuit

/// Hook `block_drops` : le cœur d'un grinceur sauvage se prend entier, à n'importe quel outil, tant que le
/// défi est ouvert. Un cœur posé par un joueur garde le butin du jeu.
pub fn coeur_du_grinceur(level: &dyn LevelHost, etat_du_bloc: BlockState, pos: [i32; 3], casse: bool, butin: &mut Vec<ItemDrop>) {
    if !casse || level.state_block(etat_du_bloc) != Some(COEUR) || !ouverte("nuit") {
        return;
    }
    if level.state_property(etat_du_bloc, "natural") != Some("true") {
        return;
    }
    let Some(coeur) = pile(COEUR, 1) else { return };
    if butin.iter().any(|d| d.stack.item() == coeur.item()) {
        return;
    }
    let p = pos.map(|v| f64::from(v) + 0.5);
    butin.push(ItemDrop::new(coeur, p, [0.0, 0.1, 0.0], 10));
}

// ---------------------------------------------------------------- le colporteur

/// Le colporteur en visite et le tic où il s'en va ; il n'est pas sauvegardé.
static MARCHAND: Mutex<Option<(EntityRef, i64)>> = Mutex::new(None);
/// Il reste une demi-journée de jeu.
const VISITE: i64 = 12_000;

fn colporteur(h: &mut dyn ServerHost, level: LevelRef) {
    let maintenant = etat::game_time();
    // Copié d'abord : un verrou pris dans la condition d'un `if let` vivrait jusqu'à la fin du bloc.
    let visite = *etat::verrou(&MARCHAND);
    if let Some((e, fin)) = visite {
        let parti = e.is_alive(h) != Some(true);
        let en_affaires = h.merchant(e).and_then(|m| m.trading_player(h)).is_some();
        let soir = etat::monde().day_time.rem_euclid(24_000) >= 12_500;
        if parti || ((soir || maintenant >= fin) && !en_affaires) {
            let _ = e.discard(h);
            *etat::verrou(&MARCHAND) = None;
        }
        return;
    }
    let Some(double) = cartes::faveur("colporteur").filter(|_| secondes() % 10 == 0) else { return };
    let (m, Some(hiver)) = (etat::monde(), monde()) else { return };
    let (jour, heure) = (m.jour(), m.day_time.rem_euclid(24_000));
    if !(500..9_000).contains(&heure) || !regles::colporteur_attendu(hiver.colporteur, jour) {
        return;
    }
    for joueur in level.online_players(h).unwrap_or_default() {
        let pres = loin_de_chez_soi(h, joueur).is_some_and(|d| d <= 48.0);
        let Some(ici) = joueur.entity().block_position(h).filter(|_| pres && !joueur.is_spectator(h).unwrap_or(false)) else { continue };
        let Some(p) = place_autour(h, level, ici, 6.0, 14.0, 21) else { continue };
        let Some(e) = level.spawn_mob(h, "minecraft:wandering_trader", centre_de(p), SpawnReason::Event) else { continue };
        let _ = e.set_saved(h, false);
        garnir_l_etal(h, e, double);
        modifier_monde(|m| m.colporteur = Some(jour));
        *etat::verrou(&MARCHAND) = Some((e, maintenant + VISITE));
        serveur::journal("hiver : le colporteur passe");
        let cap = direction(h, joueur, p);
        eau::ecrire(h, joueur, if double { "hiver_colporteur_double" } else { "hiver_colporteur" }, vec![cap]);
        let _ = e.play_sound(h, "minecraft:entity.wandering_trader.yes", 1.0, 1.0);
        return;
    }
}

/// Ce qu'il vend, à la place des offres du jeu.
fn garnir_l_etal(h: &mut dyn ServerHost, e: EntityRef, double: bool) {
    let Some(marchand) = h.merchant(e) else { return };
    let offre = |cout: (&str, u32), rend: (&str, u32), fois: i32| {
        Some(MerchantOffer::new(ItemCost::new(pile(cout.0, cout.1)?), None, pile(rend.0, rend.1)?, fois, 1, 0.0))
    };
    let mut offres: Vec<MerchantOffer> =
        CARGAISON.iter().filter_map(|&(id, n, prix, fois)| offre((EMERAUDE, prix), (id, n), fois)).collect();
    offres.extend(offre((FOURRURE, FOURRURES_REPRISES), (EMERAUDE, 1), 12));
    if double {
        offres.extend(objets::RELIQUES.iter().filter_map(|id| offre((id, 1), (EMERAUDE, PRIX_D_UNE_RELIQUE), 2)));
    }
    let mut posees = 0;
    for o in offres {
        posees += usize::from(marchand.add_offer(h, o) == Ok(true));
    }
    // Les offres du jeu, tirées au premier ajout, sont devant les siennes.
    let total = marchand.offers(h).map_or(0, |l| l.len());
    for _ in posees..total {
        marchand.remove_offer(h, 0);
    }
}

// ---------------------------------------------------------------- client

static VOILE: AtomicU8 = AtomicU8::new(0);

/// Deux fois par seconde : le voile blanc envoyé par le serveur.
pub fn tic_client(h: &mut dyn ClientHost) {
    static TICS: AtomicU32 = AtomicU32::new(0);
    if !TICS.fetch_add(1, Ordering::Relaxed).is_multiple_of(10) {
        return;
    }
    let Some(j) = h.local_player() else { return };
    let v = HIVER_VOILE.key().get_existing(h.attachments(), Holder::Player(j.uuid())).ok().flatten().unwrap_or(0);
    VOILE.store(v, Ordering::Relaxed);
}

/// Le voile, sous le HUD.
pub fn dessiner_le_voile(couche: &str, dessin: &mut dyn DrawContext) {
    let v = VOILE.load(Ordering::Relaxed);
    if v == 0 || couche != crate::jeu::client::COUCHE_HUD {
        return;
    }
    let alpha = (regles::opacite_du_voile(v) * 255.0) as u32;
    let [l, t] = dessin.size();
    dessin.fill([0.0, 0.0, l, t], (alpha << 24) | 0x00FF_FFFF);
}

pub fn oublier_client() {
    VOILE.store(0, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_message_de_l_hiver_a_ses_deux_langues() {
        let code = include_str!("cartes_hiver.rs").split("#[cfg(test)]").next().unwrap_or_default();
        for langue in ["fr_fr", "en_us"] {
            let t = crate::jeu::langue::essais::table(langue);
            let mut n = 0;
            for s in code.split('"').skip(1).step_by(2).filter(|s| s.starts_with("hiver_") && s.chars().all(|c| c.is_ascii_lowercase() || c == '_')) {
                assert!(t.contains_key(&format!("message.realistic_survival.{s}")), "{langue} : {s}");
                n += 1;
            }
            assert!(n > 40, "les clés se lisent dans le code : {n}");
            for s in ["hiver_cause_toux", "hiver_grippe_nuit"] {
                assert!(t.contains_key(&format!("message.realistic_survival.{s}")), "{langue} : {s}");
            }
        }
    }

    #[test]
    fn sans_carte_l_hiver_n_a_aucun_effet() {
        assert_eq!((ecart_de_l_air(), longue_nuit(), ciel_calme()), (0.0, false, false));
        assert_eq!((coeurs_dores(), duree_du_bois(Foyer::Poele), secondes_de_bois(Foyer::Rechaud, 7, 1)), (2.0, 1.0, 1));
        let d = DetailRessenti { vent: -8.0, ..DetailRessenti::default() };
        assert_eq!(adoucir_le_vent(d), d);
        let mut s = Symptomes { soif: 1.0, ..Symptomes::default() };
        ajouter_la_grippe(1, &mut s);
        assert_eq!(s, Symptomes { soif: 1.0, ..Symptomes::default() });
        assert!(!soin_refuse(1, 1.0) && !epargne_par_le_feu([0; 3]));
        let mut m = MeteoJour { ciel: Ciel::Orage, ..MeteoJour::default() };
        calmer_le_ciel(&mut m);
        assert_eq!(m.ciel, Ciel::Orage);
    }

    #[test]
    fn chaque_geste_a_sa_carte() {
        use crate::domaine::cartes::carte;
        for g in [Geste::PrendreUneBraise, Geste::Bruler(Offrande::Soufre), Geste::Bruler(Offrande::Coeur), Geste::Bruler(Offrande::Braise)] {
            assert!(g.cartes().iter().all(|id| carte(id).is_some()));
        }
        // Les biomes et les distances des défis viennent de la table des cartes.
        assert_eq!(carte("disette").and_then(|c| c.defi(Voie::A)).map(|d| d.min as f32), Some(regles::DISETTE_VILLAGES));
    }
}
