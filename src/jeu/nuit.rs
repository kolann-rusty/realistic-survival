//! La nuit qui compte (lot « partir et revenir ») : ce que le corps d'un dormeur vit pendant la nuit
//! sautée, le réveil anticipé quand le froid devient dangereux, et ce que la chambre lui fait au matin.
//!
//! Le déroulé : `sleep_finished_time` annonce la nuit ; `reveil_anticipe` la joue d'avance et, si un
//! dormeur descend à 34 °C, raccourcit le saut de l'horloge jusqu'à cette heure-là (le jeu réveille
//! alors tout le monde, en pleine nuit). `time_skip` donne le saut retenu : `vivre` rejoue la nuit sur
//! ces heures, avant que les pièces ne la passent ; `reveiller` applique le résultat, après elles.
//! Les règles sont dans `domaine::nuit`.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{Holder, LivingRef, PlayerRef, ServerHost, Text};

use crate::domaine::abri::temperature_interieure;
use crate::domaine::ambiance::ticks_vers_heure;
use crate::domaine::climat::{self, Exposition};
use crate::domaine::couchage::Couchage;
use crate::domaine::hydratation::{self, Boisson};
use crate::domaine::maladie::SEUIL_MANQUE;
use crate::domaine::nuit::{self as regles, Bilan, Chambre, Dormeur, Etape};
use crate::domaine::reglages::{ModeleHabitat, Reglages};
use crate::domaine::vetements::bilan;
use crate::jeu::eau::{ecrire as ecrire_message, tenir};
use crate::jeu::etat::{self, JOUEUR, verrou};
use crate::jeu::format::nombre_texte;
use crate::jeu::{couchage, lecture, serveur, thermique};

/// Ce qu'on sait du dernier réveil d'un joueur, pour les cartes (« réveil à 36 °C ou plus, dans un sac
/// de couchage, en grotte de glace »). En mémoire : oublié à la déconnexion.
#[derive(Clone, Debug, PartialEq)]
pub struct Reveil {
    pub t_corps: f32,
    /// L'air de la chambre, ou du lieu, au réveil.
    pub t_chambre: f32,
    /// Dans une pièce close.
    pub piece: bool,
    pub couchage: Option<Couchage>,
    pub dimension: String,
    /// La tête du lit.
    pub lieu: [i32; 3],
    /// Le jour du calendrier et le tic du jeu.
    pub jour: i64,
    pub tic: i64,
    /// Secondes réelles dormies.
    pub secondes: f32,
    /// Le froid l'a réveillé avant l'aube.
    pub anticipe: bool,
}

#[derive(Default)]
struct Memoire {
    reveils: HashMap<u128, Reveil>,
    /// Fin du cœur doré d'une nuit au chaud, en tics de jeu.
    coeurs: HashMap<u128, i64>,
    /// Jour où la nuit froide a été annoncée au joueur.
    annonces: HashMap<u128, i64>,
    /// Le dernier « trop froid pour dormir » de chaque joueur : son tic et sa réponse.
    couchers: HashMap<u128, (i64, bool)>,
}

static MEMOIRE: Mutex<Option<Memoire>> = Mutex::new(None);

fn memoire<T>(f: impl FnOnce(&mut Memoire) -> T) -> T {
    f(verrou(&MEMOIRE).get_or_insert_with(Memoire::default))
}

/// Le dernier réveil d'un joueur connecté, après une nuit (même écourtée par le froid).
pub fn dernier_reveil(uuid: u128) -> Option<Reveil> {
    memoire(|m| m.reveils.get(&uuid).cloned())
}

pub fn oublier(uuid: u128) {
    memoire(|m| {
        m.reveils.remove(&uuid);
        m.coeurs.remove(&uuid);
        m.annonces.remove(&uuid);
        m.couchers.remove(&uuid);
    });
}

pub fn oublier_le_monde() {
    *verrou(&MEMOIRE) = None;
}

fn actif(r: &Reglages) -> bool {
    r.nuit_compte && (r.modules.temperature || r.modules.hydratation || r.modules.nutrition)
}

/// Une nuit vécue par un dormeur.
pub struct Vecue {
    uuid: u128,
    bilan: Bilan,
    couchage: Option<Couchage>,
    lieu: [i32; 3],
    piece: bool,
}

/// L'heure du jeu à laquelle `secondes` réelles se sont écoulées depuis `from`, au plus `to`.
fn heure_apres(dimension: &str, from: i64, to: i64, secondes: f32) -> i64 {
    let (mut bas, mut haut) = (from, to.max(from));
    while bas < haut {
        let milieu = bas + (haut - bas) / 2;
        if (serveur::secondes_reelles(dimension, from, milieu) as f32) < secondes {
            bas = milieu + 1;
        } else {
            haut = milieu;
        }
    }
    bas
}

/// La nuit d'un joueur de `from` à `to` (heures du jeu), au lit dont la tête est en `lit`, sans rien
/// changer. `None` : créatif, spectateur, lieu illisible.
fn jouer(host: &mut dyn ServerHost, dimension: &str, uuid: u128, lit: Option<[i32; 3]>, from: i64, to: i64) -> Option<Vecue> {
    let r = etat::reglages();
    let player = host.player(uuid)?;
    if player.is_creative(host).unwrap_or(false) || player.is_spectator(host).unwrap_or(false) {
        return None;
    }
    let living = LivingRef::new(player.entity());
    let level = player.level(host)?;
    let position = player.entity().position(host)?;
    let tete = [position[0].floor() as i32, (position[1] + 1.2).floor() as i32, position[2].floor() as i32];
    let pieds = [tete[0], tete[1] - 1, tete[2]];
    let lit = lit.or_else(|| living.sleeping_pos(host));
    let couchage = lit.and_then(|p| couchage::couchage_en(host, level, p));
    let e = serveur::lire(host, &JOUEUR, Holder::Player(uuid))?;
    let mem = etat::memoire(uuid);
    let m = etat::monde();
    let (d, meteo) = serveur::date_et_meteo(&m, &r);
    let (mut env, t_amb) =
        serveur::air_du_lieu(host, level, dimension, pieds, tete, ticks_vers_heure(from), &m, &d, &meteo, &r, false)?;
    let vetements = bilan(&lecture::pieces_portees(host, living), t_amb);
    let (_, vent) = serveur::vents_du_lieu(dimension, &m, &d, &meteo, &env, position[1], &r);

    let dts = regles::decouper(serveur::secondes_reelles(dimension, from, to).min(1_200) as f32);
    let modele_thermique = r.modules.habitat && r.modele_habitat == ModeleHabitat::Thermique;
    let restes = if modele_thermique { crate::jeu::foyer::restes(host, level) } else { Vec::new() };
    let pieces = if modele_thermique { thermique::nuit_prevue(uuid, dimension, &dts, &restes) } else { None };
    let abri = mem.abri.filter(|_| r.modules.habitat && !modele_thermique);
    // Sous une tente (partie « voyage ») : l'air de la toile, et le réchaud tant qu'il a du charbon.
    let tente = pieces.is_none() && abri.is_none() && crate::jeu::voyage::sous_tente(host, level, tete);
    let rechaud = if tente { crate::jeu::voyage::reste_du_rechaud(host, level, tete) } else { None };
    let mut ecoule = 0.0;
    let mut etapes = Vec::with_capacity(dts.len());
    for (i, &dt) in dts.iter().enumerate() {
        ecoule += dt;
        env.heure = ticks_vers_heure(heure_apres(dimension, from, to, ecoule));
        let t_amb = climat::ambiante(&env, &d, &meteo, &r);
        let interieur = pieces
            .as_ref()
            .and_then(|p| p.get(i).copied())
            .or_else(|| abri.map(|a| temperature_interieure(t_amb, &a, mem.sources, false)))
            .or_else(|| {
                let feu = if rechaud.is_some_and(|s| ecoule > s) { 0.0 } else { mem.sources };
                tente.then(|| crate::domaine::voyage::air_sous_la_tente(t_amb, feu))
            });
        // Le feu de la pièce est déjà dans son air ; dehors, le feu de camp du bivouac chauffe toute la nuit.
        let sources = if interieur.is_some() { 0.0 } else { mem.sources };
        let x = Exposition { vent_kmh: vent, tete_couverte: vetements.tete_couverte, sources, interieur, ..Exposition::default() };
        etapes.push(Etape {
            dt,
            chambre: interieur.unwrap_or(t_amb),
            ressenti: crate::jeu::cartes_hiver::adoucir_le_vent(climat::detail_ressenti(&env, t_amb, &x)).total(),
        });
    }
    let piece = pieces.is_some() || abri.is_some();
    let faim = player.food(host).map_or(20.0, |f| f.level as f32);
    let dormeur = Dormeur {
        t_corps: e.t_corps,
        acclimatation: e.acclimatation,
        fievre: serveur::symptomes_complets(uuid, &e.maladie, 0, r.modules.hydratation).fievre,
        homeostasie: faim > SEUIL_MANQUE && e.soif.niveau > SEUIL_MANQUE,
        vetements,
        mouillure: e.mouillure,
        couchage,
        pluie: !piece && !tente && env.precipitation && env.ciel_visible && !climat::neige_ici(true, t_amb),
    };
    let mut bilan = regles::passer(&dormeur, &etapes, &r);
    if !r.modules.temperature {
        // Température coupée : la nuit ne prend que l'eau et les vivres.
        bilan = Bilan { t_corps: e.t_corps, mouillure: e.mouillure, reveille: false, secondes: ecoule, ..bilan };
    }
    Some(Vecue { uuid, bilan, couchage, lieu: lit.unwrap_or(pieds), piece })
}

/// `sleep_finished_time` : l'heure du jeu où le froid réveille le premier dormeur, avant l'aube
/// (`matin`) ; `None` si tous passent la nuit.
pub fn reveil_anticipe(host: &mut dyn ServerHost, dimension: &str, from: i64, matin: i64) -> Option<i64> {
    let r = etat::reglages();
    if !r.nuit_compte || !r.modules.temperature {
        return None;
    }
    let level = host.level(dimension)?;
    let dormeurs: Vec<u128> = level
        .online_players(host)?
        .into_iter()
        .filter(|p| LivingRef::new(p.entity()).is_sleeping(host).unwrap_or(false))
        .map(|p| p.uuid())
        .collect();
    dormeurs
        .into_iter()
        .filter_map(|u| jouer(host, dimension, u, None, from, matin))
        .filter(|v| v.bilan.reveille)
        .map(|v| heure_apres(dimension, from, matin, v.bilan.secondes).max(from + 1))
        .min()
        .filter(|t| *t < matin)
}

/// `time_skip` : la nuit de chaque dormeur sur le saut retenu, avant que les pièces ne la passent.
pub fn vivre(host: &mut dyn ServerHost, dimension: &str, from: i64, to: i64, dormeurs: &[u128]) -> Vec<Vecue> {
    if !actif(&etat::reglages()) || to <= from {
        return Vec::new();
    }
    dormeurs.iter().filter_map(|u| jouer(host, dimension, *u, None, from, to)).collect()
}

/// Dix minutes de cœur doré, une minute de lenteur, en tics.
const COEUR_DORE: i64 = 10 * 60 * 20;
const LENTEUR: i32 = 60 * 20;

/// Après la nuit : le corps, l'eau et les vivres du dormeur, l'effet de la chambre et son message.
pub fn reveiller(host: &mut dyn ServerHost, dimension: &str, from: i64, to: i64, vecues: Vec<Vecue>) {
    let r = etat::reglages();
    let m = etat::monde();
    // La nuit entière, en secondes réelles : 24 heures du mod durent 1 200 s.
    let nuit_entiere = m.ciel_a(from).duree_nuit() * 50.0;
    if dimension == lecture::OVERWORLD && to % 24_000 != 0 {
        // Réveil en pleine nuit : le jeu remet le temps au beau comme au matin ; la météo du jour revient.
        verrou(&etat::PARTAGE.monde).jour_meteo = i64::MIN;
    }
    for v in vecues {
        let Some(player) = host.player(v.uuid) else { continue };
        let holder = Holder::Player(v.uuid);
        let Some(mut e) = serveur::lire(host, &JOUEUR, holder) else { continue };
        let b = v.bilan;
        let couts = regles::couts(b.secondes / nuit_entiere.max(1.0), b.chambre, v.couchage.is_some_and(|c| c.garniture.is_some()));
        if r.modules.temperature {
            e.t_corps = b.t_corps;
            e.mouillure = b.mouillure;
        }
        if r.modules.hydratation {
            e.soif = hydratation::boire(e.soif, &Boisson { hydratation: -couts.soif, reserve: 0.0, eau: None, chaleur: 0.0 });
        }
        if r.modules.nutrition {
            for j in &mut e.nutrition.jauges {
                *j = (*j - couts.nutrition).clamp(0.0, 100.0);
            }
        }
        serveur::ecrire_si_change(host, &JOUEUR, holder, e);
        if couts.faim > 0 && let Some(f) = player.food(host) {
            player.set_food_level(host, (f.level as i32 - couts.faim).max(0));
        }
        if r.modules.temperature {
            effet_de_la_chambre(host, player, &v);
        }
        let reveil = Reveil {
            t_corps: b.t_corps,
            t_chambre: b.chambre,
            piece: v.piece,
            couchage: v.couchage,
            dimension: dimension.to_string(),
            lieu: v.lieu,
            jour: m.jour_a(to),
            tic: etat::game_time(),
            secondes: b.secondes,
            anticipe: b.reveille,
        };
        memoire(|m| m.reveils.insert(v.uuid, reveil));
    }
}

fn effet_de_la_chambre(host: &mut dyn ServerHost, player: PlayerRef, v: &Vecue) {
    let b = &v.bilan;
    let corps = || nombre_texte(b.t_corps, 1);
    let air = || nombre_texte(b.chambre, 0);
    if b.reveille {
        // Une seule cause se dit : le froid a pris le pas sur le mauvais rêve.
        crate::jeu::cartes_ete::oublier_le_reve(player.uuid());
        ecrire_message(host, player, "nuit_reveil_froid", vec![corps()]);
        return;
    }
    // Cartes de l'été : un mauvais rêve ne repose pas ; sous la belle étoile, dehors vaut une chambre chaude.
    match crate::jeu::cartes_ete::nuit_du_dormeur(host, player, v.piece) {
        crate::jeu::cartes_ete::Nuit::Ordinaire => {}
        crate::jeu::cartes_ete::Nuit::Volee => return,
        crate::jeu::cartes_ete::Nuit::BelleEtoile => return coeur_dore(host, player),
    }
    let (cle, args): (&str, Vec<Text>) = match regles::chambre(b.chambre) {
        // La grippe retire le bonus du lit (cartes de l'hiver).
        Chambre::Chaude if crate::jeu::cartes_hiver::fievre(player.uuid()) > 0.0 => ("hiver_grippe_nuit", vec![]),
        Chambre::Chaude => {
            coeur_dore(host, player);
            ("nuit_au_chaud", vec![])
        }
        Chambre::Fraiche => return,
        Chambre::Froide => {
            serveur::effet_visible(host, LivingRef::new(player.entity()), "minecraft:slowness", 0, LENTEUR);
            (if v.piece { "nuit_chambre_froide" } else { "nuit_dehors_froide" }, vec![air()])
        }
        Chambre::Gelee if b.t_corps < etat::reglages().seuil_frissons => ("nuit_gele", vec![corps()]),
        Chambre::Gelee => ("nuit_gel_protege", vec![air(), corps()]),
    };
    ecrire_message(host, player, cle, args);
}

const ATTRIBUT_COEUR: &str = "minecraft:max_absorption";

fn identifiant_coeur() -> Option<mod_api::Identifier> {
    mod_api::Identifier::from_parts(crate::MOD_ID, "nuit_au_chaud").ok()
}

/// Un cœur doré de dix minutes (deux ou quatre sous « Le ciel de cristal »). Le jeu borne l'absorption à `max_absorption` (0 pour un joueur) : le
/// cœur a besoin de son modificateur, retiré avec lui.
fn coeur_dore(host: &mut dyn ServerHost, player: PlayerRef) {
    // « Le mal du noir » (cartes de l'automne) retire ce bonus.
    if crate::jeu::cartes_automne::sans_bonus(player.uuid()) {
        return;
    }
    let Some(id) = identifiant_coeur() else { return };
    let l = LivingRef::new(player.entity());
    let points = crate::jeu::cartes_hiver::coeurs_dores();
    let m = mod_api::AttributeModifier::new(id, f64::from(points), mod_api::AttributeOperation::AddValue);
    let _ = l.replace_attribute_modifier(host, ATTRIBUT_COEUR, m, mod_api::ModifierLifetime::Transient);
    let deja = l.absorption(host).unwrap_or(0.0);
    let _ = l.set_absorption(host, deja.max(points));
    memoire(|m| m.coeurs.insert(player.uuid(), etat::game_time() + COEUR_DORE));
}

/// Chaque seconde d'un joueur : le cœur doré qui finit, et la nuit froide annoncée au soir.
pub fn seconde(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let maintenant = etat::game_time();
    if memoire(|m| m.coeurs.get(&uuid).is_some_and(|fin| maintenant >= *fin) && m.coeurs.remove(&uuid).is_some())
        && let Some(id) = identifiant_coeur()
    {
        // Le modificateur parti, le jeu ne ramène l'absorption à son nouveau maximum qu'à la prochaine
        // écriture : on la réécrit.
        let l = LivingRef::new(player.entity());
        let _ = l.remove_attribute_modifier(host, ATTRIBUT_COEUR, &id);
        let reste = l.absorption(host).unwrap_or(0.0);
        let _ = l.set_absorption(host, reste);
    }
    annoncer_la_nuit(host, player);
}

/// Au soir, près de son lit : « Cette nuit, chambre à 6 °C : prenez une couverture. » Une fois par jour,
/// et seulement si la chambre gênera (sous 8 °C, ou un corps qui frissonne au réveil).
fn annoncer_la_nuit(host: &mut dyn ServerHost, player: PlayerRef) {
    let r = etat::reglages();
    let m = etat::monde();
    let heure = m.day_time.rem_euclid(24_000);
    if !r.nuit_compte || !r.modules.temperature || !(11_500..12_500).contains(&heure) || serveur::en_arrivee(player.uuid()) {
        return;
    }
    let (uuid, jour) = (player.uuid(), m.jour());
    if memoire(|t| t.annonces.get(&uuid) == Some(&jour)) {
        return;
    }
    let Some(dimension) = player.dimension(host).map(|d| d.to_string()).filter(|d| d == lecture::OVERWORLD) else { return };
    let Some(lit) = lit_du_joueur(host, player) else { return };
    let Some(ici) = player.entity().position(host) else { return };
    let pres = [0, 1, 2].iter().all(|&a| (ici[a] - lit[a] as f64).abs() <= PRES_DU_LIT);
    if !pres {
        return;
    }
    memoire(|t| t.annonces.insert(uuid, jour));
    let matin = m.day_time - heure + 24_000;
    let Some(v) = jouer(host, &dimension, uuid, Some(lit), m.day_time, matin) else { return };
    if v.piece && (v.bilan.chambre < 8.0 || v.bilan.t_corps < r.seuil_frissons) {
        ecrire_message(host, player, "nuit_annoncee", vec![nombre_texte(v.bilan.chambre, 0)]);
    }
}

/// À cette distance de son lit, le joueur est dans sa chambre ou presque.
const PRES_DU_LIT: f64 = 12.0;

/// Le point de réapparition d'un joueur dans la Surface : son lit.
pub fn lit_du_joueur(host: &dyn ServerHost, player: PlayerRef) -> Option<[i32; 3]> {
    let config = player.respawn_config(host)??;
    if config.position.dimension().to_string() != lecture::OVERWORLD {
        return None;
    }
    let p = config.position.pos();
    Some([p.x, p.y, p.z])
}

/// La réponse à un joueur qui se couche vaut une seconde et demie : la chercher joue une nuit entière, et un client
/// peut cliquer cent fois par tic.
const REPONSE_DU_LIT: i64 = 30;

/// La réponse encore valable au tic `tic`.
fn reponse_gardee(gardee: Option<(i64, bool)>, tic: i64) -> Option<bool> {
    gardee.filter(|(t, _)| (0..REPONSE_DU_LIT).contains(&tic.saturating_sub(*t))).map(|(_, refuse)| refuse)
}

/// Un joueur se couche : refusé s'il est si froid qu'il se réveillerait aussitôt. Vrai s'il est refusé.
pub fn coucher_refuse(host: &mut dyn ServerHost, uuid: u128, lit: [i32; 3]) -> bool {
    let r = etat::reglages();
    if !r.nuit_compte || !r.modules.temperature {
        return false;
    }
    let Some(player) = host.player(uuid) else { return false };
    let froid = serveur::lire(host, &JOUEUR, Holder::Player(uuid)).is_some_and(|e| e.t_corps < regles::T_REVEIL + 0.3);
    let Some(dimension) = player.dimension(host).map(|d| d.to_string()).filter(|_| froid) else { return false };
    let tic = etat::game_time();
    if let Some(refuse) = memoire(|m| reponse_gardee(m.couchers.get(&uuid).copied(), tic)) {
        return refuse;
    }
    let day_time = etat::monde().day_time;
    let matin = day_time - day_time.rem_euclid(24_000) + 24_000;
    let refuse = jouer(host, &dimension, uuid, Some(lit), day_time, matin).is_some_and(|v| v.bilan.reveille && v.bilan.secondes < 60.0);
    memoire(|m| m.couchers.insert(uuid, (tic, refuse)));
    if refuse {
        tenir(host, player, "nuit_trop_froid", vec![]);
    }
    refuse
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_heure_du_reveil_se_retrouve_dans_la_nuit() {
        // Hors de l'Overworld, vingt tics par seconde : la recherche se vérifie à la main.
        let t = heure_apres("autre", 13_000, 24_000, 100.0);
        assert_eq!(t, 15_000);
        assert_eq!(heure_apres("autre", 13_000, 24_000, 0.0), 13_000);
        assert_eq!(heure_apres("autre", 13_000, 24_000, 1.0e9), 24_000);
        assert_eq!(heure_apres("autre", 13_000, 12_000, 5.0), 13_000);
    }

    #[test]
    fn la_reponse_du_lit_se_garde_une_seconde_et_demie() {
        assert_eq!(reponse_gardee(None, 100), None);
        assert_eq!(reponse_gardee(Some((100, true)), 100), Some(true));
        assert_eq!(reponse_gardee(Some((100, false)), 129), Some(false));
        assert_eq!(reponse_gardee(Some((100, true)), 130), None);
        assert_eq!(reponse_gardee(Some((100, true)), 5), None, "le temps du jeu a reculé");
    }

    #[test]
    fn un_joueur_oublie_n_a_plus_de_reveil() {
        let r = Reveil {
            t_corps: 36.4,
            t_chambre: -30.0,
            piece: false,
            couchage: None,
            dimension: lecture::OVERWORLD.into(),
            lieu: [0, 64, 0],
            jour: 90,
            tic: 10,
            secondes: 770.0,
            anticipe: false,
        };
        memoire(|m| m.reveils.insert(42, r.clone()));
        assert_eq!(dernier_reveil(42), Some(r));
        oublier(42);
        assert_eq!(dernier_reveil(42), None);
    }
}
