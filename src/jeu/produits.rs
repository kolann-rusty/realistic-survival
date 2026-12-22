//! Ce que donnent les bêtes, selon la saison et leur stress (§10 B) : lait, œufs, laine. Les règles
//! sont dans `domaine::elevage` ; ici, les accroches du jeu.

use std::sync::Mutex;

use mod_api::{EntityRef, Holder, ItemStack, LightLayer, LootDrops, PlayerRef, ServerHost, Text};

use crate::domaine::elevage;
use crate::domaine::meteo::Hasard;
use crate::domaine::saisons::Saison;
use crate::jeu::etat::{self, BETE};
use crate::jeu::serveur::{date_du_jour, ecrire, lire};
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
    let dessus = ent.level(host).is_some_and(|l| l.dimension().id(host).as_deref() == Some("minecraft:overworld"));
    (dessus && etat::reglages().modules.saisons).then(|| date_du_jour().0.saison)
}

/// Un mouton déjà tondu, dont la laine n'a pas repoussé.
pub fn est_tondu(host: &mut dyn ServerHost, ent: EntityRef, kind: &str) -> bool {
    kind == MOUTON
        && ent
            .nbt(host)
            .is_some_and(|n| matches!(n.get(&"Sheared".into()), Some(mod_api::Tag::Byte(b)) if *b != 0))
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
            // Mille tics font une heure de jeu.
            let heures = (reste + 999) / 1000;
            eau::dire(host, player, "lait_attente", vec![Text::literal(heures.to_string())]);
        }
        None => eau::dire(host, player, "lait_stress", vec![]),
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

/// La tonte à la main : refusée à un mouton trop stressé pour donner de la laine ; l'hiver, elle
/// passe et le joueur apprend ce qu'elle coûte à la bête.
pub fn tonte_permise(host: &mut dyn ServerHost, joueur: u128, id: i32) -> bool {
    if !etat::reglages().modules.elevage {
        return true;
    }
    let Ok(id) = u32::try_from(id) else { return true };
    let Some(ent) = host.entity(id) else { return true };
    if ent.kind(host).is_none_or(|k| k.id(host) != MOUTON) {
        return true;
    }
    let refuse = part_du_stress(host, id) <= 0.0;
    let hiver = saison_ici(host, ent) == Some(Saison::Hiver);
    if let Some(p) = host.player(joueur) {
        if refuse {
            eau::dire(host, p, "laine_stress", vec![]);
        } else if hiver && let Some(e) = elevage::espece(MOUTON) {
            let bas = elevage::confort_bas(&e, Saison::Hiver, true);
            eau::dire(host, p, "tonte_hiver", vec![Text::literal(format!("{bas:.0}"))]);
        }
    }
    !refuse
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
    let mut reste = elevage::recolte(total, part, tirage(id)).max(1);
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

// ---------------------------------------------------------------- œufs

/// Un œuf que la poule ne pondra pas : le jeu l'annonce (`entity_drop_item`), puis le pose
/// (`entity_join_level`), où il est retenu.
#[derive(Clone, Copy)]
struct Retenu {
    quand: i64,
    ou: [f64; 3],
}

static RETENU: Mutex<Option<Retenu>> = Mutex::new(None);

/// Une poule va pondre : l'œuf est gardé, retenu ou doublé selon la saison, la lumière et le stress.
pub fn oeuf_pondu(host: &mut dyn ServerHost, id: u32, objet: &str) {
    if !est_un_oeuf(objet) || !etat::reglages().modules.elevage {
        return;
    }
    let Some(ent) = host.entity(id) else { return };
    if ent.kind(host).is_none_or(|k| k.id(host) != POULE) {
        return;
    }
    let Some(ou) = ent.position(host) else { return };
    let saison = saison_ici(host, ent).map_or(1.0, |s| elevage::ponte(s, etable_eclairee(host, ent)));
    match elevage::recolte(1, saison * part_du_stress(host, id), tirage(id)) {
        0 => *etat::verrou(&RETENU) = Some(Retenu { quand: etat::game_time(), ou }),
        1 => {}
        // Le second œuf est posé dans le monde, pas pondu : il ne repasse pas par ici.
        _ => {
            if let (Some(level), Some(s)) = (ent.level(host), reserves::objet(host, objet, 1)) {
                let _ = level.spawn_item(host, ou[0], ou[1], ou[2], s, 10);
            }
        }
    }
}

/// L'objet qui apparaît est-il l'œuf retenu à l'instant ?
pub fn oeuf_retenu(host: &mut dyn ServerHost, id: u32, pos: [f64; 3]) -> bool {
    let Some(r) = *etat::verrou(&RETENU) else { return false };
    if r.quand != etat::game_time() {
        *etat::verrou(&RETENU) = None;
        return false;
    }
    if (0..3).any(|i| (r.ou[i] - pos[i]).abs() > 1.0) {
        return false;
    }
    let oeuf = host
        .entity(id)
        .and_then(|e| mod_api::ItemEntityRef::new(e).stack(host))
        .is_some_and(|s| est_un_oeuf(&s.item().id(host)));
    if oeuf {
        *etat::verrou(&RETENU) = None;
    }
    oeuf
}

/// La poule est dans une étable (pièce suivie, litière ou râtelier proches) et il y fait clair.
fn etable_eclairee(host: &dyn ServerHost, ent: EntityRef) -> bool {
    let (Some(level), Some(p)) = (ent.level(host), ent.block_position(host)) else { return false };
    level.brightness(host, LightLayer::Block, p).unwrap_or(0) >= ECLAIRAGE
        && (thermique::piece_suivie("minecraft:overworld", p).is_some() || reserves::dans_une_etable(level, p))
}

/// Un tirage de 0 à 1 propre à cette bête et à ce tic.
fn tirage(id: u32) -> f32 {
    Hasard::new(etat::game_time() as u64 ^ ((id as u64) << 20)).fraction()
}

/// Le monde se ferme.
pub fn oublier_le_monde() {
    *etat::verrou(&RETENU) = None;
}
