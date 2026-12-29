//! Le sel des défis : « La glacière » (12 sels dans un tonneau) et « Le sel des profondeurs » (12 sels dans
//! les coffres et tonneaux de la réserve). Le sel d'un conteneur est compté à son ouverture et à sa
//! fermeture : ce qu'on y a mis avance le défi, ce qu'on en a repris le fait reculer (`cartes::apres_un_depot`).
//! Le sel mis dans un tonneau du mod pour saler ou affiner y reste, il compte aussi.
//!
//! Rien n'est lu sans l'une de ces deux cartes en jeu, et seulement à la main d'un joueur, chez lui.

use std::collections::HashSet;
use std::sync::Mutex;

use mod_api::{Host, ItemPlace, LevelRef, PlayerRef, ServerHost, Text};

use crate::domaine::cartes::{CarteEnJeu, Voie, apres_un_depot};
use crate::domaine::lieux::distance;
use crate::jeu::{cartes, eau, etat, lecture, lieux, voyage};

const SEL: &str = "realistic_survival:salt";
const TONNEAU: &str = "minecraft:barrel";

/// Un conteneur ouvert chez un joueur, et le sel qu'il gardait à la dernière lecture. Un seul par bloc, pour
/// que deux joueurs qui regardent dedans ne comptent pas deux fois le même sel.
struct Ouvert {
    level: LevelRef,
    pos: [i32; 3],
    lecteurs: HashSet<u128>,
    sel: u32,
}

static OUVERTS: Mutex<Vec<Ouvert>> = Mutex::new(Vec::new());

fn ouverte(id: &str) -> bool {
    cartes::monde().is_some_and(|m| m.trouver(id).is_some_and(CarteEnJeu::ouverte))
}

/// Ce bloc est-il à la maison du joueur, et l'un des deux défis attend-il du sel ?
fn concerne(h: &dyn Host, joueur: PlayerRef, pos: [i32; 3]) -> bool {
    (ouverte("mouches") || ouverte("moisissure"))
        && !joueur.is_spectator(h).unwrap_or(false)
        && joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::SURFACE)
        && cartes::maison(h, joueur).is_some_and(|m| distance(m, pos) <= cartes::RAYON_DE_LA_MAISON)
}

fn sel_dans(h: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> u32 {
    let taille = level.capability(h, &mod_api::ITEMS, pos, None).map_or(0, |c| c.size(h));
    let mut n = 0;
    for slot in 0..taille.min(128) {
        let pile = ItemPlace::BlockEntity { level, pos, side: None, slot }.stack(h);
        n += pile.filter(|s| s.item().id(h) == SEL).map_or(0, |s| s.count());
    }
    n
}

/// Un joueur ouvre un conteneur.
pub fn ouvert(h: &mut dyn ServerHost, joueur: PlayerRef, pos: [i32; 3]) {
    if !concerne(h, joueur, pos) {
        return;
    }
    let Some(level) = joueur.level(h) else { return };
    if !lecture::bloc_a(h, level, pos).is_some_and(|b| voyage::est_un_coffre(&b.nom)) {
        return;
    }
    let sel = sel_dans(h, level, pos);
    let mut l = etat::verrou(&OUVERTS);
    match l.iter_mut().find(|o| o.level == level && o.pos == pos) {
        Some(o) => drop(o.lecteurs.insert(joueur.uuid())),
        None => l.push(Ouvert { level, pos, lecteurs: HashSet::from([joueur.uuid()]), sel }),
    }
}

/// Il le referme : le sel en plus ou en moins depuis la dernière lecture.
pub fn ferme(h: &mut dyn ServerHost, joueur: PlayerRef, pos: [i32; 3]) {
    let Some(level) = joueur.level(h) else { return };
    // Un autre joueur ou un spectateur qui referme le même coffre ne compte pas : le sel n'est pas le sien.
    if !etat::verrou(&OUVERTS).iter().any(|o| o.pos == pos && o.level == level && o.lecteurs.contains(&joueur.uuid())) {
        return;
    }
    let apres = sel_dans(h, level, pos);
    let avant = {
        let mut l = etat::verrou(&OUVERTS);
        let Some(i) = l.iter().position(|o| o.level == level && o.pos == pos) else { return };
        let avant = std::mem::replace(&mut l[i].sel, apres);
        l[i].lecteurs.remove(&joueur.uuid());
        if l[i].lecteurs.is_empty() {
            l.swap_remove(i);
        }
        avant
    };
    let tonneau = lecture::bloc_a(h, level, pos).is_some_and(|b| &*b.nom == TONNEAU);
    noter(h, joueur, tonneau, avant, apres);
}

/// Du sel versé dans un tonneau du mod, pour une salaison ou un fromage.
pub fn sel_au_tonneau(h: &mut dyn ServerHost, joueur: PlayerRef, pos: [i32; 3], n: u32) {
    if concerne(h, joueur, pos) {
        noter(h, joueur, true, 0, n);
    }
}

fn noter(h: &mut dyn ServerHost, joueur: PlayerRef, tonneau: bool, avant: u32, apres: u32) {
    if avant == apres {
        return;
    }
    for (id, voie) in [("mouches", Voie::B), ("moisissure", Voie::A)] {
        if !ouverte(id) || (id == "mouches" && !tonneau) {
            continue;
        }
        let Some((fait, objectif)) = cartes::progres(id, voie).filter(|(f, o)| f < o) else { continue };
        let n = apres_un_depot(fait, avant, apres, objectif);
        if n == fait {
            continue;
        }
        cartes::poser_le_progres(h, joueur, id, voie, n);
        if n < objectif {
            let nombre = |v: u32| Text::literal(v.to_string());
            eau::dire(h, joueur, "cartes_sel_range", vec![nombre(n), nombre(objectif)]);
        }
    }
}

/// Un joueur s'en va, conteneur ouvert ou non.
pub fn oublier(uuid: u128) {
    etat::verrou(&OUVERTS).retain_mut(|o| {
        o.lecteurs.remove(&uuid);
        !o.lecteurs.is_empty()
    });
}

pub fn oublier_le_monde() {
    etat::verrou(&OUVERTS).clear();
}
