//! Ce que plusieurs saisons demandent à une bête : si on peut la prendre, et son départ sans rien perdre de
//! ce qu'elle portait.

use mod_api::{EntityRef, EquipmentSlot, Host, ItemStack, LeashHolder, LevelRef, LivingRef, ServerHost, Tag, Text};

use crate::domaine::elevage;
use crate::jeu::eau;
use crate::jeu::format::joindre;
use crate::jeu::reserves::accorde;

/// Le nom d'une espèce, dans la langue du joueur.
pub fn nom_de_l_espece(kind: &str) -> Text {
    let (espace, chemin) = kind.split_once(':').unwrap_or(("minecraft", kind));
    Text::translate(format!("entity.{espace}.{chemin}"), vec![])
}

/// Le nom qu'on lui a donné, sinon celui de son espèce. (`EntityRef::name` dirait l'espèce en anglais.)
pub fn nom(h: &dyn Host, e: EntityRef) -> Text {
    e.custom_name(h).ok().flatten().unwrap_or_else(|| nom_de_l_espece(&e.kind(h).map(|k| k.id(h)).unwrap_or_default()))
}

/// Ce qu'il faut d'une bête pour la nommer dans un lot, même une fois morte.
#[derive(Clone, Debug)]
pub struct Tete {
    kind: String,
    nommee: Option<Text>,
}

pub fn tete(h: &dyn Host, e: EntityRef) -> Tete {
    Tete { kind: e.kind(h).map(|k| k.id(h).to_string()).unwrap_or_default(), nommee: e.custom_name(h).ok().flatten() }
}

/// « Marguerite, 3 vaches et 1 mouton » : un lot de bétail en une ligne, celles qui ont un nom d'abord.
pub fn lot(tetes: &[Tete]) -> Text {
    let mut parties: Vec<Text> = tetes.iter().filter_map(|t| t.nommee.clone()).collect();
    for (kind, n) in elevage::compter_par_espece(tetes.iter().filter(|t| t.nommee.is_none()).map(|t| t.kind.as_str())) {
        parties.push(eau::message(&cle_du_lot(kind, n), vec![Text::literal(n.to_string())]));
    }
    let derniere = parties.pop();
    match (parties.is_empty(), derniere) {
        (_, None) => Text::literal(""),
        (true, Some(d)) => d,
        (false, Some(d)) => joindre(parties, ", ").append(eau::message("lot_et", vec![])).append(d),
    }
}

/// « %s vaches » ou « %s vache » : une clé par espèce de bétail.
fn cle_du_lot(kind: &str, n: usize) -> String {
    let court = kind.rsplit(':').next().unwrap_or(kind);
    accorde(&format!("lot_{court}"), n as i64)
}

/// La selle et le dos : armure, tapis ou couverture.
const PORTES: [EquipmentSlot; 2] = [EquipmentSlot::Saddle, EquipmentSlot::Body];

fn porte(h: &dyn Host, e: EntityRef, place: EquipmentSlot) -> bool {
    LivingRef::new(e).equipment(h, place).is_some()
}

/// Un coffre sur le dos (mule, âne, lama). Les données ne se lisent que pour une bête de bât.
fn batee(h: &mut dyn ServerHost, e: EntityRef) -> bool {
    e.kind(h).is_some_and(|k| elevage::porte_un_coffre(&k.id(h)))
        && e.nbt(h).is_some_and(|n| matches!(n.get(&"ChestedHorse".into()), Some(Tag::Byte(b)) if *b != 0))
}

/// Ni la meute, ni les pillards, ni le mal du troupeau, ni la toux ne la prennent : le joueur l'a équipée, chargée ou
/// nommée, ou bien un autre que lui la mène (le lama d'un marchand ambulant).
pub fn epargnee(h: &mut dyn ServerHost, e: EntityRef) -> bool {
    if let Some(LeashHolder::Entity(meneur)) = e.leash_holder(h)
        && meneur.kind(h).is_some_and(|k| k.id(h) != "minecraft:player")
    {
        return true;
    }
    let nommee = e.custom_name(h).is_ok_and(|n| n.is_some());
    let equipee = PORTES.iter().any(|&p| porte(h, e, p));
    elevage::epargnee(LivingRef::new(e).is_tamed(h).unwrap_or(false), equipee, nommee, batee(h, e))
}

/// La prochaine bête que les cartes peuvent frapper.
pub fn prochaine_a_frapper(h: &mut dyn ServerHost, mut betes: impl Iterator<Item = EntityRef>) -> Option<EntityRef> {
    betes.find(|e| !epargnee(h, *e))
}

/// Retire la bête du monde ; sa selle, ce qu'elle a sur le dos et sa longe tombent où elle était. Une bête
/// chargée d'un coffre reste : son chargement partirait avec elle. Vrai si elle est partie.
pub fn emmener(h: &mut dyn ServerHost, level: LevelRef, e: EntityRef) -> bool {
    let Some(p) = e.position(h).filter(|_| !batee(h, e)) else { return false };
    let porte: Vec<ItemStack> = PORTES.iter().filter_map(|&s| LivingRef::new(e).equipment(h, s)).collect();
    e.detach_leash(h, true);
    if !e.discard(h) {
        return false;
    }
    for s in porte {
        let _ = level.spawn_item(h, p[0], p[1] + 0.3, p[2], s, 10);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_espece_de_betail_a_ses_deux_nombres_dans_les_deux_langues() {
        for langue in ["fr_fr", "en_us"] {
            let t = crate::jeu::langue::essais::table(langue);
            for kind in elevage::especes().filter(|k| elevage::est_du_betail(k)) {
                for n in [1, 4] {
                    let cle = format!("message.realistic_survival.{}", cle_du_lot(kind, n));
                    assert!(t.get(&cle).is_some_and(|s| s.contains("%s")), "{langue} : {cle}");
                }
            }
            for cle in ["lot_et", "ete_bete_malade", "ete_bete_malade_1", "ete_bete_guerie", "ete_bete_morte"] {
                assert!(t.contains_key(&format!("message.realistic_survival.{cle}")), "{langue} : {cle}");
            }
        }
    }

    /// Une carte qui frappe des bêtes les juge par `est_du_betail` : la table des espèces compte aussi le chat, le loup et
    /// le perroquet. Seule la faveur des portées doubles vaut pour toutes.
    #[test]
    fn aucune_carte_ne_prend_une_bete_de_compagnie_pour_du_betail() {
        let sources = [
            include_str!("cartes_printemps.rs"),
            include_str!("cartes_ete.rs"),
            include_str!("cartes_automne.rs"),
            include_str!("cartes_hiver.rs"),
        ];
        for l in sources.iter().flat_map(|s| s.lines()).filter(|l| l.contains("elevage::espece(")) {
            assert!(l.contains("effets().portees"), "{l}");
        }
    }
}
