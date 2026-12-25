//! Ce que donnent les bêtes, selon la saison et leur stress (§10 B) : lait, œufs, laine. Les règles
//! sont dans `domaine::elevage` ; ici, les accroches du jeu.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

use mod_api::{EntityRef, Holder, ItemStack, LightLayer, LootDrops, PlayerRef, ServerHost, Text};

use crate::domaine::elevage;
use crate::domaine::meteo::Hasard;
use crate::domaine::saisons::Saison;
use crate::jeu::etat::{self, BETE};
use crate::jeu::lecture::OVERWORLD;
use crate::jeu::serveur::{causes_en_mots, date_du_jour, ecrire, lire};
use crate::jeu::{eau, reserves, thermique};

const MOUTON: &str = "minecraft:sheep";
const POULE: &str = "minecraft:chicken";
const SEAU: &str = "minecraft:bucket";

/// Lumière de bloc qui compte pour l'éclairage d'une étable : une torche à cinq blocs.
const ECLAIRAGE: i32 = 9;

fn donne_du_lait(kind: &str) -> bool {
    matches!(kind, "minecraft:cow" | "minecraft:mooshroom" | "minecraft:goat")
}

fn est_un_oeuf(objet: &str) -> bool {
    matches!(objet, "minecraft:egg" | "minecraft:brown_egg" | "minecraft:blue_egg")
}

/// La saison qui compte pour cette bête : seulement dans le monde du dessus, saisons allumées.
pub fn saison_ici(host: &dyn ServerHost, ent: EntityRef) -> Option<Saison> {
    let dessus = ent.level(host).is_some_and(|l| l.dimension().id(host).as_deref() == Some(OVERWORLD));
    (dessus && etat::reglages().modules.saisons).then(|| date_du_jour().0.saison)
}

/// Un mouton sans sa laine, l'hiver : le seul moment où elle lui manque. Le reste du temps, ses
/// données ne sont pas lues.
pub fn tondu_l_hiver(host: &mut dyn ServerHost, ent: EntityRef, kind: &str) -> bool {
    kind == MOUTON
        && saison_ici(host, ent) == Some(Saison::Hiver)
        && ent
            .nbt(host)
            .is_some_and(|n| matches!(n.get(&"Sheared".into()), Some(mod_api::Tag::Byte(b)) if *b != 0))
}

/// Pourquoi la bête est stressée, en mots ; sans cause au dernier calcul, elle se remet.
fn raison(causes: u8) -> Text {
    if causes == 0 { eau::message("stress_en_baisse", vec![]) } else { causes_en_mots(causes) }
}

/// Ce que son stress laisse à une bête de ses produits.
fn part_du_stress(host: &mut dyn ServerHost, id: u32) -> f32 {
    elevage::effets(lire(host, &BETE, Holder::Entity(id)).map_or(0.0, |b| b.stress)).produits
}

// ---------------------------------------------------------------- lait

/// Un seau vide tendu à une bête qui n'a pas de lait : le refus et sa raison sont dits. Vrai si le
/// clic s'arrête là.
pub fn traite_refusee(host: &mut dyn ServerHost, player: PlayerRef, id: i32, kind: &str, stack: Option<&ItemStack>) -> bool {
    if !donne_du_lait(kind) || !etat::reglages().modules.elevage || stack.is_none_or(|s| s.item().id(host) != SEAU) {
        return false;
    }
    if player.is_spectator(host).unwrap_or(false) || player.is_creative(host).unwrap_or(false) {
        return false;
    }
    let Ok(id) = u32::try_from(id) else { return false };
    let Some(ent) = host.entity(id) else { return false };
    // Un petit n'a pas de lait : le jeu s'en charge.
    if mod_api::LivingRef::new(ent).baby(host).unwrap_or(false) {
        return false;
    }
    let (Some(b), Some(calendrier)) = (lire(host, &BETE, Holder::Entity(id)), etat::calendrier()) else { return false };
    let production = saison_ici(host, ent).map_or(1.0, elevage::lait) * elevage::effets(b.stress).produits;
    let ecoules = b.traite.map_or(i64::MAX, |t| calendrier.saturating_sub(t));
    match elevage::attente_traite(ecoules, production) {
        Some(0) => return false,
        Some(reste) => {
            // Mille tics font une heure de jeu ; au-delà d'un jour, l'attente se dit en jours.
            let (cle, n) = if reste > 24_000 {
                ("lait_attente_jours", (reste + 23_999) / 24_000)
            } else {
                ("lait_attente", (reste + 999) / 1000)
            };
            eau::dire(host, player, cle, vec![Text::literal(n.to_string())]);
        }
        None => eau::dire(host, player, "lait_stress", vec![raison(b.causes)]),
    }
    true
}

/// Une bête vient d'être traite : son repos commence.
pub fn traite_faite(host: &mut dyn ServerHost, id: i32, kind: &str) {
    if !donne_du_lait(kind) || !etat::reglages().modules.elevage {
        return;
    }
    let (Ok(id), Some(calendrier)) = (u32::try_from(id), etat::calendrier()) else { return };
    if let Some(mut b) = lire(host, &BETE, Holder::Entity(id)) {
        b.traite = Some(calendrier);
        ecrire(host, &BETE, Holder::Entity(id), b);
    }
}

// ---------------------------------------------------------------- laine

/// La tonte à la main : refusée à un mouton trop stressé pour donner de la laine ; en automne
/// et en hiver, elle passe et le joueur apprend ce qu'elle coûte à la bête.
pub fn tonte_permise(host: &mut dyn ServerHost, joueur: u128, id: i32) -> bool {
    if !etat::reglages().modules.elevage {
        return true;
    }
    let Ok(id) = u32::try_from(id) else { return true };
    let Some(ent) = host.entity(id) else { return true };
    if ent.kind(host).is_none_or(|k| k.id(host) != MOUTON) {
        return true;
    }
    let (stress, causes) = lire(host, &BETE, Holder::Entity(id)).map_or((0.0, 0), |b| (b.stress, b.causes));
    let refuse = elevage::effets(stress).produits <= 0.0;
    let avis = match saison_ici(host, ent) {
        Some(Saison::Automne) => Some("tonte_automne"),
        Some(Saison::Hiver) => Some("tonte_hiver"),
        _ => None,
    };
    if let Some(p) = host.player(joueur) {
        if refuse {
            eau::dire(host, p, "laine_stress", vec![raison(causes)]);
        } else if let (Some(cle), Some(e)) = (avis, elevage::espece(MOUTON)) {
            let bas = elevage::confort_bas(&e, Saison::Hiver, true);
            eau::dire(host, p, cle, vec![Text::literal(format!("{bas:.0}"))]);
        }
    }
    !refuse
}

/// Les moutons trop stressés pour la tonte, tenus à jour par `serveur::tick_bete` : la question du
/// distributeur (`is_shearable`) se pose sans accès à l'état des bêtes.
static SANS_LAINE: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

pub fn retenir_detresse(id: u32, kind: &str, stress: f32) {
    if kind != MOUTON {
        return;
    }
    let mut s = etat::verrou(&SANS_LAINE);
    if elevage::effets(stress).produits <= 0.0 {
        s.insert(id);
    } else {
        s.remove(&id);
    }
}

pub fn oublier_le_monde() {
    etat::verrou(&SANS_LAINE).clear();
}

/// Une bête quitte le monde (morte, déchargée) : ce qui était retenu d'elle part avec.
pub fn oublier_la_bete(id: u32, kind: &str) {
    if kind == MOUTON {
        etat::verrou(&SANS_LAINE).remove(&id);
    }
}

/// Un distributeur ne tond pas un mouton trop stressé ; la main passe par `tonte_permise`, qui dit
/// la raison.
pub struct Mouton;

#[mod_api::horizon_part]
impl mod_api::EntityPart for Mouton {
    fn is_shearable(&self, _: &dyn mod_api::Host, entity: EntityRef, player: Option<PlayerRef>, _: &ItemStack) -> Option<bool> {
        let refuse = player.is_none()
            && etat::reglages().modules.elevage
            && etat::verrou(&SANS_LAINE).contains(&entity.id());
        refuse.then_some(false)
    }
}

pub fn declarer(registrar: &mut dyn mod_api::Registrar) {
    // Horizon ne donne `entity_part` qu'aux mods natifs ; `cargo horizon-mod check` compile aussi en wasm.
    #[cfg(not(target_arch = "wasm32"))]
    registrar.entity_part(MOUTON, Mouton);
    #[cfg(target_arch = "wasm32")]
    let _ = registrar;
}

/// Hook `loot_drops` : la laine d'un mouton stressé est réduite, jamais sous un bloc.
pub fn laine_tondue(host: &mut dyn ServerHost, contexte: &LootDrops<'_>, chute: &mut Vec<ItemStack>) {
    let Some((id, MOUTON)) = contexte.entity else { return };
    if !contexte.used || !etat::reglages().modules.elevage {
        return;
    }
    let part = part_du_stress(host, id);
    if part >= 1.0 {
        return;
    }
    let laine = |s: &ItemStack| s.item().id(host).ends_with("_wool");
    let total: u32 = chute.iter().filter(|s| laine(s)).map(|s| s.count()).sum();
    if total == 0 {
        return;
    }
    let mut reste = elevage::laine_gardee(total, part, tirage(id));
    let garde = chute
        .drain(..)
        .filter_map(|s| {
            if !laine(&s) {
                return Some(s);
            }
            let n = s.count().min(reste);
            reste -= n;
            let trop = s.count() - n;
            s.shrink(trop)
        })
        .collect();
    *chute = garde;
}

/// Un distributeur vient de tondre un mouton : `loot_drops` ne l'annonce pas (vu en jeu le
/// 22/12/2026), la laine est donc réduite sur les objets qu'il vient de poser au-dessus de la bête,
/// jamais sous un bloc : dans les secondes qui suivent un chargement, un mouton trop stressé n'est pas
/// encore dans `SANS_LAINE` et se laisse tondre (contre-revue de l'alpha.4, A4-M2).
pub fn laine_du_distributeur(host: &mut dyn ServerHost, id: u32, kind: &str) {
    if kind != MOUTON || !etat::reglages().modules.elevage {
        return;
    }
    let part = part_du_stress(host, id);
    let Some(ent) = host.entity(id).filter(|_| part < 1.0) else { return };
    let (Some(level), Some(p)) = (ent.level(host), ent.position(host)) else { return };
    let zone = level.entities_in(host, [p[0] - 1.0, p[1], p[2] - 1.0], [p[0] + 1.0, p[1] + 2.0, p[2] + 1.0]);
    let laines: Vec<(EntityRef, ItemStack)> = zone
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| {
            let objet = mod_api::ItemEntityRef::new(e);
            let neuf = objet.age(host).is_some_and(|a| a <= 0);
            // Le jeu pose la laine droit au-dessus de la bête : celle du mouton voisin est ailleurs.
            let la = e.position(host).is_some_and(|q| (q[0] - p[0]).abs() < 0.05 && (q[2] - p[2]).abs() < 0.05);
            let pile = objet.stack(host).filter(|s| neuf && la && s.item().id(host).ends_with("_wool"))?;
            Some((e, pile))
        })
        .collect();
    let mut reste = elevage::laine_gardee(laines.iter().map(|(_, s)| s.count()).sum(), part, tirage(id)).max(1);
    for (e, pile) in laines {
        let n = pile.count().min(reste);
        reste -= n;
        let trop = pile.count() - n;
        match pile.shrink(trop) {
            Some(s) if trop > 0 => {
                let _ = mod_api::ItemEntityRef::new(e).set_stack(host, s);
            }
            Some(_) => {}
            None => {
                let _ = e.discard(host);
            }
        }
    }
}

// ---------------------------------------------------------------- œufs

/// Le jeu laisse au moins 6 000 tics entre deux pontes : un œuf qui apparaît plus tôt sur une poule n'est
/// pas le sien (une machine en boucle le doublerait sans fin, contre-revue de l'alpha.4, A4-M1). La
/// date de la dernière se garde avec la bête (`EtatBete::traite`).
const ENTRE_DEUX_PONTES: i64 = 6_000;

/// Cette ponte est-elle possible, d'après la précédente ?
fn ponte_possible(derniere: Option<i64>, maintenant: i64) -> bool {
    derniere.is_none_or(|d| !(0..ENTRE_DEUX_PONTES).contains(&(maintenant.saturating_sub(d))))
}

/// Un objet apparaît : est-ce un œuf qui vient d'être pondu ? Le jeu n'annonce pas la ponte
/// (`entity_drop_item` ne la dit pas, vu en jeu le 22/12/2026), mais il pose l'œuf exactement où est
/// la poule ; un œuf jeté ou craché par un distributeur part d'ailleurs. Selon la saison, la lumière
/// et le stress, l'œuf est gardé, doublé, ou retenu (vrai).
pub fn oeuf_retenu(host: &mut dyn ServerHost, id: u32, pos: [f64; 3]) -> bool {
    if !etat::reglages().modules.elevage {
        return false;
    }
    let Some(ent) = host.entity(id) else { return false };
    let objet = mod_api::ItemEntityRef::new(ent);
    // Une poule pond un œuf à la fois, et personne ne l'a lancé.
    let Some(mut pile) = objet.stack(host).filter(|s| s.count() == 1 && est_un_oeuf(&s.item().id(host))) else { return false };
    if objet.owner(host).is_some() {
        return false;
    }
    // Le temps du jeu, qui avance même quand le jour est arrêté.
    let maintenant = etat::game_time();
    // Des poules serrées au même point : celle qui a pu pondre.
    let pondeuse = pondeuses(host, ent, pos).into_iter().find_map(|p| {
        lire(host, &BETE, Holder::Entity(p.id())).filter(|b| ponte_possible(b.traite, maintenant)).map(|b| (p, b))
    });
    let Some((poule, mut b)) = pondeuse else { return false };
    b.traite = Some(maintenant);
    ecrire(host, &BETE, Holder::Entity(poule.id()), b);
    let saison = saison_ici(host, poule).map_or(1.0, |s| elevage::ponte(s, etable_eclairee(host, poule)));
    let n = elevage::recolte(pile.count(), saison * part_du_stress(host, poule.id()), tirage(poule.id()));
    if n > pile.count() && pile.set_count(n).is_ok() {
        let _ = objet.set_stack(host, pile);
    }
    n == 0
}

/// Les poules adultes dont la position est exactement `pos`.
fn pondeuses(host: &dyn ServerHost, oeuf: EntityRef, pos: [f64; 3]) -> Vec<EntityRef> {
    let Some(level) = oeuf.level(host) else { return Vec::new() };
    let proches = level.entities_in(host, pos.map(|c| c - 0.1), pos.map(|c| c + 0.1)).unwrap_or_default();
    proches.into_iter().filter(|e| {
        e.kind(host).is_some_and(|k| k.id(host) == POULE)
            && !mod_api::LivingRef::new(*e).baby(host).unwrap_or(true)
            && e.position(host).is_some_and(|q| (0..3).all(|i| (q[i] - pos[i]).abs() < 0.01))
    }).collect()
}

/// La poule est dans une étable (pièce suivie, litière ou râtelier proches) et il y fait clair.
fn etable_eclairee(host: &dyn ServerHost, ent: EntityRef) -> bool {
    let (Some(level), Some(p)) = (ent.level(host), ent.block_position(host)) else { return false };
    // La lumière se lit au-dessus : sur de la terre labourée ou de la boue, la poule est dans leur bloc.
    level.brightness(host, LightLayer::Block, [p[0], p[1] + 1, p[2]]).unwrap_or(0) >= ECLAIRAGE
        && (thermique::piece_suivie(OVERWORLD, p).is_some() || reserves::dans_une_etable(level, p))
}

/// Un tirage de 0 à 1 propre à cette bête et à ce tic.
fn tirage(id: u32) -> f32 {
    Hasard::new(etat::game_time() as u64 ^ ((id as u64) << 20)).fraction()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_poule_ne_pond_pas_deux_fois_de_suite() {
        assert!(ponte_possible(None, 10));
        assert!(!ponte_possible(Some(10), 10) && !ponte_possible(Some(10), 6_009));
        assert!(ponte_possible(Some(10), 6_010));
        // L'horloge du jeu a reculé : la poule n'est pas bloquée.
        assert!(ponte_possible(Some(9_000), 10));
    }
}
