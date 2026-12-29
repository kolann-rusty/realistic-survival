//! Rendre au client ce que le serveur lui a refusé. Le client joue un geste avant la réponse du serveur : le bloc
//! posé quitte la main, le seau se remplit. Quand le mod refuse le geste, le serveur garde l'objet, mais il croit que
//! le client l'a toujours aussi et ne renvoie rien : la case reste vide à l'écran (essai du 28/12/2026).
//!
//! L'interface n'a pas de « renvoie l'inventaire » : le jeu n'envoie qu'une case qui change. Les objets des deux mains
//! portent donc une marque pendant deux tics, puis la perdent, et la case part au client. Une case vide ne se marque
//! pas : elle part par le paquet du jeu, pour le lait ou la soupe que le client a cru recevoir.
//!
//! La marque ne sort pas de l'inventaire : un objet marqué ne s'empile plus, et le feu refuse une gourde marquée. Elle
//! s'ôte donc aussi de l'objet qui tombe au sol, à l'ouverture et à la fermeture d'un conteneur, et au départ du joueur
//! (contre-revue du 28/12/2026, M2).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{
    ClientboundPlayPacket, Compound, EntityRef, Hand, Host, Identifier, ItemEntityRef, ItemPlace, ItemStack, LivingRef, PlayerRef,
    ServerHost, Tag,
};

use crate::jeu::eau::{donnees_changees, remplacer};
use crate::jeu::etat::verrou;
use crate::jeu::serveur::journal_une_fois;

const MARQUE: &str = "realistic_survival:renvoi";
const DONNEES: &str = "minecraft:custom_data";
/// La main gauche, dans les numéros de l'inventaire du jeu ; de 0 à 35, le sac et la barre.
const MAIN_GAUCHE: u32 = 40;
const SAC: u32 = 36;
/// Tics entre la marque et son retrait : le jeu envoie les cases changées une fois par tic.
const TICS: u8 = 2;
/// Cases lues au plus dans un conteneur : un grand coffre en a 54.
const CASES_MAX: usize = 256;
/// Les cases du menu de l'inventaire qui ne sont pas dans l'inventaire : la grille de fabrication et son résultat.
const GRILLE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Etape {
    /// Cette case est à marquer ; vrai : les cases vides sont à renvoyer aussi.
    AMarquer(u32, bool),
    /// Marquée depuis tant de tics.
    Marquee(u8),
}

static ATTENTES: Mutex<Option<HashMap<u128, Etape>>> = Mutex::new(None);
static EN_COURS: AtomicBool = AtomicBool::new(false);

fn attentes<T>(f: impl FnOnce(&mut HashMap<u128, Etape>) -> T) -> T {
    let mut g = verrou(&ATTENTES);
    let t = g.get_or_insert_with(HashMap::new);
    let r = f(t);
    EN_COURS.store(!t.is_empty(), Ordering::Relaxed);
    r
}

/// Un récipient que le jeu remplit d'avance à l'écran : le plein peut y occuper une autre case.
fn se_remplit(id: &str) -> bool {
    matches!(id, "minecraft:bucket" | "minecraft:bowl" | "minecraft:glass_bottle")
}

/// Cet objet, le client le joue sans attendre : un bloc se pose, un récipient se remplit.
pub fn joue_d_avance(h: &dyn Host, s: &ItemStack) -> bool {
    let id = s.item().id(h);
    se_remplit(&id) || h.block_state_id(&id).is_some()
}

/// Le mod refuse un geste de ce joueur : ses mains repartent à son client au tic suivant. À appeler à chaque refus que
/// le client a pu jouer d'avance (pose d'un bloc, seau, bol).
pub fn demander(h: &dyn Host, joueur: PlayerRef) {
    let Some(case) = joueur.selected_slot(h) else { return };
    let vivant = LivingRef::new(joueur.entity());
    let remplit = Hand::BOTH.into_iter().filter_map(|m| vivant.hand_item(h, m)).any(|s| se_remplit(&s.item().id(h)));
    attentes(|t| t.insert(joueur.uuid(), Etape::AMarquer(case as u32, remplit)));
}

/// Un clic s'est arrêté au mod : si rien n'a changé dans la main, c'était un refus.
pub fn si_refus(h: &dyn Host, joueur: PlayerRef, main: Hand, avant: Option<&ItemStack>) {
    let Some(avant) = avant else { return };
    if LivingRef::new(joueur.entity()).hand_item(h, main).is_some_and(|s| s.count() == avant.count() && s.same_item(avant) && s.same_components(avant)) {
        demander(h, joueur);
    }
}

/// À chaque tic d'un joueur ; ne lit qu'un drapeau quand rien n'attend.
pub fn tic(h: &mut dyn ServerHost, joueur: PlayerRef) {
    if !EN_COURS.load(Ordering::Relaxed) {
        return;
    }
    let uuid = joueur.uuid();
    match attentes(|t| t.get(&uuid).copied()) {
        None => {}
        Some(Etape::AMarquer(case, vides)) => {
            for (i, s) in joueur.inventory_slots(h).unwrap_or_default() {
                if (i == case || i == MAIN_GAUCHE)
                    && let Some(m) = donnees_changees(&s, |d| drop(d.insert(MARQUE.into(), Tag::Byte(1))))
                {
                    let _ = joueur.update_inventory_slot(h, i, m);
                }
            }
            if vides {
                vider_a_l_ecran(h, joueur);
            }
            attentes(|t| t.insert(uuid, Etape::Marquee(0)));
        }
        Some(Etape::Marquee(n)) if n < TICS => drop(attentes(|t| t.insert(uuid, Etape::Marquee(n + 1)))),
        // Un joueur mort qui garde son inventaire ne se réécrit qu'une fois debout.
        Some(Etape::Marquee(_)) if !LivingRef::new(joueur.entity()).alive(h).unwrap_or(false) => {}
        Some(Etape::Marquee(_)) => {
            nettoyer(h, joueur);
            // Au bout de la souris ou dans la grille, l'objet reviendra dans une case : le mod l'y attend.
            if !hors_des_cases(h, joueur) {
                attentes(|t| t.remove(&uuid));
            }
        }
    }
}

/// À la connexion : une marque a pu rester d'un arrêt brutal ou d'un départ depuis l'écran de mort. `tic` l'ôte dès que
/// le joueur est debout.
pub fn arrivee(uuid: u128) {
    attentes(|t| t.insert(uuid, Etape::Marquee(TICS)));
}

/// Retire la marque de tout ce que porte le joueur : elle a pu changer de case en deux tics.
fn nettoyer(h: &mut dyn ServerHost, joueur: PlayerRef) {
    for (i, s) in joueur.inventory_slots(h).unwrap_or_default() {
        if let Some(propre) = sans_marque(&s) {
            let _ = joueur.update_inventory_slot(h, i, propre);
        }
    }
}

fn hors_des_cases(h: &dyn Host, joueur: PlayerRef) -> bool {
    let Some(menu) = joueur.container_menu(h) else { return false };
    let grille = if menu.container_id(h) == Some(0) { GRILLE } else { 0 };
    let tenu = menu.carried(h).flatten();
    tenu.into_iter().chain((0..grille).filter_map(|i| menu.slot(h, i).flatten())).any(|s| sans_marque(&s).is_some())
}

/// Le joueur s'en va, inventaire encore là : ce qui se garde de lui n'a plus de marque.
pub fn depart(h: &mut dyn ServerHost, joueur: PlayerRef) {
    nettoyer(h, joueur);
    oublier(joueur.uuid());
}

/// Un objet arrive au sol, lâché, jeté d'un menu ou tombé à la mort, ou revient avec son chunk.
pub fn au_sol(h: &mut dyn ServerHost, entite: EntityRef) {
    let objet = ItemEntityRef::new(entite);
    if let Some(propre) = objet.stack(h).and_then(|s| sans_marque(&s)) {
        let _ = objet.set_stack(h, propre);
    }
}

/// Un conteneur s'ouvre : le jeu envoie alors toutes les cases au client, la marque ne sert plus et n'ira pas dans le
/// conteneur. Un objet qui la porterait depuis une version d'avant la perd là aussi.
pub fn conteneur_ouvert(h: &mut dyn ServerHost, joueur: PlayerRef, pos: Option<[i32; 3]>) {
    let uuid = joueur.uuid();
    if attentes(|t| t.contains_key(&uuid)) {
        nettoyer(h, joueur);
        // `tic` repasse : l'objet encore au bout de la souris revient dans une case.
        attentes(|t| t.insert(uuid, Etape::Marquee(TICS)));
    }
    if let Some(pos) = pos {
        nettoyer_le_conteneur(h, joueur, pos);
    }
}

/// Ôte la marque des objets du conteneur en `pos`. Un spectateur regarde sans toucher.
pub fn nettoyer_le_conteneur(h: &mut dyn ServerHost, joueur: PlayerRef, pos: [i32; 3]) {
    if joueur.is_spectator(h).unwrap_or(false) {
        return;
    }
    let Some(level) = joueur.level(h) else { return };
    let Some(taille) = level.capability(h, &mod_api::ITEMS, pos, None).map(|c| c.size(h)) else { return };
    for slot in 0..taille.min(CASES_MAX) {
        let place = ItemPlace::BlockEntity { level, pos, side: None, slot };
        if let Some(propre) = place.stack(h).and_then(|s| sans_marque(&s)) {
            remplacer(h, &place, propre);
        }
    }
}

/// L'objet sans la marque, tel qu'il était : il s'empile de nouveau avec les autres. `None` : il ne la porte pas.
pub fn sans_marque(s: &ItemStack) -> Option<ItemStack> {
    let mut propre = s.clone();
    propre.set_components(composants_sans_marque(s.components()?.as_nbt())?).ok()?;
    Some(propre)
}

fn composants_sans_marque(composants: &Compound) -> Option<Compound> {
    let Some(Tag::Compound(d)) = composants.get(&DONNEES.into()) else { return None };
    let mut d = d.clone();
    d.remove(&MARQUE.into())?;
    let mut neufs = composants.clone();
    if d.is_empty() {
        neufs.remove(&DONNEES.into());
    } else {
        neufs.insert(DONNEES.into(), Tag::Compound(d));
    }
    Some(neufs)
}

/// Le corps de `ClientboundSetPlayerInventoryPacket` pour une case vide : son numéro, puis un objet sans quantité.
fn case_vide(case: u32) -> Vec<u8> {
    vec![case as u8, 0]
}

fn vider_a_l_ecran(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let Ok(id) = Identifier::from_parts("minecraft", "set_player_inventory") else { return };
    let pleines: Vec<u32> = joueur.inventory_slots(h).unwrap_or_default().into_iter().map(|(i, _)| i).collect();
    for case in (0..SAC).chain([MAIN_GAUCHE]).filter(|c| !pleines.contains(c)) {
        if let Err(e) = h.player_send_packet(joueur, ClientboundPlayPacket::new(id.clone(), case_vide(case))) {
            journal_une_fois("renvoi des cases vides", &format!("une case vide ne part pas au client ({e:?})"));
            return;
        }
    }
}

pub fn oublier(uuid: u128) {
    attentes(|t| t.remove(&uuid));
}

pub fn oublier_le_monde() {
    attentes(HashMap::clear);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_marque_partie_l_objet_est_comme_avant() {
        let marque = |autre: bool| {
            let mut d = Compound::new();
            d.insert(MARQUE.into(), Tag::Byte(1));
            if autre {
                d.insert("autre".into(), Tag::Int(4));
            }
            let mut c = Compound::new();
            c.insert(DONNEES.into(), Tag::Compound(d));
            c.insert("minecraft:bees".into(), Tag::List(vec![Tag::Int(1)]));
            c
        };
        // Sans autre donnée, le composant s'en va aussi : sinon l'objet ne s'empilerait plus avec un neuf.
        let c = composants_sans_marque(&marque(false)).unwrap();
        assert!(c.len() == 1 && c.contains_key(&"minecraft:bees".into()));
        let c = composants_sans_marque(&marque(true)).unwrap();
        assert!(matches!(c.get(&DONNEES.into()), Some(Tag::Compound(d)) if d.len() == 1 && d.contains_key(&"autre".into())));
        assert_eq!(composants_sans_marque(&c), None, "pas de marque : rien à réécrire");
    }

    #[test]
    fn une_case_vide_s_ecrit_comme_dans_le_jeu() {
        // Le numéro tient sur un octet de l'entier à taille variable du jeu.
        assert!(SAC.max(MAIN_GAUCHE) < 128);
        assert_eq!(case_vide(MAIN_GAUCHE), [40, 0]);
    }

    #[test]
    fn rien_n_attend_apres_le_depart() {
        attentes(|t| t.insert(9, Etape::Marquee(0)));
        assert!(EN_COURS.load(Ordering::Relaxed));
        oublier(9);
        assert!(!attentes(|t| t.contains_key(&9)));
    }
}
