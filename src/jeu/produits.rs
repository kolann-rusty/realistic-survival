//! Ce que donnent les bêtes, selon la saison et leur stress (§10 B) : lait, œufs, laine. Les règles
//! sont dans `domaine::elevage` ; ici, les accroches du jeu. Le lot « animaux » (27/12/2026) y ajoute la
//! tonte tous les quatre jours, la mue des poules, le brossage, la soupe d'un bol par jour, la
//! couverture du cheval et la chaleur des bêtes (`[elevage] roles`).

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

use mod_api::{EntityRef, EquipmentSlot, Hand, Holder, Host, ItemStack, LevelRef, LightLayer, LivingRef, LootDrops, PlayerRef, ServerHost, Text};

use crate::domaine::elevage::{self, Brossage};
use crate::domaine::meteo::Hasard;
use crate::domaine::saisons::Saison;
use crate::jeu::contenu::user_de;
use crate::jeu::etat::{self, BETE, EtatBete};
use crate::jeu::lecture::OVERWORLD;
use crate::jeu::serveur::{causes_en_mots, date_du_jour, ecrire, lire};
use crate::jeu::{eau, reserves, thermique};

const MOUTON: &str = "minecraft:sheep";
const POULE: &str = "minecraft:chicken";
const SEAU: &str = "minecraft:bucket";
const BOL: &str = "minecraft:bowl";
pub const BROSSE: &str = "minecraft:brush";
pub const COUVERTURE: &str = "realistic_survival:horse_blanket";
pub const CRIN: &str = "realistic_survival:horsehair";
const PLUME: &str = "minecraft:feather";

/// Lumière de bloc qui compte pour l'éclairage d'une étable : une torche à cinq blocs.
const ECLAIRAGE: i32 = 9;

/// Les rôles des bêtes comptent-ils (`[modules] elevage` et `[elevage] roles`) ?
fn roles_actifs() -> bool {
    let r = etat::reglages();
    r.modules.elevage && r.roles_des_betes
}

/// Des tics du calendrier en jours entamés, pour une attente.
fn en_jours(tics: i64) -> Text {
    Text::literal(((tics + 23_999) / 24_000).to_string())
}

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
    lire(host, &BETE, Holder::Entity(id)).map_or(1.0, |b| elevage::produits(b.stress, b.causes))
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
    let production = saison_ici(host, ent).map_or(1.0, elevage::lait) * elevage::produits(b.stress, b.causes);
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
    let bete = lire(host, &BETE, Holder::Entity(id)).unwrap_or_default();
    let (stress, causes) = (bete.stress, bete.causes);
    let refuse = elevage::produits(stress, causes) <= 0.0;
    // Une tonte tous les quatre jours : la laine courte se laisse pousser.
    let reste = repos_de_tonte(&bete);
    if !refuse && reste > 0 {
        if let Some(p) = host.player(joueur) {
            eau::dire(host, p, "laine_courte", vec![en_jours(reste)]);
        }
        return false;
    }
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

/// Tics avant la prochaine tonte ; 0 si le mouton peut être tondu, ou si les rôles sont coupés.
fn repos_de_tonte(b: &EtatBete) -> i64 {
    if !roles_actifs() {
        return 0;
    }
    etat::calendrier().map_or(0, |c| elevage::attente(b.soin, elevage::REPOS_TONTE, c))
}

/// Un mouton vient d'être tondu : son repos commence, le distributeur l'apprend tout de suite.
fn tonte_faite(host: &mut dyn ServerHost, id: u32) {
    let (true, Some(calendrier)) = (roles_actifs(), etat::calendrier()) else { return };
    if let Some(mut b) = lire(host, &BETE, Holder::Entity(id)) {
        b.soin = Some(calendrier);
        retenir_detresse(id, MOUTON, &b);
        ecrire(host, &BETE, Holder::Entity(id), b);
    }
}

/// Les moutons trop stressés ou tondus depuis peu, tenus à jour par `serveur::tick_bete` : la question
/// du distributeur (`is_shearable`) se pose sans accès à l'état des bêtes.
static SANS_LAINE: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

pub fn retenir_detresse(id: u32, kind: &str, b: &EtatBete) {
    if kind != MOUTON {
        return;
    }
    let sans_laine = elevage::produits(b.stress, b.causes) <= 0.0 || repos_de_tonte(b) > 0;
    let mut s = etat::verrou(&SANS_LAINE);
    if sans_laine {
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

/// Un distributeur ne tond ni un mouton trop stressé, ni un mouton tondu depuis moins de quatre jours ;
/// la main passe par `tonte_permise`, qui dit la raison.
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
    let total: u32 = chute.iter().filter(|s| s.item().id(host).ends_with("_wool")).map(|s| s.count()).sum();
    if total == 0 {
        return;
    }
    tonte_faite(host, id);
    let part = part_du_stress(host, id);
    if part >= 1.0 {
        return;
    }
    let laine = |s: &ItemStack| s.item().id(host).ends_with("_wool");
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
    tonte_faite(host, id);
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

// ---------------------------------------------------------------- mue, brosse, soupe

/// En automne, une poule adulte nourrie (à la main ou au râtelier) perd une plume tous les deux jours.
/// `yeux` : d'où elle voit le râtelier. L'état `b` est écrit par l'appelant.
pub fn muer(host: &mut dyn ServerHost, level: LevelRef, bete: EntityRef, kind: &str, pos: [i32; 3], maintenant: i64, b: &mut EtatBete) {
    if kind != POULE || !elevage::mue(kind, saison_ici(host, bete)) || elevage::attente(b.soin, elevage::REPOS_MUE, maintenant) > 0 {
        return;
    }
    if LivingRef::new(bete).baby(host).unwrap_or(true) || elevage::produits(b.stress, b.causes) <= 0.0 {
        return;
    }
    if b.nourrie_jusqua <= maintenant {
        let Some(e) = elevage::espece(kind) else { return };
        let yeux = bete.eye_position(host).unwrap_or([pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]);
        if !reserves::nourrir(host, level, pos, yeux, e.fourrage, 1.0) {
            return;
        }
        b.nourrie_jusqua = maintenant.saturating_add(crate::domaine::reserves::REPAS);
    }
    if crate::jeu::fumier::laisser(host, level, bete, PLUME) {
        b.soin = Some(maintenant);
        let _ = bete.play_sound(host, "minecraft:entity.chicken.step", 0.4, 1.3);
    }
}

/// La laine d'un lama, selon sa robe (`Variant` du jeu) : crème, blanc, brun, gris.
fn laine_du_lama(robe: i32) -> &'static str {
    match robe {
        2 => "minecraft:brown_wool",
        3 => "minecraft:gray_wool",
        _ => "minecraft:white_wool",
    }
}

/// Usure de la brosse du jeu, et ce qu'en prend une bête : seize brossages par brosse.
const USURE_BROSSE: u32 = 64;
const COUPS_DE_BROSSE: u32 = 4;

/// La brosse du jeu tendue à une bête : la chèvre donne une fourrure au printemps, le lama une laine, le
/// cheval deux crins, une fois par semaine chacun. Vrai si le clic s'arrête là.
pub fn brosser(host: &mut dyn ServerHost, player: PlayerRef, id: i32, kind: &str, main: Hand, stack: Option<&ItemStack>) -> bool {
    let Some(brosse) = stack.filter(|s| s.item().id(host) == BROSSE) else { return false };
    if !roles_actifs() || player.is_spectator(host).unwrap_or(false) {
        return false;
    }
    let Ok(id) = u32::try_from(id) else { return false };
    let Some(ent) = host.entity(id) else { return false };
    let Some(don) = elevage::brossage(kind, saison_ici(host, ent)) else { return false };
    let vivant = LivingRef::new(ent);
    if vivant.baby(host).unwrap_or(true) {
        return false;
    }
    let (Some(mut b), Some(calendrier)) = (lire(host, &BETE, Holder::Entity(id)), etat::calendrier()) else { return false };
    let reste = elevage::attente(b.soin, elevage::REPOS_BROSSAGE, calendrier);
    let (objet, n) = match don {
        Brossage::PasLaSaison => {
            eau::dire(host, player, "brosse_saison", vec![]);
            return true;
        }
        // Un cheval ou un lama sauvage ne se laisse pas faire ; la chèvre ne s'apprivoise pas.
        _ if vivant.is_tamed(host) == Some(false) => {
            eau::dire(host, player, "brosse_sauvage", vec![]);
            return true;
        }
        _ if reste > 0 => {
            eau::dire(host, player, "brosse_attente", vec![en_jours(reste)]);
            return true;
        }
        _ if elevage::produits(b.stress, b.causes) <= 0.0 => {
            eau::dire(host, player, "brosse_stress", vec![raison(b.causes)]);
            return true;
        }
        Brossage::Fourrure => ("realistic_survival:fur", 1),
        Brossage::Laine => {
            let robe = ent.nbt(host).and_then(|n| match n.get(&"Variant".into()) {
                Some(mod_api::Tag::Int(v)) => Some(*v),
                _ => None,
            });
            (laine_du_lama(robe.unwrap_or(0)), 1)
        }
        Brossage::Crin => (CRIN, 2),
    };
    let Some(pile) = reserves::objet(host, objet, n) else { return false };
    let _ = player.give_stack(host, pile);
    b.soin = Some(calendrier);
    ecrire(host, &BETE, Holder::Entity(id), b);
    if !player.is_creative(host).unwrap_or(false) {
        let _ = LivingRef::new(player.entity()).set_hand_item(host, main, user_de(brosse.clone(), COUPS_DE_BROSSE, USURE_BROSSE));
    }
    let _ = ent.play_sound(host, "minecraft:item.brush.brushing.generic", 0.8, 1.0);
    eau::dire(host, player, "brosse_faite", vec![]);
    true
}

/// Un bol tendu à une champimeuh : un bol de soupe par jour. Vrai si le clic s'arrête là ; sinon le jeu
/// donne la soupe, et le repos commence.
pub fn soupe_refusee(host: &mut dyn ServerHost, player: PlayerRef, id: i32, kind: &str, stack: Option<&ItemStack>) -> bool {
    if kind != "minecraft:mooshroom" || !roles_actifs() || stack.is_none_or(|s| s.item().id(host) != BOL) {
        return false;
    }
    if player.is_spectator(host).unwrap_or(false) || player.is_creative(host).unwrap_or(false) {
        return false;
    }
    let Ok(id) = u32::try_from(id) else { return false };
    let Some(ent) = host.entity(id) else { return false };
    if LivingRef::new(ent).baby(host).unwrap_or(false) {
        return false;
    }
    let (Some(mut b), Some(calendrier)) = (lire(host, &BETE, Holder::Entity(id)), etat::calendrier()) else { return false };
    let reste = elevage::attente(b.soin, elevage::REPOS_SOUPE, calendrier);
    if reste > 0 {
        eau::dire(host, player, "soupe_attente", vec![Text::literal(((reste + 999) / 1000).to_string())]);
        return true;
    }
    b.soin = Some(calendrier);
    ecrire(host, &BETE, Holder::Entity(id), b);
    false
}

// ---------------------------------------------------------------- couverture

/// Ce cheval porte-t-il une couverture ?
pub fn couvert(host: &dyn Host, ent: EntityRef, kind: &str) -> bool {
    elevage::porte_une_couverture(kind)
        && LivingRef::new(ent).equipment(host, EquipmentSlot::Body).is_some_and(|s| s.item().id(host) == COUVERTURE)
}

/// Une couverture tendue à un cheval apprivoisé : elle prend la place de l'armure, et s'enlève comme elle
/// (inventaire du cheval). Vrai si le clic s'arrête là.
pub fn couvrir(host: &mut dyn ServerHost, player: PlayerRef, id: i32, kind: &str, main: Hand, stack: Option<&ItemStack>) -> bool {
    let Some(couverture) = stack.filter(|s| s.item().id(host) == COUVERTURE) else { return false };
    if !elevage::porte_une_couverture(kind) || player.is_spectator(host).unwrap_or(false) {
        return false;
    }
    let Some(ent) = u32::try_from(id).ok().and_then(|i| host.entity(i)) else { return false };
    let cheval = LivingRef::new(ent);
    if cheval.is_tamed(host) != Some(true)
        || cheval.baby(host).unwrap_or(true)
        || cheval.equipment(host, EquipmentSlot::Body).is_some()
    {
        return false;
    }
    let mut une = couverture.clone();
    if une.set_count(1).is_err() || cheval.set_equipment(host, EquipmentSlot::Body, Some(une)) != Ok(true) {
        return false;
    }
    if !player.is_creative(host).unwrap_or(false) {
        let _ = LivingRef::new(player.entity()).set_hand_item(host, main, couverture.clone().shrink(1));
    }
    eau::dire(host, player, "couverture_mise", vec![Text::literal(format!("{:.0}", elevage::CHALEUR_COUVERTURE))]);
    true
}

// ---------------------------------------------------------------- chaleur

/// Bêtes comptées au plus dans la zone d'un joueur, comme les occupants de l'air.
const BETES_CHAUDES_MAX: usize = 64;

/// Toutes les 10 s : les bêtes de la zone de chaleur du joueur, avec leur puissance. Celles qui sont dans
/// une pièce close la réchauffent (`Zone::noter_betes`) ; leur souffle se compte déjà avec l'air
/// (`air::regarder_la_zone`). Rôles coupés, plus aucune ne chauffe.
pub fn chaleur_des_betes(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let Some(dimension) = player.dimension(host).map(|d| d.to_string()) else { return };
    let Some((min, max)) = thermique::boite(uuid, &dimension) else { return };
    let mut betes = Vec::new();
    if roles_actifs()
        && let Some(level) = player.level(host)
    {
        for e in level.entities_in(host, min, max).unwrap_or_default() {
            let watts = e.kind(host).map_or(0.0, |k| elevage::chaleur(&k.id(host)));
            if watts <= 0.0 || LivingRef::new(e).baby(host).unwrap_or(true) {
                continue;
            }
            let Some(p) = e.position(host) else { continue };
            // Presque un bloc au-dessus des pieds : l'air, même quand la bête est sur une litière.
            betes.push(([p[0].floor() as i32, (p[1] + 0.9).floor() as i32, p[2].floor() as i32], watts));
            if betes.len() >= BETES_CHAUDES_MAX {
                break;
            }
        }
    }
    thermique::noter_betes(uuid, &dimension, &betes);
}

/// Un tirage de 0 à 1 propre à cette bête et à ce tic.
fn tirage(id: u32) -> f32 {
    Hasard::new(etat::game_time() as u64 ^ ((id as u64) << 20)).fraction()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_laine_du_lama_suit_sa_robe_et_la_brosse_sert_seize_fois() {
        assert_eq!([0, 1, 2, 3, 9].map(laine_du_lama), [
            "minecraft:white_wool", "minecraft:white_wool", "minecraft:brown_wool", "minecraft:gray_wool", "minecraft:white_wool",
        ]);
        assert_eq!(USURE_BROSSE / COUPS_DE_BROSSE, 16);
    }

    #[test]
    fn une_poule_ne_pond_pas_deux_fois_de_suite() {
        assert!(ponte_possible(None, 10));
        assert!(!ponte_possible(Some(10), 10) && !ponte_possible(Some(10), 6_009));
        assert!(ponte_possible(Some(10), 6_010));
        // L'horloge du jeu a reculé : la poule n'est pas bloquée.
        assert!(ponte_possible(Some(9_000), 10));
    }
}
