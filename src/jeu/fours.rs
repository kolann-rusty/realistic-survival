//! Les plats laissés dans la sortie d'un four (contre-revue de l'alpha.4, A4-m1). Une marque de
//! fraîcheur y bloquerait la cuisson suivante, qui ne s'empile que sur un plat identique : four fermé,
//! ils n'en portent pas, et le four retient lui-même depuis quand ils sont là (`etat::PLATS`). À son
//! ouverture, des plats d'un certain âge prennent leur marque : le joueur lit leur fraîcheur et les prend
//! avec elle. À la fermeture, ceux qui restent la perdent et le four reprend leur âge. Des crus posés à
//! côté de vieux plats ne cuisent donc qu'une fois ceux-ci pris, ou le four fermé.
//! Leur âge compte depuis le premier regard qui les a vus cuits. Four cassé, il part avec lui.

use mod_api::{Holder, ItemPlace, ItemStack, LevelRef, PlayerRef, ServerHost, Tag};

use crate::domaine::conservation::{self, Filiation, Lieu, Plats};
use crate::jeu::etat::{self, PLATS};
use crate::jeu::fraicheur::{self, Marque};
use crate::jeu::lecture;
use crate::jeu::serveur::ecrire_si_change;

/// Où un four prend ce qu'il cuit, et où il pose ce qu'il a cuit.
const ENTREE: usize = 0;
pub const SORTIE: usize = 2;

/// Les blocs du jeu qui empilent leur cuisson en `SORTIE`.
pub fn est_un_four(nom: &str) -> bool {
    matches!(nom, "minecraft:furnace" | "minecraft:smoker" | "minecraft:blast_furnace")
}

/// Un four s'ouvre (`ferme` faux) ou se ferme : voir l'en-tête. `partage` : un autre joueur l'a encore
/// ouvert, ses plats gardent leur marque.
pub fn revoir(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], ferme: bool, partage: bool) {
    if !fraicheur::module_actif() || player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let (Some(maintenant), Some(level)) = (etat::calendrier(), player.level(host)) else { return };
    if !lecture::bloc_a(host, level, pos).is_some_and(|b| est_un_four(&b.nom)) {
        return;
    }
    let place = |slot| ItemPlace::BlockEntity { level, pos, side: None, slot };
    let crus = place(ENTREE).stack(host).map_or(0, |s| s.count());
    let plat = place(SORTIE)
        .stack(host)
        .map(|s| (s.item().id(host).to_string(), s))
        .filter(|(id, _)| conservation::duree(id).is_some());
    let holder = Holder::BlockEntity(pos);
    let Some(t) = fraicheur::temperature_du_conteneur(host, player, pos) else { return };
    let lieu = Lieu::conteneur(t);
    if let Some((id, s)) = &plat
        && let Some(m) = fraicheur::lu(s)
    {
        // Déjà marqué : ouvert par un autre joueur, ou resté tel quel après un arrêt brutal.
        if ferme && !partage && fraicheur::sans_marque(s).is_some_and(|nu| changer_la_sortie(host, level, pos, &nu)) {
            let etat = conservation::vieillir(id, m.etat(), maintenant.saturating_sub(m.vu), lieu).unwrap_or(m.etat());
            ecrire_si_change(host, &PLATS, holder, Plats { id: id.clone(), n: s.count(), crus, etat, vu: maintenant });
        }
        return;
    }
    let Ok(avant) = PLATS.get_existing(host.attachments(), holder) else { return };
    let (id, n) = plat.as_ref().map_or((String::new(), 0), |(id, s)| (id.clone(), s.count()));
    if avant.is_none() && n == 0 && crus == 0 {
        return;
    }
    // Les plats datés portaient leur marque, four ouvert : ceux d'à présent, sans marque, sont neufs.
    let avant = avant.filter(|a| !(ferme && a.crus == 0 && a.a_dater()));
    let plats = Plats::revus(avant.as_ref(), id, n, crus, maintenant, lieu, ferme);
    // Pendant une cuisson, la marque l'arrêterait : les plats restent nus.
    if !ferme
        && crus == 0
        && plats.a_dater()
        && let Some((_, s)) = &plat
        && let Some(date) = fraicheur::marque(
            s,
            &Marque::apres(plats.etat, Filiation::de_naissance(maintenant, plats.etat.age), maintenant, Some(t)),
        )
    {
        changer_la_sortie(host, level, pos, &date);
    }
    ecrire_si_change(host, &PLATS, holder, plats);
}

/// Les composants de l'objet en sortie remplacés par ceux de `objet`, dans les données du four. Un
/// emplacement s'y refuse : la sortie n'accepte aucun dépôt, et l'objet partirait dans l'entrée (vu en
/// jeu le 25/12/2026). Vrai si c'est fait.
fn changer_la_sortie(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], objet: &ItemStack) -> bool {
    let Some(four) = host.block_entity(level, pos) else { return false };
    let Some(Tag::List(mut objets)) = four.data(host).and_then(|d| d.get(&"Items".into()).cloned()) else { return false };
    let sortie = objets.iter_mut().find_map(|o| match o {
        Tag::Compound(o) if matches!(o.get(&"Slot".into()), Some(Tag::Byte(b)) if *b as usize == SORTIE) => Some(o),
        _ => None,
    });
    let Some(sortie) = sortie else { return false };
    match objet.components().map(|c| c.as_nbt().clone()).filter(|c| !c.is_empty()) {
        Some(c) => {
            sortie.insert("components".into(), Tag::Compound(c));
        }
        None => {
            sortie.remove(&"components".into());
        }
    }
    let mut d = mod_api::Compound::new();
    d.insert("Items".into(), Tag::List(objets));
    matches!(four.merge_data_quiet(host, d), Ok(true))
}
