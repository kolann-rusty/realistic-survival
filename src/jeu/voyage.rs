//! Le voyage (partie « voyage » des cartes) : la tente qu'on monte et qu'on plie, le réchaud, les haltes, le repas
//! d'expédition, l'autonomie de la maison, le climat d'un lieu lointain, le bilan et la fin de l'almanach. Les
//! règles sont dans `domaine::voyage`.
//!
//! La tente est deux blocs posés un bloc au-dessus du sol : le sol reste libre pour un sac de couchage. L'état d'un
//! joueur (`etat::ROUTE`) vit en mémoire, sa pièce jointe n'en est que la copie gardée et envoyée à son client.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use mod_api::{
    BlockFace, BlockState, BlockUpdateFlags, ClientHost, Compound, Hand, Holder, Host, ItemPlace, ItemStack, LevelRef, LivingRef,
    PlayerRef, ServerHost, SupportType, Text,
};

use crate::domaine::cartes::{Bilan, Evenement};
use crate::domaine::corps::CONFORT_PLAT_CHAUD;
use crate::domaine::couchage::{SAC, pied_du_lit, tete_du_lit};
use crate::domaine::eau::{Contenu, Gourde};
use crate::domaine::elevage::{self, Fourrage};
use crate::domaine::lieux::{Lieu, distance};
use crate::domaine::maladie::Provenance;
use crate::domaine::nutrition::{Aliment, apport};
use crate::domaine::voyage::{self as regles, BilanVu, Halte, Inventaire, RECHAUD, Route, TENTE, TENTE_PLIEE};
use crate::jeu::bouilloire::{etat_texte, main_nue, poser, proprietes};
use crate::jeu::couchage::objet;
use crate::jeu::eau::{self, dire, ecrire as ecrire_message, son};
use crate::jeu::etat::{self, Garde, MAX_RECHAUDS, Popote, Popotes, RECHAUDS, ROUTE, verrou};
use crate::jeu::file::FileParDimension;
use crate::jeu::lecture::{self, bloc_a, est_air};
use crate::jeu::{cartes, foyer, fraicheur, gourde, lieux, reserves, serveur};

/// La relique de l'almanach complet.
pub const ALMANACH: &str = "realistic_survival:complete_almanac";

/// Côté serveur : ses réglages.
fn actif() -> bool {
    etat::reglages().modules.voyage
}

/// Côté client : ce que le serveur a dit, pas les réglages d'ici.
fn actif_client() -> bool {
    etat::du_serveur(etat::VOYAGE_DU_SERVEUR)
}

// ---------------------------------------------------------------- blocs

/// La tente montée et le réchaud, déclarés en code (`contenu::blocs`).
pub fn blocs() -> Vec<mod_api::Block> {
    use mod_api::{Block, BlockProperties, BlockShapes, BlockStateProperty, PushReaction, StateLight};
    let px = |v: f64| v / 16.0;
    let formes = |boites: Vec<[f64; 6]>| BlockShapes { properties: Vec::new(), values: BTreeMap::new(), default: Some(boites) };
    let choix = |v: &[&str]| BlockStateProperty::Enum { values: v.iter().map(|x| x.to_string()).collect() };

    let mut tente = Block::new(TENTE, "minecraft:white_wool").with_item(false);
    tente.block_item = Some(TENTE_PLIEE.into());
    tente.properties = BlockProperties {
        hardness: Some(0.3),
        occludes: Some(false),
        push_reaction: Some(PushReaction::Immoveable),
        ..BlockProperties::default()
    };
    tente.state_properties =
        BTreeMap::from([("facing".to_string(), choix(&["north", "south", "west", "east"])), ("part".to_string(), choix(&["foot", "head"]))]);
    tente.default_state = BTreeMap::from([("facing".to_string(), "north".to_string()), ("part".to_string(), "foot".to_string())]);
    // Le contour suit les pans, en escalier ; le bas des pans, sous ce bloc, se traverse.
    let pans = [(1.4, 0.0, 3.4, 5.0), (12.6, 0.0, 14.6, 5.0), (3.4, 5.0, 5.5, 10.0), (10.5, 5.0, 12.6, 10.0), (5.5, 10.0, 10.5, 16.0)];
    let en_z: Vec<[f64; 6]> = pans.iter().map(|&(a, y0, b, y1)| [px(a), px(y0), 0.0, px(b), px(y1), 1.0]).collect();
    let en_x: Vec<[f64; 6]> = pans.iter().map(|&(a, y0, b, y1)| [0.0, px(y0), px(a), 1.0, px(y1), px(b)]).collect();
    tente.shapes = Some(BlockShapes {
        properties: vec!["facing".into()],
        values: BTreeMap::from([
            ("north".to_string(), en_z.clone()),
            ("south".to_string(), en_z.clone()),
            ("west".to_string(), en_x.clone()),
            ("east".to_string(), en_x),
        ]),
        default: Some(en_z),
    });
    // Le faîte seul arrête : on se tient dessous debout (1,8 bloc), la pluie et la neige du jeu s'y arrêtent.
    tente.collision_shapes = Some(formes(vec![[0.0, px(12.9), 0.0, 1.0, 1.0, 1.0]]));

    let mut rechaud = Block::new(RECHAUD, "minecraft:iron_block");
    rechaud.properties = BlockProperties {
        hardness: Some(0.8),
        explosion_resistance: Some(3.0),
        requires_tool: Some(false),
        sounds: Some("minecraft:copper_block".into()),
        occludes: Some(false),
        push_reaction: Some(PushReaction::Immoveable),
        ..BlockProperties::default()
    };
    rechaud.shapes = Some(formes(vec![[px(3.0), 0.0, px(3.0), px(13.0), px(8.0), px(13.0)], [px(5.0), px(8.0), px(5.0), px(11.0), px(13.0), px(11.0)]]));
    rechaud.state_properties = BTreeMap::from([
        ("lit".to_string(), choix(&["false", "true"])),
        ("charge".to_string(), BlockStateProperty::Enum { values: crate::domaine::chauffage::valeurs_de_charge() }),
        ("popote".to_string(), choix(&["non", "eau", "prete"])),
    ]);
    rechaud.default_state = BTreeMap::from([
        ("lit".to_string(), "false".to_string()),
        ("charge".to_string(), "0".to_string()),
        ("popote".to_string(), "non".to_string()),
    ]);
    rechaud.state_light =
        Some(StateLight { properties: vec!["lit".into()], values: BTreeMap::from([("true".to_string(), 10), ("false".to_string(), 0)]), default: Some(0) });
    vec![tente, rechaud]
}

/// La ligne d'infobulle d'un ragoût ou d'une soupe.
pub fn infobulle(id: &str) -> Option<Text> {
    actif_client().then(|| infobulle_du_plat(id)).flatten()
}

fn infobulle_du_plat(id: &str) -> Option<Text> {
    regles::plat_chaud(id).then(|| {
        let args = vec![
            crate::jeu::format::nombre_texte(CONFORT_PLAT_CHAUD, 0),
            Text::literal((regles::DUREE_REPAS / 1_200).to_string()),
        ];
        Text::translate("infobulle.realistic_survival.plat_chaud".to_string(), args)
    })
}

// ---------------------------------------------------------------- état d'un joueur

static ROUTES: LazyLock<RwLock<HashMap<u128, Arc<Route>>>> = LazyLock::new(|| RwLock::new(HashMap::new()));

fn route(uuid: u128) -> Option<Arc<Route>> {
    ROUTES.read().unwrap_or_else(|e| e.into_inner()).get(&uuid).cloned()
}

/// L'état d'un joueur, lu une fois ; `None` si sa pièce jointe ne se lit pas ou vient d'une version plus récente.
fn charger(h: &mut dyn ServerHost, uuid: u128) -> Option<Arc<Route>> {
    if let Some(r) = route(uuid) {
        return Some(r);
    }
    let g = serveur::lire(h, &ROUTE, Holder::Player(uuid)).filter(|g| g.inconnu.is_none())?;
    let r = Arc::new(g.val);
    ROUTES.write().unwrap_or_else(|e| e.into_inner()).insert(uuid, r.clone());
    Some(r)
}

/// Change l'état d'un joueur ; il ne s'écrit, et ne part au client, que s'il a changé.
fn modifier<T>(h: &mut dyn ServerHost, uuid: u128, f: impl FnOnce(&mut Route) -> T) -> Option<T> {
    let avant = charger(h, uuid)?;
    let mut neuf = Route::clone(&avant);
    let r = f(&mut neuf);
    if neuf != *avant {
        ROUTES.write().unwrap_or_else(|e| e.into_inner()).insert(uuid, Arc::new(neuf.clone()));
        serveur::ecrire(h, &ROUTE, Holder::Player(uuid), Garde { val: neuf, inconnu: None });
    }
    Some(r)
}

/// Les joueurs dont le minage est accéléré : leur modificateur est posé.
static MINEURS: Mutex<Option<HashSet<u128>>> = Mutex::new(None);
/// La place de chaque joueur au dernier regard : on ne cherche un campement qu'autour de qui s'arrête.
static PLACES: Mutex<Option<HashMap<u128, [i32; 3]>>> = Mutex::new(None);

// ---------------------------------------------------------------- évènements et secondes

/// Une carte s'expose, commence, finit ou est conjurée. L'almanach se regarde à la seconde des joueurs : ceux qui
/// étaient absents l'apprennent aussi.
pub fn evenement(_h: &mut dyn ServerHost, _e: &Evenement) {}

/// Une fois par seconde et par joueur.
pub fn seconde(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    if !actif() {
        // Module coupé en cours de partie : le minage accéléré s'arrête aussi.
        accelerer_le_minage(h, joueur);
        return;
    }
    if serveur::en_arrivee(uuid) || joueur.is_spectator(h).unwrap_or(false) {
        return;
    }
    if charger(h, uuid).is_none() || !LivingRef::new(joueur.entity()).alive(h).unwrap_or(false) {
        return;
    }
    accelerer_le_minage(h, joueur);
    // Le travail long s'étale : chaque joueur a sa seconde.
    let t = etat::game_time() / 20 + (uuid % 60) as i64;
    if t % 5 == 0 {
        suivre_les_haltes(h, joueur);
    }
    if t % 60 == 0 || (t % 10 == 0 && route(uuid).is_some_and(|r| r.releve.is_none())) {
        relever_la_maison(h, joueur);
    }
    if t % 10 == 5 {
        finir_l_almanach(h, joueur);
    }
}

/// Une fois par seconde et par niveau chargé : l'eau des réchauds.
pub fn seconde_du_monde(h: &mut dyn ServerHost, ici: LevelRef) {
    chauffer(h, ici);
}

/// Un joueur s'en va : son état est déjà écrit.
pub fn oublier(uuid: u128) {
    ROUTES.write().unwrap_or_else(|e| e.into_inner()).remove(&uuid);
    if let Some(m) = verrou(&MINEURS).as_mut() {
        m.remove(&uuid);
    }
    if let Some(p) = verrou(&PLACES).as_mut() {
        p.remove(&uuid);
    }
}

/// Le monde se ferme.
pub fn oublier_le_monde() {
    ROUTES.write().unwrap_or_else(|e| e.into_inner()).clear();
    *verrou(&MINEURS) = None;
    *verrou(&PLACES) = None;
    *verrou(&SILENCES) = None;
    *verrou(&POPOTES) = None;
    *verrou(&NUITS) = None;
    PARTIES.vider();
}

// ---------------------------------------------------------------- tente

/// Le joueur dont la tête est en `tete` est-il sous une tente montée ?
pub fn sous_tente(h: &dyn Host, level: LevelRef, tete: [i32; 3]) -> bool {
    actif() && bloc_a(h, level, tete).is_some_and(|b| &*b.nom == TENTE)
}

/// Les tentes défaites sans passer par `plier` : la place de leur entrée et leur sens.
static PARTIES: FileParDimension<Tente> = FileParDimension::new(256);
/// Les tentes que le mod ou un joueur en créatif retire : leur départ ne lâche rien. Une note ne vaut que jusqu'au
/// prochain passage de `ramasser_les_tentes`, au tic suivant : plus vieille, elle ferait perdre la tente remontée au
/// même endroit. Le sens en fait partie : la tente remontée tournée autrement n'est pas celle qu'on a pliée.
static SILENCES: Mutex<Option<HashSet<(String, Tente)>>> = Mutex::new(None);
/// La place de l'entrée d'une tente et son sens.
type Tente = ([i32; 3], String);

fn taire(dimension: &str, pied: [i32; 3], sens: &str) {
    let mut g = verrou(&SILENCES);
    let t = g.get_or_insert_with(HashSet::new);
    if t.len() > 256 {
        t.clear();
    }
    t.insert((dimension.to_string(), (pied, sens.to_string())));
}

/// Une tente se monte ici : son départ rendra la toile.
fn parler(dimension: &str, pied: [i32; 3], sens: &str) {
    if let Some(t) = verrou(&SILENCES).as_mut() {
        t.remove(&(dimension.to_string(), (pied, sens.to_string())));
    }
}

/// Prend les notes de ce niveau : il n'en reste aucune.
fn prendre_les_silences(dimension: &str) -> HashSet<Tente> {
    verrou(&SILENCES).as_mut().map(|t| t.extract_if(|(d, _)| d == dimension).map(|(_, p)| p).collect()).unwrap_or_default()
}

/// L'entrée et le sens de la tente dont une moitié est en `pos`.
fn tente_a(h: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<([i32; 3], String)> {
    let texte = etat_texte(h, level, pos)?;
    if texte.split('[').next() != Some(TENTE) {
        return None;
    }
    let p = proprietes(&texte);
    let sens = p.get("facing").copied().unwrap_or("north").to_string();
    Some((pied_de(pos, p.get("part").copied().unwrap_or("foot"), &sens), sens))
}

fn pied_de(pos: [i32; 3], moitie: &str, sens: &str) -> [i32; 3] {
    if moitie == "head" { pied_du_lit(pos, sens) } else { pos }
}

/// Où se monterait la tente : le sens, les deux cases du sol, et si un sac de couchage y est déjà. `None` : ce
/// clic n'est pas pour elle (le flanc d'un mur, le dessus d'un coffre).
fn emplacement(h: &dyn Host, joueur: PlayerRef, level: LevelRef, pos: [i32; 3], face: [i32; 3]) -> Option<(String, [[i32; 3]; 2], bool)> {
    let bloc = bloc_a(h, level, pos)?;
    if &*bloc.nom == SAC {
        let texte = etat_texte(h, level, pos)?;
        let p = proprietes(&texte);
        let sens = p.get("facing").copied().unwrap_or("north").to_string();
        let tete = tete_du_lit(pos, p.get("part").copied().unwrap_or("head"), &sens);
        return Some((sens.clone(), [pied_du_lit(tete, &sens), tete], true));
    }
    let pied = if bloc.passable {
        pos
    } else if face == [0, 1, 0] && level.block_face_sturdy(h, pos, BlockFace::Up, SupportType::Full) == Some(true) {
        [pos[0], pos[1] + 1, pos[2]]
    } else {
        return None;
    };
    let sens = regles::regard(joueur.entity().rotation(h)?[0]).to_string();
    let fond = tete_du_lit(pied, "foot", &sens);
    Some((sens, [pied, fond], false))
}

/// Pourquoi la tente ne tient pas là, s'il y a une raison.
fn refus(h: &dyn Host, level: LevelRef, cases: &[[i32; 3]; 2], sac: bool) -> Option<&'static str> {
    for c in cases {
        let dessous = [c[0], c[1] - 1, c[2]];
        if !sac {
            if level.block_face_sturdy(h, dessous, BlockFace::Up, SupportType::Full) != Some(true) {
                return Some("tente_sol_plat");
            }
            // L'air passe aussi dans l'eau et la lave : on n'y campe pas.
            let libre = |b: &lecture::InfoBloc| b.passable && !b.nom.ends_with("water") && &*b.nom != "minecraft:lava";
            if !bloc_a(h, level, *c).is_some_and(|b| libre(&b) || &*b.nom == SAC) {
                return Some("tente_place");
            }
        }
        if !bloc_a(h, level, [c[0], c[1] + 1, c[2]]).is_some_and(|b| est_air(&b.nom)) {
            return Some("tente_place");
        }
    }
    None
}

fn monter(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, main: Hand, pile: &ItemStack, sens: &str, cases: [[i32; 3]; 2], sac: bool) {
    if let Some(cle) = refus(h, level, &cases, sac) {
        dire(h, joueur, cle, vec![]);
        return;
    }
    let haut = cases.map(|c| [c[0], c[1] + 1, c[2]]);
    for (k, (p, moitie)) in haut.into_iter().zip(["foot", "head"]).enumerate() {
        if !poser(h, level, p, &format!("{TENTE}[facing={sens},part={moitie}]")) {
            if k == 1 {
                retirer(h, joueur, level, haut[0], sens);
            }
            return;
        }
    }
    if let Some(d) = joueur.dimension(h) {
        parler(&d.to_string(), haut[0], sens);
    }
    if !joueur.is_creative(h).unwrap_or(false) {
        let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, pile.clone().shrink(1));
    }
    son(h, joueur, "minecraft:block.wool.place");
    dire(h, joueur, if sac { "tente_montee_sac" } else { "tente_montee" }, vec![]);
}

/// Ôte les deux moitiés de la tente dont l'entrée est en `pied`, sans rien lâcher.
fn retirer(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, pied: [i32; 3], sens: &str) {
    let Some(dimension) = joueur.dimension(h).map(|d| d.to_string()) else { return };
    effacer(h, level, &dimension, pied, sens);
}

fn effacer(h: &mut dyn ServerHost, level: LevelRef, dimension: &str, pied: [i32; 3], sens: &str) {
    let Some(air) = h.block_state_id("minecraft:air") else { return };
    for p in moities(pied, sens) {
        // Seulement les moitiés de cette tente : une voisine reste.
        if tente_a(h, level, p) == Some((pied, sens.to_string())) {
            taire(dimension, pied, sens);
            let _ = level.set_block(h, p, air, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
        }
    }
}

fn moities(pied: [i32; 3], sens: &str) -> [[i32; 3]; 2] {
    [pied, tete_du_lit(pied, "foot", sens)]
}

/// Un joueur va casser `pos` : en créatif, la tente s'efface sans rien lâcher, comme tout bloc.
pub fn avant_la_casse(h: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(j) = h.players().acting_player().filter(|j| j.is_creative(h).unwrap_or(false)) else { return };
    let (Some(level), Some(dimension)) = (j.level(h), j.dimension(h)) else { return };
    if let Some((pied, sens)) = tente_a(h, level, pos) {
        taire(&dimension.to_string(), pied, &sens);
    }
}

/// Hook `block_changed` : une moitié de tente a quitté sa place. Le hook ne peut pas écrire : le tic du niveau ôte
/// l'autre et rend la toile.
pub fn bloc_change(level: &dyn mod_api::LevelHost, dimension: &str, pos: [i32; 3], old: BlockState, new: BlockState) {
    if level.state_block(old) != Some(TENTE) || level.state_block(new) == Some(TENTE) {
        return;
    }
    let sens = level.state_property(old, "facing").unwrap_or("north").to_string();
    let pied = pied_de(pos, level.state_property(old, "part").unwrap_or("foot"), &sens);
    PARTIES.pousser_une_fois(dimension, (pied, sens));
}

/// À chaque tic du niveau. Attendre la seconde perdait la tente pliée, remontée au même endroit et cassée entre-temps :
/// deux départs n'en faisaient plus qu'un, muet (contre-revue du 28/12/2026, M1).
pub fn ramasser_les_tentes(h: &mut dyn ServerHost, ici: LevelRef) {
    if verrou(&SILENCES).as_ref().is_none_or(HashSet::is_empty) && PARTIES.est_vide() {
        return;
    }
    let Some(dimension) = ici.dimension().id(h) else { return };
    let parties = PARTIES.prendre_pour(h, ici);
    let muettes = prendre_les_silences(&dimension);
    for tente in parties {
        let muette = muettes.contains(&tente);
        let (pied, sens) = tente;
        let debout = moities(pied, &sens).into_iter().filter(|p| tente_a(h, ici, *p) == Some((pied, sens.clone()))).count();
        // Repliée puis remontée au même endroit dans le tic : elle est entière, rien à faire.
        if debout == 2 {
            continue;
        }
        if debout == 1 {
            // Cette moitié-là part à son tour, en silence : la toile est rendue ici, une fois.
            effacer(h, ici, &dimension, pied, &sens);
        }
        if !muette && let Some(o) = objet(h, TENTE_PLIEE) {
            let _ = ici.spawn_item(h, pied[0] as f64 + 0.5, pied[1] as f64, pied[2] as f64 + 0.5, o, 10);
        }
    }
}

// ---------------------------------------------------------------- gestes

/// Ce qu'un clic fait, d'après ce que les deux côtés voient ; le voyage allumé, à l'appelant de le savoir.
#[derive(Clone, Debug, PartialEq)]
enum Geste {
    Plier,
    Monter { sens: String, cases: [[i32; 3]; 2], sac: bool },
    /// Poser l'eau tenue sur le réchaud.
    Chauffer,
    /// Reprendre ce qui chauffe, main nue.
    Reprendre,
}

fn geste(h: &dyn Host, joueur: PlayerRef, level: LevelRef, main: Hand, pos: [i32; 3], face: [i32; 3], pile: Option<&ItemStack>) -> Option<Geste> {
    if joueur.is_spectator(h).unwrap_or(false) {
        return None;
    }
    let nom = bloc_a(h, level, pos)?.nom;
    if &*nom == TENTE {
        return main_nue(h, joueur, main, pile).then_some(Geste::Plier);
    }
    if &*nom == RECHAUD {
        if pile.is_some_and(|s| eau_tenue(h, s).is_some()) {
            return Some(Geste::Chauffer);
        }
        let texte = etat_texte(h, level, pos)?;
        let garni = proprietes(&texte).get("popote").is_some_and(|p| *p != "non");
        return (garni && main_nue(h, joueur, main, pile)).then_some(Geste::Reprendre);
    }
    if pile?.item().id(h) != TENTE_PLIEE {
        return None;
    }
    let (sens, cases, sac) = emplacement(h, joueur, level, pos, face)?;
    Some(Geste::Monter { sens, cases, sac })
}

/// Côté client : le clic s'arrête-t-il là ? Le serveur seul agit.
pub fn clic_client(h: &dyn Host, joueur: PlayerRef, level: LevelRef, main: Hand, pos: [i32; 3], face: [i32; 3], pile: Option<&ItemStack>) -> bool {
    actif_client() && geste(h, joueur, level, main, pos, face, pile).is_some()
}

/// Clic droit sur un bloc, côté serveur. Vrai si le clic s'arrête là.
pub fn clic(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pos: [i32; 3], face: [i32; 3], pile: Option<&ItemStack>) -> bool {
    let Some(level) = joueur.level(h).filter(|_| actif()) else { return false };
    let Some(g) = geste(h, joueur, level, main, pos, face, pile) else { return false };
    match (g, pile) {
        (Geste::Plier, _) => {
            if let Some((pied, sens)) = tente_a(h, level, pos)
                && let Some(o) = objet(h, TENTE_PLIEE)
            {
                retirer(h, joueur, level, pied, &sens);
                let _ = joueur.give_stack(h, o);
                son(h, joueur, "minecraft:item.armor.equip_leather");
            }
        }
        (Geste::Monter { sens, cases, sac }, Some(s)) => monter(h, joueur, level, main, s, &sens, cases, sac),
        (Geste::Chauffer, Some(s)) => mettre_a_chauffer(h, joueur, level, main, pos, s),
        (Geste::Reprendre, _) => reprendre(h, joueur, level, pos),
        _ => {}
    }
    true
}

// ---------------------------------------------------------------- réchaud

#[derive(Default)]
struct Niveau {
    lu: bool,
    change: bool,
    popotes: HashMap<[i32; 3], Popote>,
    /// Pièce jointe d'une version plus récente du mod : rien n'est suivi ni réécrit.
    fige: bool,
}

static POPOTES: Mutex<Option<HashMap<LevelRef, Niveau>>> = Mutex::new(None);

fn popotes<T>(ici: LevelRef, f: impl FnOnce(&mut Niveau) -> T) -> T {
    f(verrou(&POPOTES).get_or_insert_with(HashMap::new).entry(ici).or_default())
}

/// L'eau d'une bouteille ou d'une gourde tenue, et la gourde ; `None` : autre chose, ou rien à y chauffer.
fn eau_tenue(h: &dyn Host, s: &ItemStack) -> Option<(Provenance, Option<Gourde>)> {
    if !eau::module_actif() {
        return None;
    }
    if eau::est_bouteille_d_eau(h, s) {
        return Some((eau::provenance_notee(s).unwrap_or(Provenance::Inconnue), None));
    }
    let g = gourde::gourde_lue(h, s)?;
    Some((g.eau()?, Some(g)))
}

fn mettre_a_chauffer(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, main: Hand, pos: [i32; 3], s: &ItemStack) {
    let Some((p, _)) = eau_tenue(h, s) else { return };
    let allume = foyer::foyer_a(h, level, pos).is_some_and(|(_, lit, _)| lit);
    let (occupe, plein) = popotes(level, |n| (n.popotes.contains_key(&pos), n.fige || !n.lu || n.popotes.len() >= MAX_RECHAUDS));
    let refus = match p {
        _ if occupe => Some("rechaud_occupe"),
        Provenance::Pure => Some("feu_deja_potable"),
        Provenance::Mer => Some("feu_mer"),
        _ if !allume => Some("rechaud_eteint"),
        _ if plein => Some("rechaud_trop"),
        _ => None,
    };
    if let Some(cle) = refus {
        dire(h, joueur, cle, vec![]);
        return;
    }
    if !montrer_la_popote(h, level, pos, "eau") {
        return;
    }
    let popote = Popote {
        objet: s.item().id(h).to_string(),
        composants: s.components().map(Compound::from).unwrap_or_default(),
        secondes: 0,
    };
    popotes(level, |n| {
        n.popotes.insert(pos, popote);
        n.change = true;
    });
    if !joueur.is_creative(h).unwrap_or(false) {
        let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, s.clone().shrink(1));
    }
    son(h, joueur, "minecraft:item.bottle.empty");
    dire(h, joueur, "rechaud_chauffe", vec![Text::literal(regles::EBULLITION_RECHAUD.to_string())]);
}

fn montrer_la_popote(h: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], etat: &str) -> bool {
    let Some(texte) = etat_texte(h, level, pos).filter(|t| t.split('[').next() == Some(RECHAUD)) else { return false };
    let p = proprietes(&texte);
    let lu = |cle: &str, defaut: &str| p.get(cle).copied().unwrap_or(defaut).to_string();
    let neuf = format!("{RECHAUD}[charge={},lit={},popote={etat}]", lu("charge", "0"), lu("lit", "false"));
    texte == neuf || poser(h, level, pos, &neuf)
}

/// La bouteille ou la gourde rendue : bouillie si son temps est fait, telle que posée sinon.
fn rendue(h: &dyn Host, p: &Popote) -> Option<ItemStack> {
    let mut s = objet(h, &p.objet)?;
    if !p.composants.is_empty() {
        s.apply_components(&p.composants).ok()?;
    }
    if p.secondes < regles::EBULLITION_RECHAUD {
        return Some(s);
    }
    match eau_tenue(h, &s) {
        Some((_, None)) => gourde::bouteille_d_eau(Provenance::Pure),
        Some((_, Some(g))) => gourde::avec_gourde(&s, Gourde { contenu: Some(Contenu::Eau(Provenance::Pure)), ..g }),
        None => Some(s),
    }
}

fn reprendre(h: &mut dyn ServerHost, joueur: PlayerRef, level: LevelRef, pos: [i32; 3]) {
    let Some(p) = popotes(level, |n| n.popotes.get(&pos).cloned()) else {
        // Un bloc copié par une commande : il montre une bouteille que rien ne garde.
        if popotes(level, |n| n.lu && !n.fige) {
            montrer_la_popote(h, level, pos, "non");
        }
        return;
    };
    let reste = regles::EBULLITION_RECHAUD.saturating_sub(p.secondes);
    // Debout, on attend l'ébullition ; accroupi, on reprend tout de suite.
    if reste > 0 && !joueur.entity().is_shift_key_down(h).unwrap_or(false) {
        dire(h, joueur, "rechaud_encore", vec![Text::literal(reste.to_string())]);
        return;
    }
    let Some(s) = rendue(h, &p) else { return };
    popotes(level, |n| {
        n.popotes.remove(&pos);
        n.change = true;
    });
    montrer_la_popote(h, level, pos, "non");
    let _ = joueur.give_stack(h, s);
    son(h, joueur, "minecraft:item.bottle.fill");
    dire(h, joueur, if reste == 0 { "rechaud_prete" } else { "rechaud_reprise" }, vec![]);
}

/// Une seconde de feu pour chaque popote du niveau ; celle d'un réchaud disparu tombe à sa place.
fn chauffer(h: &mut dyn ServerHost, ici: LevelRef) {
    if !popotes(ici, |n| n.lu) {
        // Une lecture qui échoue n'est pas une table vide : elle est retentée à la seconde suivante.
        let Some(gardees) = serveur::lire(h, &RECHAUDS, Holder::Level) else { return };
        popotes(ici, |n| {
            n.lu = true;
            n.fige = gardees.inconnu.is_some();
            n.popotes = gardees.popotes.into_iter().collect();
        });
    }
    let mut places: Vec<[i32; 3]> = popotes(ici, |n| n.popotes.keys().copied().collect());
    places.retain(|p| ici.is_loaded(h, *p));
    for pos in places {
        match foyer::foyer_a(h, ici, pos) {
            Some((crate::domaine::chauffage::Foyer::Rechaud, true, _)) => {
                let bout = popotes(ici, |n| {
                    n.popotes.get_mut(&pos).is_some_and(|p| {
                        p.secondes = p.secondes.saturating_add(1).min(regles::EBULLITION_RECHAUD + 1);
                        p.secondes == regles::EBULLITION_RECHAUD
                    })
                });
                if bout {
                    montrer_la_popote(h, ici, pos, "prete");
                    popotes(ici, |n| n.change = true);
                }
            }
            Some((crate::domaine::chauffage::Foyer::Rechaud, ..)) => {}
            _ => {
                let Some(p) = popotes(ici, |n| {
                    n.change = true;
                    n.popotes.remove(&pos)
                }) else {
                    continue;
                };
                if let Some(s) = rendue(h, &p) {
                    let _ = ici.spawn_item(h, pos[0] as f64 + 0.5, pos[1] as f64 + 0.3, pos[2] as f64 + 0.5, s, 10);
                }
            }
        }
    }
    let a_ecrire = popotes(ici, |n| {
        (std::mem::take(&mut n.change) && !n.fige).then(|| {
            let mut v: Vec<_> = n.popotes.iter().map(|(p, x)| (*p, x.clone())).collect();
            v.sort_by_key(|(p, _)| *p);
            Popotes { popotes: v, inconnu: None }
        })
    });
    if let Some(p) = a_ecrire {
        serveur::ecrire(h, &RECHAUDS, Holder::Level, p);
    }
}

/// Les secondes de charbon du meilleur réchaud allumé à cinq blocs, pour la nuit sous la tente ; `None` : aucun.
pub fn reste_du_rechaud(h: &dyn Host, level: LevelRef, ici: [i32; 3]) -> Option<f32> {
    foyer::restes(h, level)
        .into_iter()
        .filter(|(p, _)| (0..3).all(|a| (p[a] - ici[a]).abs() <= regles::AUTOUR_DU_COUCHAGE))
        .filter(|(p, _)| bloc_a(h, level, *p).is_some_and(|b| &*b.nom == RECHAUD))
        .map(|(_, s)| s)
        .reduce(f32::max)
}

/// Y a-t-il un feu allumé (réchaud, feu de camp, foyer, four, lave) à `rayon` blocs de `centre` ? Pour les défis « sans
/// feu » : « La nuit bleue », « La grippe » (`regles::RAYON_SANS_FEU`). Lit au plus 21 blocs de côté : à appeler à un
/// réveil ou une fois de temps en temps, jamais par tic.
pub fn feu_proche(h: &dyn Host, level: LevelRef, centre: [i32; 3], rayon: i32) -> bool {
    let r = rayon.clamp(1, 10);
    (-r..=r).any(|dy| {
        (-r..=r).any(|dx| {
            (-r..=r).any(|dz| {
                bloc_a(h, level, [centre[0] + dx, centre[1] + dy, centre[2] + dz]).is_some_and(|b| regles::est_un_feu(&b.nom, b.allume))
            })
        })
    })
}

// ---------------------------------------------------------------- haltes

/// La dernière halte vue par ce joueur, dans la Surface.
pub fn derniere_halte(uuid: u128) -> Option<[i32; 3]> {
    route(uuid).filter(|_| actif())?.haltes.last().map(|h| h.pos)
}

/// Où rentrer avant la nuit : la maison, ou la halte la plus proche si elle l'est davantage (vrai).
pub fn refuge(uuid: u128, ici: [i32; 3], maison: [i32; 3]) -> ([i32; 3], bool) {
    let r = route(uuid).filter(|_| actif());
    let haltes = r.as_ref().map(|r| r.haltes.as_slice()).unwrap_or_default();
    regles::refuge(ici, Some(maison), haltes).unwrap_or((maison, false))
}

pub(crate) fn est_un_coffre(nom: &str) -> bool {
    nom == "minecraft:barrel" || nom.starts_with("minecraft:") && nom.ends_with("chest") && nom != "minecraft:ender_chest"
}

/// Toutes les cinq secondes, un joueur qui s'est arrêté loin de chez lui : son campement devient une halte, ou une
/// halte dont il ne reste ni couchage ni coffre s'efface.
fn suivre_les_haltes(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let surface = joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::SURFACE);
    let Some(ici) = joueur.entity().block_position(h).filter(|_| surface) else { return };
    let maison = cartes::maison(h, joueur);
    // La page Route ne parle que d'une maison choisie : le point de départ du monde n'en est pas une.
    let choisie = cartes::maison_choisie(h, joueur);
    if route(uuid).is_some_and(|r| r.maison != choisie) {
        modifier(h, uuid, |r| r.maison = choisie);
    }
    let avant = verrou(&PLACES).get_or_insert_with(HashMap::new).insert(uuid, ici);
    let arrete = avant.is_some_and(|a| distance(a, ici) <= 6.0);
    if !arrete || maison.is_some_and(|m| distance(m, ici) < regles::LOIN_DE_LA_MAISON) {
        return;
    }
    let Some(level) = joueur.level(h) else { return };
    let r = regles::AUTOUR_DU_COUCHAGE;
    let (mut couchage, mut feu, mut coffre): (Option<[i32; 3]>, bool, bool) = (None, false, false);
    for dy in -2..=3 {
        for dx in -r..=r {
            for dz in -r..=r {
                let p = [ici[0] + dx, ici[1] + dy, ici[2] + dz];
                let Some(b) = bloc_a(h, level, p).filter(|b| !b.air) else { continue };
                if &*b.nom == TENTE {
                    couchage = Some([p[0], p[1] - 1, p[2]]);
                } else if &*b.nom == SAC {
                    couchage = couchage.or(Some(p));
                } else if est_un_coffre(&b.nom) {
                    coffre = true;
                } else if regles::est_un_feu(&b.nom, b.allume) {
                    feu = true;
                }
            }
        }
    }
    let jour = etat::monde().jour();
    if let Some(pos) = couchage.filter(|_| feu || coffre) {
        // Déjà notée aujourd'hui, à la même place : rien à redire.
        if route(uuid).is_some_and(|r| r.haltes.last().is_some_and(|x| x.vue == jour && distance(x.pos, pos) <= regles::MEME_HALTE)) {
            return;
        }
        let biome = level.biome_at(h, pos).unwrap_or_else(|| "minecraft:plains".into());
        let nom = lieux::nom_du_lieu(&biome, false);
        if modifier(h, uuid, |r| regles::noter_halte(&mut r.haltes, Halte { pos, biome, vue: jour })) == Some(true) {
            serveur::journal(&format!("voyage : halte notée en {pos:?}"));
            ecrire_message(h, joueur, "voyage_halte_neuve", vec![nom]);
            son(h, joueur, "minecraft:item.book.page_turn");
        }
    } else if couchage.is_none() && !coffre {
        // Le campement levé, dont le joueur est à deux pas.
        let levee = modifier(h, uuid, |r| {
            let n = r.haltes.len();
            r.haltes.retain(|x| distance(x.pos, ici) > 3.0 || (x.pos[1] - ici[1]).abs() > 2);
            r.haltes.len() < n
        });
        if levee == Some(true) {
            dire(h, joueur, "voyage_halte_levee", vec![]);
        }
    }
}

// ---------------------------------------------------------------- repas d'expédition

/// L'effet d'un plat chaud court-il pour ce joueur (`corps::apres_plat_chaud`) ?
pub fn plat_chaud_actif(uuid: u128) -> bool {
    actif() && route(uuid).is_some_and(|r| regles::minutes_restantes(r.repas.chaud_jusqua, etat::game_time()) > 0)
}

/// Un joueur a fini un aliment sain.
pub fn mange(h: &mut dyn ServerHost, joueur: PlayerRef, id: &str, apport: [f32; 4]) {
    let r = etat::reglages();
    if !r.modules.voyage || joueur.is_creative(h).unwrap_or(false) {
        return;
    }
    // « Le mal du noir » : plus aucun bonus de repas.
    if crate::jeu::cartes_automne::sans_bonus(joueur.uuid()) {
        return;
    }
    let (jour, tic) = (etat::monde().jour(), etat::game_time());
    let Some(b) = modifier(h, joueur.uuid(), |x| x.repas.manger(id, apport, jour, tic)) else { return };
    let minutes = || Text::literal((regles::DUREE_REPAS / 1_200).to_string());
    if b.quatre && r.modules.nutrition {
        let gain = crate::jeu::format::nombre_texte((regles::MINAGE_DES_QUATRE * 100.0) as f32, 0);
        ecrire_message(h, joueur, "repas_quatre", vec![gain, minutes()]);
    }
    if b.chaud && r.modules.temperature {
        dire(h, joueur, "repas_chaud", vec![crate::jeu::format::nombre_texte(CONFORT_PLAT_CHAUD, 0), minutes()]);
    }
}

const ATTRIBUT_MINAGE: &str = "minecraft:block_break_speed";

/// Pose ou retire les 10 % de minage. Reposé toutes les dix secondes : un joueur qui renaît perd son modificateur.
fn accelerer_le_minage(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let court = actif()
        && etat::reglages().modules.nutrition
        && route(uuid).is_some_and(|r| regles::minutes_restantes(r.repas.minage_jusqua, etat::game_time()) > 0);
    let pose = verrou(&MINEURS).as_ref().is_some_and(|m| m.contains(&uuid));
    if !court && !pose {
        return;
    }
    let Ok(id) = mod_api::Identifier::from_parts(crate::MOD_ID, "quatre_groupes") else { return };
    let vivant = LivingRef::new(joueur.entity());
    let mineurs = |present: bool| {
        let mut g = verrou(&MINEURS);
        let m = g.get_or_insert_with(HashSet::new);
        if present { m.insert(uuid) } else { m.remove(&uuid) }
    };
    if !court {
        mineurs(false);
        let _ = vivant.remove_attribute_modifier(h, ATTRIBUT_MINAGE, &id);
    } else if mineurs(true) || etat::game_time() / 20 % 10 == 0 {
        let m = mod_api::AttributeModifier::new(id, regles::MINAGE_DES_QUATRE, mod_api::AttributeOperation::AddMultipliedTotal);
        let _ = vivant.replace_attribute_modifier(h, ATTRIBUT_MINAGE, m, mod_api::ModifierLifetime::Transient);
    }
}

// ---------------------------------------------------------------- autonomie de la maison

/// Coffres lus au plus par relevé, et bêtes regardées.
const COFFRES_LUS: usize = 48;
const BETES_LUES: usize = 128;
/// Le relevé se fait quand le joueur est à tant de blocs de chez lui : ses chunks sont chargés.
const PRES_DE_LA_MAISON: f32 = 48.0;
/// La température d'un coffre, pour dire si un aliment y est gâté : une cave (la vraie coûterait un relevé de plus).
const COFFRE_FRAIS: f32 = 10.0;

/// Une fois par minute, près de chez lui : ce que la maison tient, d'après les coffres, tonneaux, râteliers, foyers et
/// bêtes à 32 blocs. Loin, le dernier relevé reste, avec sa date.
fn relever_la_maison(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let surface = joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::SURFACE);
    let (Some(ici), Some(m), Some(level)) =
        (joueur.entity().block_position(h).filter(|_| surface), cartes::maison_choisie(h, joueur), joueur.level(h))
    else {
        return;
    };
    if distance(ici, m) > PRES_DE_LA_MAISON || !level.is_loaded(h, m) {
        return;
    }
    let reglages = etat::reglages();
    let mut inventaire = Inventaire::default();
    let mut compter = |id: &str, viande: Option<&str>, n: u32| {
        if id == crate::domaine::reserves::BALLE {
            inventaire.balles += n as f32;
        } else if let Some(c) = crate::domaine::chauffage::charges_du_combustible(id) {
            inventaire.feu += f32::from(c) * 60.0 * n as f32;
        } else if let Some(a) = apport(Aliment { id, viande, roles: reglages.roles_des_betes }) {
            inventaire.points += a.iter().sum::<f32>() * n as f32;
        }
    };
    let rayon = regles::RAYON_AUTONOMIE;
    let (min, max) = (m.map(|c| c - rayon), m.map(|c| c + rayon + 1));
    let coffres = level.block_entities(h, min, max).unwrap_or_default().into_iter();
    for pos in coffres
        .filter(|b| matches!(b.id.as_str(), "minecraft:chest" | "minecraft:trapped_chest" | "minecraft:barrel"))
        .map(|b| b.pos)
        // Un grand coffre répond entier par chacune de ses moitiés : la droite seule compte.
        .filter(|p| !etat_texte(h, level, *p).is_some_and(|t| proprietes(&t).get("type") == Some(&"left")))
        .take(COFFRES_LUS)
        .collect::<Vec<_>>()
    {
        let taille = level.capability(h, &mod_api::ITEMS, pos, None).map_or(0, |c| c.size(h));
        for slot in 0..taille.min(54) {
            let Some(s) = (ItemPlace::BlockEntity { level, pos, side: None, slot }).stack(h) else { continue };
            let id = s.item().id(h).to_string();
            if !fraicheur::avarie(h, &s, COFFRE_FRAIS) {
                compter(&id, reserves::viande_de(&s).as_deref(), s.count());
            }
        }
    }
    let (objets, balles) = reserves::contenus_autour(level, m, rayon);
    for (id, n) in objets {
        compter(id, None, n);
    }
    inventaire.balles += balles;
    for (_, secondes) in foyer::restes(h, level).into_iter().filter(|(p, _)| (0..3).all(|a| (p[a] - m[a]).abs() <= rayon)) {
        inventaire.feu += secondes;
        inventaire.foyers += 1;
    }
    for e in level.entities_in(h, min.map(f64::from), max.map(f64::from)).unwrap_or_default().into_iter().take(BETES_LUES) {
        let Some(kind) = e.kind(h).map(|k| k.id(h).to_string()) else { continue };
        if elevage::espece(&kind).is_some_and(|x| x.fourrage == Fourrage::Foin)
            && e.block_position(h).is_some_and(|p| serveur::est_d_elevage(h, e, level, p))
        {
            inventaire.rations += if reglages.roles_des_betes { elevage::ration(&kind) } else { 1.0 };
        }
    }
    let neuf = inventaire.releve(etat::monde().jour(), &reglages);
    modifier(h, joueur.uuid(), |r| {
        if !r.releve.is_some_and(|avant| avant.pareil(&neuf)) {
            r.releve = Some(neuf);
        }
    });
}

// ---------------------------------------------------------------- climat d'un lieu lointain

/// Par lieu : son biome, et la nuit calculée pour un jour du calendrier et l'écart des cartes, au degré près.
type Nuits = HashMap<[i32; 3], (Option<String>, (i64, i32), Option<i32>)>;
static NUITS: Mutex<Option<Nuits>> = Mutex::new(None);

/// La nuit qui attend le voyageur à ce lieu en cette saison, en °C. Rien ne se charge : le biome d'une construction se
/// demande au générateur du monde, une fois par lieu ; la nuit se recalcule une fois par jour, et quand le grand hiver ou
/// la canicule gagne ou perd un degré.
pub fn nuit_au_lieu(h: &dyn Host, lieu: &Lieu) -> Option<i32> {
    let m = etat::monde();
    let carte = if m.meteo.carte.is_finite() { m.meteo.carte } else { 0.0 };
    let jour = (m.jour(), carte.round() as i32);
    let connu = verrou(&NUITS).as_ref().and_then(|n| n.get(&lieu.pos).cloned());
    if let Some((_, j, nuit)) = &connu
        && *j == jour
    {
        return *nuit;
    }
    let level = h.level(lieux::SURFACE)?;
    let biome = match connu {
        Some((b, ..)) => b,
        None if !lieu.construction => Some(lieu.id.clone()),
        None => {
            let p = mod_api::BiomeSearch::new([lieu.pos[0], 80, lieu.pos[2]], 0, 1, 4096);
            level.find_closest_biome(h, "#minecraft:is_overworld", p).map(|r| r.biome)
        }
    };
    let nuit = biome.as_ref().and_then(|b| {
        let r = etat::reglages();
        let p = level.biome_properties(h, b)?;
        let (date, _) = serveur::date_et_meteo(&m, &r);
        let t = regles::nuit_du_biome(b, p.temperature, p.downfall, &date, m.ciel_du_jour(), carte, &r);
        t.is_finite().then(|| t.round() as i32)
    });
    let mut g = verrou(&NUITS);
    let n = g.get_or_insert_with(HashMap::new);
    if n.len() > 64 {
        n.clear();
    }
    n.insert(lieu.pos, (biome, jour, nuit));
    nuit
}

// ---------------------------------------------------------------- bilan et almanach

/// Le bilan de l'année passée vient d'être dit au joueur (`cartes::dire_le_bilan`) : les vivres qui restent, et la page
/// du carnet.
pub fn bilan(h: &mut dyn ServerHost, joueur: PlayerRef, b: &Bilan) {
    if !actif() {
        return;
    }
    let vivres = charger(h, joueur.uuid()).and_then(|r| r.releve).map(|x| x.vivres.floor() as u32);
    let vu = BilanVu {
        annee: (b.annee + 1).clamp(0, i64::from(u32::MAX)) as u32,
        jours: b.jours,
        conjurees: b.conjurees,
        traversees: b.traversees,
        betes: b.betes_perdues,
        vivres,
    };
    modifier(h, joueur.uuid(), |r| r.bilan = Some(vu));
    if let Some(v) = vivres {
        ecrire_message(h, joueur, "voyage_bilan_vivres", vec![Text::literal(v.to_string())]);
    }
}

/// Les 34 maux sont maîtres : le dire une fois à chaque joueur, avec sa relique. Le compte est celui du monde, qui fixe
/// les rangs.
fn finir_l_almanach(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let Some(m) = cartes::monde() else { return };
    let uuid = joueur.uuid();
    if route(uuid).is_none_or(|r| r.almanach) || !regles::almanach_complet(&|id| m.conjurations.get(id).copied().unwrap_or(0)) {
        return;
    }
    let Some(o) = objet(h, ALMANACH) else { return };
    if modifier(h, uuid, |r| r.almanach = true).is_none() {
        return;
    }
    let _ = joueur.give_stack(h, o);
    serveur::journal("voyage : l'almanach est complet");
    ecrire_message(h, joueur, "almanach_complet", vec![]);
    son(h, joueur, "minecraft:ui.toast.challenge_complete");
}

// ---------------------------------------------------------------- client

static CLIENT: LazyLock<RwLock<(Arc<Route>, i64)>> = LazyLock::new(|| RwLock::new((Arc::default(), 0)));

/// Au tic client, deux fois par seconde : la route reçue du serveur et le temps du monde, pour la page du carnet.
pub fn tic_client(h: &mut dyn ClientHost) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static TICS: AtomicU32 = AtomicU32::new(0);
    if !TICS.fetch_add(1, Ordering::Relaxed).is_multiple_of(10) {
        return;
    }
    let Some(j) = h.local_player() else { return };
    let tic = j.level(h).and_then(|l| l.game_time(h)).unwrap_or(0);
    let recue = ROUTE.key().get_existing(h.attachments(), Holder::Player(j.uuid())).ok().flatten().map(|g| g.val).unwrap_or_default();
    let mut c = CLIENT.write().unwrap_or_else(|e| e.into_inner());
    c.1 = tic;
    if *c.0 != recue {
        c.0 = Arc::new(recue);
    }
}

/// La route du joueur de la fenêtre et le temps du monde.
pub(crate) fn vue_client() -> (Arc<Route>, i64) {
    CLIENT.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn oublier_client() {
    *CLIENT.write().unwrap_or_else(|e| e.into_inner()) = (Arc::default(), 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_silence_d_une_tente_ne_dure_pas() {
        let (d, pied) = ("essai:silence", [4, 70, -2]);
        let nord = (pied, "north".to_string());
        taire(d, pied, "north");
        taire("essai:ailleurs", pied, "north");
        // Pliée au nord, remontée vers l'est dans le même tic : le départ de la première reste muet, sans quoi elle
        // rendrait une seconde toile.
        parler(d, pied, "east");
        assert_eq!(prendre_les_silences(d), HashSet::from([nord]));
        assert!(prendre_les_silences(d).is_empty(), "une note ne sert qu'un tic");
        // Remontée dans le même sens : cassée ensuite, elle rendra sa toile.
        taire(d, pied, "north");
        parler(d, pied, "north");
        assert!(prendre_les_silences(d).is_empty());
        assert_eq!(prendre_les_silences("essai:ailleurs").len(), 1);
    }

    #[test]
    fn les_deux_moities_d_une_tente_se_retrouvent() {
        for sens in ["north", "south", "west", "east"] {
            let [pied, tete] = moities([10, 65, -4], sens);
            assert_eq!(pied_de(pied, "foot", sens), pied);
            assert_eq!(pied_de(tete, "head", sens), pied, "{sens}");
            assert_eq!(distance(pied, tete), 1.0);
        }
    }

    #[test]
    fn la_tente_laisse_un_joueur_debout_dessous_et_arrete_la_pluie() {
        let blocs = blocs();
        let tente = blocs.iter().find(|b| b.id == TENTE).unwrap();
        let faite = &tente.collision_shapes.as_ref().unwrap().default.as_ref().unwrap()[0];
        assert!(1.0 + faite[1] > 1.8, "un joueur debout fait 1,8 bloc");
        // La règle « bloque le mouvement » du jeu : la taille moyenne de la forme atteint 0,7292.
        let taille = ((faite[3] - faite[0]) + (faite[4] - faite[1]) + (faite[5] - faite[2])) / 3.0;
        assert!(taille >= 0.729_166_7, "{taille}");
        assert!(!tente.item && tente.block_item.as_deref() == Some(TENTE_PLIEE));
        let contour = tente.shapes.as_ref().unwrap();
        assert!(contour.values.len() == 4 && contour.values.values().flatten().flatten().all(|v| (0.0..=1.0).contains(v)));
        // Chaque état du réchaud que le code écrit est déclaré.
        let rechaud = blocs.iter().find(|b| b.id == RECHAUD).unwrap();
        assert_eq!(rechaud.state_properties.keys().map(String::as_str).collect::<Vec<_>>(), ["charge", "lit", "popote"]);
    }

    #[test]
    fn un_coffre_se_reconnait() {
        assert!(est_un_coffre("minecraft:chest") && est_un_coffre("minecraft:barrel") && est_un_coffre("minecraft:waxed_copper_chest"));
        assert!(!est_un_coffre("minecraft:ender_chest") && !est_un_coffre("minecraft:crafting_table"));
    }

    #[test]
    fn un_joueur_sans_etat_n_a_ni_halte_ni_effet() {
        assert!(!plat_chaud_actif(77) && derniere_halte(77).is_none());
        assert_eq!(refuge(77, [0, 64, 0], [500, 64, 0]), ([500, 64, 0], false));
        assert!(infobulle_du_plat("minecraft:rabbit_stew").is_some() && infobulle_du_plat("minecraft:bread").is_none());
    }

    /// Chaque clé dite par ce module, le réchaud et la boussole existe dans les deux langues.
    #[test]
    fn chaque_message_du_voyage_est_traduit() {
        let (fr, en) = (crate::jeu::langue::essais::table("fr_fr"), crate::jeu::langue::essais::table("en_us"));
        let source = [include_str!("voyage.rs"), include_str!("foyer.rs"), include_str!("boussole.rs")]
            .map(|s| s.split("#[cfg(test)]").next().unwrap_or_default().to_string())
            .concat();
        let mut n = 0;
        for mot in source.split('"') {
            let a_nous = ["tente_", "rechaud_", "voyage_", "repas_", "almanach_", "feu_"].iter().any(|p| mot.starts_with(p));
            if !a_nous || !mot.chars().all(|c| c.is_ascii_lowercase() || c == '_') || mot.ends_with('_') {
                continue;
            }
            let cle = format!("message.realistic_survival.{mot}");
            assert!(fr.contains_key(&cle) && en.contains_key(&cle), "{cle}");
            n += 1;
        }
        assert!(n >= 20, "{n}");
        for cle in ["infobulle.realistic_survival.plat_chaud", "infobulle.realistic_survival.tent", "infobulle.realistic_survival.camp_stove"] {
            assert!(fr.contains_key(cle) && en.contains_key(cle), "{cle}");
        }
    }
}
