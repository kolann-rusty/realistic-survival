//! Les effets et les défis des cartes de l'automne ; les règles sont dans `domaine::cartes_automne`, le
//! mode d'emploi dans `docs/lots/cartes-socle.md`.
//!
//! - Corps : les rhumatismes (mouillé, on mine moins vite et on ne court plus), le mal du noir (deux
//!   jours sans lumière), la brume (côté client, `brouillard`).
//! - Domaine : la moisissure (`moisir`, à l'ouverture d'un coffre), les grandes tempêtes (dates
//!   ajoutées à celles de `jeu::vent`), les rats (à l'aube, coffre par coffre).
//! - Fléaux : le mal du bois (`butin`), les pillards (une patrouille suivie seconde par seconde).
//! - Faveurs : `butin` (bêtes grasses, forêt généreuse), `saler` (bon sel), `reveler` (bon cap).
//!
//! Rien ne se calcule quand la carte n'est pas en jeu. L'état du monde vit en mémoire et s'écrit au tic
//! de l'Overworld (`etat::AUTOMNE`).

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::client::fog::{FogData, FogType};
use mod_api::{
    ClientHost, Compound, EntityPlaceEvent, EntityRef, Hand, Heightmap, Holder, Host, HostTransaction, ItemKey, ItemPlace, ItemResource,
    ItemStack, LevelRef, LightLayer, LivingRef, LootDrops, PlayerRef, ServerHost, SoundSource, SpawnReason, Tag, Text,
};

use crate::domaine::abri::{Cellule, LecteurBlocs};
use crate::domaine::ambiance::ticks_vers_heure;
use crate::domaine::cartes::{self as modele, CartesMonde, Evenement, Rang, Voie, objets};
use crate::domaine::cartes_automne::{self as regles, Case, Expose, Noir, Pas, Phare, Piece, Soir, Tronc};
use crate::domaine::conservation::{self, Vieilli};
use crate::domaine::corps::EtatCorps;
use crate::domaine::lieux::{self as geo, But};
use crate::domaine::meteo::Hasard;
use crate::domaine::retour::y_habite;
use crate::domaine::saisons::Saison;
use crate::domaine::{air, chauffage, elevage, meteo, saisons, vent};
use crate::jeu::bouilloire::{etat_texte, poser};
use crate::jeu::etat::{self, AUTOMNE, ContexteMonde, EtatAutomne, Garde, JOUEUR, MAX_POSES_PAR_CHUNK, NOIR, POSES, Pose, VENT};
use crate::jeu::lieux::{self, NETHER, Recherche, SURFACE};
use crate::jeu::nuit::lit_du_joueur;
use crate::jeu::{betes, cartes, eau, fraicheur, lecture, reserves, serveur, thermique};

/// Ce que donne une bûche malade.
pub const BOIS_VERMOULU: &str = "realistic_survival:worm_eaten_wood";

// ---------------------------------------------------------------- mémoire

/// Les coffres que les rats visitent à l'aube, et ce qu'ils y ont pris.
#[derive(Default)]
struct Ronde {
    /// Le coffre et la maison d'où on l'a vu.
    coffres: VecDeque<([i32; 3], [i32; 3])>,
    faits: HashSet<[i32; 3]>,
    /// Par maison : grains mangés, coffres touchés, un coffre et sa faute, coffres gardés par un chat.
    bilans: HashMap<[i32; 3], BilanDesRats>,
}

#[derive(Clone, Copy, Default)]
struct BilanDesRats {
    mange: u32,
    coffres: u32,
    exemple: Option<([i32; 3], Expose)>,
    gardes: u32,
}

/// Une patrouille en marche.
struct Patrouille {
    /// Celui dont c'est la maison : lui seul apprend où est le coffre forcé.
    joueur: u128,
    maison: [i32; 3],
    membres: Vec<u32>,
    depuis: i64,
    /// Par où ils sont venus, et repartent.
    vers: [f64; 3],
    fuite: Option<Fuite>,
}

struct Fuite {
    voleur: u32,
    bete: Option<u32>,
    butin: Vec<ItemStack>,
    depuis: i64,
    /// Où était le voleur à la dernière seconde : son butin y tombe.
    lieu: [f64; 3],
}

/// La construction que « Le bon cap » cherche.
struct Cap {
    saison: i64,
    ordre: Vec<usize>,
    rang: usize,
    recherche: Option<Recherche>,
}

#[derive(Default)]
struct Memoire {
    garde: Option<Garde<EtatAutomne>>,
    a_ecrire: bool,
    raides: HashSet<u128>,
    etuves: HashMap<u128, u32>,
    noirs: HashMap<u128, Noir>,
    /// Les joueurs que le mal du noir tient.
    dans_le_noir: HashSet<u128>,
    /// Secondes passées en haut pendant ce lever : jour, compte.
    aubes: HashMap<u128, (i64, u32)>,
    /// Les baies lumineuses qu'un joueur vient de planter.
    baies: Vec<(u128, [i32; 3])>,
    /// Ce qui a déjà été dit : joueur, sujet, date.
    dits: HashSet<(u128, &'static str, i64)>,
    /// Les bûches malades coupées il y a peu, pour reconnaître le reste du tronc.
    coupees: HashMap<[i32; 3], i64>,
    secondes_de_feu: u32,
    dernier_jour: Option<i64>,
    ronde: Ronde,
    patrouille: Option<Patrouille>,
    dates: Option<((u64, i64, i64), Vec<i64>)>,
    /// Les bêtes déjà affolées par la tempête du jour.
    betes: (i64, HashSet<u32>),
    cap: Option<Cap>,
    /// L'essai demandé par un opérateur (`rats`, `pillards`).
    demande: Option<&'static str>,
}

static MEMOIRE: LazyLock<Mutex<Memoire>> = LazyLock::new(|| Mutex::new(Memoire::default()));

/// Jamais un appel au jeu là-dedans : il pourrait rappeler le mod.
fn mem<T>(f: impl FnOnce(&mut Memoire) -> T) -> T {
    f(&mut etat::verrou(&MEMOIRE))
}

/// Vrai la première fois que ce sujet se dit à ce joueur pour cette date.
fn une_fois(uuid: u128, sujet: &'static str, date: i64) -> bool {
    mem(|m| {
        if m.dits.len() > 4096 {
            m.dits.clear();
        }
        m.dits.insert((uuid, sujet, date))
    })
}

fn ouverte(m: &CartesMonde, id: &str) -> bool {
    m.trouver(id).is_some_and(|c| c.ouverte())
}

fn heure() -> f32 {
    ticks_vers_heure(etat::monde().day_time)
}

fn jour() -> i64 {
    etat::monde().jour()
}

fn nombre(n: impl ToString) -> Text {
    Text::literal(n.to_string())
}

fn a_la_surface(h: &dyn Host, joueur: PlayerRef) -> bool {
    joueur.dimension(h).is_some_and(|d| d.to_string() == SURFACE)
}

fn creatif(h: &dyn Host, joueur: PlayerRef) -> bool {
    joueur.is_creative(h).unwrap_or(false)
}

fn vivant(h: &dyn Host, joueur: PlayerRef) -> bool {
    !joueur.is_spectator(h).unwrap_or(false) && joueur.entity().is_alive(h).unwrap_or(false)
}

fn ecart(a: [f64; 3], b: [i32; 3]) -> f64 {
    let d = [0, 1, 2].map(|k| a[k] - (f64::from(b[k]) + 0.5));
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

fn centre(p: [i32; 3]) -> [f64; 3] {
    p.map(|v| f64::from(v) + 0.5)
}

/// Les entités à moins de `r` blocs (`haut` en hauteur) de `p`.
fn entites_pres(h: &dyn Host, level: LevelRef, p: [i32; 3], r: f64, haut: f64) -> Vec<EntityRef> {
    let c = centre(p);
    level.entities_in(h, [c[0] - r, c[1] - haut, c[2] - r], [c[0] + r, c[1] + haut, c[2] + r]).unwrap_or_default()
}

fn espece(h: &dyn Host, e: EntityRef) -> String {
    e.kind(h).map(|k| k.id(h)).unwrap_or_default()
}

fn nom_du_bloc(h: &dyn Host, level: LevelRef, p: [i32; 3]) -> String {
    lecture::bloc_a(h, level, p).map(|b| b.nom.to_string()).unwrap_or_default()
}

/// La première hauteur libre d'une colonne de l'Overworld.
fn sol_en(h: &dyn ServerHost, x: i32, z: i32) -> Option<i32> {
    h.surface_heights(SURFACE, &[(x, z)], Heightmap::MotionBlocking).ok()?.first().copied().flatten()
}

// ---------------------------------------------------------------- état du monde

fn charger(h: &mut dyn ServerHost) {
    if mem(|m| m.garde.is_none())
        && let Some(g) = serveur::lire(h, &AUTOMNE, Holder::Level)
    {
        mem(|m| m.garde = Some(g));
    }
}

fn automne<T>(f: impl FnOnce(&EtatAutomne) -> T) -> Option<T> {
    mem(|m| m.garde.as_ref().filter(|g| g.inconnu.is_none()).map(|g| f(&g.val)))
}

/// Change l'état du monde ; il s'écrit au prochain passage du tic de l'Overworld.
fn changer(f: impl FnOnce(&mut EtatAutomne)) {
    mem(|m| {
        if let Some(g) = m.garde.as_mut().filter(|g| g.inconnu.is_none()) {
            f(&mut g.val);
            m.a_ecrire = true;
        }
    });
}

fn ecrire(h: &mut dyn ServerHost) {
    let a_ecrire = mem(|m| if std::mem::take(&mut m.a_ecrire) { m.garde.clone() } else { None });
    if let Some(g) = a_ecrire {
        serveur::ecrire(h, &AUTOMNE, Holder::Level, g);
    }
}

// ---------------------------------------------------------------- points d'entrée du socle

/// Une carte s'expose, commence, finit ou est conjurée.
pub fn evenement(h: &mut dyn ServerHost, e: &Evenement) {
    let id = match e {
        Evenement::Conjuree { id, .. } | Evenement::Finie { id, .. } => id.as_str(),
        _ => return,
    };
    match id {
        "bois" => {
            changer(|a| {
                a.brasier = None;
                a.pousses.clear();
            });
            mem(|m| m.coupees.clear());
        }
        "pillards" => {
            changer(|a| a.patrouille = None);
            disperser(h);
        }
        "rats" => mem(|m| m.ronde = Ronde::default()),
        _ => {}
    }
}

/// Une fois par seconde et par joueur.
pub fn seconde(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let Some(m) = cartes::monde().filter(|m| !m.en_jeu.is_empty()) else {
        // Cartes coupées ou main vide : la raideur et le mal du noir s'en vont avec elles.
        assouplir(h, joueur);
        mem(|m| m.dans_le_noir.remove(&joueur.uuid()));
        return;
    };
    if !vivant(h, joueur) {
        assouplir(h, joueur);
        return;
    }
    let present = |id: &str| m.trouver(id).is_some_and(|c| c.exposee);
    if present("rhumatismes") {
        rhumatismes(h, joueur);
        etuve(h, joueur, &m);
    } else {
        assouplir(h, joueur);
    }
    if present("noir") {
        noir(h, joueur);
        voir_l_aube(h, joueur, &m);
        eclairer_la_chambre(h, joueur);
    } else {
        mem(|m| m.dans_le_noir.remove(&joueur.uuid()));
    }
    let cinq = etat::game_time() / 20 % 5 == 0;
    if cinq && ouverte(&m, "brume") {
        phare(h, joueur);
    }
    if ouverte(&m, "tempetes") {
        annoncer_les_tempetes(h, joueur, &m);
    }
    if cinq && ouverte(&m, "rats") {
        chat_ramene(h, joueur);
    }
    if cartes::active("pillards") {
        cor_de_la_veille(h, joueur, &m);
    }
}

/// Une fois par seconde et par niveau chargé : seul l'Overworld a des cartes d'automne.
pub fn seconde_du_monde(h: &mut dyn ServerHost, ici: LevelRef) {
    let Some(m) = cartes::monde() else { return };
    let suivies = ["bois", "rats", "pillards", "boncap"];
    if h.level(SURFACE) != Some(ici) || !m.en_jeu.iter().any(|c| suivies.contains(&c.id.as_str())) {
        // Un jour passé sans la carte ne compte pas comme une aube à rattraper.
        if h.level(SURFACE) == Some(ici) {
            mem(|m| m.dernier_jour = None);
            ecrire(h);
        }
        return;
    }
    charger(h);
    essayer(h, ici);
    if ouverte(&m, "bois") {
        tenir_le_feu(h, ici, &m);
    }
    ronde_des_rats(h, ici);
    pillards(h, ici, &m);
    if m.faveur("boncap") == Some(true) {
        reveler(h, ici, &m);
    }
    ecrire(h);
}

/// Un joueur s'en va.
pub fn oublier(uuid: u128) {
    mem(|m| {
        m.raides.remove(&uuid);
        m.etuves.remove(&uuid);
        m.noirs.remove(&uuid);
        m.dans_le_noir.remove(&uuid);
        m.aubes.remove(&uuid);
        m.baies.retain(|(u, _)| *u != uuid);
    });
}

/// Le monde se ferme.
pub fn oublier_le_monde() {
    mem(|m| *m = Memoire::default());
}

// ---------------------------------------------------------------- les rhumatismes

const VITESSE_DE_MINAGE: &str = "minecraft:block_break_speed";

fn identifiant_raideur() -> Option<mod_api::Identifier> {
    mod_api::Identifier::from_parts(crate::MOD_ID, "rhumatismes").ok()
}

fn assouplir(h: &mut dyn ServerHost, joueur: PlayerRef) -> bool {
    if !mem(|m| m.raides.remove(&joueur.uuid())) {
        return false;
    }
    if let Some(id) = identifiant_raideur() {
        LivingRef::new(joueur.entity()).remove_attribute_modifier(h, VITESSE_DE_MINAGE, &id);
    }
    true
}

/// Mouillé au-delà de 40 %, le joueur mine moins vite et ne court plus, jusqu'au séchage.
fn rhumatismes(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let malus = (cartes::active_pour(uuid, "rhumatismes") && !creatif(h, joueur))
        .then(|| serveur::lire(h, &JOUEUR, Holder::Player(uuid)))
        .flatten()
        .and_then(|e| regles::raideur(e.mouillure, cartes::force("rhumatismes")));
    let Some(part) = malus else {
        if assouplir(h, joueur) && cartes::active_pour(uuid, "rhumatismes") {
            eau::dire(h, joueur, "automne_souple", vec![]);
        }
        return;
    };
    if let Some(id) = identifiant_raideur() {
        let m = mod_api::AttributeModifier::new(id, -f64::from(part), mod_api::AttributeOperation::AddMultipliedTotal);
        LivingRef::new(joueur.entity()).replace_attribute_modifier(h, VITESSE_DE_MINAGE, m, mod_api::ModifierLifetime::Transient);
    }
    // Relu à chaque tic par `serveur::maintenir`, remis à zéro à la seconde suivante.
    etat::modifier_memoire(uuid, |m| m.sprint_interdit = true);
    if mem(|m| m.raides.insert(uuid)) {
        // La première fois de la partie, dans la discussion, à relire.
        if une_fois(uuid, "raide", 0) {
            eau::ecrire(h, joueur, "automne_raide", vec![]);
        } else {
            eau::dire(h, joueur, "automne_raide", vec![]);
        }
    }
}

/// L'étuve : dix minutes d'affilée au Nether sans coup de chaleur, ou un bain en grotte de soufre.
fn etuve(h: &mut dyn ServerHost, joueur: PlayerRef, m: &CartesMonde) {
    if !ouverte(m, "rhumatismes") {
        return;
    }
    let uuid = joueur.uuid();
    let au_nether = joueur.dimension(h).is_some_and(|d| d.to_string() == NETHER);
    let avant = mem(|m| m.etuves.get(&uuid).copied().unwrap_or(0));
    if au_nether || avant > 0 {
        let r = etat::reglages();
        let brulant = serveur::lire(h, &JOUEUR, Holder::Player(uuid))
            .is_some_and(|e| matches!(e.etat_corps(&r), EtatCorps::CoupDeChaleur | EtatCorps::MortChaud));
        let s = regles::etuve(avant, au_nether, brulant);
        mem(|m| if s == 0 { m.etuves.remove(&uuid) } else { m.etuves.insert(uuid, s) });
        if s == 0 || s % 5 == 0 {
            cartes::poser_le_progres(h, joueur, "rhumatismes", Voie::A, s);
        }
        if s == 0 && au_nether && avant >= 30 && !conjuree_pour(m, uuid, "rhumatismes") {
            eau::dire(h, joueur, "automne_etuve_perdue", vec![]);
        }
    }
    if joueur.entity().is_in_water(h).unwrap_or(false) && lieux::pres_du_lieu(h, joueur, "rhumatismes", Voie::B) == Some(0.0) {
        cartes::avancer(h, joueur, "rhumatismes", Voie::B, 1);
    }
}

/// Ce joueur a-t-il déjà conjuré cette épreuve du corps, une fois la carte commencée ?
fn conjuree_pour(m: &CartesMonde, uuid: u128, id: &str) -> bool {
    m.trouver(id).is_some_and(|c| c.commencee) && !cartes::active_pour(uuid, id)
}

// ---------------------------------------------------------------- le mal du noir

/// Ce que le jour a donné à un joueur, lu une fois ; `None` si sa pièce jointe ne se lit pas.
fn noir_de(h: &mut dyn ServerHost, uuid: u128) -> Option<Noir> {
    mem(|m| m.noirs.get(&uuid).copied()).or_else(|| serveur::lire_garde(h, &NOIR, Holder::Player(uuid)))
}

/// Une aube ou un mât compte une fois par jour : la date s'écrit aussitôt, pour qu'une reconnexion ne l'efface pas.
fn compter_ce_jour(h: &mut dyn ServerHost, uuid: u128, compter: fn(&mut Noir, i64) -> bool) -> bool {
    let Some(mut n) = noir_de(h, uuid) else { return false };
    if !compter(&mut n, jour()) {
        return false;
    }
    mem(|m| m.noirs.insert(uuid, n));
    serveur::ecrire_garde(h, &NOIR, Holder::Player(uuid), n);
    true
}

/// Compte la lumière du jour reçue ; deux jours sombres de suite fatiguent.
fn noir(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    if !cartes::active_pour(uuid, "noir") || creatif(h, joueur) || serveur::en_arrivee(uuid) {
        mem(|m| m.dans_le_noir.remove(&uuid));
        return;
    }
    let voulue = regles::lumiere_voulue(cartes::force("noir"));
    let a_la_lumiere = regles::plein_jour(heure()) && a_la_surface(h, joueur) && lumiere_a_la_tete(h, joueur) >= regles::LUMIERE_DU_JOUR;
    let Some(mut n) = noir_de(h, uuid) else { return };
    let avant = n;
    n.seconde(jour(), a_la_lumiere, voulue);
    mem(|m| m.noirs.insert(uuid, n));
    if n.jour != avant.jour || n.presence % 10 == 0 {
        serveur::ecrire_garde(h, &NOIR, Holder::Player(uuid), n);
    }
    let atteint = n.atteint(voulue);
    let deja = mem(|m| if atteint { !m.dans_le_noir.insert(uuid) } else { m.dans_le_noir.remove(&uuid) });
    let minutes = || vec![nombre(voulue / 60)];
    match (atteint, deja) {
        (true, false) => eau::ecrire(h, joueur, "automne_noir", minutes()),
        (false, true) => eau::ecrire(h, joueur, "automne_noir_passe", vec![]),
        // Un premier jour sombre finit : le dire avant qu'il ne coûte.
        (false, false) if n.lumiere < voulue && heure() >= 15.0 && heure() < 17.0 && une_fois(uuid, "noir", n.jour) => {
            eau::ecrire(h, joueur, "automne_noir_avis", minutes());
        }
        _ => {}
    }
    if atteint {
        serveur::effet_visible(h, LivingRef::new(joueur.entity()), "minecraft:mining_fatigue", 0, 60);
    }
}

fn lumiere_a_la_tete(h: &dyn Host, joueur: PlayerRef) -> i32 {
    let (Some(level), Some(p)) = (joueur.level(h), joueur.entity().block_position(h)) else { return 0 };
    level.brightness(h, LightLayer::Sky, [p[0], p[1] + 1, p[2]]).unwrap_or(0)
}

/// Ce joueur est-il atteint de cette épreuve du corps ? `None` : elle n'a pas d'état.
pub fn atteint(uuid: u128, id: &str) -> Option<bool> {
    match id {
        "noir" => Some(sans_bonus(uuid)),
        "rhumatismes" => Some(mem(|m| m.raides.contains(&uuid))),
        _ => None,
    }
}

/// Le mal du noir retire à ce joueur les bonus de repas et de sommeil. Lu par les nuits et les repas.
pub fn sans_bonus(uuid: u128) -> bool {
    mem(|m| m.dans_le_noir.contains(&uuid))
}

/// Au-dessus de Y 200, à ciel ouvert, pendant le lever du soleil : une aube.
fn voir_l_aube(h: &mut dyn ServerHost, joueur: PlayerRef, m: &CartesMonde) {
    if !ouverte(m, "noir") || !regles::aube(heure()) || !a_la_surface(h, joueur) {
        return;
    }
    let (Some(level), Some(p)) = (joueur.level(h), joueur.entity().block_position(h)) else { return };
    if p[1] < regles::HAUTEUR_DE_L_AUBE || !level.can_see_sky(h, [p[0], p[1] + 1, p[2]]).unwrap_or(false) {
        return;
    }
    let (uuid, jour) = (joueur.uuid(), jour());
    let s = mem(|m| {
        let a = m.aubes.entry(uuid).or_insert((jour, 0));
        *a = if a.0 == jour { (jour, a.1.saturating_add(1)) } else { (jour, 1) };
        a.1
    });
    if s == regles::SECONDES_D_AUBE && compter_ce_jour(h, uuid, Noir::compter_l_aube) {
        cartes::avancer(h, joueur, "noir", Voie::A, 1);
    }
}

const LIANE: &str = "minecraft:cave_vines";

/// « Au-dessus des nuages », l'autre voie : les baies plantées autour de son lit. Une liane plantée luit
/// aussitôt ; toutes celles qui luisent à huit blocs du lit comptent.
fn eclairer_la_chambre(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let plantees: Vec<[i32; 3]> = mem(|m| m.baies.extract_if(.., |(u, _)| *u == uuid).map(|(_, p)| p).collect());
    if plantees.is_empty() {
        return;
    }
    let (Some(level), Some(objectif)) = (joueur.level(h).filter(|l| h.level(SURFACE) == Some(*l)), objectif_du_noir()) else { return };
    let lit = crate::jeu::nuit::lit_du_joueur(h, joueur);
    let Some(lit) = lit.filter(|l| plantees.iter().any(|p| regles::dans_la_chambre(*l, *p))) else {
        eau::dire(h, joueur, "automne_baies_loin", vec![nombre(regles::BAIES_PRES_DU_LIT)]);
        return;
    };
    for p in plantees.into_iter().filter(|p| regles::dans_la_chambre(lit, *p)) {
        if let Some(t) = etat_texte(h, level, p).filter(|t| t.split('[').next() == Some(LIANE) && t.contains("berries=false")) {
            poser(h, level, p, &t.replace("berries=false", "berries=true"));
        }
    }
    let r = regles::BAIES_PRES_DU_LIT;
    let mut n = 0;
    for dx in -r..=r {
        for dy in -r..=r {
            for dz in -r..=r {
                let p = [lit[0] + dx, lit[1] + dy, lit[2] + dz];
                let luit = regles::dans_la_chambre(lit, p)
                    && nom_du_bloc(h, level, p).starts_with(LIANE)
                    && etat_texte(h, level, p).is_some_and(|t| t.contains("berries=true"));
                n += u32::from(luit);
            }
        }
    }
    cartes::poser_le_progres(h, joueur, "noir", Voie::B, n);
    if n < objectif {
        eau::dire(h, joueur, "automne_baies", vec![nombre(n), nombre(objectif)]);
    }
}

fn objectif_du_noir() -> Option<u32> {
    let m = cartes::monde()?;
    let c = m.trouver("noir").filter(|c| c.ouverte())?;
    Some(c.carte()?.defi(Voie::B)?.objectif(c.rang()))
}

// ---------------------------------------------------------------- la brume

/// Brume affichée (0 à 1) et vue qu'elle laisse, en bits de `f32` : lues par les hooks de dessin.
static BRUME: AtomicU32 = AtomicU32::new(0);
static VUE: AtomicU32 = AtomicU32::new(0);
static TIC: AtomicU32 = AtomicU32::new(0);
static LANTERNE: AtomicU32 = AtomicU32::new(0);
/// Pas d'un tic : la brume tombe et se lève en cinq secondes.
const PAS: f32 = 0.01;

fn lire_f32(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

/// Chaque tic du client : l'épaisseur de la brume chez le joueur, d'après l'heure et le vent reçus.
pub fn tic_client(h: &mut dyn ClientHost) {
    let actuelle = lire_f32(&BRUME);
    let active = cartes::active_client("brume");
    if !active && actuelle <= 0.0 {
        return;
    }
    let v = etat::vue_client();
    use crate::domaine::saisons::Famille;
    let dehors = v.pret && !v.sous_terre && !matches!(v.famille, Famille::Nether | Famille::End);
    let voulue = if active && dehors {
        let heure = ticks_vers_heure(crate::jeu::client::jour_client(h));
        // Le vent reçu du serveur, celui du dehors même quand le joueur est à couvert.
        regles::epaisseur(heure, crate::jeu::vent::vent_du_hud(v.etat.vent))
    } else {
        0.0
    };
    if TIC.fetch_add(1, Ordering::Relaxed).is_multiple_of(20) {
        LANTERNE.store(u32::from(voulue > 0.0 && lanterne_proche(h)), Ordering::Relaxed);
    }
    let force = cartes::vue_client().0.trouver("brume").map_or(1.0, |c| Rang::de(c.conjurations).force());
    let cible = regles::vue_dans_la_brume(force, LANTERNE.load(Ordering::Relaxed) != 0);
    let vue = lire_f32(&VUE);
    let vue = if vue <= 0.0 { cible } else { vue + (cible - vue).clamp(-1.0, 1.0) };
    VUE.store(vue.to_bits(), Ordering::Relaxed);
    BRUME.store((actuelle + (voulue - actuelle).clamp(-PAS, PAS)).clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
}

/// Une lanterne posée à moins de huit blocs du joueur (2 601 cases lues par seconde, sous la brume).
fn lanterne_proche(h: &dyn ClientHost) -> bool {
    let Some(j) = h.local_player() else { return false };
    let (Some(level), Some(p)) = (j.level(h), j.entity().block_position(h)) else { return false };
    let r = regles::PORTEE_DES_LANTERNES;
    (-r..=r).any(|dx| {
        (-4..=4).any(|dy| {
            (-r..=r).any(|dz| {
                lecture::bloc_a(h, level, [p[0] + dx, p[1] + dy, p[2] + dz])
                    .is_some_and(|b| b.nom.ends_with("lantern") || (b.nom.ends_with("campfire") && b.allume))
            })
        })
    })
}

/// Hook `render_fog` : on ne voit plus à 32 blocs.
pub fn brouillard(sorte: FogType, fog: &mut FogData) {
    let e = lire_f32(&BRUME);
    if e <= 0.0 || sorte != FogType::Atmospheric {
        return;
    }
    let vue = lire_f32(&VUE);
    let fin = |v: f32| regles::fin_du_brouillard(v, vue, e);
    // Le voile commence près du joueur : un mur net à 32 blocs ne ressemble pas à de la brume.
    let debut = |v: f32, fin: f32| if v.is_finite() { v + (v.min(fin * 0.1) - v) * e } else { v };
    fog.environmental_end = fin(fog.environmental_end);
    fog.environmental_start = debut(fog.environmental_start, fog.environmental_end);
    fog.render_distance_end = fin(fog.render_distance_end);
    fog.render_distance_start = debut(fog.render_distance_start, fog.render_distance_end);
    fog.sky_end = fin(fog.sky_end);
    fog.cloud_end = fin(fog.cloud_end);
}

/// Ce que la brume cache du soleil, de la lune et des étoiles : ils ne guident plus.
pub fn voile_du_ciel() -> f32 {
    lire_f32(&BRUME)
}

/// Le client quitte le monde.
pub fn oublier_client() {
    for a in [&BRUME, &VUE, &TIC, &LANTERNE] {
        a.store(0, Ordering::Relaxed);
    }
}

/// Un feu au-dessus de Y 100, visible de chez soi : le joueur est à côté quand il se juge.
fn phare(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let (Some(level), Some(p)) = (joueur.level(h), joueur.entity().block_position(h)) else { return };
    if p[1] < regles::HAUTEUR_DU_PHARE - 10 || !a_la_surface(h, joueur) {
        return;
    }
    let Some(maison) = cartes::maison(h, joueur) else { return };
    let mut feux: Vec<[i32; 3]> = Vec::new();
    for dx in -5..=5 {
        for dy in -3..=4 {
            for dz in -5..=5 {
                let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                if lecture::bloc_a(h, level, q).is_some_and(|b| est_un_feu(&b.nom, b.allume)) {
                    feux.push(q);
                }
            }
        }
    }
    let Some(feu) = feux.into_iter().max_by_key(|q| q[1]) else { return };
    let distance = geo::distance(maison, feu);
    // Vu du sol de la maison, à ciel ouvert : son toit ne cache pas le phare.
    let sol = sol_en(h, maison[0], maison[2]);
    let vue = sol.is_some_and(|y| {
        let yeux = [f64::from(maison[0]) + 0.5, f64::from(y) + 1.6, f64::from(maison[2]) + 0.5];
        level.line_of_sight(h, yeux, [f64::from(feu[0]) + 0.5, f64::from(feu[1]) + 1.2, f64::from(feu[2]) + 0.5]) == Some(true)
    });
    let verdict = regles::phare(feu[1], sol.unwrap_or(maison[1]), distance, vue);
    let cle = match verdict {
        Phare::Bon => {
            cartes::avancer(h, joueur, "brume", Voie::B, 1);
            return;
        }
        Phare::TropBas => "automne_phare_bas",
        Phare::TropLoin => "automne_phare_loin",
        Phare::Cache => "automne_phare_cache",
    };
    if !cartes::monde().is_some_and(|m| conjuree_pour(&m, uuid, "brume")) {
        eau::dire(h, joueur, cle, vec![]);
    }
}

fn est_un_feu(nom: &str, allume: bool) -> bool {
    match nom {
        "minecraft:fire" | "minecraft:soul_fire" => true,
        _ => est_un_feu_de_camp(nom) && allume,
    }
}

fn est_un_feu_de_camp(nom: &str) -> bool {
    matches!(nom, "minecraft:campfire" | "minecraft:soul_campfire")
}

// ---------------------------------------------------------------- les grandes tempêtes

/// Les dates tirées pour la carte en jeu, gardées tant qu'elle ne change pas.
fn dates(m: &CartesMonde, w: &ContexteMonde) -> Vec<i64> {
    let Some(c) = m.trouver("tempetes") else { return Vec::new() };
    let cle = (w.graine, c.debut, c.fin);
    if let Some(d) = mem(|m| m.dates.as_ref().filter(|(k, _)| *k == cle).map(|(_, d)| d.clone())) {
        return d;
    }
    let jps = etat::reglages().jours_par_saison;
    let date = |j: i64| saisons::date(j, 0.0, jps);
    let pluvieux = |j: i64| meteo::du_jour(w.graine, &date(j), &date(j.saturating_add(1))).ciel.pleut();
    let d = regles::dates_des_tempetes(w.graine, c.debut, c.fin, &pluvieux);
    mem(|m| m.dates = Some((cle, d.clone())));
    d
}

/// La grande tempête d'aujourd'hui, à la place de celle que `jeu::vent` tire chaque jour.
pub fn tempete_du_jour(w: &ContexteMonde) -> Option<vent::Tempete> {
    let m = cartes::monde()?;
    if !m.trouver("tempetes").is_some_and(|c| c.en_cours()) {
        return None;
    }
    let jour = w.jour();
    dates(&m, w).contains(&jour).then(|| regles::grande_tempete(w.graine, jour, cartes::force("tempetes")))
}

/// Deux jours avant, la veille et le matin même.
fn annoncer_les_tempetes(h: &mut dyn ServerHost, joueur: PlayerRef, m: &CartesMonde) {
    let w = etat::monde();
    let jour = w.jour();
    let force = cartes::force("tempetes");
    for d in dates(m, &w) {
        let reste = d - jour;
        if !(0..=regles::ANNONCE).contains(&reste) {
            continue;
        }
        let t = regles::grande_tempete(w.graine, d, force);
        if reste == 0 && w.fraction_jour() >= t.fin {
            continue;
        }
        if une_fois(joueur.uuid(), "tempete", d * 4 + reste) {
            let cle = ["automne_tempete_ce_jour", "automne_tempete_demain", "automne_tempete_deux_jours"][reste as usize];
            eau::ecrire(h, joueur, cle, vec![crate::jeu::format::nombre_texte(t.pic, 0)]);
            if reste == 0 {
                eau::son(h, joueur, "minecraft:entity.breeze.whirl");
            }
        }
    }
}

/// Le stress que la tempête du jour donne à cette bête, une fois : dehors, sans mur au vent, elle
/// s'affole.
pub fn stress_de_la_tempete(h: &mut dyn ServerHost, level: LevelRef, id: u32, p: [i32; 3], d_elevage: bool) -> f32 {
    if !d_elevage || !cartes::active("tempetes") || h.level(SURFACE) != Some(level) {
        return 0.0;
    }
    let w = etat::monde();
    let Some(t) = tempete_du_jour(&w).filter(|_| etat::reglages().vent_souffle()) else { return 0.0 };
    if vent::vent_de_tempete(&t, w.fraction_jour()) < vent::SEUIL_KMH {
        return 0.0;
    }
    let jour = w.jour();
    if mem(|m| m.betes.0 == jour && m.betes.1.contains(&id)) {
        return 0.0;
    }
    let (d, meteo_jour) = serveur::date_et_meteo(&w, &etat::reglages());
    let colonnes = vent::colonnes_au_vent(centre(p), vent::cap_du_jour(d.saison, &meteo_jour));
    let dehors = h.surface_heights(SURFACE, &colonnes, Heightmap::MotionBlocking).is_ok_and(|l| vent::a_decouvert(p[1], &l));
    if !dehors {
        return 0.0;
    }
    mem(|m| {
        if m.betes.0 != jour {
            m.betes = (jour, HashSet::new());
        }
        m.betes.1.insert(id);
    });
    for j in level.online_players(h).unwrap_or_default() {
        if j.entity().position(h).is_some_and(|q| ecart(q, p) <= 64.0) && une_fois(j.uuid(), "betes", jour) {
            eau::ecrire(h, j, "automne_betes_affolees", vec![]);
        }
    }
    regles::STRESS_D_UNE_TEMPETE * cartes::force("tempetes")
}

/// Le mât : une bannière plantée sur un sommet, au-dessus de Y 160, par un vent de 60 km/h ou plus ; une
/// par jour au plus.
fn planter_le_mat(h: &mut dyn ServerHost, joueur: PlayerRef, pos: [i32; 3]) {
    if !cartes::monde().is_some_and(|m| ouverte(&m, "tempetes")) || !a_la_surface(h, joueur) {
        return;
    }
    let sommet = lieux::pres_du_lieu(h, joueur, "tempetes", Voie::A).is_some_and(|d| d <= 48.0);
    if pos[1] <= regles::HAUTEUR_DU_MAT || !sommet {
        // Une bannière posée chez soi n'est pas un essai manqué : on ne parle qu'en altitude.
        if pos[1] > 120 {
            eau::dire(h, joueur, "automne_mat_bas", vec![]);
        }
        return;
    }
    let kmh = serveur::lire(h, &VENT, Holder::Player(joueur.uuid())).map_or(0.0, |v| v.kmh);
    if kmh < regles::VENT_DU_MAT {
        eau::dire(h, joueur, "automne_mat_calme", vec![crate::jeu::format::nombre_texte(kmh, 0)]);
        return;
    }
    if !compter_ce_jour(h, joueur.uuid(), Noir::compter_le_mat) {
        eau::dire(h, joueur, "automne_mat_demain", vec![]);
        return;
    }
    cartes::avancer(h, joueur, "tempetes", Voie::A, 1);
}

// ---------------------------------------------------------------- la moisissure

/// Cases d'air lues autour d'un coffre pour savoir s'il est dans une pièce.
const LIMITE_PIECE: usize = 900;

fn piece_du_coffre(h: &dyn Host, level: LevelRef, coffre: [i32; 3]) -> Piece {
    let monde = lecture::LecteurMonde { host: h, level };
    regles::piece_du_coffre(coffre, LIMITE_PIECE, &mut |p| match monde.cellule(p) {
        Cellule::Ciel => Case::Ciel,
        Cellule::Air => Case::Air,
        Cellule::Paroi { .. } if air::est_grille(court(&nom_du_bloc(h, level, p))) => Case::Grille,
        Cellule::Paroi { .. } => Case::Paroi,
    })
}

fn court(nom: &str) -> &str {
    nom.rsplit(':').next().unwrap_or(nom)
}

/// Un coffre s'ouvre ou se ferme : le grain, le pain et la farine d'une pièce mal aérée ont vieilli deux
/// fois plus vite depuis la dernière fois. À appeler avant la passe de fraîcheur, qui compte le temps
/// ordinaire ; `t` : la température du coffre.
pub fn moisir(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, coffre: [i32; 3], places: &[ItemPlace], maintenant: i64, t: f32) {
    if !cartes::active("moisissure") || h.level(SURFACE) != Some(level) {
        return;
    }
    let grains: Vec<(usize, ItemStack, String)> = places
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let s = p.stack(h)?;
            let id = s.item().id(h).to_string();
            regles::est_du_grain(&id).then_some((i, s, id))
        })
        .collect();
    if grains.is_empty() {
        return;
    }
    let piece = piece_du_coffre(h, level, coffre);
    let air = regles::AUTOUR.iter().find_map(|d| thermique::air_suivi(SURFACE, [coffre[0] + d[0], coffre[1] + d[1], coffre[2] + d[2]]));
    if !regles::mal_aeree(piece, air) {
        return;
    }
    let debut = cartes::monde().and_then(|m| m.trouver("moisissure").map(|c| c.debut)).unwrap_or(0).saturating_mul(24_000);
    let k = regles::vitesse_de_la_moisissure(cartes::force("moisissure"));
    for (i, s, id) in grains {
        let Some(m) = fraicheur::lu(&s) else { continue };
        let lieu = conservation::Lieu::conteneur(conservation::temperature_du_passage(m.t, t));
        let apres = conservation::vieillir(&id, m.etat(), maintenant.saturating_sub(m.vu), lieu).map_or(m.age, |v| v.age);
        // La passe ordinaire ne note rien en deçà : la moisissure se compterait deux fois.
        if apres - m.age < conservation::ECART_REECRITURE {
            continue;
        }
        let plus = (apres - conservation::age_au_debut(&id, m.etat(), m.vu, maintenant, debut, lieu)) * (k - 1.0);
        if plus > 0.0
            && let Some(n) = fraicheur::marque(&s, &fraicheur::Marque { age: conservation::age_lu(m.age + plus), ..m })
        {
            eau::remplacer(h, &places[i], n);
        }
    }
    if une_fois(joueur.uuid(), "moisi", jour()) {
        let sans_grille = piece == Piece::Close { grille: false };
        eau::ecrire(h, joueur, if sans_grille { "automne_moisi_grille" } else { "automne_moisi_air" }, vec![]);
    }
}

// ---------------------------------------------------------------- les rats

/// Autour de la maison, en blocs : à plat et en hauteur.
const RAYON_DES_RATS: i32 = 24;
const HAUTEUR_DES_RATS: i32 = 16;
/// Coffres visités par seconde.
const COFFRES_PAR_SECONDE: usize = 2;

/// La maison d'un joueur, si son lit est tout près : les rats et les pillards n'en visent pas d'autre. Une boussole
/// reliée à la magnétite d'un autre joueur ne les envoie donc pas chez lui.
fn chez_lui(h: &dyn ServerHost, joueur: PlayerRef) -> Option<[i32; 3]> {
    cartes::maison(h, joueur).filter(|m| y_habite(lit_du_joueur(h, joueur), *m))
}

/// À l'aube, une fois : les coffres proches de la maison des joueurs présents ; puis deux par seconde.
fn ronde_des_rats(h: &mut dyn ServerHost, ici: LevelRef) {
    let jour = jour();
    let avant = mem(|m| m.dernier_jour.replace(jour));
    if !cartes::active("rats") {
        return;
    }
    if avant.is_some_and(|a| a < jour && jour - a <= 2) {
        passer_la_nuit_des_rats(h, ici);
    }
    for _ in 0..COFFRES_PAR_SECONDE {
        let Some((coffre, maison)) = mem(|m| m.ronde.coffres.pop_front()) else { return };
        visiter(h, ici, coffre, maison);
        if mem(|m| m.ronde.coffres.is_empty()) {
            dire_le_bilan_des_rats(h, ici);
            return;
        }
    }
}

fn passer_la_nuit_des_rats(h: &mut dyn ServerHost, ici: LevelRef) -> usize {
    let mut maisons: Vec<[i32; 3]> = Vec::new();
    for j in ici.online_players(h).unwrap_or_default() {
        if let Some(m) = chez_lui(h, j).filter(|m| maisons.iter().all(|a| geo::distance(*a, *m) > 48.0)) {
            maisons.push(m);
        }
    }
    let mut coffres = VecDeque::new();
    for m in maisons {
        coffres.extend(coffres_pres(h, ici, m, RAYON_DES_RATS, HAUTEUR_DES_RATS).into_iter().map(|c| (c, m)));
    }
    let n = coffres.len();
    mem(|m| m.ronde = Ronde { coffres, ..Ronde::default() });
    n
}

/// Les coffres des chunks chargés autour de `p`, du plus proche au plus lointain ; ni les tonneaux, que
/// les rats ne percent pas, ni un coffre dont le butin n'a jamais été ouvert.
fn coffres_pres(h: &dyn Host, level: LevelRef, p: [i32; 3], r: i32, haut: i32) -> Vec<[i32; 3]> {
    let bas = [p[0] - r, p[1] - haut, p[2] - r];
    let mut l: Vec<[i32; 3]> = level
        .block_entities(h, bas, [p[0] + r, p[1] + haut, p[2] + r])
        .unwrap_or_default()
        .into_iter()
        .filter(|b| b.id.ends_with("chest") && !b.id.ends_with("ender_chest"))
        .map(|b| b.pos)
        .filter(|q| !h.block_entity(level, *q).and_then(|e| e.data(h)).is_some_and(|d| d.contains_key(&"LootTable".into())))
        .collect();
    l.sort_by(|a, b| ecart(centre(*a), p).total_cmp(&ecart(centre(*b), p)).then(a.cmp(b)));
    l
}

/// Le contenu d'un coffre : ses emplacements garnis. Un grand coffre rend ses deux moitiés.
fn contenu(h: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> (usize, Vec<(ItemPlace, ItemStack, String)>) {
    let Some(taille) = level.capability(h, &mod_api::ITEMS, pos, None).map(|c| c.size(h)) else { return (0, Vec::new()) };
    let l = (0..taille.min(128))
        .filter_map(|slot| {
            let place = ItemPlace::BlockEntity { level, pos, side: None, slot };
            let s = place.stack(h)?;
            let id = s.item().id(h).to_string();
            Some((place, s, id))
        })
        .collect();
    (taille, l)
}

/// Retire jusqu'à `n` objets de ces piles, les plus grosses d'abord ; rend ce qui a été pris.
fn prelever(h: &mut dyn ServerHost, mut piles: Vec<(ItemPlace, ItemStack, String)>, n: u32) -> Vec<ItemStack> {
    piles.sort_by_key(|p| std::cmp::Reverse(p.1.count()));
    let mut reste = n;
    let mut pris = Vec::new();
    for (place, s, _) in piles {
        if reste == 0 {
            break;
        }
        let k = s.count().min(reste);
        let r = ItemResource::of(&s);
        let ok = h.transaction(|h, tx| if place.extract(h, tx, &r, k) == k { Ok(()) } else { Err(()) }).is_ok();
        let mut part = s;
        if ok && part.set_count(k).is_ok() {
            reste -= k;
            pris.push(part);
        }
    }
    pris
}

fn visiter(h: &mut dyn ServerHost, ici: LevelRef, coffre: [i32; 3], maison: [i32; 3]) {
    if !mem(|m| m.ronde.faits.insert(coffre)) || !ici.is_loaded(h, coffre) {
        return;
    }
    let (taille, piles) = contenu(h, ici, coffre);
    let voisines = [[1, 0], [-1, 0], [0, 1], [0, -1]].map(|[x, z]| [coffre[0] + x, coffre[1], coffre[2] + z]);
    let mut moities = vec![coffre];
    if taille > 27 {
        // L'autre moitié d'un grand coffre : même contenu, à ne pas visiter deux fois.
        for v in voisines {
            if nom_du_bloc(h, ici, v).ends_with("chest") {
                mem(|m| m.ronde.faits.insert(v));
                moities.push(v);
            }
        }
    }
    let grains: Vec<_> = piles.into_iter().filter(|p| regles::est_du_grain(&p.2)).collect();
    let total: u32 = grains.iter().map(|p| p.1.count()).sum();
    let mange = regles::part_des_rats(total, cartes::force("rats"));
    if mange == 0 {
        return;
    }
    let sous = |c: [i32; 3]| nom_du_bloc(h, ici, [c[0], c[1] - 1, c[2]]);
    let sol = moities.iter().map(|c| sous(*c)).find(|s| regles::sol_de_terre(s)).unwrap_or_else(|| sous(coffre));
    let piece = if regles::sol_de_terre(&sol) { Piece::Ouverte } else { piece_du_coffre(h, ici, coffre) };
    let Some(faute) = regles::expose_aux_rats(&sol, piece) else { return };
    let garde = entites_pres(h, ici, coffre, regles::GARDE_DU_CHAT, 8.0)
        .into_iter()
        .any(|e| espece(h, e) == "minecraft:cat" && LivingRef::new(e).is_tamed(h).unwrap_or(false));
    let pris: u32 = if garde { 0 } else { prelever(h, grains, mange).iter().map(ItemStack::count).sum() };
    mem(|m| {
        let b = m.ronde.bilans.entry(maison).or_default();
        if garde {
            b.gardes += 1;
        } else if pris > 0 {
            b.mange += pris;
            b.coffres += 1;
            b.exemple.get_or_insert((coffre, faute));
        }
    });
}

fn dire_le_bilan_des_rats(h: &mut dyn ServerHost, ici: LevelRef) {
    let bilans = mem(|m| std::mem::take(&mut m.ronde.bilans));
    for j in ici.online_players(h).unwrap_or_default() {
        let Some(b) = chez_lui(h, j).and_then(|m| bilans.iter().find(|(a, _)| geo::distance(**a, m) <= 48.0).map(|(_, b)| *b)) else {
            continue;
        };
        if let Some((p, faute)) = b.exemple {
            let cle = match faute {
                Expose::SolDeTerre => "automne_rats_terre",
                Expose::SansPorte => "automne_rats_porte",
            };
            let lieu = Text::literal(format!("{} {} {}", p[0], p[1], p[2]));
            eau::ecrire(h, j, cle, vec![nombre(b.mange), nombre(b.coffres), lieu]);
        } else if b.gardes > 0 {
            eau::ecrire(h, j, "automne_rats_chat", vec![]);
        }
    }
    let (n, c) = bilans.values().fold((0, 0), |s, b| (s.0 + b.mange, s.1 + b.coffres));
    if n > 0 {
        serveur::journal(&format!("rats : {n} grains mangés dans {c} coffres"));
    }
}

/// L'étiquette d'un chat apprivoisé près d'un village, à ramener chez soi.
const CHAT_DU_VILLAGE: &str = "realistic_survival.chat_du_village";

/// Hook `entity_tame` : un chat vient d'accorder sa confiance.
pub fn apprivoise(h: &mut dyn ServerHost, entite: u32, espece: &str, maitre: Option<u128>) {
    if espece != "minecraft:cat" || !cartes::monde().is_some_and(|m| ouverte(&m, "rats")) {
        return;
    }
    let Some(joueur) = maitre.and_then(|u| h.player(u)) else { return };
    let pres = |v: Voie| lieux::pres_du_lieu(h, joueur, "rats", v).is_some_and(|d| d <= 48.0);
    let (village, cabane) = (pres(Voie::A), pres(Voie::B));
    if cabane {
        cartes::avancer(h, joueur, "rats", Voie::B, 1);
    } else if village {
        if let Some(e) = h.entity(entite) {
            e.add_tag(h, CHAT_DU_VILLAGE);
        }
        eau::ecrire(h, joueur, "automne_chat_village", vec![]);
    }
}

/// Le chat du village est arrivé, vivant, à moins de 32 blocs de la maison.
fn chat_ramene(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let (Some(level), Some(p), Some(maison)) = (joueur.level(h), joueur.entity().block_position(h), cartes::maison(h, joueur)) else {
        return;
    };
    if !a_la_surface(h, joueur) || geo::distance(p, maison) > cartes::RAYON_DE_LA_MAISON {
        return;
    }
    for e in entites_pres(h, level, maison, f64::from(cartes::RAYON_DE_LA_MAISON), 24.0) {
        let a_lui = || LivingRef::new(e).owner(h) == Some(joueur.uuid());
        if espece(h, e) == "minecraft:cat" && a_lui() && e.tags(h).is_some_and(|t| t.iter().any(|t| t == CHAT_DU_VILLAGE)) {
            e.remove_tag(h, CHAT_DU_VILLAGE);
            cartes::avancer(h, joueur, "rats", Voie::A, 1);
        }
    }
}

// ---------------------------------------------------------------- blocs posés

/// Hook `entity_place` : retient la bûche ou le champignon qu'un joueur pose (une bûche posée reste
/// saine), et juge la bannière du mât.
pub fn pose(h: &mut dyn ServerHost, event: &EntityPlaceEvent) {
    if !cartes::actif() {
        return;
    }
    let nom = lecture::info(h, event.state).nom;
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    if nom.ends_with("_banner") {
        if let Some(j) = event.placer.and_then(|e| e.uuid(h)).and_then(|u| h.player(u)) {
            planter_le_mat(h, j, pos);
        }
        return;
    }
    if &*nom == LIANE {
        // Comptée à la seconde qui vient, une fois le bloc en place.
        if cartes::monde().is_some_and(|m| ouverte(&m, "noir"))
            && let Some(uuid) = event.placer.and_then(|e| e.uuid(h)).filter(|u| h.player(*u).is_some())
        {
            mem(|m| {
                if m.baies.len() < 256 {
                    m.baies.push((uuid, pos));
                }
            });
        }
        return;
    }
    if !se_suit(&nom) {
        return;
    }
    let qui = event.placer.and_then(|e| e.uuid(h)).unwrap_or(0);
    let chunk = Holder::Chunk([pos[0] >> 4, pos[2] >> 4]);
    let mut l = POSES.get_existing(h.attachments(), chunk).ok().flatten().unwrap_or_default().val;
    // La note d'une bûche disparue sans butin (brûlée) ne garde pas le nom de l'ancien.
    l.retain(|p| p.pos != pos);
    let trop = (l.len() + 1).saturating_sub(MAX_POSES_PAR_CHUNK);
    l.drain(..trop);
    l.push(Pose { pos, qui });
    serveur::ecrire_garde(h, &POSES, chunk, l);
}

/// Ce bloc se retient-il quand un joueur le pose ?
fn se_suit(nom: &str) -> bool {
    chauffage::est_une_buche(nom) || regles::est_un_champignon(nom)
}

/// Ce que ce joueur a posé dans un chunk du niveau en place.
pub fn poses_de(h: &mut dyn ServerHost, chunk: [i32; 2], qui: u128) -> HashSet<[i32; 3]> {
    let l = POSES.get_existing(h.attachments(), Holder::Chunk(chunk)).ok().flatten().unwrap_or_default().val;
    l.into_iter().filter(|p| p.qui == qui && qui != 0).map(|p| p.pos).collect()
}

/// Le bloc cassé en `pos` avait-il été posé par un joueur ? Il est alors oublié.
fn reprendre_la_pose(h: &mut dyn ServerHost, pos: [i32; 3]) -> bool {
    let chunk = Holder::Chunk([pos[0] >> 4, pos[2] >> 4]);
    let Some(mut l) = POSES.get_existing(h.attachments(), chunk).ok().flatten().map(|g| g.val) else { return false };
    let Some(i) = l.iter().position(|p| p.pos == pos) else { return false };
    l.remove(i);
    serveur::ecrire_garde(h, &POSES, chunk, l);
    true
}

// ---------------------------------------------------------------- butin : bois, forêt, bêtes

/// Hook `loot_drops` : la bûche malade, les dons de la forêt, les bêtes grasses.
pub fn butin(h: &mut dyn ServerHost, c: &LootDrops<'_>, chute: &mut Vec<ItemStack>) {
    if !cartes::actif() {
        return;
    }
    if let Some((pos, state)) = c.block {
        let nom = lecture::info(h, state).nom;
        let pose = se_suit(&nom) && reprendre_la_pose(h, pos);
        if chauffage::est_une_buche(&nom) && !pose && cartes::active("bois") && c.dimension == SURFACE {
            bois_malade(h, pos, c.player, chute);
        }
        if let Some(doublee) = cartes::faveur("foret").filter(|_| !pose) {
            let k = regles::abondance(doublee);
            // Une cueillette n'a pas toujours de table : le nom du bloc la remplace.
            let table = if c.table.is_empty() { &*nom } else { c.table };
            for s in chute.iter_mut() {
                if regles::don_de_la_foret(table, &s.item().id(h)) {
                    let _ = s.set_count((s.count() * k).min(64));
                }
            }
        }
    }
    if let (Some((_, kind)), false, Some(doublee)) = (c.entity, c.used, cartes::faveur("betesgrasses"))
        && c.table.contains("entities/")
    {
        engraisser(h, kind, regles::pieces_de_plus(doublee), chute);
    }
}

fn ajouter(h: &dyn Host, chute: &mut Vec<ItemStack>, meme: impl Fn(&str) -> bool, a_defaut: &str, n: u32) {
    if let Some(s) = chute.iter_mut().find(|s| meme(&s.item().id(h))) {
        let _ = s.set_count((s.count() + n).min(64));
    } else if let Some(s) = reserves::objet(h, a_defaut, n) {
        chute.push(s);
    }
}

fn engraisser(h: &dyn Host, bete: &str, n: u32, chute: &mut Vec<ItemStack>) {
    if let Some(viande) = regles::viande_de_la_bete(bete) {
        ajouter(h, chute, |id| regles::meme_viande(id, viande), viande, n);
    }
    let nom = bete.strip_prefix("minecraft:").unwrap_or(bete);
    if crate::jeu::contenu::ANIMAUX_A_FOURRURE.contains(&nom) {
        const FOURRURE: &str = "realistic_survival:fur";
        ajouter(h, chute, |id| id == FOURRURE, FOURRURE, n);
    }
}

/// Dix minutes : le temps d'abattre le reste de l'arbre.
const MEMOIRE_DU_TRONC: i64 = 12_000;

/// Une bûche d'un arbre du pays, en climat tempéré, froid ou au bord de l'eau, tombe en bois vermoulu.
fn bois_malade(h: &mut dyn ServerHost, pos: [i32; 3], joueur: Option<u128>, chute: &mut [ItemStack]) {
    let Some(level) = h.level(SURFACE) else { return };
    let climat = lecture::climat_retenu(SURFACE, pos).or_else(|| lecture::climat(h, level, pos));
    if !climat.is_some_and(|c| regles::climat_malade(c.famille)) {
        return;
    }
    let maintenant = etat::game_time();
    let coupees: HashSet<[i32; 3]> = mem(|m| {
        m.coupees.retain(|_, t| (0..=MEMOIRE_DU_TRONC).contains(&maintenant.saturating_sub(*t)));
        // Seules celles d'à côté comptent : un tronc ne fait pas dix mille blocs.
        m.coupees.keys().filter(|p| (0..3).all(|k| (p[k] - pos[k]).abs() <= 32)).copied().collect()
    });
    let malade = regles::arbre_du_pays(pos, &mut |p| {
        if coupees.contains(&p) {
            return Tronc::Coupee;
        }
        match lecture::bloc_a(h, level, p) {
            Some(b) if chauffage::est_une_buche(&b.nom) => Tronc::Buche,
            Some(b) if b.nom.ends_with("_leaves") && !b.persistant => Tronc::Feuille,
            _ => Tronc::Autre,
        }
    });
    if !malade {
        return;
    }
    mem(|m| {
        if m.coupees.len() < 4096 {
            m.coupees.insert(pos, maintenant);
        }
    });
    for s in chute.iter_mut() {
        if chauffage::est_une_buche(&s.item().id(h))
            && let Some(v) = reserves::objet(h, BOIS_VERMOULU, s.count())
        {
            *s = v;
        }
    }
    if let Some(j) = joueur.and_then(|u| h.player(u)).filter(|j| une_fois(j.uuid(), "vermoulu", jour())) {
        eau::ecrire(h, j, "automne_vermoulu", vec![]);
    }
}

// ---------------------------------------------------------------- le mal du bois : la souche et le remède

fn est_une_pousse(nom: &str) -> bool {
    nom.ends_with("_sapling") || nom.ends_with("_propagule")
}

/// Ce que l'objet tenu fait sur ce bloc : la même réponse des deux côtés.
fn geste(h: &dyn Host, level: LevelRef, pos: [i32; 3], stack: Option<&ItemStack>) -> Option<&'static str> {
    let id = stack?.item().id(h);
    let nom = || nom_du_bloc(h, level, pos);
    match id.as_str() {
        objets::SOUCHE if est_un_feu_de_camp(&nom()) => Some(objets::SOUCHE),
        objets::REMEDE if est_une_pousse(&nom()) => Some(objets::REMEDE),
        _ => None,
    }
}

pub fn clic_client(h: &dyn Host, level: LevelRef, pos: [i32; 3], stack: Option<&ItemStack>) -> bool {
    geste(h, level, pos, stack).is_some()
}

/// Clic droit sur un bloc : la souche mère sur un feu de camp de la mine, le remède sur une pousse.
pub fn clic_bloc(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pos: [i32; 3], stack: Option<&ItemStack>) -> bool {
    let (Some(level), Some(s)) = (joueur.level(h), stack) else { return false };
    let Some(g) = geste(h, level, pos, stack) else { return false };
    let Some(m) = cartes::monde() else { return true };
    let carte = m.trouver("bois").filter(|c| c.ouverte());
    let Some(c) = carte.filter(|c| lieux::objet_vaut(h, s, g, c.saison)) else {
        eau::dire(h, joueur, "automne_bois_rien", vec![]);
        return true;
    };
    if g == objets::SOUCHE {
        bruler_la_souche(h, joueur, level, main, pos, s);
    } else if a_la_surface(h, joueur) {
        arroser(h, joueur, c, main, pos, s);
    }
    true
}

fn user(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, s: &ItemStack) {
    if !creatif(h, joueur) {
        let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, s.clone().shrink(1));
    }
}

fn bruler_la_souche(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, main: Hand, pos: [i32; 3], s: &ItemStack) {
    let refus = if !lecture::bloc_a(h, level, pos).is_some_and(|b| b.allume) {
        Some("automne_souche_eteint")
    } else if lieux::pres_du_lieu(h, joueur, "bois", Voie::A) != Some(0.0) {
        Some("automne_souche_mine")
    } else if automne(|a| a.brasier.is_some()) != Some(false) {
        Some("automne_souche_deja")
    } else {
        None
    };
    if let Some(cle) = refus {
        eau::dire(h, joueur, cle, vec![]);
        return;
    }
    changer(|a| a.brasier = Some(pos));
    mem(|m| m.secondes_de_feu = 0);
    user(h, joueur, main, s);
    eau::son(h, joueur, "minecraft:item.firecharge.use");
    eau::ecrire(h, joueur, "automne_souche_brule", vec![]);
}

fn arroser(h: &mut dyn ServerHost, joueur: PlayerRef, c: &modele::CarteEnJeu, main: Hand, pos: [i32; 3], s: &ItemStack) {
    if automne(|a| a.pousses.contains(&pos)) != Some(false) {
        eau::dire(h, joueur, "automne_pousse_deja", vec![]);
        return;
    }
    let objectif = c.carte().and_then(|x| x.defi(Voie::B)).map_or(1, |d| d.objectif(c.rang()));
    let fait = (c.progres.fait[Voie::B.index()] + 1).min(objectif);
    changer(|a| a.pousses.push(pos));
    // Une fiole pour toutes les pousses : elle se vide à la dernière.
    if fait >= objectif {
        user(h, joueur, main, s);
    }
    eau::son(h, joueur, "minecraft:item.bottle.empty");
    eau::dire(h, joueur, "automne_pousse", vec![nombre(fait), nombre(objectif)]);
    cartes::avancer(h, joueur, "bois", Voie::B, 1);
}

/// Clic droit ailleurs : comment se sert l'objet.
pub fn clic_objet(h: &mut dyn ServerHost, joueur: PlayerRef, stack: &ItemStack) -> bool {
    let cle = match stack.item().id(h).as_str() {
        objets::SOUCHE => "automne_souche_geste",
        objets::REMEDE => "automne_remede_geste",
        _ => return false,
    };
    eau::dire(h, joueur, cle, vec![]);
    true
}

/// Trois minutes de feu : les secondes comptent tant qu'un joueur garde le brasier, parmi les araignées.
/// Éteint ou cassé, il rend la souche.
fn tenir_le_feu(h: &mut dyn ServerHost, ici: LevelRef, m: &CartesMonde) {
    let Some(pos) = automne(|a| a.brasier).flatten() else { return };
    // La souche est réduite en cendres : au rang III, la carte attend l'autre voie, plus les araignées.
    if m.trouver("bois").is_none_or(|c| c.progres.voies[Voie::A.index()]) {
        changer(|a| a.brasier = None);
        return;
    }
    if !ici.is_loaded(h, pos) {
        return;
    }
    let joueurs = ici.online_players(h).unwrap_or_default();
    let brule = lecture::bloc_a(h, ici, pos).is_some_and(|b| est_un_feu_de_camp(&b.nom) && b.allume);
    if !brule {
        changer(|a| a.brasier = None);
        let saison = m.trouver("bois").map_or(0, |c| c.saison);
        if let Some(p) = lieux::pile_relique(objets::SOUCHE, saison) {
            let _ = ici.pop_resource(h, pos, p);
        }
        for j in joueurs {
            if j.entity().position(h).is_some_and(|q| ecart(q, pos) <= 48.0) {
                eau::ecrire(h, j, "automne_souche_perdue", vec![]);
            }
        }
        return;
    }
    let gardien = joueurs
        .into_iter()
        .find(|j| vivant(h, *j) && j.entity().position(h).is_some_and(|q| ecart(q, pos) <= regles::GARDE_DU_FEU));
    let Some(joueur) = gardien else { return };
    let s = mem(|m| {
        m.secondes_de_feu += 1;
        m.secondes_de_feu
    });
    let presentes = entites_pres(h, ici, pos, 20.0, 10.0).into_iter().filter(|e| espece(h, *e).ends_with("spider")).count();
    for k in 0..regles::araignees(s, presentes) {
        araignee(h, ici, pos, joueur, s + k as u32);
    }
    if s % 30 == 0
        && let Some(c) = m.trouver("bois")
    {
        let objectif = c.carte().and_then(|x| x.defi(Voie::A)).map_or(0, |d| d.objectif(c.rang()));
        let reste = objectif.saturating_sub(c.progres.fait[0]);
        eau::dire(h, joueur, "automne_souche_reste", vec![nombre(reste)]);
    }
    cartes::avancer(h, joueur, "bois", Voie::A, 1);
}

/// Une araignée des cavernes sort d'une galerie, à quelques blocs du feu.
fn araignee(h: &mut dyn ServerHost, ici: LevelRef, feu: [i32; 3], cible: PlayerRef, graine: u32) {
    let mut g = Hasard::new(etat::game_time() as u64 ^ (u64::from(graine) << 32));
    for _ in 0..24 {
        let (a, r) = (g.entre(0.0, std::f32::consts::TAU), g.entre(5.0, 11.0));
        let p = [feu[0] + (a.cos() * r) as i32, feu[1] + g.entre(-1.0, 3.0) as i32, feu[2] + (a.sin() * r) as i32];
        let libre = lecture::bloc_a(h, ici, p).is_some_and(|b| b.air);
        let pleine = lecture::bloc_a(h, ici, [p[0], p[1] - 1, p[2]]).is_some_and(|b| !b.passable);
        if !libre || !pleine {
            continue;
        }
        let ou = [f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5];
        if let Some(e) = ici.spawn_mob(h, "minecraft:cave_spider", ou, SpawnReason::Event) {
            if let Some(m) = h.mob(e) {
                m.set_target(h, Some(LivingRef::new(cible.entity())));
            }
            return;
        }
    }
}

// ---------------------------------------------------------------- les pillards

/// Un pillard de la patrouille, à son étiquette.
const ETIQUETTE: &str = "realistic_survival.patrouille";
/// Ils volent au bout de ce temps, même s'ils n'ont pas trouvé la porte ; puis s'enfuient.
const APPROCHE_MAX: i64 = 90 * 20;
const FUITE_MAX: i64 = 60 * 20;
/// À cette distance de la maison, ils sont partis.
const HORS_D_ATTEINTE: f64 = 56.0;

/// La veille, un cor sonne au loin.
fn cor_de_la_veille(h: &mut dyn ServerHost, joueur: PlayerRef, m: &CartesMonde) {
    let Some(debut) = m.trouver("pillards").map(|c| c.debut) else { return };
    let jour = jour();
    if regles::soir_des_pillards(jour, debut) == Soir::Cor && heure() >= regles::HEURE_DU_COR && une_fois(joueur.uuid(), "cor", jour) {
        if joueur.level(h).is_some_and(|l| cartes::paisible(h, l)) {
            eau::ecrire(h, joueur, "automne_pillards_paisible", vec![]);
        } else {
            sonner_le_cor(h, joueur);
        }
    }
}

fn sonner_le_cor(h: &mut dyn ServerHost, joueur: PlayerRef) {
    joueur.play_sound(h, "minecraft:item.goat_horn.sound.2", SoundSource::Records, 1.0, 0.8);
    eau::ecrire(h, joueur, "automne_cor", vec![]);
}

/// La patrouille en cours avance ; sinon, le soir venu, elle part vers la maison d'un joueur présent.
fn pillards(h: &mut dyn ServerHost, ici: LevelRef, m: &CartesMonde) {
    if let Some(p) = mem(|m| m.patrouille.take()) {
        if let Some(p) = suivre(h, ici, p) {
            mem(|m| m.patrouille = Some(p));
        }
        return;
    }
    let Some(debut) = m.trouver("pillards").filter(|c| c.en_cours()).map(|c| c.debut) else { return };
    let jour = jour();
    let ce_soir = regles::soir_des_pillards(jour, debut) == Soir::Patrouille && heure() >= regles::HEURE_DES_PILLARDS;
    // Déjà venue ce soir, ou état du monde illisible : personne ne part.
    if !ce_soir || automne(|a| a.patrouille != Some(jour)) != Some(true) {
        return;
    }
    if let Some((joueur, maison)) = present(h, ici)
        && envoyer(h, ici, joueur, maison)
    {
        changer(|a| a.patrouille = Some(jour));
    }
}

/// Un joueur dans la région de sa maison, et cette maison.
fn present(h: &dyn ServerHost, ici: LevelRef) -> Option<(PlayerRef, [i32; 3])> {
    ici.online_players(h)?.into_iter().filter(|j| vivant(h, *j)).find_map(|j| {
        let (p, m) = (j.entity().block_position(h)?, chez_lui(h, j)?);
        (geo::distance(p, m) <= regles::REGION && ici.is_loaded(h, m)).then_some((j, m))
    })
}

/// Fait partir la patrouille à une quarantaine de blocs de la maison, sur un sol sec.
fn envoyer(h: &mut dyn ServerHost, ici: LevelRef, joueur: PlayerRef, maison: [i32; 3]) -> bool {
    if cartes::paisible(h, ici) {
        serveur::journal_une_fois("patrouille_paisible", "pillards : difficulté Paisible, aucune patrouille ne vient");
        return false;
    }
    let mut g = Hasard::new(etat::monde().graine ^ etat::game_time() as u64);
    let base = g.entre(0.0, std::f32::consts::TAU);
    let depart = (0..24).find_map(|k| {
        let (a, r) = (base + k as f32 * 0.7, 44.0 - k as f32);
        let (x, z) = (maison[0] + (a.cos() * r) as i32, maison[2] + (a.sin() * r) as i32);
        let y = sol_en(h, x, z)?;
        let dessous = lecture::bloc_a(h, ici, [x, y - 1, z])?;
        ((y - maison[1]).abs() <= 24 && !dessous.passable && ici.is_loaded(h, [x, y, z])).then_some([x, y, z])
    });
    let Some(d) = depart else {
        serveur::journal_une_fois("patrouille", "pillards : aucun sol libre autour de la maison, la patrouille attend");
        return false;
    };
    let mut membres = Vec::new();
    for k in 0..regles::effectif(cartes::force("pillards")) as i32 {
        let (x, z) = (d[0] + k % 3 - 1, d[2] + k / 3);
        let y = sol_en(h, x, z).filter(|y| (y - d[1]).abs() <= 3).unwrap_or(d[1]);
        let ou = [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5];
        if let Some(e) = ici.spawn_mob(h, "minecraft:pillager", ou, SpawnReason::Event) {
            e.add_tag(h, ETIQUETTE);
            // Jamais gardés dans la sauvegarde : personne ne les suivrait à la réouverture.
            let _ = e.set_saved(h, false);
            membres.push(e.id());
        }
    }
    if membres.is_empty() {
        return false;
    }
    let (dx, dz) = (f64::from(d[0] - maison[0]), f64::from(d[2] - maison[2]));
    let vers = [f64::from(maison[0]) + dx * 2.0, f64::from(d[1]), f64::from(maison[2]) + dz * 2.0];
    let dir = lieux::au_nord(maison, d);
    joueur.play_sound(h, "minecraft:event.raid.horn", SoundSource::Hostile, 1.0, 1.0);
    prevenir_pres(h, ici, maison, "automne_pillards_arrivent", vec![dir]);
    serveur::journal(&format!("pillards : {} partent de {d:?} vers {maison:?}", membres.len()));
    mem(|m| m.patrouille = Some(Patrouille { joueur: joueur.uuid(), maison, membres, depuis: etat::game_time(), vers, fuite: None }));
    true
}

fn prevenir_pres(h: &mut dyn ServerHost, ici: LevelRef, maison: [i32; 3], cle: &str, args: Vec<Text>) {
    for j in presents(h, ici, maison) {
        eau::ecrire(h, j, cle, args.clone());
    }
}

/// Les joueurs assez près de la maison pour voir la patrouille.
fn presents(h: &dyn Host, ici: LevelRef, maison: [i32; 3]) -> Vec<PlayerRef> {
    let pres = |j: &PlayerRef| j.entity().block_position(h).is_some_and(|p| geo::distance(p, maison) <= regles::REGION + 32.0);
    ici.online_players(h).unwrap_or_default().into_iter().filter(pres).collect()
}

/// Une seconde de la patrouille ; `None` : c'est fini.
fn suivre(h: &mut dyn ServerHost, ici: LevelRef, mut p: Patrouille) -> Option<Patrouille> {
    let maintenant = etat::game_time();
    p.membres.retain(|id| h.entity(*id).is_some_and(|e| e.is_alive(h).unwrap_or(false) && e.tags(h).is_some_and(|t| t.iter().any(|t| t == ETIQUETTE))));
    if let Some(f) = p.fuite.take() {
        return fuir(h, ici, p, f, maintenant);
    }
    if p.membres.is_empty() {
        prevenir_pres(h, ici, p.maison, "automne_pillards_repousses", vec![]);
        return None;
    }
    let but = centre(p.maison);
    let mut arrive = false;
    for id in &p.membres {
        let Some(e) = h.entity(*id) else { continue };
        let Some(m) = h.mob(e) else { continue };
        m.set_no_action_time(h, 0);
        arrive |= e.position(h).is_some_and(|q| (q[0] - but[0]).hypot(q[2] - but[2]) <= 10.0);
        // Un pillard qui se bat garde sa cible ; les autres vont droit à la maison.
        if m.target(h).is_none() && maintenant / 20 % 2 == 0 {
            m.move_to(h, but, 1.0);
        }
    }
    if arrive || maintenant.saturating_sub(p.depuis) >= APPROCHE_MAX {
        p.fuite = Some(piller(h, ici, &p, maintenant));
    }
    Some(p)
}

/// Ils prennent une bête mal gardée et quelques vivres d'un coffre, puis s'en vont. Rien n'est cassé.
fn piller(h: &mut dyn ServerHost, ici: LevelRef, p: &Patrouille, maintenant: i64) -> Fuite {
    let force = cartes::force("pillards");
    let chien = entites_pres(h, ici, p.maison, 24.0, 12.0)
        .into_iter()
        .any(|e| espece(h, e) == "minecraft:wolf" && LivingRef::new(e).is_tamed(h).unwrap_or(false));
    let bete = if chien { None } else { bete_a_prendre(h, ici, p.maison) };
    // Un coffre à plus de huit blocs sous le sol est à la cave : ils ne le trouvent pas.
    let coffre = coffres_pres(h, ici, p.maison, 24, 12).into_iter().find_map(|c| {
        if sol_en(h, c[0], c[2]).is_none_or(|y| y - c[1] > 8) {
            return None;
        }
        let vivres: Vec<_> = contenu(h, ici, c).1.into_iter().filter(|v| conservation::duree(&v.2).is_some()).collect();
        (!vivres.is_empty()).then_some((c, vivres))
    });
    let mut butin = Vec::new();
    if let Some((c, vivres)) = coffre {
        butin = prelever(h, vivres, regles::vivres_pilles(force));
        let n: u32 = butin.iter().map(ItemStack::count).sum();
        ici.play_sound(h, "minecraft:block.chest.open", centre(c), SoundSource::Blocks, 1.0, 0.8);
        let lieu = Text::literal(format!("{} {} {}", c[0], c[1], c[2]));
        for j in presents(h, ici, p.maison) {
            if j.uuid() == p.joueur {
                eau::ecrire(h, j, "automne_pillards_coffre", vec![lieu.clone(), nombre(n)]);
            } else {
                eau::ecrire(h, j, "automne_pillards_coffre_voisin", vec![nombre(n)]);
            }
        }
    }
    // Le voleur : le plus proche de la bête, ou de la maison.
    let pres_de = bete.and_then(|b| b.block_position(h)).unwrap_or(p.maison);
    let voleur = p
        .membres
        .iter()
        .copied()
        .min_by(|a, b| {
            let d = |id: &u32| h.entity(*id).and_then(|e| e.position(h)).map_or(f64::MAX, |q| ecart(q, pres_de));
            d(a).total_cmp(&d(b))
        })
        .unwrap_or_default();
    if let (Some(b), Some(v)) = (bete, h.entity(voleur)) {
        if let Some(q) = b.position(h).filter(|_| v.position(h).is_some_and(|q| ecart(q, pres_de) > 6.0)) {
            v.teleport_to(h, q, None);
        }
        // Sa longe, si elle en avait une, reste sur place.
        b.detach_leash(h, true);
        b.leash_to(h, v);
        let nom = betes::nom(h, b);
        prevenir_pres(h, ici, p.maison, "automne_pillards_bete", vec![nom]);
    } else if chien {
        prevenir_pres(h, ici, p.maison, "automne_pillards_chien", vec![]);
    }
    if bete.is_none() && butin.is_empty() {
        prevenir_pres(h, ici, p.maison, "automne_pillards_rien", vec![]);
    }
    let lieu = h.entity(voleur).and_then(|e| e.position(h)).unwrap_or(centre(p.maison));
    ici.play_sound(h, "minecraft:entity.pillager.celebrate", lieu, SoundSource::Hostile, 1.0, 1.0);
    Fuite { voleur, bete: bete.map(|b| b.id()), butin, depuis: maintenant, lieu }
}


/// Le bétail le plus proche de la maison dont l'enclos est ouvert ; jamais une monture équipée ou
/// chargée.
fn bete_a_prendre(h: &mut dyn ServerHost, ici: LevelRef, maison: [i32; 3]) -> Option<EntityRef> {
    let mut l: Vec<(f64, EntityRef, [i32; 3])> = entites_pres(h, ici, maison, 32.0, 12.0)
        .into_iter()
        .filter(|e| elevage::est_du_betail(&espece(h, *e)))
        .filter_map(|e| {
            let (q, p) = (e.position(h)?, e.block_position(h)?);
            let libre = !LivingRef::new(e).baby(h).unwrap_or(false) && !e.is_vehicle(h).unwrap_or(false);
            (libre && serveur::est_d_elevage(h, e, ici, p)).then_some((ecart(q, maison), e, p))
        })
        .collect();
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.into_iter()
        .take(8)
        .find(|(_, e, p)| !regles::enclos_ferme(*p, &mut |q| pas_en(h, ici, q)) && !betes::epargnee(h, *e))
        .map(|(_, e, _)| e)
}

fn pas_en(h: &dyn Host, level: LevelRef, p: [i32; 3]) -> Pas {
    let Some(b) = lecture::bloc_a(h, level, p) else { return Pas::Vide };
    let nom = court(&b.nom);
    let cloture = nom.ends_with("_fence") || nom.ends_with("_wall") || nom.ends_with("_bars") || nom.ends_with("_pane") || nom.contains("glass");
    if b.passable {
        Pas::Vide
    } else if cloture || nom.ends_with("_fence_gate") || nom.ends_with("_door") {
        Pas::Barriere
    } else {
        Pas::Marche
    }
}

/// La fuite : le voleur mort, la bête et les vivres reviennent ; parti assez loin, tout est perdu.
fn fuir(h: &mut dyn ServerHost, ici: LevelRef, p: Patrouille, mut f: Fuite, maintenant: i64) -> Option<Patrouille> {
    let voleur = h.entity(f.voleur).filter(|_| p.membres.contains(&f.voleur));
    let bete = f.bete.and_then(|id| h.entity(id)).filter(|e| e.is_alive(h).unwrap_or(false));
    let Some(v) = voleur else {
        // Parti avec son chunk, il n'est pas mort : son butin tomberait dans le vide. La fuite attend, puis finit.
        if !ici.is_loaded(h, f.lieu.map(|c| c.floor() as i32)) {
            if maintenant.saturating_sub(f.depuis) < FUITE_MAX {
                return Some(Patrouille { fuite: Some(f), ..p });
            }
            congedier(h, &p.membres);
            // Les vivres sont perdus ; la bête, elle, est restée dans son chunk et reviendra avec lui.
            if !f.butin.is_empty() {
                prevenir_pres(h, ici, p.maison, "automne_pillards_partis", vec![]);
            }
            return None;
        }
        let rendu = bete.is_some() || !f.butin.is_empty();
        lacher(h, ici, bete, f);
        if rendu {
            prevenir_pres(h, ici, p.maison, "automne_pillards_rattrapes", vec![]);
        }
        congedier(h, &p.membres);
        return None;
    };
    f.lieu = v.position(h).unwrap_or(f.lieu);
    let loin = (f.lieu[0] - centre(p.maison)[0]).hypot(f.lieu[2] - centre(p.maison)[2]);
    if loin >= HORS_D_ATTEINTE || maintenant.saturating_sub(f.depuis) >= FUITE_MAX {
        if let Some(b) = bete {
            b.detach_leash(h, false);
            if betes::emmener(h, ici, b) {
                cartes::bete_perdue();
            }
        }
        congedier(h, &p.membres);
        if f.bete.is_some() || !f.butin.is_empty() {
            prevenir_pres(h, ici, p.maison, "automne_pillards_partis", vec![]);
        }
        return None;
    }
    for id in &p.membres {
        if let Some(m) = h.entity(*id).and_then(|e| h.mob(e)) {
            m.set_no_action_time(h, 0);
            if *id == f.voleur {
                m.set_target(h, None);
            }
            m.move_to(h, p.vers, 1.15);
        }
    }
    // La bête suit de près : une laisse trop tendue se romprait.
    if let Some(b) = bete.filter(|b| b.position(h).is_some_and(|q| (0..3).map(|k| (q[k] - f.lieu[k]).powi(2)).sum::<f64>() > 36.0)) {
        b.teleport_to(h, f.lieu, None);
        b.leash_to(h, v);
    }
    Some(Patrouille { fuite: Some(f), ..p })
}

fn lacher(h: &mut dyn ServerHost, ici: LevelRef, bete: Option<EntityRef>, f: Fuite) {
    if let Some(b) = bete {
        b.detach_leash(h, false);
    }
    for s in f.butin {
        let _ = ici.spawn_item(h, f.lieu[0], f.lieu[1] + 0.3, f.lieu[2], s, 10);
    }
}

fn congedier(h: &mut dyn ServerHost, membres: &[u32]) {
    for id in membres {
        if let Some(e) = h.entity(*id) {
            e.discard(h);
        }
    }
}

/// Le serveur s'arrête, les mondes encore ouverts : la patrouille ne sera pas gardée. Ses vivres retombent
/// à la maison, sinon où est le voleur, et la bête est lâchée.
pub fn arret(h: &mut dyn ServerHost) {
    let maison = mem(|m| m.patrouille.as_ref().map(|p| p.maison));
    if let (Some(maison), Some(ici)) = (maison, h.level(SURFACE))
        && ici.is_loaded(h, maison)
    {
        let la = centre([maison[0], maison[1] + 1, maison[2]]);
        mem(|m| {
            if let Some(f) = m.patrouille.as_mut().and_then(|p| p.fuite.as_mut()) {
                f.lieu = la;
            }
        });
    }
    disperser(h);
}

/// Sans chef, ils se dispersent, et laissent ce qu'ils emportaient.
fn disperser(h: &mut dyn ServerHost) {
    let Some(mut p) = mem(|m| m.patrouille.take()) else { return };
    if let (Some(f), Some(ici)) = (p.fuite.take(), h.level(SURFACE)) {
        let bete = f.bete.and_then(|id| h.entity(id));
        lacher(h, ici, bete, f);
    }
    congedier(h, &p.membres);
}

/// Hook `raid_state_change` : un village défendu jusqu'au bout.
pub fn raid(h: &mut dyn ServerHost, pos: [i32; 3], issue: &str) {
    if issue != "victory" || !cartes::monde().is_some_and(|m| ouverte(&m, "pillards")) {
        return;
    }
    let Some(ici) = h.level(SURFACE) else { return };
    let defenseur = ici
        .online_players(h)
        .unwrap_or_default()
        .into_iter()
        .find(|j| vivant(h, *j) && j.entity().block_position(h).is_some_and(|p| geo::distance(p, pos) <= 96.0));
    if let Some(j) = defenseur {
        cartes::avancer(h, j, "pillards", Voie::B, 1);
    }
}

// ---------------------------------------------------------------- le bon sel

/// Combien de fois plus longtemps cet objet se garde, noté quand il a été salé, séché ou fumé.
const CLE_DU_SEL: &str = "realistic_survival:bon_sel";
static CONSERVES: OnceLock<Vec<ItemKey>> = OnceLock::new();

/// Au démarrage : les objets que le bon sel conserve.
pub fn retenir(registrar: &mut dyn mod_api::Registrar) {
    let _ = CONSERVES.set(regles::SALE_SECHE_FUME.iter().map(|id| registrar.item_key(id)).collect());
}

fn bon_sel(s: &ItemStack) -> Option<f32> {
    let Some(Tag::Compound(d)) = eau::composant(s, "minecraft:custom_data") else { return None };
    match d.get(&CLE_DU_SEL.into()) {
        Some(Tag::Float(b)) => Some(regles::facteur_lu(f32::from_bits(*b))).filter(|f| *f > 1.0),
        _ => None,
    }
}

/// Première marque de fraîcheur d'un objet salé, séché ou fumé pendant la faveur : le bonus s'y note et
/// lui reste. `d` : ses données, la marque pas encore posée.
pub fn saler(s: &ItemStack, d: &mut Compound) {
    if let Some(doublee) = cartes::faveur("bonsel")
        && fraicheur::lu(s).is_none()
        && CONSERVES.get().is_some_and(|l| l.contains(&s.item()))
    {
        d.insert(CLE_DU_SEL.into(), Tag::Float(regles::garde_du_bon_sel(doublee).to_bits()));
    }
}

/// Un plat rendu à son four reprend l'état que le jeu lui donne.
pub fn dessaler(d: &mut Compound) {
    d.remove(&CLE_DU_SEL.into());
}

/// Ce qui a vieilli de `avant` à `v` vieillit moins vite s'il porte le bon sel.
pub fn ralentir(s: &ItemStack, avant: f32, v: Vieilli) -> Vieilli {
    match bon_sel(s) {
        Some(f) if v.age > avant => Vieilli { age: avant + (v.age - avant) / f, ..v },
        _ => v,
    }
}

/// Les jours qui restent à un aliment au bon sel, à la place de la ligne ordinaire.
pub fn ligne_de_fraicheur(id: &str, s: &ItemStack) -> Option<(&'static str, Vec<String>)> {
    let restant = conservation::jours_restants(id, fraicheur::lu(s)?.age)? * bon_sel(s)?;
    let n = conservation::jours_affiches(id, restant).filter(|n| *n > 1)?;
    Some(("fraicheur_jours", vec![n.to_string()]))
}

pub fn infobulle_du_sel(s: &ItemStack) -> Option<Text> {
    let cle = if bon_sel(s)? >= 2.0 { "bon_sel_double" } else { "bon_sel" };
    Some(Text::translate(format!("infobulle.realistic_survival.{cle}"), vec![]))
}

/// La clé d'infobulle des objets de l'automne.
pub fn infobulle(id: &str) -> Option<&'static str> {
    (id == BOIS_VERMOULU).then_some("worm_eaten_wood")
}

// ---------------------------------------------------------------- le bon cap

/// Doublé, il révèle une construction qu'aucune carte ne montre : une recherche par seconde, puis le
/// lieu se dit et reste au carnet.
fn reveler(h: &mut dyn ServerHost, ici: LevelRef, m: &CartesMonde) {
    let Some(c) = m.trouver("boncap").filter(|c| c.lieux[0].is_none()) else { return };
    let joueurs = ici.online_players(h).unwrap_or_default();
    let Some(origine) = joueurs.first().and_then(|j| cartes::maison(h, *j)) else { return };
    let mut cap = mem(|m| m.cap.take()).filter(|k| k.saison == c.saison).unwrap_or_else(|| Cap {
        saison: c.saison,
        ordre: regles::ordre_des_constructions(etat::monde().graine, c.saison),
        rang: 0,
        recherche: None,
    });
    let Some(&i) = cap.ordre.get(cap.rang) else {
        // Rien à portée : la recherche ne recommence pas.
        mem(|m| m.cap = Some(cap));
        return;
    };
    let recherche = cap.recherche.get_or_insert_with(|| {
        let (min, max) = geo::bornes(Saison::Automne, etat::reglages().cartes_distance_max, 0);
        Recherche::nouvelle(But::Construction(&regles::A_REVELER[i..=i]), origine, min, max)
    });
    if let Some(trouve) = recherche.pas(h, ici) {
        cap.recherche = None;
        cap.rang += 1;
        let connu = |p: [i32; 3]| m.en_jeu.iter().flat_map(|c| c.lieux.iter().flatten()).any(|l| geo::distance(l.pos, p) < 200.0);
        if let Some(l) = trouve.filter(|l| !connu(l.pos)) {
            let blocs = nombre(geo::distance(origine, l.pos).round() as i32);
            let dir = lieux::au_nord(origine, l.pos);
            let args = vec![lieux::nom_du_lieu(&l.id, true), dir, blocs];
            serveur::journal(&format!("bon cap : {} en {:?}", l.id, l.pos));
            if cartes::noter_le_lieu("boncap", l) {
                for j in joueurs {
                    eau::ecrire(h, j, "automne_revele", args.clone());
                    eau::son(h, j, "minecraft:item.book.page_turn");
                }
                return;
            }
        }
    }
    mem(|m| m.cap = Some(cap));
}

// ---------------------------------------------------------------- commande d'essai

/// `/survie automne` : ce que l'automne prépare ; `essai` : `cor`, `pillards` ou `rats`, tout de suite.
pub fn commande(h: &mut dyn ServerHost, joueur: Option<PlayerRef>, essai: Option<&str>) -> Vec<Text> {
    let Some(m) = cartes::monde() else { return vec![eau::message("cmd_cartes_coupees", vec![])] };
    let Some(quoi) = essai else { return lignes_etat(h, joueur, &m) };
    let id = match quoi {
        "cor" | "pillards" => "pillards",
        "rats" => "rats",
        _ => return vec![eau::message("cmd_automne_inconnu", vec![])],
    };
    if !cartes::active(id) {
        return vec![eau::message("cmd_automne_inactive", vec![cartes::nom(id)])];
    }
    if id == "pillards" && h.level(SURFACE).is_some_and(|l| cartes::paisible(h, l)) {
        serveur::journal(&format!("cartes : essai de l'automne « {quoi} » refusé, le monde est en Paisible"));
        return vec![eau::message("cmd_automne_paisible", vec![])];
    }
    if quoi == "cor" {
        if let Some(j) = joueur {
            sonner_le_cor(h, j);
        }
    } else {
        // Au tic de l'Overworld, le seul moment où ses coffres se lisent.
        mem(|m| m.demande = Some(id));
    }
    serveur::journal(&format!("cartes : essai de l'automne « {quoi} »"));
    vec![eau::message("cmd_automne_fait", vec![])]
}

/// L'essai demandé par un opérateur.
fn essayer(h: &mut dyn ServerHost, ici: LevelRef) {
    let fait = match mem(|m| m.demande.take()) {
        Some("rats") => passer_la_nuit_des_rats(h, ici) > 0,
        Some(_) => mem(|m| m.patrouille.is_none()) && present(h, ici).is_some_and(|(j, p)| envoyer(h, ici, j, p)),
        None => return,
    };
    if !fait {
        serveur::journal("cartes : essai de l'automne sans effet (aucun coffre, ou aucun joueur près de sa maison)");
    }
}

fn lignes_etat(h: &mut dyn ServerHost, joueur: Option<PlayerRef>, m: &CartesMonde) -> Vec<Text> {
    let w = etat::monde();
    let mut l = Vec::new();
    if ouverte(m, "tempetes") {
        let jours: Vec<String> = dates(m, &w).iter().map(|j| (j + 1).to_string()).collect();
        l.push(eau::message("cmd_automne_tempetes", vec![Text::literal(jours.join(", "))]));
    }
    if let Some(c) = m.trouver("pillards").filter(|c| c.ouverte()) {
        let n = regles::prochaine_patrouille(w.jour(), c.debut);
        l.push(eau::message("cmd_automne_patrouille", vec![nombre(w.jour() + n + 1)]));
    }
    if m.trouver("noir").is_some_and(|c| c.exposee)
        && let Some(n) = joueur.and_then(|j| serveur::lire_garde(h, &NOIR, Holder::Player(j.uuid())))
    {
        let voulue = regles::lumiere_voulue(cartes::force("noir"));
        l.push(eau::message("cmd_automne_noir", vec![nombre(n.lumiere), nombre(voulue), nombre(n.sombres)]));
    }
    if ouverte(m, "bois")
        && let Some((feu, pousses)) = automne(|a| (a.brasier, a.pousses.len()))
    {
        let feu = feu.map_or_else(|| Text::literal("-"), |p| Text::literal(format!("{} {} {}", p[0], p[1], p[2])));
        l.push(eau::message("cmd_automne_bois", vec![feu, nombre(pousses)]));
    }
    if l.is_empty() {
        l.push(eau::message("cmd_automne_rien", vec![]));
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_message_de_l_automne_est_traduit() {
        for langue in ["fr_fr", "en_us"] {
            let t = crate::jeu::langue::essais::table(langue);
            let code = include_str!("cartes_automne.rs").split("#[cfg(test)]").next().unwrap_or_default();
            let mut n = 0;
            for s in code.split('"').skip(1).step_by(2) {
                if (s.starts_with("automne_") || s.starts_with("cmd_automne_")) && s.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                    assert!(t.contains_key(&format!("message.realistic_survival.{s}")), "{langue} : {s}");
                    n += 1;
                }
            }
            assert!(n > 40, "{n}");
            for cle in ["worm_eaten_wood", "bon_sel", "bon_sel_double"] {
                assert!(t.contains_key(&format!("infobulle.realistic_survival.{cle}")), "{langue} : {cle}");
            }
            assert!(t.contains_key("item.realistic_survival.worm_eaten_wood"));
        }
    }

    #[test]
    fn sans_carte_rien_n_agit() {
        assert!(tempete_du_jour(&ContexteMonde::default()).is_none());
        assert!(!sans_bonus(1) && voile_du_ciel() == 0.0);
        let mut f = FogData {
            color: [0.0; 4],
            environmental_start: 0.0,
            environmental_end: 1024.0,
            render_distance_start: 172.0,
            render_distance_end: 192.0,
            sky_end: 192.0,
            cloud_end: 2048.0,
        };
        let avant = f;
        brouillard(FogType::Atmospheric, &mut f);
        assert_eq!(f, avant);
    }

    #[test]
    fn un_chat_un_sujet_se_dit_une_fois_par_date() {
        assert!(une_fois(77, "essai", 3));
        assert!(!une_fois(77, "essai", 3));
        assert!(une_fois(77, "essai", 4) && une_fois(78, "essai", 3));
    }

    #[test]
    fn les_objets_de_l_automne_ont_leur_geste() {
        assert!(est_un_feu("minecraft:campfire", true) && !est_un_feu("minecraft:campfire", false));
        assert!(est_un_feu("minecraft:fire", false) && !est_un_feu("minecraft:torch", true));
        assert!(est_une_pousse("minecraft:oak_sapling") && est_une_pousse("minecraft:mangrove_propagule"));
        assert!(!est_une_pousse("minecraft:oak_leaves"));
        assert_eq!(infobulle(BOIS_VERMOULU), Some("worm_eaten_wood"));
    }
}
