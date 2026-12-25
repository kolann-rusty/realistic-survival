//! Les plats laissés dans la sortie d'un four (contre-revue de l'alpha.4, A4-m1). Une marque de
//! fraîcheur y bloquerait la cuisson suivante, qui ne s'empile que sur un plat identique : le four
//! retient donc lui-même depuis quand ils sont là (`etat::PLATS`), et le joueur qui les prend les
//! reçoit avec leur âge. Le compte se fait à l'ouverture et à la fermeture du four, pas entre les deux.

use mod_api::{Holder, ItemPlace, PlayerRef, ServerHost};

use crate::domaine::conservation::{self, Filiation, Lieu, Plats, Vieilli};
use crate::jeu::etat::{self, PLATS};
use crate::jeu::fraicheur::{self, Marque};
use crate::jeu::serveur::ecrire_si_change;

/// Où un four prend ce qu'il cuit, et où il pose ce qu'il a cuit.
const ENTREE: usize = 0;
pub const SORTIE: usize = 2;

/// Les blocs du jeu qui empilent leur cuisson en `SORTIE`.
pub fn est_un_four(nom: &str) -> bool {
    matches!(nom, "minecraft:furnace" | "minecraft:smoker" | "minecraft:blast_furnace")
}

/// Un four s'ouvre (`ferme` faux) ou se ferme : ses plats sont comptés. À la fermeture, ceux que le
/// joueur vient d'en sortir prennent l'âge qu'ils y ont pris.
pub fn revoir(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], ferme: bool) {
    if !fraicheur::module_actif() || player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let (Some(maintenant), Some(level)) = (etat::calendrier(), player.level(host)) else { return };
    if !crate::jeu::lecture::bloc_a(host, level, pos).is_some_and(|b| est_un_four(&b.nom)) {
        return;
    }
    let mut lu = |slot| (ItemPlace::BlockEntity { level, pos, side: None, slot }).stack(host);
    let crus = lu(ENTREE).map_or(0, |s| s.count());
    // Un plat déjà marqué (posé là par une version d'avant) vieillit par sa marque.
    let sortie = lu(SORTIE)
        .filter(|s| fraicheur::lu(s).is_none())
        .map(|s| (s.item().id(host).to_string(), s.count()))
        .filter(|(id, _)| conservation::duree(id).is_some());
    let (id, n) = sortie.unwrap_or_default();
    let holder = Holder::BlockEntity(pos);
    let Ok(avant) = PLATS.get_existing(host.attachments(), holder) else { return };
    if avant.is_none() && n == 0 && crus == 0 {
        return;
    }
    let pris = avant.as_ref().filter(|a| ferme && a.n > 0 && (a.id != id || n < a.n));
    if let Some(a) = pris {
        dater_les_plats_pris(host, player, pos, a, maintenant);
    }
    let apres = Plats::revus(avant.as_ref(), id, n, crus, maintenant, ferme);
    ecrire_si_change(host, &PLATS, holder, apres);
}

/// Les plats sans marque du sac et de la main gauche, de la même sorte que ceux qui viennent de
/// quitter le four.
fn dater_les_plats_pris(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], plats: &Plats, maintenant: i64) {
    let Some(t) = fraicheur::temperature_du_conteneur(host, player, pos) else { return };
    let tics = maintenant.saturating_sub(plats.depuis);
    let Some(v) = conservation::vieillir(&plats.id, Vieilli { age: 0.0, gel: 0.0, degel: 0.0 }, tics, Lieu::conteneur(t)) else { return };
    let marque = Marque::apres(v, Filiation::de_naissance(maintenant, v.age), maintenant, Some(t));
    for slot in fraicheur::SAC.chain([fraicheur::MAIN_GAUCHE]) {
        let place = ItemPlace::PlayerSlot { player: player.uuid(), slot };
        let Some(s) = place.stack(host) else { continue };
        if s.item().id(host) == plats.id.as_str()
            && fraicheur::lu(&s).is_none()
            && let Some(n) = fraicheur::marque(&s, &marque)
        {
            crate::jeu::eau::remplacer(host, &place, n);
        }
    }
}
