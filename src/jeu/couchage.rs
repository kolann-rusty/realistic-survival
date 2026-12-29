//! Couchages (lot « partir et revenir ») : la doublure et l'enduit posés sur un lit ou un sac, gardés
//! par chunk (`etat::COUCHAGES`, à la position de la tête) ou dans les données de l'objet ; le sac de
//! couchage qui se déroule, se dort sans changer le point de réapparition, et se range d'un clic.
//!
//! Un sac et une paillasse copient le lit du jeu : la pose des deux moitiés, le sommeil et la casse
//! sont les siens. Les règles et les chiffres sont dans `domaine::couchage`.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use mod_api::{
    BlockFace, BlockState, BlockUpdateFlags, Compound, EntityPlaceEvent, Hand, Holder, Host, Identifier, ItemKey, ItemStack,
    LevelDimension, LevelHost, LevelRef, LivingRef, PlayerRef, ServerHost, SupportType, Tag, Text,
};

use crate::domaine::couchage::{
    Ajout, Couchage, Garniture, LIT_DE_PAILLE, SAC, Sorte, heure_de_dormir, pied_du_lit, tete_du_lit,
};
use crate::jeu::bouilloire::{etat_texte, main_nue, proprietes};
use crate::jeu::cultures::nom_dimension;
use crate::jeu::eau::{composant, dire, donnees_changees, message, son};
use crate::jeu::etat::{self, COUCHAGES, MAX_COUCHAGES_PAR_CHUNK, verrou};
use crate::jeu::file::FileParDimension;
use crate::jeu::format::nombre_texte;
use crate::jeu::vetements::{CISAILLE, cisaille_apres};

/// Clé de la doublure et de l'enduit d'un sac, dans les données de l'objet.
const CLE: &str = "realistic_survival:couchage";

/// Les moitiés de lit parties (casse, eau, explosion, piston) : position.
static PARTIS: FileParDimension<[i32; 3]> = FileParDimension::new(1024);

/// Les sacs dont la pose vient d'être demandée : leurs couches s'écrivent avant les blocs, et un autre mod peut encore
/// refuser la pose. Le tic du niveau vérifie que le sac est là.
static POSES: FileParDimension<[i32; 3]> = FileParDimension::new(1024);

/// Les sacs qu'un joueur en créatif casse : leur départ ne lâche rien.
static RANGES: Mutex<Option<HashSet<(String, [i32; 3])>>> = Mutex::new(None);

fn noter_range(dimension: &str, tete: [i32; 3]) {
    let mut g = verrou(&RANGES);
    let table = g.get_or_insert_with(HashSet::new);
    if table.len() > 1024 {
        table.clear();
    }
    table.insert((dimension.to_string(), tete));
}

pub fn oublier_le_monde() {
    PARTIS.vider();
    POSES.vider();
    *verrou(&RANGES) = None;
}

/// Les couchages isolent la nuit : sans la température ni la nuit qui compte, une doublure ne servirait
/// à rien. Le sac, lui, se déroule et se range toujours.
fn module_actif() -> bool {
    let r = etat::reglages();
    r.modules.temperature && r.nuit_compte
}

// ---------------------------------------------------------------- objets reconnus

/// Les ajouts et la cisaille, reconnus par le patron d'artisanat qui n'a pas d'hôte. Un objet absent
/// (doublure de duvet d'un autre lot) manque sans gêner les autres : demander sa clé à
/// l'enregistrement arrêterait le jeu.
struct Cles {
    sac: ItemKey,
    cisaille: ItemKey,
    ajouts: Vec<(ItemKey, Ajout)>,
}

static CLES: OnceLock<Cles> = OnceLock::new();

fn cle(host: &dyn Host, id: &str) -> Option<ItemKey> {
    Identifier::parse(id).ok().and_then(|i| host.item_key(&i))
}

/// Retient les objets une fois les registres prêts : au premier tic du serveur ou du client.
pub fn reconnaitre(host: &dyn Host) {
    if CLES.get().is_some() {
        return;
    }
    let (Some(sac), Some(cisaille)) = (cle(host, SAC), cle(host, CISAILLE)) else { return };
    let ajouts = Garniture::TOUTES
        .into_iter()
        .map(Ajout::Garniture)
        .chain([Ajout::Enduit])
        .filter_map(|a| Some((cle(host, a.objet())?, a)))
        .collect();
    let _ = CLES.set(Cles { sac, cisaille, ajouts });
}

/// Le patron `realistic_survival:couchage` : coudre une doublure ou un enduit sur un sac, à l'établi,
/// ou les reprendre à la cisaille (`register`).
pub fn retenir(registrar: &mut dyn mod_api::Registrar) {
    registrar.register_crafting_recipe_serializer("couchage", Patron);
}

// ---------------------------------------------------------------- le sac en objet

/// Le sac et ses couches, lus dans les données de l'objet : une valeur inconnue ne compte pas.
fn sac_des_donnees(donnees: &Compound) -> Couchage {
    let mut sac = Couchage::nu(Sorte::Sac);
    if let Some(Tag::Compound(c)) = donnees.get(&CLE.into()) {
        if let Some(Tag::String(s)) = c.get(&"doublure".into()) {
            sac.garniture = Garniture::depuis_nom(&s.to_string_lossy());
        }
        sac.enduit = matches!(c.get(&"enduit".into()), Some(Tag::Byte(1)) | Some(Tag::Int(1)));
    }
    sac
}

fn sac_de(stack: &ItemStack) -> Couchage {
    match composant(stack, "minecraft:custom_data") {
        Some(Tag::Compound(d)) => sac_des_donnees(d),
        _ => Couchage::nu(Sorte::Sac),
    }
}

fn ecrire_couches(donnees: &mut Compound, c: Couchage) {
    donnees.remove(&CLE.into());
    if c.est_nu() {
        return;
    }
    let mut d = Compound::new();
    if let Some(g) = c.garniture {
        d.insert("doublure".into(), Tag::String(g.nom().into()));
    }
    if c.enduit {
        d.insert("enduit".into(), Tag::Byte(1));
    }
    donnees.insert(CLE.into(), Tag::Compound(d));
}

/// Le même sac avec ces couches.
fn sac_avec(stack: &ItemStack, c: Couchage) -> Option<ItemStack> {
    donnees_changees(stack, |d| ecrire_couches(d, c))
}

pub(crate) fn objet(host: &dyn Host, id: &str) -> Option<ItemStack> {
    cle(host, id).map(ItemStack::of)
}

/// Le sac rangé, prêt à être donné.
fn sac_range(host: &dyn Host, c: Couchage) -> Option<ItemStack> {
    let s = objet(host, SAC)?;
    if c.est_nu() { Some(s) } else { sac_avec(&s, c) }
}

// ---------------------------------------------------------------- patron d'artisanat

/// Une case de la grille, vue par le patron.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    Sac(Couchage),
    Ajout(Ajout),
    Cisaille,
    Autre,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Issue {
    Cousu { sac: usize, couches: Couchage },
    Decousu { sac: usize, cisaille: usize, couches: Couchage, ote: Ajout },
}

/// Un sac et un ajout, ou un sac et une cisaille, rien d'autre dans la grille.
fn issue(cases: &[Option<Case>]) -> Option<Issue> {
    let pleines: Vec<(usize, Case)> = cases.iter().enumerate().filter_map(|(i, c)| c.map(|c| (i, c))).collect();
    let [(i, a), (j, b)] = pleines.as_slice() else { return None };
    let (sac, couches, avec, autre) = match (a, b) {
        (Case::Sac(c), autre) => (*i, *c, *j, *autre),
        (autre, Case::Sac(c)) => (*j, *c, *i, *autre),
        _ => return None,
    };
    match autre {
        Case::Ajout(x) => Some(Issue::Cousu { sac, couches: couches.poser(x)? }),
        Case::Cisaille => {
            let (couches, ote) = couches.reprendre()?;
            Some(Issue::Decousu { sac, cisaille: avec, couches, ote })
        }
        _ => None,
    }
}

fn case_de(cles: &Cles, s: &ItemStack) -> Case {
    let k = s.item();
    if k == cles.sac && s.count() == 1 {
        Case::Sac(sac_de(s))
    } else if k == cles.cisaille && s.count() == 1 {
        Case::Cisaille
    } else {
        cles.ajouts.iter().find(|(x, _)| *x == k).map_or(Case::Autre, |(_, a)| Case::Ajout(*a))
    }
}

fn issue_de(cellules: &[Option<ItemStack>]) -> Option<Issue> {
    if !module_actif() {
        return None;
    }
    let cles = CLES.get()?;
    let cases: Vec<Option<Case>> = cellules.iter().map(|c| c.as_ref().map(|s| case_de(cles, s))).collect();
    issue(&cases)
}

/// Le patron ne porte aucune valeur : une seule recette coud et découd.
struct Patron;

impl mod_api::CraftingRecipeKind for Patron {
    type Value = u32;

    fn codec(&self) -> Option<mod_api::CraftingRecipeCodec<u32>> {
        Some(mod_api::CraftingRecipeCodec::wire())
    }

    fn decode(&self, _json: &str) -> Result<u32, String> {
        Ok(0)
    }

    fn write(&self, _value: &u32) -> Result<String, String> {
        Ok("{}".into())
    }

    fn matches(&self, _value: &u32, grid: mod_api::CraftingGrid) -> bool {
        issue_de(&grid.cells).is_some()
    }

    fn assemble(&self, _value: &u32, grid: mod_api::CraftingGrid) -> Option<ItemStack> {
        let (sac, couches) = match issue_de(&grid.cells)? {
            Issue::Cousu { sac, couches } | Issue::Decousu { sac, couches, .. } => (sac, couches),
        };
        sac_avec(grid.cells.get(sac)?.as_ref()?, couches)
    }

    fn remaining_items(&self, _value: &u32, grid: mod_api::CraftingGrid) -> Option<Vec<Option<ItemStack>>> {
        let Issue::Decousu { sac, cisaille, ote, .. } = issue_de(&grid.cells)? else { return None };
        let cles = CLES.get()?;
        let mut restes = vec![None; grid.cells.len()];
        *restes.get_mut(sac)? = cles.ajouts.iter().find(|(_, a)| *a == ote).map(|(k, _)| ItemStack::of(*k));
        *restes.get_mut(cisaille)? = grid.cells.get(cisaille)?.as_ref().and_then(cisaille_apres);
        Some(restes)
    }
}

// ---------------------------------------------------------------- couchages posés

fn chunk_de(pos: [i32; 3]) -> Holder {
    Holder::Chunk([pos[0] >> 4, pos[2] >> 4])
}

/// Un lit visé : la position de sa tête, sa direction, son nom, s'il est occupé.
struct Lit {
    tete: [i32; 3],
    direction: String,
    nom: String,
    occupe: bool,
}

fn lit_a(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Lit> {
    let texte = etat_texte(host, level, pos)?;
    let nom = texte.split('[').next()?.to_string();
    Couchage::du_bloc(&nom)?;
    let p = proprietes(&texte);
    let direction = p.get("facing").copied().unwrap_or("north").to_string();
    let tete = tete_du_lit(pos, p.get("part").copied().unwrap_or("head"), &direction);
    Some(Lit { tete, direction, nom, occupe: p.get("occupied") == Some(&"true") })
}

/// Le couchage dont une moitié est en `pos`, couches comprises, dans le niveau en place ; `None` si ce
/// n'est pas un lit. Des couches gardées pour une autre sorte de lit ne comptent pas.
pub fn couchage_en(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Couchage> {
    let lit = lit_a(host, level, pos)?;
    let nu = Couchage::du_bloc(&lit.nom)?;
    let gardes = COUCHAGES.get_existing(host.attachments(), chunk_de(lit.tete)).ok().flatten();
    let garde = gardes.and_then(|g| g.lits.get(&lit.tete).copied()).filter(|g| g.sorte == nu.sorte);
    Some(garde.unwrap_or(nu))
}

/// Garde les couches d'un lit ; un lit nu n'est pas gardé, un sac l'est toujours (il rend son objet).
/// Faux si le chunk n'a plus de place ou vient d'une version plus récente du mod.
fn garder(host: &mut dyn ServerHost, tete: [i32; 3], c: Couchage) -> bool {
    let Ok(mut t) = COUCHAGES.get(host.attachments(), chunk_de(tete)) else { return false };
    if t.inconnu.is_some() {
        return false;
    }
    if c.est_nu() && c.sorte != Sorte::Sac {
        if t.lits.remove(&tete).is_none() {
            return true;
        }
    } else {
        if t.lits.len() >= MAX_COUCHAGES_PAR_CHUNK && !t.lits.contains_key(&tete) {
            return false;
        }
        t.lits.insert(tete, c);
    }
    COUCHAGES.set(host.attachments(), chunk_de(tete), t).is_ok()
}

/// Retire et rend les couches gardées en `tete`.
fn retirer(host: &mut dyn ServerHost, tete: [i32; 3]) -> Option<Couchage> {
    let mut t = COUCHAGES.get_existing(host.attachments(), chunk_de(tete)).ok().flatten()?;
    if t.inconnu.is_some() {
        return None;
    }
    let c = t.lits.remove(&tete)?;
    let _ = COUCHAGES.set(host.attachments(), chunk_de(tete), t);
    Some(c)
}

/// Un joueur pose un sac (`entity_place`, avant l'écriture des blocs) : ses couches passent de l'objet
/// au chunk. Refusé sur un sol qui n'est pas plat. Vrai si la pose peut se faire.
pub fn pose(host: &mut dyn ServerHost, event: &EntityPlaceEvent) -> bool {
    let Some(texte) = host.block_state_string(event.state) else { return true };
    if texte.split('[').next() != Some(SAC) {
        return true;
    }
    let Some(placeur) = event.placer else { return true };
    let Some(level) = placeur.level(host) else { return true };
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    let p = proprietes(&texte);
    let direction = p.get("facing").copied().unwrap_or("north").to_string();
    let tete = tete_du_lit(pos, p.get("part").copied().unwrap_or("foot"), &direction);
    let joueur = placeur.uuid(host).and_then(|u| host.player(u));
    let refuser = |host: &mut dyn ServerHost, cle: &str| {
        if let Some(j) = joueur {
            dire(host, j, cle, vec![]);
        }
        false
    };
    for case in [tete, pied_du_lit(tete, &direction)] {
        let dessous = [case[0], case[1] - 1, case[2]];
        if level.block_face_sturdy(host, dessous, BlockFace::Up, SupportType::Full) == Some(false) {
            return refuser(host, "sac_sol_plat");
        }
    }
    let vivant = LivingRef::new(placeur);
    let tenu = [Hand::Main, Hand::Off]
        .into_iter()
        .filter_map(|h| vivant.hand_item(host, h))
        .find(|s| s.item().id(host) == SAC);
    let couches = tenu.as_ref().map_or(Couchage::nu(Sorte::Sac), sac_de);
    // Une pose qu'on ne pourrait pas vérifier ne se fait pas : sa note oubliée rendrait un sac de trop.
    let suivie = level.dimension().id(host).is_some_and(|d| POSES.pousser_une_fois(&d, tete));
    if !suivie || !garder(host, tete, couches) {
        return refuser(host, "couchages_chunk_plein");
    }
    true
}

/// Hook `block_changed` : une moitié de lit a quitté sa place. Le hook ne peut pas écrire : la position
/// attend le tic du niveau.
pub fn bloc_change(level: &dyn LevelHost, dimension: LevelDimension, pos: [i32; 3], old: BlockState, new: BlockState) {
    let Some(avant) = level.state_block(old) else { return };
    if Couchage::du_bloc(avant).is_none() || level.state_block(new) == Some(avant) {
        return;
    }
    PARTIS.pousser_une_fois(&nom_dimension(dimension), pos);
}

/// Un joueur va casser `pos` : en créatif, un sac s'efface sans rien lâcher, comme tout bloc.
pub fn avant_la_casse(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(j) = host.players().acting_player() else { return };
    if !j.is_creative(host).unwrap_or(false) {
        return;
    }
    let (Some(level), Some(dimension)) = (j.level(host), j.dimension(host)) else { return };
    if let Some(lit) = lit_a(host, level, pos).filter(|l| l.nom == SAC) {
        noter_range(&dimension.to_string(), lit.tete);
    }
}

/// Au tic du niveau : ce que gardaient les lits partis tombe à leur place. Un sac rend son objet avec
/// ses couches ; un lit rend sa doublure et son enduit (le jeu fait tomber le lit lui-même).
pub fn appliquer(host: &mut dyn ServerHost, ici: LevelRef) {
    reconnaitre(host);
    // La casse en créatif et le départ du bloc ont lieu dans le même geste : ces notes ne servent qu'une fois.
    let ranges: Vec<[i32; 3]> = verrou(&RANGES)
        .as_mut()
        .map(|t| t.extract_if(|(d, _)| host.level(d) == Some(ici)).map(|(_, p)| p).collect())
        .unwrap_or_default();
    for pos in PARTIS.prendre_pour(host, ici) {
        // Rien n'est gardé au pied d'un lit : seule la tête partie rend quelque chose. Un lit revenu
        // entre-temps (bloc réécrit) garde ce qu'il a.
        if lit_a(host, ici, pos).is_some_and(|l| l.tete == pos) {
            continue;
        }
        let Some(c) = retirer(host, pos) else { continue };
        if ranges.contains(&pos) {
            continue;
        }
        let mut objets: Vec<ItemStack> = Vec::new();
        if c.sorte == Sorte::Sac {
            objets.extend(sac_range(host, c));
        } else {
            let mut reste = c;
            while let Some((suite, ote)) = reste.reprendre() {
                objets.extend(objet(host, ote.objet()));
                reste = suite;
            }
        }
        for o in objets {
            let _ = ici.spawn_item(host, pos[0] as f64 + 0.5, pos[1] as f64 + 0.3, pos[2] as f64 + 0.5, o, 10);
        }
    }
    // Après les lits partis : un sac posé et cassé dans le même tic a déjà rendu le sien.
    for tete in POSES.prendre_pour(host, ici) {
        if !lit_a(host, ici, tete).is_some_and(|l| l.nom == SAC && l.tete == tete) {
            retirer(host, tete);
        }
    }
}

// ---------------------------------------------------------------- gestes

/// Ce qu'un clic fait à un lit, d'après ce que le joueur tient.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Geste {
    Poser(Ajout),
    Reprendre,
    Ranger,
    /// Accroupi, mains nues : dire l'état du lit.
    Regarder,
}

/// Le geste d'un clic de la main droite ; `None` : le jeu suit son cours (dormir).
fn geste(tenu: Option<&str>, main_nue: bool, accroupi: bool, sorte: Sorte, actif: bool, peut_dormir: bool) -> Option<Geste> {
    if let Some(id) = tenu.filter(|_| actif) {
        if let Some(a) = Ajout::de_l_objet(id) {
            return Some(Geste::Poser(a));
        }
        if id == CISAILLE {
            return Some(Geste::Reprendre);
        }
    }
    if sorte == Sorte::Sac && (accroupi || !peut_dormir) {
        return Some(Geste::Ranger);
    }
    (actif && main_nue && accroupi).then_some(Geste::Regarder)
}

fn geste_du_joueur(
    host: &dyn Host,
    player: PlayerRef,
    level: LevelRef,
    main: Hand,
    lit: &Lit,
    stack: Option<&ItemStack>,
) -> Option<Geste> {
    if main != Hand::Main || lit.occupe || player.is_spectator(host).unwrap_or(false) {
        return None;
    }
    let sorte = Couchage::du_bloc(&lit.nom)?.sorte;
    let id = stack.map(|s| s.item().id(host));
    let nuit = heure_de_dormir(level.day_time(host).unwrap_or(0), level.is_thundering(host).unwrap_or(false));
    let accroupi = player.entity().is_shift_key_down(host).unwrap_or(false);
    geste(id.as_deref(), main_nue(host, player, main, stack), accroupi, sorte, module_actif(), nuit)
}

/// Côté client : le clic s'arrête-t-il sur ce lit ? Le serveur seul décide du reste.
pub fn clic_client(host: &dyn Host, player: PlayerRef, level: LevelRef, main: Hand, pos: [i32; 3], stack: Option<&ItemStack>) -> bool {
    lit_a(host, level, pos).is_some_and(|lit| geste_du_joueur(host, player, level, main, &lit, stack).is_some())
}

/// Clic droit sur un lit, côté serveur. Vrai si le clic s'arrête là.
pub fn clic(host: &mut dyn ServerHost, player: PlayerRef, main: Hand, pos: [i32; 3], stack: Option<&ItemStack>) -> bool {
    let Some(level) = player.level(host) else { return false };
    let Some(lit) = lit_a(host, level, pos) else { return false };
    let Some(g) = geste_du_joueur(host, player, level, main, &lit, stack) else { return false };
    let Some(ici) = couchage_en(host, level, lit.tete).or_else(|| Couchage::du_bloc(&lit.nom)) else { return false };
    let creatif = player.is_creative(host).unwrap_or(false);
    let vivant = LivingRef::new(player.entity());
    match g {
        Geste::Regarder => dire(host, player, "couchage_etat", etat_du_couchage(ici)),
        Geste::Poser(ajout) => {
            // Le lit de paille du jeu se défait au réveil : une doublure y serait perdue.
            if lit.nom == LIT_DE_PAILLE {
                dire(host, player, "couchage_une_nuit", vec![]);
                return true;
            }
            let Some(c) = ici.poser(ajout) else {
                dire(host, player, "couchage_deja", vec![]);
                return true;
            };
            if !garder(host, lit.tete, c) {
                dire(host, player, "couchages_chunk_plein", vec![]);
                return true;
            }
            if !creatif && let Some(s) = stack {
                let _ = vivant.set_hand_item(host, main, s.clone().shrink(1));
            }
            son(host, player, "minecraft:item.armor.equip_leather");
            dire(host, player, "couchage_etat", etat_du_couchage(c));
        }
        Geste::Reprendre => {
            let Some((c, ote)) = ici.reprendre() else {
                dire(host, player, "couchage_rien_a_reprendre", vec![]);
                return true;
            };
            // L'objet d'abord : sans lui (contenu du mod refusé), la couche reste sur le lit.
            let Some(o) = objet(host, ote.objet()) else { return true };
            if !garder(host, lit.tete, c) {
                return true;
            }
            if !creatif && let Some(s) = stack {
                let _ = vivant.set_hand_item(host, main, cisaille_apres(s));
            }
            let _ = player.give_stack(host, o);
            son(host, player, "minecraft:entity.sheep.shear");
            dire(host, player, "couchage_etat", etat_du_couchage(c));
        }
        Geste::Ranger => ranger(host, player, level, &lit, ici),
    }
    true
}

/// Range un sac : ses deux moitiés partent, l'objet revient au joueur avec ses couches.
fn ranger(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, lit: &Lit, c: Couchage) {
    let Some(sac) = sac_range(host, c) else { return };
    let Some(air) = host.block_state_id("minecraft:air") else { return };
    // Les couches partent avant les blocs : le départ du sac ne trouvera rien à lâcher.
    let _ = retirer(host, lit.tete);
    let drapeaux = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    for case in [pied_du_lit(lit.tete, &lit.direction), lit.tete] {
        // Une moitié peut manquer (commande) : on n'efface que ce sac, pas un voisin.
        if lit_a(host, level, case).is_some_and(|l| l.nom == SAC && l.tete == lit.tete) {
            let _ = level.set_block(host, case, air, drapeaux);
        }
    }
    let _ = player.give_stack(host, sac);
    son(host, player, "minecraft:item.armor.equip_leather");
}

/// Le point de réapparition va-t-il à un sac de couchage ? Le mod le refuse alors.
pub fn reapparition_refusee(host: &dyn Host, dimension: &str, pos: Option<[i32; 3]>, force: bool) -> bool {
    if force {
        return false;
    }
    let (Some(pos), Some(level)) = (pos, host.level(dimension)) else { return false };
    lit_a(host, level, pos).is_some_and(|l| l.nom == SAC)
}

// ---------------------------------------------------------------- textes

/// Les arguments de « Lit doublé de laine : tient chaud jusqu'à 0 °C ».
fn etat_du_couchage(c: Couchage) -> Vec<Text> {
    let nom = message(
        match c.sorte {
            Sorte::Lit => "couchage_lit",
            Sorte::Paillasse => "couchage_paillasse",
            Sorte::Sac => "couchage_sac",
        },
        vec![],
    );
    vec![nom, message(cle_couches(c), vec![]), degres(c)]
}

/// Le froid supporté, avec une décimale seulement s'il en a une.
fn degres(c: Couchage) -> Text {
    let t = c.froid_supporte(&etat::reglages());
    nombre_texte(t, if (t - t.round()).abs() < 0.05 { 0 } else { 1 })
}

/// La clé des couches : « sans doublure », « doublure de laine, enduit »…
fn cle_couches(c: Couchage) -> &'static str {
    match (c.garniture, c.enduit) {
        (None, false) => "couches_aucune",
        (None, true) => "couches_enduit",
        (Some(Garniture::Laine), false) => "couches_laine",
        (Some(Garniture::Laine), true) => "couches_laine_enduit",
        (Some(Garniture::Fourrure), false) => "couches_fourrure",
        (Some(Garniture::Fourrure), true) => "couches_fourrure_enduit",
        (Some(Garniture::Duvet), false) => "couches_duvet",
        (Some(Garniture::Duvet), true) => "couches_duvet_enduit",
    }
}

fn infobulle_texte(cle: &str, args: Vec<Text>) -> Text {
    Text::translate(format!("infobulle.realistic_survival.{cle}"), args)
}

/// Les lignes d'infobulle d'un lit, d'une paillasse ou d'un sac : le froid supporté, nu et doublé.
pub fn infobulle(host: &dyn Host, stack: &ItemStack) -> Vec<Text> {
    let id = stack.item().id(host);
    let Some(nu) = Couchage::du_bloc(&id) else { return Vec::new() };
    let mut l = Vec::new();
    if module_actif() {
        let c = if nu.sorte == Sorte::Sac { sac_de(stack) } else { nu };
        l.push(infobulle_texte("couchage_froid", vec![degres(c)]));
        if !c.est_nu() {
            l.push(infobulle_texte("couchage_couches", vec![message(cle_couches(c), vec![])]));
        }
        if c.garniture.is_none() && id != LIT_DE_PAILLE {
            let avec = |g| degres(Couchage { garniture: Some(g), ..nu });
            l.push(infobulle_texte("couchage_doubler", vec![avec(Garniture::Laine), avec(Garniture::Fourrure)]));
        }
    }
    if nu.sorte == Sorte::Sac {
        l.push(infobulle_texte("sac_geste", vec![]));
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    const NU: Couchage = Couchage::nu(Sorte::Sac);
    const LAINE: Ajout = Ajout::Garniture(Garniture::Laine);

    #[test]
    fn les_couches_d_un_sac_se_gardent_dans_l_objet() {
        let c = Couchage { garniture: Some(Garniture::Duvet), enduit: true, ..NU };
        let mut d = Compound::new();
        d.insert("autre".into(), Tag::Int(4));
        ecrire_couches(&mut d, c);
        assert_eq!(sac_des_donnees(&d), c);
        ecrire_couches(&mut d, NU);
        assert_eq!((sac_des_donnees(&d), d.len()), (NU, 1), "les autres données restent");
        // Des données forgées ne donnent rien.
        let mut f = Compound::new();
        f.insert("doublure".into(), Tag::String("diamant".into()));
        f.insert("enduit".into(), Tag::Int(9));
        d.insert(CLE.into(), Tag::Compound(f));
        assert_eq!(sac_des_donnees(&d), NU);
    }

    #[test]
    fn le_patron_coud_et_decoud_un_sac() {
        let sac = Some(Case::Sac(NU));
        let double = NU.poser(LAINE).unwrap();
        assert_eq!(issue(&[None, Some(Case::Ajout(LAINE)), sac]), Some(Issue::Cousu { sac: 2, couches: double }));
        assert_eq!(issue(&[Some(Case::Sac(double)), Some(Case::Ajout(Ajout::Garniture(Garniture::Duvet)))]), None);
        assert_eq!(
            issue(&[Some(Case::Cisaille), Some(Case::Sac(double))]),
            Some(Issue::Decousu { sac: 1, cisaille: 0, couches: NU, ote: LAINE })
        );
        assert_eq!(issue(&[Some(Case::Cisaille), sac]), None);
        assert_eq!(issue(&[sac, Some(Case::Autre)]), None);
        assert_eq!(issue(&[sac, Some(Case::Ajout(LAINE)), Some(Case::Ajout(Ajout::Enduit))]), None);
        assert_eq!(issue(&[sac]), None);
    }

    #[test]
    fn chaque_clic_a_son_geste() {
        let g = |tenu, nue, accroupi, sorte, nuit| geste(tenu, nue, accroupi, sorte, true, nuit);
        let laine = Some("realistic_survival:wool_lining");
        assert_eq!(g(laine, false, false, Sorte::Lit, true), Some(Geste::Poser(LAINE)));
        assert_eq!(g(Some(CISAILLE), false, false, Sorte::Lit, false), Some(Geste::Reprendre));
        // Le sac se range de jour, se dort la nuit, et se range la nuit accroupi.
        assert_eq!(g(None, true, false, Sorte::Sac, false), Some(Geste::Ranger));
        assert_eq!(g(None, true, false, Sorte::Sac, true), None);
        assert_eq!(g(None, true, true, Sorte::Sac, true), Some(Geste::Ranger));
        // Un lit : le jeu, sauf accroupi mains nues.
        assert_eq!(g(None, true, false, Sorte::Lit, false), None);
        assert_eq!(g(None, true, true, Sorte::Lit, false), Some(Geste::Regarder));
        assert_eq!(g(Some("minecraft:stone"), false, true, Sorte::Lit, false), None);
        // La nuit qui compte coupée : le lit du jeu, et un sac qui se range encore.
        assert_eq!(geste(laine, false, false, Sorte::Lit, false, true), None);
        assert_eq!(geste(None, true, false, Sorte::Sac, false, false), Some(Geste::Ranger));
    }
}
