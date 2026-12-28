//! Ce que plusieurs saisons demandent à une bête : si on peut la prendre, et son départ sans rien perdre de
//! ce qu'elle portait.

use mod_api::{EntityRef, EquipmentSlot, Host, ItemStack, LeashHolder, LevelRef, LivingRef, ServerHost, Tag, Text};

use crate::domaine::elevage;

/// Le nom d'une espèce, dans la langue du joueur.
pub fn nom_de_l_espece(kind: &str) -> Text {
    let (espace, chemin) = kind.split_once(':').unwrap_or(("minecraft", kind));
    Text::translate(format!("entity.{espace}.{chemin}"), vec![])
}

/// Le nom qu'on lui a donné, sinon celui de son espèce. (`EntityRef::name` dirait l'espèce en anglais.)
pub fn nom(h: &dyn Host, e: EntityRef) -> Text {
    e.custom_name(h).ok().flatten().unwrap_or_else(|| nom_de_l_espece(&e.kind(h).map(|k| k.id(h)).unwrap_or_default()))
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
