//! Le retour garanti (lot « partir et revenir ») : une magnétite chez soi, une boussole reliée à elle.
//!
//! La boussole est celle du jeu (`minecraft:lodestone_tracker`), la magnétite aussi. `garantir`, que les
//! cartes appellent au présage, donne ce qui manque ; ces objets portent la marque du présage dans leurs
//! données (`minecraft:custom_data`) : à qui ils sont, et leur numéro. Un joueur n'a qu'un jeu actif :
//! en recevoir un autre périme l'ancien, retiré dès que le mod le voit dans un sac.
//!
//! Chaque seconde, boussole en main, la ligne « Maison : sud-ouest, un jour et demi de marche ». Toutes
//! les cinq secondes, le sac est relu (magnétite connue, objets périmés, demi-tour, lever du jour). Les
//! règles sont dans `domaine::retour`.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use mod_api::{
    Compound, EntityPlaceEvent, Hand, Holder, Host, ItemDrop, ItemKey, ItemStack, LevelRef, LivingRef, PlayerRef, ServerHost, Tag, Text,
};
use mod_api::text::TextContent;

use crate::domaine::reglages::Reglages;
use crate::domaine::retour::{self as regles, Besoin, Constat, Perte, cap, distance};
use crate::jeu::couchage::objet;
use crate::jeu::eau::{composant, dire, donnees_changees, ecrire as ecrire_message, message};
use crate::jeu::etat::{self, EtatRetour, Garde, MAGNETITES, MAX_MAGNETITES, MagnetitesPosees, RETOUR, verrou};
use crate::jeu::file::FileParDimension;
use crate::jeu::format::nombre_texte;
use crate::jeu::lecture::{self, OVERWORLD};
use crate::jeu::nuit::lit_du_joueur;
use crate::jeu::serveur::{self, journal_une_fois};

const BOUSSOLE: &str = "minecraft:compass";
const MAGNETITE: &str = "minecraft:lodestone";
const NETHER: &str = "minecraft:the_nether";
const LIEN: &str = "minecraft:lodestone_tracker";
/// Clé de la marque du présage dans les données d'un objet.
const MARQUE: &str = "realistic_survival:presage";
/// Un objet tombé au sol disparaît en cinq minutes : passé ce temps, un paquet jamais ramassé se redonne.
const PAQUET_PERDU: i64 = 6_100;
/// La ligne d'action s'efface en trois secondes : on la repose avant.
const REPOSER: i64 = 40;

/// Ce que `garantir` a trouvé ou fait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retour {
    /// La boussole du joueur montre sa maison : il peut partir.
    Pret,
    /// Il vient de recevoir ce qui lui manquait.
    Donne,
    /// Il lui reste à poser la magnétite et à y relier la boussole, ou il lui manque encore quelque
    /// chose (`donner` à faux).
    AFaire,
}

#[derive(Default)]
struct Memoire {
    /// La magnétite reliée de chaque joueur en ligne.
    maisons: HashMap<u128, [i32; 3]>,
    /// Les joueurs dont le sac a déjà été lu depuis leur arrivée.
    vus: HashSet<u128>,
    /// Dernière ligne d'action : son contenu et son tic.
    lignes: HashMap<u128, (String, i64)>,
    /// Marge du retour au dernier regard, et son jour.
    marges: HashMap<u128, (i64, f32)>,
    /// Les magnétites du présage posées, par dimension : la pièce jointe relue, et si elle est à réécrire.
    poses: HashMap<String, (MagnetitesPosees, bool)>,
    /// Messages à dire à la prochaine seconde (un hook en lecture seule les demande).
    a_dire: Vec<(u128, &'static str)>,
}

static MEMOIRE: Mutex<Option<Memoire>> = Mutex::new(None);

/// Les magnétites parties : `block_changed` passe avant le butin, qui a encore besoin de leur note. Elles
/// s'oublient au tic du niveau.
static PARTIES: FileParDimension<[i32; 3]> = FileParDimension::new(1024);

/// La clé de la magnétite, pour le butin qui n'a pas d'hôte.
static CLE_MAGNETITE: OnceLock<ItemKey> = OnceLock::new();

fn memoire<T>(f: impl FnOnce(&mut Memoire) -> T) -> T {
    f(verrou(&MEMOIRE).get_or_insert_with(Memoire::default))
}

pub fn oublier(uuid: u128) {
    memoire(|m| {
        m.maisons.remove(&uuid);
        m.vus.remove(&uuid);
        m.lignes.remove(&uuid);
        m.marges.remove(&uuid);
        m.a_dire.retain(|(u, _)| *u != uuid);
    });
}

pub fn oublier_le_monde() {
    PARTIES.vider();
    *verrou(&MEMOIRE) = None;
}

// ---------------------------------------------------------------- objets

/// La marque du présage : à qui est l'objet, et son numéro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Marque {
    joueur: u128,
    lot: i32,
}

fn marque_des_donnees(d: &Compound) -> Option<Marque> {
    let Some(Tag::Compound(c)) = d.get(&MARQUE.into()) else { return None };
    let joueur = match c.get(&"joueur".into()) {
        Some(Tag::String(s)) => u128::from_str_radix(&s.to_string_lossy(), 16).ok()?,
        _ => return None,
    };
    match c.get(&"lot".into()) {
        Some(Tag::Int(lot)) => Some(Marque { joueur, lot: *lot }),
        _ => None,
    }
}

fn marque(stack: &ItemStack) -> Option<Marque> {
    match composant(stack, "minecraft:custom_data") {
        Some(Tag::Compound(d)) => marque_des_donnees(d),
        _ => None,
    }
}

fn ecrire_marque(d: &mut Compound, m: Marque) {
    let mut c = Compound::new();
    c.insert("joueur".into(), Tag::String(format!("{:032x}", m.joueur).as_str().into()));
    c.insert("lot".into(), Tag::Int(m.lot));
    d.insert(MARQUE.into(), Tag::Compound(c));
}

fn marque_sur(stack: &ItemStack, m: Marque) -> Option<ItemStack> {
    donnees_changees(stack, |d| ecrire_marque(d, m))
}

/// La magnétite que suit une boussole : dimension et position, lues dans son composant.
fn cible_du_lien(lien: &Tag) -> Option<(String, [i32; 3])> {
    let Tag::Compound(c) = lien else { return None };
    let Some(Tag::Compound(t)) = c.get(&"target".into()) else { return None };
    let dimension = match t.get(&"dimension".into()) {
        Some(Tag::String(s)) => s.to_string_lossy().to_string(),
        _ => return None,
    };
    let pos = match t.get(&"pos".into())? {
        Tag::IntArray(v) => <[i32; 3]>::try_from(v.as_slice()).ok()?,
        Tag::List(l) => {
            let v: Vec<i32> = l.iter().filter_map(|t| if let Tag::Int(i) = t { Some(*i) } else { None }).collect();
            <[i32; 3]>::try_from(v.as_slice()).ok()?
        }
        _ => return None,
    };
    Some((dimension, pos))
}

fn lien_vers(pos: [i32; 3]) -> Tag {
    let mut cible = Compound::new();
    cible.insert("dimension".into(), Tag::String(OVERWORLD.into()));
    cible.insert("pos".into(), Tag::IntArray(pos.to_vec()));
    let mut c = Compound::new();
    c.insert("target".into(), Tag::Compound(cible));
    // Suivie : si la magnétite disparaît, le jeu délie la boussole, comme une boussole reliée à la main.
    c.insert("tracked".into(), Tag::Byte(1));
    Tag::Compound(c)
}

/// La magnétite de la Surface que suit cette boussole.
fn reliee(stack: &ItemStack) -> Option<[i32; 3]> {
    cible_du_lien(composant(stack, LIEN)?).filter(|(d, _)| d == OVERWORLD).map(|(_, p)| p)
}

fn boussole_reliee(host: &dyn Host, pos: [i32; 3], m: Marque) -> Option<ItemStack> {
    let mut s = marque_sur(&objet(host, BOUSSOLE)?, m)?;
    let mut patch = Compound::new();
    patch.insert(LIEN.into(), lien_vers(pos));
    s.apply_components(&patch).ok()?;
    Some(s)
}

// ---------------------------------------------------------------- le sac du joueur

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lieu {
    Sac(u32),
    Ender(u32),
}

/// Une boussole ou une magnétite du joueur.
struct Porte {
    lieu: Lieu,
    stack: ItemStack,
    boussole: bool,
    marque: Option<Marque>,
}

fn portes(host: &dyn Host, player: PlayerRef) -> Vec<Porte> {
    let sac = player.inventory_slots(host).unwrap_or_default().into_iter().map(|(i, s)| (Lieu::Sac(i), s));
    let ender = player.ender_chest(host).unwrap_or_default().into_iter().map(|(i, s)| (Lieu::Ender(i), s));
    sac.chain(ender)
        .filter_map(|(lieu, stack)| {
            let id = stack.item().id(host);
            let boussole = id == BOUSSOLE;
            (boussole || id == MAGNETITE).then(|| Porte { lieu, marque: marque(&stack), stack, boussole })
        })
        .collect()
}

/// Un objet du présage de ce joueur qu'un plus récent a remplacé.
fn perime(p: &Porte, uuid: u128, e: &EtatRetour) -> bool {
    let actif = if p.boussole { e.lot_boussole } else { e.lot_magnetite };
    p.marque.is_some_and(|m| m.joueur == uuid && m.lot != actif)
}

/// La boussole reliée qui compte : celle du présage d'abord, puis la première du sac.
fn boussole_active(portes: &[Porte], uuid: u128) -> Option<(&Porte, [i32; 3])> {
    let mut reliees = portes.iter().filter(|p| p.boussole).filter_map(|p| Some((p, reliee(&p.stack)?)));
    let premiere = reliees.next()?;
    let du_presage = |p: &Porte| p.marque.is_some_and(|m| m.joueur == uuid);
    if du_presage(premiere.0) {
        return Some(premiere);
    }
    reliees.find(|(p, _)| du_presage(p)).or(Some(premiere))
}

/// La magnétite de la Surface en `pos` existe-t-elle ? `charger` : lire son chunk s'il n'est pas chargé
/// (coûteux : au présage, à la commande, et au lever du jour pour une boussole perdue). `None` : inconnu.
fn magnetite_en(host: &mut dyn ServerHost, pos: [i32; 3], charger: bool) -> Option<bool> {
    let level = host.level(OVERWORLD)?;
    if !level.is_loaded(host, pos) && !(charger && level.load_chunk(host, [pos[0] >> 4, pos[2] >> 4])) {
        return None;
    }
    lecture::bloc_a(host, level, pos).map(|b| &*b.nom == MAGNETITE)
}

/// Ce que le joueur a pour rentrer, et la magnétite où relier une boussole neuve. `charger` : lire le
/// chunk de la magnétite s'il n'est pas chargé ; sinon, une magnétite qu'on ne voit pas compte comme en
/// place (la boussole du jeu se délie toute seule quand elle disparaît). Où est le dernier lit ne compte pas : dormir en
/// route ne fait pas perdre sa maison, et ne redonne rien.
fn constater(host: &mut dyn ServerHost, player: PlayerRef, e: &EtatRetour, charger: bool) -> (Constat, Option<[i32; 3]>) {
    let uuid = player.uuid();
    let portes: Vec<Porte> = portes(host, player).into_iter().filter(|p| !perime(p, uuid, e)).collect();
    let visee = boussole_active(&portes, uuid).map(|(_, p)| p);
    let posee = memoire(|m| {
        let (t, _) = m.poses.get(OVERWORLD)?;
        t.blocs.iter().find(|(_, u, lot)| *u == uuid && *lot == e.lot_magnetite).map(|b| b.0)
    });
    let mut reliee = false;
    let mut maison = None;
    for (candidat, par_la_boussole) in [(visee, true), (e.maison, false), (posee, false)] {
        let Some(p) = candidat else { continue };
        if magnetite_en(host, p, charger) != Some(false) {
            reliee = par_la_boussole;
            maison = Some(p);
            break;
        }
    }
    let constat = Constat {
        reliee,
        magnetite_posee: maison.is_some(),
        magnetite_en_sac: portes.iter().any(|p| !p.boussole),
        // Une boussole reliée à une magnétite disparue peut être reliée de nouveau.
        boussole: portes.iter().any(|p| p.boussole),
    };
    (constat, maison)
}

/// Ce qui manque au joueur pour rentrer ; donne magnétite et boussole si `donner`. Sans `donner`, rien
/// n'est chargé ni dit : les cartes peuvent le demander souvent.
pub fn garantir(host: &mut dyn ServerHost, joueur: PlayerRef, donner: bool) -> Retour {
    // Coupé, le retour ne retient personne : les cartes montrent leurs lieux sans condition.
    if !etat::reglages().retour_garanti {
        return Retour::Pret;
    }
    let holder = Holder::Player(joueur.uuid());
    let Some(mut e) = serveur::lire_garde(host, &RETOUR, holder) else { return Retour::AFaire };
    let avant = e.clone();
    let (constat, maison) = constater(host, joueur, &e, donner);
    let besoin = regles::besoin(constat);
    if besoin == Besoin::Rien {
        retenir_la_maison(&mut e, joueur.uuid(), maison);
    }
    let mut retour = if besoin == Besoin::Rien { Retour::Pret } else { Retour::AFaire };
    if donner {
        e.suivi = true;
        match besoin {
            Besoin::Rien => {
                dire_ou_est_la_maison(host, joueur, maison);
                // Le dernier lit en est loin : une nuit en route, ou un déménagement.
                let lit = lit_du_joueur(host, joueur);
                if lit.is_some() && maison.is_some_and(|p| !regles::y_habite(lit, p)) {
                    ecrire_message(host, joueur, "retour_demenage", vec![]);
                }
            }
            Besoin::Relier => ecrire_message(host, joueur, "retour_consigne", vec![]),
            Besoin::BoussoleReliee => {
                if let Some(p) = maison
                    && donner_boussole(host, joueur, &mut e, Some(p))
                {
                    retenir_la_maison(&mut e, joueur.uuid(), maison);
                    ecrire_message(host, joueur, "retour_boussole_donnee", vec![]);
                    retour = Retour::Donne;
                }
            }
            Besoin::Donner { magnetite, boussole } => {
                let a = magnetite && donner_magnetite(host, joueur, &mut e);
                let b = boussole && donner_boussole(host, joueur, &mut e, None);
                if a || b {
                    e.donne_le = Some(etat::game_time());
                    let cle = match (a, b) {
                        (true, true) => "retour_donne_deux",
                        (true, false) => "retour_donne_magnetite",
                        _ => "retour_donne_boussole",
                    };
                    ecrire_message(host, joueur, cle, vec![]);
                    ecrire_message(host, joueur, "retour_consigne", vec![]);
                    retour = Retour::Donne;
                }
            }
        }
    }
    if e != avant {
        serveur::ecrire_garde(host, &RETOUR, holder, e);
    }
    retour
}

/// « Votre boussole montre la maison : sud-ouest, un jour de marche. »
fn dire_ou_est_la_maison(host: &mut dyn ServerHost, joueur: PlayerRef, maison: Option<[i32; 3]>) {
    let en_surface = joueur.dimension(host).is_some_and(|d| d.to_string() == OVERWORLD);
    match (maison, position(host, joueur).filter(|_| en_surface)) {
        (Some(p), Some(ici)) => {
            let chemin = crate::jeu::format::joindre(chemin(ici, p).into(), ", ");
            ecrire_message(host, joueur, "retour_pret_ou", vec![chemin]);
        }
        _ => ecrire_message(host, joueur, "retour_pret", vec![]),
    }
}

/// La direction et la durée du chemin de `ici` à `p`.
fn chemin(ici: [i32; 3], p: [i32; 3]) -> [Text; 2] {
    let blocs = distance(ici, p);
    let duree = if blocs < regles::TOUT_PRES {
        message("marche_pres", vec![])
    } else {
        let (cle, nombre) = regles::duree_en_mots(regles::jours_de_marche(blocs, minutes_de_jour()));
        duree_texte(cle, nombre)
    };
    [message(cap(ici, p).cle(), vec![]), duree]
}

/// Le joueur porte-t-il une boussole reliée à une magnétite qui existe ? Où elle est par rapport à son
/// lit ne compte pas. Rien n'est chargé ni dit, une magnétite dans un chunk lointain compte comme en place.
pub fn montre_la_maison(host: &mut dyn ServerHost, joueur: PlayerRef) -> bool {
    if !etat::reglages().retour_garanti {
        return true;
    }
    let uuid = joueur.uuid();
    let Some(e) = serveur::lire_garde(host, &RETOUR, Holder::Player(uuid)) else { return false };
    let portes: Vec<Porte> = portes(host, joueur).into_iter().filter(|p| !perime(p, uuid, &e)).collect();
    let visee = boussole_active(&portes, uuid).map(|(_, p)| p);
    visee.is_some_and(|p| magnetite_en(host, p, false) != Some(false))
}

fn retenir_la_maison(e: &mut EtatRetour, uuid: u128, maison: Option<[i32; 3]>) {
    if let Some(p) = maison {
        e.maison = Some(p);
        e.donne_le = None;
        memoire(|m| m.maisons.insert(uuid, p));
    }
}

/// Donne une boussole du présage, reliée à `vers` s'il y en a une ; l'ancienne ne vaut plus.
fn donner_boussole(host: &mut dyn ServerHost, joueur: PlayerRef, e: &mut EtatRetour, vers: Option<[i32; 3]>) -> bool {
    let m = Marque { joueur: joueur.uuid(), lot: e.lot_boussole.saturating_add(1) };
    let s = match vers {
        Some(p) => boussole_reliee(host, p, m),
        None => objet(host, BOUSSOLE).and_then(|s| marque_sur(&s, m)),
    };
    let donne = s.is_some_and(|s| joueur.give_stack(host, s).is_ok());
    if donne {
        e.lot_boussole = m.lot;
    }
    donne
}

fn donner_magnetite(host: &mut dyn ServerHost, joueur: PlayerRef, e: &mut EtatRetour) -> bool {
    let m = Marque { joueur: joueur.uuid(), lot: e.lot_magnetite.saturating_add(1) };
    let donne = objet(host, MAGNETITE).and_then(|s| marque_sur(&s, m)).is_some_and(|s| joueur.give_stack(host, s).is_ok());
    if donne {
        e.lot_magnetite = m.lot;
    }
    donne
}

/// La position de la magnétite reliée du joueur, dans la Surface. Vue au plus tard cinq secondes après
/// l'avoir reliée ; la dernière connue si la boussole est perdue, aucune si la magnétite n'existe plus.
pub fn maison(joueur: PlayerRef) -> Option<[i32; 3]> {
    memoire(|m| m.maisons.get(&joueur.uuid()).copied())
}

// ---------------------------------------------------------------- chaque seconde

/// Une seconde d'un joueur : la ligne de la boussole en main, et toutes les cinq secondes son sac.
pub fn seconde(host: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    if serveur::en_arrivee(uuid) || joueur.is_spectator(host).unwrap_or(false) {
        return;
    }
    let r = etat::reglages();
    let a_dire: Vec<&'static str> = memoire(|m| m.a_dire.extract_if(.., |(u, _)| *u == uuid).map(|(_, c)| c).collect());
    for cle in a_dire {
        ecrire_message(host, joueur, cle, vec![]);
    }
    if r.retour_ligne {
        ligne_de_la_boussole(host, joueur);
    }
    // Dès la première seconde : d'ici là, un lit de voyage passerait pour la maison (`cartes::maison`).
    if memoire(|m| m.vus.insert(uuid)) || (etat::game_time() / 20 + (uuid % 5) as i64) % 5 == 0 {
        suivre(host, joueur);
    }
}

/// « Maison : sud-ouest, un jour et demi de marche », boussole en main ; dans le Nether, le portail
/// d'arrivée. La ligne ne repart que si elle change ou s'efface.
fn ligne_de_la_boussole(host: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let vivant = LivingRef::new(joueur.entity());
    let cible = [Hand::Main, Hand::Off]
        .into_iter()
        .filter_map(|h| vivant.hand_item(host, h))
        .filter(|s| s.item().id(host) == BOUSSOLE)
        .find_map(|s| reliee(&s));
    let dimension = joueur.dimension(host).map(|d| d.to_string()).unwrap_or_default();
    // Accroupi, la dernière halte (partie « voyage »).
    let accroupi = joueur.entity().is_shift_key_down(host).unwrap_or(false);
    let halte = if accroupi { crate::jeu::voyage::derniere_halte(uuid) } else { None };
    let vers = match (cible, dimension.as_str()) {
        (Some(_), OVERWORLD) if halte.is_some() => halte.map(|p| ("voyage_halte", p)),
        (Some(p), OVERWORLD) => Some(("retour_maison", p)),
        (Some(_), NETHER) => serveur::lire_garde(host, &RETOUR, Holder::Player(uuid)).and_then(|e| e.portail).map(|p| ("retour_portail", p)),
        _ => None,
    };
    let (Some((lieu, p)), Some(ici)) = (vers, position(host, joueur)) else {
        memoire(|m| m.lignes.remove(&uuid));
        return;
    };
    // Un message qui ne se dit qu'une fois garde ses trois secondes, comme la réponse du jeu à un clic ; la ligne se
    // repose ensuite. Le client retient aussi la ligne devant les autres messages du jeu (`cede_la_place`).
    if crate::jeu::eau::message_a_lire(uuid) {
        memoire(|m| m.lignes.remove(&uuid));
        return;
    }
    let blocs = distance(ici, p);
    let direction = cap(ici, p);
    let pres = blocs < regles::TOUT_PRES;
    let (duree, nombre) = regles::duree_en_mots(regles::jours_de_marche(blocs, minutes_de_jour()));
    let cle = format!("{lieu}|{}|{pres}|{duree}|{nombre:?}", direction.cle());
    let maintenant = etat::game_time();
    let a_poser = memoire(|m| match m.lignes.get(&uuid) {
        Some((avant, tic)) if *avant == cle && (0..REPOSER).contains(&(maintenant - tic)) => false,
        _ => {
            m.lignes.insert(uuid, (cle, maintenant));
            true
        }
    });
    if a_poser {
        let _ = joueur.action_bar(host, message(lieu, chemin(ici, p).into()));
    }
}

/// Client : une ligne arrive au-dessus de la barre. Celle de la boussole s'efface devant tout autre message, du jeu ou
/// d'un autre mod, encore affiché. Vrai si elle ne doit pas se montrer.
pub fn cede_la_place(ligne: &Text) -> bool {
    static AUTRE: Mutex<Option<Instant>> = Mutex::new(None);
    let mut autre = verrou(&AUTRE);
    if !est_la_ligne(ligne) {
        *autre = Some(Instant::now());
        return false;
    }
    autre.is_some_and(|t| t.elapsed() < A_L_ECRAN)
}

/// Le temps qu'un message reste au-dessus de la barre : 60 tics du client.
const A_L_ECRAN: Duration = Duration::from_secs(3);

/// Les clés de la ligne : la maison, le portail, la halte.
const LIGNES: [&str; 3] = ["retour_maison", "retour_portail", "voyage_halte"];

fn est_la_ligne(t: &Text) -> bool {
    matches!(&t.content, TextContent::Translatable { key, .. }
        if key.strip_prefix("message.realistic_survival.").is_some_and(|c| LIGNES.contains(&c)))
}

fn duree_texte(cle: &str, nombre: Option<u32>) -> Text {
    message(cle, nombre.map(|n| Text::literal(n.to_string())).into_iter().collect())
}

/// Minutes réelles de jour clair aujourd'hui : une heure du mod dure 50 s.
fn minutes_de_jour() -> f32 {
    etat::monde().ciel_du_jour().duree() * 50.0 / 60.0
}

fn position(host: &dyn ServerHost, joueur: PlayerRef) -> Option<[i32; 3]> {
    joueur.entity().position(host).map(|p| p.map(|v| v.floor() as i32))
}

/// Toutes les cinq secondes : la boussole gardée à la mort, les objets périmés, la magnétite connue, le
/// paquet perdu, le lever du jour et le demi-tour.
fn suivre(host: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    if !LivingRef::new(joueur.entity()).alive(host).unwrap_or(false) {
        return;
    }
    let r = etat::reglages();
    let holder = Holder::Player(uuid);
    let Some(mut e) = serveur::lire_garde(host, &RETOUR, holder) else { return };
    let avant = e.clone();
    if let Some(patch) = e.garde.take()
        && !rendre(host, joueur, &patch)
    {
        e.garde = Some(patch);
    }
    let tous = portes(host, joueur);
    for p in tous.iter().filter(|p| perime(p, uuid, &e)) {
        let _ = match p.lieu {
            Lieu::Sac(i) => joueur.set_inventory_slot(host, i, None),
            Lieu::Ender(i) => joueur.set_ender_chest_slot(host, i, None),
        };
    }
    let gardes: Vec<Porte> = tous.into_iter().filter(|p| !perime(p, uuid, &e)).collect();
    let visee = boussole_active(&gardes, uuid).map(|(_, p)| p);
    if let Some(p) = visee.filter(|p| magnetite_en(host, *p, false) != Some(false)) {
        // Reliée à l'instant : le joueur l'apprend, si un présage l'attendait.
        if e.maison != Some(p) && e.suivi && r.retour_garanti {
            dire_ou_est_la_maison(host, joueur, Some(p));
        }
        e.maison = Some(p);
        e.donne_le = None;
    }
    if let Some(p) = e.maison {
        if magnetite_en(host, p, false) == Some(false) {
            // Cassée : elle n'est plus la maison, le lit la remplace (`cartes::maison`).
            e.maison = None;
            memoire(|m| m.maisons.remove(&uuid));
        } else {
            memoire(|m| m.maisons.insert(uuid, p));
        }
    }
    let jour = etat::monde().jour();
    let leve = e.jour_vu != i64::MIN && jour > e.jour_vu;
    e.jour_vu = jour;
    if r.retour_garanti && e.suivi {
        if leve && visee.is_none() {
            au_lever_du_jour(host, joueur, &mut e, &r);
        }
        if e.donne_le.is_some_and(|t| etat::game_time().saturating_sub(t) > PAQUET_PERDU) {
            // Le paquet tombé au sol a disparu sans être ramassé : il revient, une fois par saison.
            let ecrit = e.clone();
            serveur::ecrire_garde(host, &RETOUR, holder, EtatRetour { donne_le: None, ..ecrit });
            let besoin = regles::besoin(constater(host, joueur, &e, true).0);
            match regles::perte(besoin, e.remplace, saison(&r)) {
                Perte::Rien => {}
                Perte::Expliquer => refuser(host, joueur, besoin, &r),
                Perte::Remplacer => {
                    if garantir(host, joueur, true) == Retour::Donne
                        && let Some(e) = serveur::lire_garde(host, &RETOUR, holder)
                    {
                        serveur::ecrire_garde(host, &RETOUR, holder, EtatRetour { remplace: Some(saison(&r)), ..e });
                    }
                }
            }
            return;
        }
    }
    if r.retour_demi_tour && visee.is_some() {
        prevenir_du_demi_tour(host, joueur, &mut e, jour);
    }
    if e != avant {
        serveur::ecrire_garde(host, &RETOUR, holder, e);
    }
}

/// La boussole perdue, jetée ou brûlée est remplacée au lever du jour, déjà reliée, si la magnétite
/// existe toujours ; une fois par saison.
fn au_lever_du_jour(host: &mut dyn ServerHost, joueur: PlayerRef, e: &mut EtatRetour, r: &Reglages) {
    let (constat, maison) = constater(host, joueur, e, true);
    let besoin = regles::besoin(constat);
    let (Besoin::BoussoleReliee, Some(p)) = (besoin, maison) else { return };
    if regles::perte(besoin, e.remplace, saison(r)) == Perte::Remplacer {
        if donner_boussole(host, joueur, e, Some(p)) {
            e.maison = Some(p);
            e.remplace = Some(saison(r));
            ecrire_message(host, joueur, "retour_boussole_retrouvee", vec![]);
        }
    } else if e.refus_dit.replace(saison(r)) != Some(saison(r)) {
        ecrire_message(host, joueur, "retour_boussole_a_refaire", vec![]);
    }
}

fn saison(r: &Reglages) -> i64 {
    crate::domaine::cartes::saison_absolue(etat::monde().jour(), r.jours_par_saison.max(1))
}

/// Dit, une fois par saison, ce que le joueur doit retrouver ou refaire lui-même.
fn refuser(host: &mut dyn ServerHost, joueur: PlayerRef, besoin: Besoin, r: &Reglages) {
    let holder = Holder::Player(joueur.uuid());
    let Some(e) = serveur::lire_garde(host, &RETOUR, holder).filter(|e| e.refus_dit != Some(saison(r))) else { return };
    let cle = if matches!(besoin, Besoin::Donner { boussole: false, .. }) { "retour_magnetite_a_refaire" } else { "retour_boussole_a_refaire" };
    ecrire_message(host, joueur, cle, vec![]);
    serveur::ecrire_garde(host, &RETOUR, holder, EtatRetour { refus_dit: Some(saison(r)), ..e });
}

/// « Demi-tour : il reste juste assez de jour pour rentrer », une fois par jour, au moment où la marge
/// s'épuise.
fn prevenir_du_demi_tour(host: &mut dyn ServerHost, joueur: PlayerRef, e: &mut EtatRetour, jour: i64) {
    let uuid = joueur.uuid();
    let dehors = joueur.dimension(host).is_some_and(|d| d.to_string() == OVERWORLD);
    let (Some(maison), Some(ici)) = (e.maison.filter(|_| dehors), position(host, joueur)) else { return };
    // La maison, ou une halte plus proche (partie « voyage »).
    let (maison, halte) = crate::jeu::voyage::refuge(uuid, ici, maison);
    let m = etat::monde();
    let ciel = m.ciel_du_jour();
    // Secondes réelles jusqu'au coucher : le jour dure `duree` heures de 50 s.
    let reste = ciel.duree() * 50.0 - (ciel.reel_depuis_lever(m.day_time) / 20.0) as f32;
    let blocs = distance(ici, maison);
    let marge = regles::marge_du_retour(blocs, reste);
    let avant = memoire(|m| m.marges.insert(uuid, (jour, marge))).filter(|(j, _)| *j == jour).map(|(_, v)| v);
    if reste > 0.0 && regles::demi_tour(avant, marge, blocs, e.demi_tour_dit == jour) {
        e.demi_tour_dit = jour;
        let cle = if halte { "voyage_demi_tour_halte" } else { "retour_demi_tour" };
        ecrire_message(host, joueur, cle, chemin(ici, maison).into());
    }
}

// ---------------------------------------------------------------- mort et dimensions

/// Un joueur meurt : sa boussole reliée quitte le butin, pour lui revenir à la réapparition.
pub fn mort(host: &mut dyn ServerHost, uuid: u128, butin: &mut Vec<ItemDrop>) {
    if !etat::reglages().retour_garanti {
        return;
    }
    let holder = Holder::Player(uuid);
    let Some(mut e) = serveur::lire_garde(host, &RETOUR, holder) else { return };
    let candidates: Vec<(usize, bool, bool)> = butin
        .iter()
        .enumerate()
        .filter(|(_, d)| d.stack.item().id(host) == BOUSSOLE)
        .filter_map(|(i, d)| {
            let p = reliee(&d.stack)?;
            let m = marque(&d.stack);
            // Une boussole périmée part au butin et s'efface dès qu'on la ramasse.
            if m.is_some_and(|m| m.joueur == uuid && m.lot != e.lot_boussole) {
                return None;
            }
            Some((i, m.is_some_and(|m| m.joueur == uuid), e.maison == Some(p)))
        })
        .collect();
    let Some((i, ..)) = candidates.iter().copied().max_by_key(|(i, presage, maison)| (*presage, *maison, std::cmp::Reverse(*i))) else {
        return;
    };
    let Some(patch) = butin[i].stack.components().map(Compound::from) else { return };
    e.garde = Some(patch);
    if RETOUR.set(host.attachments(), holder, Garde::de(e)).is_err() {
        // Rien n'est gardé : la boussole reste au butin.
        return;
    }
    match butin[i].stack.clone().shrink(1) {
        Some(reste) => butin[i].stack = reste,
        None => {
            butin.remove(i);
        }
    }
}

/// Rend la boussole gardée à la mort. Vrai si c'est fait, ou si elle est illisible (rien à attendre).
fn rendre(host: &mut dyn ServerHost, joueur: PlayerRef, patch: &Compound) -> bool {
    let Some(mut s) = objet(host, BOUSSOLE) else { return false };
    if s.apply_components(patch).is_err() {
        journal_une_fois("boussole gardée", "la boussole gardée à la mort ne se relit pas : elle est perdue");
        return true;
    }
    joueur.give_stack(host, s).is_ok()
}

/// Un joueur change de dimension : le portail du Nether par lequel il entre se retient.
pub fn change_de_dimension(host: &mut dyn ServerHost, uuid: u128, de: &str, vers: &str) {
    if vers != NETHER || de != OVERWORLD {
        return;
    }
    let Some(joueur) = host.player(uuid) else { return };
    let Some(p) = position(host, joueur) else { return };
    let holder = Holder::Player(uuid);
    if let Some(e) = serveur::lire_garde(host, &RETOUR, holder) {
        serveur::ecrire_garde(host, &RETOUR, holder, EtatRetour { portail: Some(p), ..e });
    }
}

// ---------------------------------------------------------------- la magnétite du présage

/// Relit une fois les magnétites posées d'un niveau, et les réécrit quand elles ont changé (tic du
/// niveau, une fois par seconde).
pub fn appliquer(host: &mut dyn ServerHost, ici: LevelRef) {
    if ici.game_time(host).unwrap_or(1) % 20 != 0 {
        return;
    }
    if CLE_MAGNETITE.get().is_none()
        && let Some(s) = objet(host, MAGNETITE)
    {
        let _ = CLE_MAGNETITE.set(s.item());
    }
    let Some(dimension) = ici.dimension().id(host) else { return };
    if !memoire(|m| m.poses.contains_key(&dimension)) {
        match MAGNETITES.get(host.attachments(), Holder::Level) {
            Ok(t) => {
                memoire(|m| m.poses.insert(dimension.clone(), (t, false)));
            }
            Err(e) => {
                journal_une_fois("magnétites illisibles", &format!("la pièce jointe des magnétites ne se lit pas ({e:?}) : on réessaie"));
                return;
            }
        }
    }
    let parties = PARTIES.prendre_pour(host, ici);
    // Une magnétite reposée depuis au même endroit garde sa note neuve.
    let parties: Vec<[i32; 3]> =
        parties.into_iter().filter(|p| lecture::bloc_a(host, ici, *p).is_none_or(|b| &*b.nom != MAGNETITE)).collect();
    let a_ecrire = memoire(|m| {
        if let Some((t, change)) = m.poses.get_mut(&dimension).filter(|_| !parties.is_empty()) {
            let n = t.blocs.len();
            t.blocs.retain(|b| !parties.contains(&b.0));
            *change |= t.blocs.len() != n;
        }
        m.poses.get_mut(&dimension).filter(|(t, change)| *change && t.inconnu.is_none()).map(|(t, change)| {
            *change = false;
            t.clone()
        })
    });
    if let Some(t) = a_ecrire {
        serveur::ecrire(host, &MAGNETITES, Holder::Level, t);
    }
}

fn magnetite_du_presage(dimension: &str, pos: [i32; 3]) -> Option<Marque> {
    memoire(|m| {
        let (t, _) = m.poses.get(dimension)?;
        t.blocs.iter().find(|b| b.0 == pos).map(|&(_, joueur, lot)| Marque { joueur, lot })
    })
}

/// Une magnétite se pose (`entity_place`) : celle du présage est notée avec sa place.
pub fn pose(host: &mut dyn ServerHost, event: &EntityPlaceEvent) {
    if host.block_state_string(event.state).as_deref() != Some(MAGNETITE) {
        return;
    }
    let Some(placeur) = event.placer else { return };
    let Some(dimension) = placeur.level(host).and_then(|l| l.dimension().id(host)) else { return };
    let vivant = LivingRef::new(placeur);
    let m = [Hand::Main, Hand::Off]
        .into_iter()
        .filter_map(|h| vivant.hand_item(host, h))
        .filter(|s| s.item().id(host) == MAGNETITE)
        .find_map(|s| marque(&s));
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    memoire(|t| {
        // Pas encore relu (première seconde du monde) : ne pas écrire par-dessus ce qui est gardé.
        let Some((t, change)) = t.poses.get_mut(&dimension) else { return };
        let n = t.blocs.len();
        t.blocs.retain(|b| b.0 != pos);
        *change |= t.blocs.len() != n;
        if let Some(m) = m.filter(|_| t.blocs.len() < MAX_MAGNETITES) {
            t.blocs.push((pos, m.joueur, m.lot));
            *change = true;
        }
    });
    if m.is_some()
        && let Some(j) = placeur.uuid(host).and_then(|u| host.player(u))
    {
        dire(host, j, "retour_magnetite_posee", vec![]);
    }
}

/// Une magnétite cassée (`block_drops`, en lecture seule) : celle du présage rend son objet marqué, et
/// le joueur dont elle était la maison est prévenu.
pub fn casse(dimension: &str, pos: [i32; 3], casseur: Option<u128>, butin: &mut [ItemDrop]) {
    if let Some(m) = magnetite_du_presage(dimension, pos) {
        for d in butin.iter_mut().filter(|d| CLE_MAGNETITE.get() == Some(&d.stack.item())) {
            if let Some(s) = marque_sur(&d.stack, m) {
                d.stack = s;
            }
        }
    }
    if dimension != OVERWORLD {
        return;
    }
    memoire(|m| {
        let prevenus: Vec<u128> = m.maisons.iter().filter(|(u, p)| **p == pos && Some(**u) == casseur).map(|(u, _)| *u).collect();
        m.a_dire.extend(prevenus.into_iter().map(|u| (u, "retour_magnetite_cassee")));
    });
}

/// Hook `block_changed` : une magnétite a quitté sa place, sa note s'oubliera au tic du niveau.
pub fn bloc_change(level: &dyn mod_api::LevelHost, dimension: &str, pos: [i32; 3], old: mod_api::BlockState, new: mod_api::BlockState) {
    if level.state_block(old) == Some(MAGNETITE) && level.state_block(new) != Some(MAGNETITE) {
        PARTIES.pousser_une_fois(dimension, pos);
    }
}

/// Le bloc d'un butin est-il une magnétite ?
pub fn est_magnetite(level: &dyn mod_api::LevelHost, state: mod_api::BlockState) -> bool {
    level.state_block(state) == Some(MAGNETITE)
}

/// Une explosion épargne les magnétites du présage.
pub fn epargner(dimension: &str, blocs: &mut Vec<[i32; 3]>) {
    if blocs.is_empty() || !etat::reglages().retour_garanti {
        return;
    }
    memoire(|m| {
        if let Some((t, _)) = m.poses.get(dimension).filter(|(t, _)| !t.blocs.is_empty()) {
            blocs.retain(|p| !t.blocs.iter().any(|b| b.0 == *p));
        }
    });
}

// ---------------------------------------------------------------- textes

/// La ligne d'infobulle d'un objet du présage.
pub fn infobulle(stack: &ItemStack) -> Option<Text> {
    marque(stack).map(|_| Text::translate("infobulle.realistic_survival.presage".to_string(), vec![]))
}

/// L'état du retour pour `/survie boussole`.
pub fn lignes_etat(host: &mut dyn ServerHost, joueur: PlayerRef) -> Vec<Text> {
    let Some(e) = serveur::lire_garde(host, &RETOUR, Holder::Player(joueur.uuid())) else { return Vec::new() };
    // Ce que la boussole montre, où que soit le lit : la même règle que les cartes.
    let (constat, maison) = constater(host, joueur, &e, false);
    let mut l = vec![message(
        match regles::besoin(constat) {
            Besoin::Rien => "cmd_boussole_prete",
            Besoin::Relier => "cmd_boussole_a_relier",
            Besoin::BoussoleReliee => "cmd_boussole_perdue",
            Besoin::Donner { .. } => "cmd_boussole_manque",
        },
        vec![],
    )];
    if let (Some(p), Some(ici)) = (maison, position(host, joueur)) {
        let entier = |v: i32| Text::literal(v.to_string());
        l.push(message(
            "cmd_boussole_maison",
            vec![entier(p[0]), entier(p[1]), entier(p[2]), nombre_texte(distance(ici, p), 0), crate::jeu::lieux::au_nord(ici, p)],
        ));
    }
    l.push(message(if e.suivi { "cmd_boussole_suivie" } else { "cmd_boussole_pas_suivie" }, vec![]));
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_marque_se_garde_et_se_relit() {
        let m = Marque { joueur: u128::MAX - 3, lot: 4 };
        let mut d = Compound::new();
        d.insert("autre".into(), Tag::Int(1));
        ecrire_marque(&mut d, m);
        assert_eq!(marque_des_donnees(&d), Some(m));
        assert_eq!(d.len(), 2);
        assert_eq!(marque_des_donnees(&Compound::new()), None);
        // Une marque forgée ou abîmée n'en est pas une.
        let mut c = Compound::new();
        c.insert("joueur".into(), Tag::String("pas un nombre".into()));
        c.insert("lot".into(), Tag::Int(1));
        d.insert(MARQUE.into(), Tag::Compound(c));
        assert_eq!(marque_des_donnees(&d), None);
    }

    #[test]
    fn le_lien_d_une_boussole_se_lit_comme_il_s_ecrit() {
        assert_eq!(cible_du_lien(&lien_vers([-10, 70, 1_600])), Some((OVERWORLD.to_string(), [-10, 70, 1_600])));
        // Déliée par le jeu : le composant reste, sans cible.
        let mut c = Compound::new();
        c.insert("tracked".into(), Tag::Byte(1));
        assert_eq!(cible_du_lien(&Tag::Compound(c)), None);
        // La position peut venir en liste de nombres.
        let mut t = Compound::new();
        t.insert("dimension".into(), Tag::String(NETHER.into()));
        t.insert("pos".into(), Tag::List(vec![Tag::Int(1), Tag::Int(2), Tag::Int(3)]));
        let mut c = Compound::new();
        c.insert("target".into(), Tag::Compound(t));
        assert_eq!(cible_du_lien(&Tag::Compound(c)), Some((NETHER.to_string(), [1, 2, 3])));
    }

    #[test]
    fn casser_sa_magnetite_previent_et_une_explosion_epargne_celle_du_presage() {
        let mut butin: Vec<ItemDrop> = Vec::new();
        memoire(|m| m.maisons.insert(7, [1, 2, 3]));
        casse(OVERWORLD, [1, 2, 3], Some(7), &mut butin);
        casse(OVERWORLD, [1, 2, 3], Some(8), &mut butin);
        casse(NETHER, [1, 2, 3], Some(7), &mut butin);
        let t = MagnetitesPosees { blocs: vec![([5, 6, 7], 7, 1)], inconnu: None };
        memoire(|m| m.poses.insert("essai:monde".into(), (t, false)));
        let mut blocs = vec![[5, 6, 7], [5, 6, 8]];
        epargner("essai:monde", &mut blocs);
        assert_eq!(blocs, vec![[5, 6, 8]]);
        assert_eq!(memoire(|m| m.a_dire.clone()), vec![(7, "retour_magnetite_cassee")], "celui qui casse sa maison");
        oublier(7);
        assert!(memoire(|m| m.a_dire.is_empty() && m.maisons.is_empty()));
    }

    /// Chaque clé que le retour, la nuit et le couchage peuvent dire existe dans les deux langues.
    #[test]
    fn chaque_message_du_lot_est_traduit() {
        use crate::jeu::langue::essais::table;
        let (fr, en) = (table("fr_fr"), table("en_us"));
        let source = [
            include_str!("boussole.rs"),
            include_str!("nuit.rs"),
            include_str!("couchage.rs"),
            include_str!("../domaine/retour.rs"),
        ]
        .concat();
        let prefixes = ["retour_", "nuit_", "couchage_", "couches_", "couchages_", "marche_", "cap_", "cmd_boussole_", "sac_"];
        // Ce qui n'est pas un message : identifiant du modificateur, infobulles vérifiées plus bas.
        let infobulles = ["couchage_froid", "couchage_couches", "couchage_doubler", "sac_geste"];
        let mut n = 0;
        for mot in source.split('"') {
            if !prefixes.iter().any(|p| mot.starts_with(p)) || !mot.chars().all(|c| c.is_ascii_lowercase() || c == '_') || mot.ends_with('_') {
                continue;
            }
            let espace = if infobulles.contains(&mot) { "infobulle" } else { "message" };
            let cle = format!("{espace}.realistic_survival.{mot}");
            assert!(fr.contains_key(&cle) && en.contains_key(&cle), "{cle}");
            n += 1;
        }
        assert!(n > 50, "{n}");
        assert!(fr.contains_key("infobulle.realistic_survival.presage"));
    }

    #[test]
    fn la_ligne_de_la_maison_se_lit() {
        use crate::jeu::langue::essais::{rendre, table};
        let (fr, en) = (table("fr_fr"), table("en_us"));
        let t = message("retour_maison", vec![message("cap_sud_ouest", vec![]), duree_texte("marche_un_jour_et_demi", None)]);
        assert_eq!(rendre(&t, &fr), "Maison\u{a0}: sud-ouest, un jour et demi de marche");
        assert_eq!(rendre(&t, &en), "Home: southwest, a day and a half's walk");
        assert_eq!(rendre(&duree_texte("marche_jours", Some(3)), &fr), "3 jours de marche");
    }

    #[test]
    fn la_ligne_attend_qu_un_message_du_jeu_soit_lu() {
        let ligne = |cle: &str| message(cle, vec![message("cap_sud", vec![])]);
        assert!(!cede_la_place(&ligne("retour_maison")), "rien d'autre à l'écran");
        assert!(!cede_la_place(&Text::translate("block.minecraft.bed.obstructed", vec![])), "un message du jeu passe toujours");
        assert!(LIGNES.iter().all(|c| cede_la_place(&ligne(c))));
        assert!(!est_la_ligne(&ligne("retour_magnetite_posee")) && !est_la_ligne(&Text::literal("retour_maison")));
    }
}
