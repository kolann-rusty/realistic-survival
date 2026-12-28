//! Ne parler à un joueur que de ce qui le concerne : ses champs (semés par lui ou près de chez lui). Les règles sont
//! dans `domaine::debut`.

use mod_api::{Holder, PlayerRef, ServerHost};

use crate::domaine::debut::RAYON_DU_JARDIN;
use crate::domaine::retour::distance;
use crate::jeu::etat::REPERES;
use crate::jeu::lecture::OVERWORLD;
use crate::jeu::{cartes, cultures, serveur};

fn chunk_de(pos: [i32; 3]) -> [i32; 2] {
    [pos[0] >> 4, pos[2] >> 4]
}

/// Un joueur pose un bloc : une culture dit où est son champ.
pub fn pose(h: &mut dyn ServerHost, event: &mod_api::EntityPlaceEvent) {
    let culture = h.block_state_string(event.state).is_some_and(|t| cultures::est_une_culture(t.split('[').next().unwrap_or_default()));
    if !culture {
        return;
    }
    let Some(j) = event.placer.and_then(|e| e.uuid(h)).and_then(|u| h.player(u)) else { return };
    if j.dimension(h).is_none_or(|d| d.to_string() != OVERWORLD) {
        return;
    }
    let porteur = Holder::Player(j.uuid());
    let Some(mut r) = serveur::lire_garde(h, &REPERES, porteur) else { return };
    if r.semer(chunk_de([event.pos.x, event.pos.y, event.pos.z])) {
        serveur::ecrire_garde(h, &REPERES, porteur, r);
    }
}

/// Cette culture est-elle à ce joueur : près de chez lui, ou dans un champ qu'il a semé ? Hors de la Surface, personne
/// d'autre que les joueurs ne sème.
pub fn son_champ(h: &mut dyn ServerHost, joueur: PlayerRef, dimension: &str, pos: [i32; 3]) -> bool {
    dimension != OVERWORLD
        || cartes::maison_choisie(h, joueur).is_some_and(|m| distance(m, pos) <= RAYON_DU_JARDIN)
        || serveur::lire_garde(h, &REPERES, Holder::Player(joueur.uuid())).is_some_and(|r| r.champs.contains(&chunk_de(pos)))
}
