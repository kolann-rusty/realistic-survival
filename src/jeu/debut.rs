//! Ne parler à un joueur que de ce qui le concerne, au bon moment : l'accueil d'un monde neuf, sa première bête
//! d'élevage, ses champs (semés par lui ou près de chez lui). Les règles sont dans `domaine::debut`.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

use mod_api::{EntityRef, Holder, LeashHolder, LevelRef, LivingRef, PlayerRef, ServerHost, Text};

use crate::domaine::debut::{self as regles, RAYON_DU_JARDIN};
use crate::domaine::elevage;
use crate::domaine::retour::distance;
use crate::jeu::etat::{self, JOUEUR, Piece, REPERES};
use crate::jeu::lecture::OVERWORLD;
use crate::jeu::{cartes, cultures, eau, reserves, serveur};

/// Les joueurs à accueillir dont le premier message n'est pas encore parti.
static A_ACCUEILLIR: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
/// Les joueurs présents à qui l'avis de l'élevage a été dit : rien ne se relit pour eux.
static AVERTIS: LazyLock<Mutex<HashSet<u128>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

/// Un joueur arrive : sur un monde neuf, quoi faire d'abord et où est le reste, avant tout autre message.
pub fn arrivee(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let inconnu = matches!(JOUEUR.presente(h.attachments(), Holder::Player(uuid)), Ok(None));
    let tic = h.level(OVERWORLD).and_then(|l| l.game_time(h));
    if tic.is_some_and(|t| regles::a_accueillir(inconnu, t)) {
        etat::verrou(&A_ACCUEILLIR).insert(uuid);
        accueillir(h, joueur);
    }
}

/// Redit chaque seconde tant que le message n'est pas parti.
pub fn accueillir(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let attendu = etat::verrou(&A_ACCUEILLIR).contains(&uuid);
    if attendu && joueur.tell(h, eau::message("accueil", vec![])) == Ok(true) {
        etat::verrou(&A_ACCUEILLIR).remove(&uuid);
    }
}

/// Une bête que quelqu'un mène, a apprivoisée, nourrie, ou logée près d'un râtelier ou d'une litière : la première fois, son
/// éleveur (son maître, celui qui tient la longe, sinon le joueur le plus proche) apprend ce qui comptera pour elle.
pub fn premiere_bete(h: &mut dyn ServerHost, ent: EntityRef, level: LevelRef, kind: &str, p: [i32; 3]) {
    let presents = level.online_players(h).unwrap_or_default();
    if !elevage::est_du_betail(kind) || presents.iter().all(|j| etat::verrou(&AVERTIS).contains(&j.uuid())) {
        return;
    }
    let maitre = LivingRef::new(ent).owner(h);
    let meneur = match ent.leash_holder(h) {
        Some(LeashHolder::Entity(e)) => e.uuid(h),
        _ => None,
    };
    let logee = || {
        ent.tags(h).is_some_and(|t| t.iter().any(|t| t == serveur::ETIQUETTE_ELEVAGE)) || reserves::dans_une_etable(level, p)
    };
    let joueur = match maitre.or(meneur) {
        Some(u) => h.player(u),
        None if logee() => serveur::joueur_proche(h, level, ent),
        None => None,
    };
    let Some(joueur) = joueur.filter(|j| etat::verrou(&AVERTIS).insert(j.uuid())) else { return };
    let porteur = Holder::Player(joueur.uuid());
    let Some(r) = serveur::lire_garde(h, &REPERES, porteur).filter(|r| !r.elevage_dit) else { return };
    match serveur::jours_de_grace() {
        Some(n) => eau::ecrire(h, joueur, &reserves::accorde("elevage_grace", n), vec![Text::literal(n.to_string())]),
        None => eau::ecrire(h, joueur, "elevage_compte", vec![]),
    }
    serveur::ecrire_garde(h, &REPERES, porteur, regles::Reperes { elevage_dit: true, ..r });
}

/// Un joueur s'en va.
pub fn oublier(uuid: u128) {
    etat::verrou(&A_ACCUEILLIR).remove(&uuid);
    etat::verrou(&AVERTIS).remove(&uuid);
}

pub fn oublier_le_monde() {
    etat::verrou(&A_ACCUEILLIR).clear();
    etat::verrou(&AVERTIS).clear();
}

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
