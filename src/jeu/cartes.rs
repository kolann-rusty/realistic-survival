//! Les cartes des saisons (lot « cartes ») : le tirage, le présage, le début et la fin de chaque
//! carte, les défis simples suivis pour tous, la conjuration et ses récompenses. Les règles sont dans
//! `domaine::cartes`, les lieux dans `jeu::lieux`.
//!
//! L'état du monde et des joueurs vit en mémoire (`MONDE`, `JOUEURS`), lisible de partout sans hôte ;
//! les pièces jointes n'en sont que la copie gardée. Les modules des saisons :
//!
//! - lisent `active`, `active_pour`, `force`, `faveur`, `lieu` (serveur), `active_client` (client) ;
//! - font avancer un défi par `avancer`, ou le lèvent par `conjurer` ;
//! - s'abonnent aux évènements en ajoutant leur fonction à `ABONNES`.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, LazyLock, Mutex, RwLock};
use std::time::Instant;

use mod_api::{
    ClientHost, Compound, Hand, Holder, Host, HurtSource, ItemStack, LevelRef, LivingRef, PlayerDataRefusal, PlayerRef, ServerHost, Tag,
    Text,
};

use crate::domaine::cartes::{
    self as regles, ATirer, Carte, CarteEnJeu, CarteVue, CartesJoueur, CartesMonde, Collection, Contexte, Defi, Evenement, Genre,
    LieuVu, Ou, Progres, Sorte, VueCartes, Voie, objets,
};
use crate::domaine::lieux::{self as geo, But, Lieu};
use crate::domaine::retour::jours_de_marche;
use crate::jeu::format::nombre_texte;
use crate::jeu::etat::{self, CARTES_JOUEUR, CARTES_MONDE, COLLECTION, Garde, Piece, VUE_CARTES};
use crate::jeu::lieux::{self, Recherche};
use crate::jeu::{eau, lecture, serveur};

/// « Chez soi », pour rapporter un objet ou s'en servir.
pub const RAYON_DE_LA_MAISON: f32 = 32.0;
/// À moins de tant de blocs d'un lieu, le joueur y est passé.
const RAYON_DE_VISITE: f32 = 48.0;
/// Un monstre vaincu à moins de tant de blocs du lieu compte.
const RAYON_DE_CHASSE: f32 = 96.0;
/// « Vous approchez. »
const RAYON_D_APPROCHE: f32 = 300.0;

/// Les modules prévenus de chaque évènement, une ligne par saison :
/// `crate::jeu::cartes_hiver::evenement,`.
const ABONNES: &[fn(&mut dyn ServerHost, &Evenement)] = &[
    crate::jeu::cartes_printemps::evenement,
    crate::jeu::cartes_ete::evenement,
    crate::jeu::cartes_automne::evenement,
    crate::jeu::cartes_hiver::evenement,
    crate::jeu::voyage::evenement,
];

// ---------------------------------------------------------------- à brancher à l'assemblage

/// Le retour est-il garanti : une boussole reliée à une magnétite qui existe, où que dorme le joueur ?
/// Tant qu'il ne l'est pas, le lieu du défi reste caché. Toujours vrai quand le réglage `[cartes]
/// retour_garanti` est coupé.
pub fn retour_garanti(h: &mut dyn ServerHost, joueur: PlayerRef) -> bool {
    !etat::reglages().cartes_retour_garanti || crate::jeu::boussole::montre_la_maison(h, joueur)
}

/// La maison du joueur, dans la Surface : sa magnétite reliée, sinon son lit, sinon le point de
/// départ du monde.
pub fn maison(h: &dyn Host, joueur: PlayerRef) -> Option<[i32; 3]> {
    maison_choisie(h, joueur).or_else(|| h.level(lieux::SURFACE)?.respawn_data(h).map(|d| d.pos))
}

/// La maison que le joueur s'est donnée : sa magnétite reliée, sinon son lit. Aucune tant qu'il n'a ni l'une ni l'autre.
pub fn maison_choisie(h: &dyn Host, joueur: PlayerRef) -> Option<[i32; 3]> {
    if let Some(magnetite) = crate::jeu::boussole::maison(joueur) {
        return Some(magnetite);
    }
    let lit = joueur.respawn_config(h).flatten().filter(|l| l.position.dimension().to_string() == lieux::SURFACE)?;
    let p = lit.position.pos();
    Some([p.x, p.y, p.z])
}

// ---------------------------------------------------------------- état en mémoire

static ACTIF: AtomicBool = AtomicBool::new(false);
static MONDE: RwLock<Option<Arc<CartesMonde>>> = RwLock::new(None);
/// L'état du monde a changé depuis sa dernière écriture.
static A_ECRIRE: AtomicBool = AtomicBool::new(false);
/// L'état gardé vient d'une version plus récente du mod : les cartes restent éteintes.
static ILLISIBLE: AtomicBool = AtomicBool::new(false);
static JOUEURS: LazyLock<RwLock<HashMap<u128, Arc<CartesJoueur>>>> = LazyLock::new(|| RwLock::new(HashMap::new()));
/// Ce que chaque client a déjà reçu : rien ne repart sans changement.
static ENVOYE: LazyLock<Mutex<HashMap<u128, (VueCartes, Collection)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// Les approches déjà dites : joueur, carte, saison, voie.
static APPROCHES: LazyLock<Mutex<HashSet<(u128, String, i64, Voie)>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
/// Depuis quel tic le bilan de l'année attend d'être dit à chaque joueur.
static BILANS: LazyLock<Mutex<HashMap<u128, i64>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// Une minute : le bilan laisse passer les messages du changement de saison.
const ATTENTE_DU_BILAN: i64 = 1_200;
static TIRAGE: Mutex<Option<Tirage>> = Mutex::new(None);

fn lire_verrou<T: Clone>(v: &RwLock<T>) -> T {
    v.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Les cartes agissent-elles : module et saisons allumés, monde chargé ?
pub fn actif() -> bool {
    ACTIF.load(Ordering::Relaxed)
}

/// L'état du monde : une copie du pointeur, sans verrou gardé.
pub(crate) fn monde() -> Option<Arc<CartesMonde>> {
    if !actif() {
        return None;
    }
    lire_verrou(&MONDE)
}

pub(crate) fn joueur_connu(uuid: u128) -> Option<Arc<CartesJoueur>> {
    JOUEURS.read().unwrap_or_else(|e| e.into_inner()).get(&uuid).cloned()
}

/// Change l'état du monde ; il s'écrit au prochain tic de l'Overworld, où sa pièce jointe vit.
fn modifier_monde<T>(f: impl FnOnce(&mut CartesMonde) -> T) -> Option<T> {
    let mut g = MONDE.write().unwrap_or_else(|e| e.into_inner());
    let m = g.as_mut()?;
    let mut neuf = CartesMonde::clone(m);
    let r = f(&mut neuf);
    if neuf != **m {
        *m = Arc::new(neuf);
        A_ECRIRE.store(true, Ordering::Relaxed);
    }
    Some(r)
}

/// L'état d'un joueur, lu une fois ; `None` si sa pièce jointe ne se lit pas ou vient d'une version
/// plus récente du mod.
fn charger_joueur(h: &mut dyn ServerHost, uuid: u128) -> Option<Arc<CartesJoueur>> {
    if let Some(j) = joueur_connu(uuid) {
        return Some(j);
    }
    let g = serveur::lire(h, &CARTES_JOUEUR, Holder::Player(uuid))?;
    if g.inconnu.is_some() {
        return None;
    }
    let j = Arc::new(g.val);
    JOUEURS.write().unwrap_or_else(|e| e.into_inner()).insert(uuid, j.clone());
    Some(j)
}

fn modifier_joueur<T>(h: &mut dyn ServerHost, uuid: u128, f: impl FnOnce(&mut CartesJoueur) -> T) -> Option<T> {
    let avant = charger_joueur(h, uuid)?;
    let mut neuf = CartesJoueur::clone(&avant);
    let r = f(&mut neuf);
    if neuf != *avant {
        JOUEURS.write().unwrap_or_else(|e| e.into_inner()).insert(uuid, Arc::new(neuf.clone()));
        serveur::ecrire(h, &CARTES_JOUEUR, Holder::Player(uuid), Garde { val: neuf, inconnu: None });
    }
    Some(r)
}

/// Les joueurs connectés que les cartes suivent.
fn joueurs(h: &dyn Host) -> Vec<PlayerRef> {
    let mut uuids: Vec<u128> = JOUEURS.read().unwrap_or_else(|e| e.into_inner()).keys().copied().collect();
    // Toujours le même premier : c'est de sa maison que se mesurent les lieux d'une main.
    uuids.sort_unstable();
    uuids.into_iter().filter_map(|u| h.player(u)).collect()
}

fn aujourd_hui() -> (i64, u32) {
    (etat::monde().jour(), etat::reglages().jours_par_saison.max(1))
}

fn annee() -> i64 {
    let (jour, jps) = aujourd_hui();
    regles::annee_de(regles::saison_absolue(jour, jps))
}

// ---------------------------------------------------------------- ce que lisent les saisons

/// L'effet de cette carte court-il dans le monde : jour atteint, pas conjurée pour tous ?
pub fn active(id: &str) -> bool {
    monde().is_some_and(|m| m.trouver(id).is_some_and(CarteEnJeu::en_cours))
}

/// Idem, et ce joueur ne l'a pas conjurée.
pub fn active_pour(uuid: u128, id: &str) -> bool {
    active(id) && !joueur_connu(uuid).is_some_and(|j| j.conjuree(id))
}

/// Ce qui multiplie les effets d'une carte selon son rang : 1, 1,5 ou 2 ; 1 si elle n'est pas en jeu.
pub fn force(id: &str) -> f32 {
    monde().and_then(|m| m.trouver(id).map(|c| c.rang().force())).unwrap_or(1.0)
}

/// Le monde est-il en Paisible : ni monstre, ni patrouille, ni meute ? Non si la difficulté ne se lit pas.
pub(crate) fn paisible(h: &dyn Host, level: LevelRef) -> bool {
    level.difficulty(h) == Some("peaceful")
}

/// La faveur est-elle en cours, et doublée ?
pub fn faveur(id: &str) -> Option<bool> {
    monde()?.faveur(id)
}

/// Où en est ce joueur avec une carte en jeu : lieux visités, conjurée ou non.
pub(crate) fn suivi(uuid: u128, id: &str) -> Option<regles::SuiviJoueur> {
    joueur_connu(uuid)?.suivi(id).cloned()
}

/// Le progrès commun d'une voie (épreuve du domaine, fléau) et son objectif.
pub(crate) fn progres(id: &str, voie: Voie) -> Option<(u32, u32)> {
    let m = monde()?;
    let c = m.trouver(id)?;
    Some((c.progres.fait[voie.index()], c.carte()?.defi(voie)?.objectif(c.rang())))
}

/// Le lieu retenu au tirage pour cette voie.
pub fn lieu(id: &str, voie: Voie) -> Option<Lieu> {
    monde()?.trouver(id)?.lieu(voie, false).cloned()
}

/// Le nom d'une carte, traduit.
pub fn nom(id: &str) -> Text {
    Text::translate(format!("carte.realistic_survival.{id}.nom"), vec![])
}

/// Une bête d'élevage est morte de froid, de faim ou de maladie : elle compte au bilan de l'année.
pub fn bete_perdue() {
    if actif() {
        modifier_monde(|m| m.bilan.betes_perdues += 1);
    }
}

// ---------------------------------------------------------------- tic du monde

/// Chaque tic de l'Overworld : charge l'état, étale les recherches de lieux, avance le calendrier une
/// fois par seconde. Coupé, un test de réglage et rien d'autre.
pub fn tic(h: &mut dyn ServerHost, level: LevelRef) {
    let r = etat::reglages();
    if !r.modules.cartes_des_saisons() {
        if ACTIF.swap(false, Ordering::Relaxed) {
            eteindre(h);
        }
        return;
    }
    if h.level(lieux::SURFACE) != Some(level) || !etat::monde().pret || !charger(h) {
        return;
    }
    avancer_le_tirage(h, level);
    for s in lieux::sorties() {
        if let Some(uuid) = s.joueur {
            modifier_joueur(h, uuid, |j| {
                if let Some(x) = j.suivi_mut(&s.carte).filter(|x| x.saison == s.saison) {
                    x.reliques[s.voie.index()] = true;
                }
            });
            continue;
        }
        modifier_monde(|m| {
            if let Some(c) = m.en_jeu.iter_mut().find(|c| c.id == s.carte && c.saison == s.saison) {
                c.reliques[s.voie.index()] = true;
            }
        });
    }
    if etat::game_time() % 20 == 0 {
        journee(h, level);
    }
    ecrire(h);
}

/// Au tic de l'Overworld, avant que le ciel et la météo du jour ne se calculent : ils lisent les cartes.
pub fn charger_avant_le_ciel(h: &mut dyn ServerHost) {
    if etat::reglages().modules.cartes_des_saisons() {
        charger(h);
    }
}

fn charger(h: &mut dyn ServerHost) -> bool {
    if actif() {
        return true;
    }
    if ILLISIBLE.load(Ordering::Relaxed) {
        return false;
    }
    let Some(g) = serveur::lire(h, &CARTES_MONDE, Holder::Level) else { return false };
    if g.inconnu.is_some() {
        ILLISIBLE.store(true, Ordering::Relaxed);
        serveur::journal("cartes : l'état de ce monde vient d'une version plus récente du mod ; cartes éteintes, état gardé");
        return false;
    }
    *MONDE.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(g.val));
    ACTIF.store(true, Ordering::Relaxed);
    let longue_nuit = crate::jeu::cartes_hiver::longue_nuit();
    refaire_le_jour(&mut etat::verrou(&etat::PARTAGE.monde), longue_nuit);
    true
}

/// Les cartes arrivent en cours de journée (module rallumé) : la météo du jour se retire, et le ciel se recale
/// s'il n'a pas la nuit que veut la main.
fn refaire_le_jour(m: &mut etat::ContexteMonde, longue_nuit: bool) {
    m.jour_meteo = i64::MIN;
    if longue_nuit != m.reglage_ciel.longue_nuit {
        m.jour_du_ciel = i64::MIN;
    }
}

/// Écrit l'état du monde s'il a changé. Seulement au tic de l'Overworld : `Holder::Level` est le
/// niveau en place.
fn ecrire(h: &mut dyn ServerHost) {
    if A_ECRIRE.swap(false, Ordering::Relaxed)
        && let Some(m) = lire_verrou(&MONDE)
    {
        serveur::ecrire(h, &CARTES_MONDE, Holder::Level, Garde { val: CartesMonde::clone(&m), inconnu: None });
    }
}

/// Le module vient d'être coupé : les cartes quittent la mémoire et l'écran des joueurs. L'état gardé
/// reste ; rallumées, elles reprennent.
fn eteindre(h: &mut dyn ServerHost) {
    for j in joueurs(h) {
        serveur::ecrire(h, &VUE_CARTES, Holder::Player(j.uuid()), VueCartes::default());
    }
    oublier_le_monde();
}

fn journee(h: &mut dyn ServerHost, level: LevelRef) {
    let (jour, jps) = aujourd_hui();
    let naissance = etat::monde().decalage_jours;
    let Some((ev, a_tirer)) = modifier_monde(|m| m.journee(jour, naissance, jps)) else { return };
    dire_les_departs(h, &ev);
    for e in &ev {
        prevenir(h, e);
    }
    let presents = joueurs(h);
    let Some(premier) = presents.first().copied() else { return };
    // Le climat de la maison, relevé quand elle est chargée ; loin d'elle, le dernier connu reste.
    if etat::game_time() % 200 == 0 {
        relever_le_climat(h, level, premier);
    }
    if let ATirer::Saison(s) = a_tirer {
        let libre = etat::verrou(&TIRAGE).is_none();
        if libre && let Some(origine) = maison(h, premier) {
            relever_le_climat(h, level, premier);
            tirer_la_main(s, origine, 0, paisible(h, level));
        }
    }
}

fn relever_le_climat(h: &dyn Host, level: LevelRef, joueur: PlayerRef) {
    if let Some(m) = maison(h, joueur)
        && let Some(c) = lecture::climat(h, level, m)
    {
        modifier_monde(|w| w.climat = c.famille as u8);
    }
}

/// Les cartes que la saison emporte, en une seule ligne ; celles qu'un joueur a conjurées ne lui sont pas dites.
fn dire_les_departs(h: &mut dyn ServerHost, ev: &[Evenement]) {
    let finies: Vec<(&str, bool)> =
        ev.iter().filter_map(|e| if let Evenement::Finie { id, levee } = e { Some((id.as_str(), *levee)) } else { None }).collect();
    if finies.is_empty() {
        return;
    }
    for j in joueurs(h) {
        let connu = joueur_connu(j.uuid());
        let conjuree = |id: &str| connu.as_ref().is_some_and(|s| s.conjuree(id));
        let noms: Vec<Text> = finies.iter().filter(|(id, levee)| !levee && !conjuree(id)).map(|(id, _)| nom(id)).collect();
        let cle = if noms.len() == 1 { "cartes_finie" } else { "cartes_finies" };
        let liste = noms.into_iter().reduce(|a, b| a.append(Text::literal(", ")).append(b));
        if let Some(l) = liste {
            eau::ecrire(h, j, cle, vec![l]);
        }
    }
}

/// Dit un évènement au journal, aux joueurs et aux modules des saisons.
fn prevenir(h: &mut dyn ServerHost, e: &Evenement) {
    match e {
        Evenement::Exposee(id) => serveur::journal(&format!("cartes : {id} exposée")),
        Evenement::Commencee(id) => {
            serveur::journal(&format!("cartes : {id} commence"));
            if let Some(m) = monde()
                && let Some(c) = m.trouver(id).filter(|c| !c.levee())
            {
                for j in joueurs(h) {
                    // À qui n'a pas encore lu cette main, le présage la dira avec son effet, une seule fois.
                    let connue = |s: Arc<CartesJoueur>| s.presage_dit.is_some_and(|d| d >= c.saison) && !s.conjuree(id);
                    if joueur_connu(j.uuid()).is_some_and(connue) {
                        dire_le_debut(h, j, c);
                    }
                }
            }
        }
        Evenement::Finie { id, levee } => {
            // Aux joueurs : `dire_les_departs`, une ligne pour toutes.
            serveur::journal(&format!("cartes : {id} finie{}", if *levee { ", levée" } else { "" }));
        }
        Evenement::Conjuree { id, joueur } => {
            serveur::journal(&format!("cartes : {id} conjurée{}", if joueur.is_some() { " par un joueur, pour lui" } else { "" }));
        }
    }
    for f in ABONNES {
        f(h, e);
    }
}

/// L'annonce d'une carte dont l'effet court : son nom, son effet, son risque s'il faut s'y exposer (`Carte::annonce`), et
/// ce que son rang y change.
fn dire_le_debut(h: &mut dyn ServerHost, j: PlayerRef, c: &CarteEnJeu) {
    let Some(carte) = c.carte() else { return };
    let (annonce, rang) = (carte.annonce(), c.rang());
    let mut args = vec![nom(&c.id), texte_de(&c.id, "effet")];
    if annonce == regles::Annonce::Risque {
        args.push(texte_de(&c.id, "declencheur"));
    }
    eau::ecrire(h, j, annonce.cle(), args);
    if let Some((cle, nombres)) = regles::effet_du_rang(&c.id, rang) {
        let mut args = vec![Text::literal(rang.chiffre())];
        args.extend(nombres.into_iter().flatten().map(|v| nombre_texte(v, decimales(v))));
        eau::ecrire(h, j, cle, args);
    }
}

/// Ce joueur est-il atteint en ce moment de cette épreuve du corps ? `None` : elle vaut pour tous, ou ne se sent pas.
fn atteint(uuid: u128, id: &str) -> Option<bool> {
    crate::jeu::cartes_printemps::atteint(uuid, id)
        .or_else(|| crate::jeu::cartes_ete::atteint(uuid, id))
        .or_else(|| crate::jeu::cartes_automne::atteint(uuid, id))
        .or_else(|| crate::jeu::cartes_hiver::atteint(uuid, id))
}

/// Une décimale, seulement si le nombre en a besoin.
pub(crate) fn decimales(v: f32) -> usize {
    usize::from(v.fract().abs() >= 0.05)
}

/// Un texte d'une carte (`effet`, `defi`…), traduit.
fn texte_de(id: &str, champ: &str) -> Text {
    Text::translate(format!("carte.realistic_survival.{id}.{champ}"), vec![])
}

// ---------------------------------------------------------------- tirage

/// À quoi sert le tirage en cours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Usage {
    /// Une main de saison : une carte sans lieu cède sa place à la suivante.
    Main,
    /// Des cartes posées par un opérateur : gardées même sans lieu.
    Pose,
    /// Un opérateur demande où est le lieu d'une carte ; rien ne se pose.
    Lieu(u128),
}

struct Tirage {
    usage: Usage,
    saison: i64,
    jps: u32,
    origine: [i32; 3],
    distance_max: i32,
    /// Les cartes possibles de chaque place, dans l'ordre où les essayer.
    places: Vec<Vec<&'static Carte>>,
    place: usize,
    choix: usize,
    /// Le lieu cherché : voie A, sa suite, voie B, sa suite.
    cible: usize,
    lieux: [Option<Lieu>; 4],
    recherche: Option<Recherche>,
    main: Vec<CarteEnJeu>,
    /// Pas d'appel au jeu avant ce tic.
    prochain: i64,
    cout: geo::Cout,
}

impl Tirage {
    fn nouveau(usage: Usage, saison: i64, jps: u32, origine: [i32; 3], places: Vec<Vec<&'static Carte>>) -> Tirage {
        Tirage {
            usage,
            saison,
            jps,
            origine,
            distance_max: etat::reglages().cartes_distance_max,
            places,
            place: 0,
            choix: 0,
            cible: 0,
            lieux: [const { None }; 4],
            recherche: None,
            main: Vec::new(),
            prochain: 0,
            cout: geo::Cout::default(),
        }
    }

    /// Pose-t-il des cartes au bout, ou répond-il seulement à « où est ce lieu ? » ?
    fn remplace_la_main(&self) -> bool {
        !matches!(self.usage, Usage::Lieu(_))
    }

    fn suivante(&mut self) {
        self.choix += 1;
        self.recommencer();
    }

    fn place_suivante(&mut self) {
        self.place += 1;
        self.choix = 0;
        self.recommencer();
    }

    fn recommencer(&mut self) {
        self.cible = 0;
        self.lieux = [const { None }; 4];
        self.recherche = None;
    }

    /// Avance d'un appel au jeu au plus ; rend son poids, `None` quand tout est fini. `chercher` fait
    /// un pas d'une recherche.
    fn pas(&mut self, rang: &dyn Fn(&str) -> regles::Rang, chercher: &mut dyn FnMut(&mut Recherche) -> Option<Option<Lieu>>) -> Option<u32> {
        let Some(place) = self.places.get(self.place) else { return None };
        let Some(&carte) = place.get(self.choix) else {
            self.place_suivante();
            return Some(0);
        };
        if self.usage == Usage::Main && self.main.iter().any(|c| !regles::compatibles(&c.id, carte.id)) {
            self.suivante();
            return Some(0);
        }
        if let Some(defis) = &carte.defis
            && self.cible < 4
        {
            let defi = &defis[self.cible / 2];
            let but = if self.cible % 2 == 0 { defi.but } else { defi.suite };
            if !but.a_chercher() {
                self.cible += 1;
                return Some(0);
            }
            let (min, max) = geo::bornes(carte.saison, self.distance_max, defi.min);
            let recherche = self.recherche.get_or_insert_with(|| Recherche::nouvelle(but, self.origine, min, max));
            let poids = recherche.poids();
            if let Some(trouve) = chercher(recherche) {
                self.lieux[self.cible] = trouve;
                self.recherche = None;
                self.cible += 1;
            }
            return Some(poids);
        }
        let rang = rang(carte.id);
        if self.usage == Usage::Main && !faisable(carte, &self.lieux, rang) {
            serveur::journal(&format!("cartes : {} écartée, aucun lieu à portée", carte.id));
            self.suivante();
            return Some(0);
        }
        let conjurations = match rang {
            regles::Rang::I => 0,
            regles::Rang::II => 1,
            _ => 2,
        };
        self.main.push(CarteEnJeu::nouvelle(carte, self.saison, self.jps, conjurations, std::mem::take(&mut self.lieux)));
        self.place_suivante();
        Some(0)
    }
}

/// Un des défis de la carte (les deux, au rang III) a-t-il tous ses lieux ?
fn faisable(carte: &Carte, lieux: &[Option<Lieu>; 4], rang: regles::Rang) -> bool {
    let Some(defis) = &carte.defis else { return true };
    let voie = |d: &Defi, k: usize| {
        (!d.but.a_chercher() || lieux[k].is_some()) && (!d.suite.a_chercher() || lieux[k + 1].is_some())
    };
    let (a, b) = (voie(&defis[0], 0), voie(&defis[1], 2));
    if rang.deux_voies() { a && b } else { a || b }
}

/// Ce que les recherches peuvent coûter en un tic (`Recherche::poids`) : une construction, ou quelques biomes de surface.
/// Un tic de recherche en est suivi d'autres sans (`lieux::pause_apres`).
const BUDGET_DU_TIC: u32 = 4;

fn avancer_le_tirage(h: &mut dyn ServerHost, level: LevelRef) {
    let Some(mut t) = etat::verrou(&TIRAGE).take() else { return };
    let tic = etat::game_time();
    // Une date plus lointaine que la plus longue pause : le temps du monde a reculé.
    if (1..=geo::PAUSE_MAX).contains(&(t.prochain - tic)) {
        *etat::verrou(&TIRAGE) = Some(t);
        return;
    }
    let m = monde();
    let rang = |id: &str| m.as_ref().map_or(regles::Rang::I, |m| m.rang(id));
    let mut depense = 0;
    let (mut construction, mut pris) = (false, 0.0);
    while depense < BUDGET_DU_TIC && pris <= geo::APPEL_LENT_MS {
        let hote: &dyn Host = h;
        let mut appel = None;
        let suite = t.pas(&rang, &mut |r| {
            let (quoi, c, debut) = (r.quoi(), r.construction(), Instant::now());
            let lu = r.pas(hote, level);
            appel = Some((quoi, c, debut.elapsed().as_secs_f32() * 1_000.0));
            lu
        });
        if let Some((quoi, c, ms)) = appel {
            t.cout.noter(quoi, ms);
            construction |= c;
            pris += ms;
        }
        match suite {
            Some(p) => depense += p,
            None => {
                finir_le_tirage(h, level, t);
                return;
            }
        }
    }
    t.prochain = tic + geo::pause_apres(construction, pris);
    *etat::verrou(&TIRAGE) = Some(t);
}

fn finir_le_tirage(h: &mut dyn ServerHost, level: LevelRef, t: Tirage) {
    if t.cout.appels > 0 {
        let c = &t.cout;
        serveur::journal(&format!(
            "cartes : lieux cherchés en {} appels, {:.0} ms en tout ; le plus long {:.1} ms ({})",
            c.appels, c.ms, c.plus_long, c.quoi
        ));
    }
    if let Usage::Lieu(uuid) = t.usage {
        if let Some(j) = h.player(uuid) {
            for c in &t.main {
                for l in lignes_des_lieux(c, t.origine) {
                    let _ = j.tell(h, l);
                }
            }
        }
        return;
    }
    let ids: Vec<&str> = t.main.iter().map(|c| c.id.as_str()).collect();
    serveur::journal(&format!("cartes : main de la saison {} : {}", t.saison, ids.join(", ")));
    let saison = t.saison;
    modifier_monde(|m| m.ranger(saison, t.main));
    // Une main qui en remplace une autre (commande, calendrier déplacé) s'annonce aussi, si son présage est passé :
    // `journee` l'expose et la commence, et chacun lit à sa seconde les cartes tirées, puis leurs effets. Sinon, elle
    // attend son jour sans rien redire.
    let (jour, jps) = aujourd_hui();
    if monde().is_some_and(|m| jour >= m.jour_du_presage(saison, jps)) {
        for j in joueurs(h) {
            modifier_joueur(h, j.uuid(), |j| j.presage_dit = None);
        }
    }
    journee(h, level);
}

/// Lance le tirage de la main d'une saison absolue. `essai` change la main (`/survie cartes tirer`). `paisible` : les
/// cartes qui demandent des monstres restent dans le paquet.
fn tirer_la_main(saison: i64, origine: [i32; 3], essai: u64, paisible: bool) {
    let Some(m) = monde() else { return };
    let r = etat::reglages();
    let w = etat::monde();
    let jps = r.jours_par_saison.max(1);
    let force = essai > 0;
    let c = Contexte {
        graine: w.graine ^ essai.wrapping_mul(0x9E37_79B9_7F4A_7C15),
        saison,
        jps,
        climat: etat::famille_depuis(m.climat),
        epreuves: regles::nombre_d_epreuves(&r),
        fleaux: r.fleaux_permis(),
        // Une main demandée par un opérateur ne ménage pas un jeune monde.
        age: if force { regles::JOURS_SANS_FLEAU } else { saison.saturating_mul(i64::from(jps)) - w.decalage_jours },
        fleau_deja: !force && m.fleau_deja(saison, jps),
    };
    let t = regles::tirer(&c, &|id| {
        let rang = m.rang(id);
        rang == regles::Rang::Maitresse || !regles::jouable(id, &r) || (paisible && regles::demande_des_monstres(id, rang))
    });
    // Le domaine d'abord : son fléau écarte l'épreuve du corps qui ne va pas avec lui.
    let places = [t.domaine, t.corps, t.faveur].into_iter().filter(|p| !p.is_empty()).collect();
    *etat::verrou(&TIRAGE) = Some(Tirage::nouveau(Usage::Main, saison, jps, origine, places));
}

// ---------------------------------------------------------------- défis

/// Fait avancer un défi de `n`. Une épreuve du corps avance pour ce joueur, les autres pour tous. Au
/// bout, la carte est conjurée (au rang III, il faut les deux voies). Sans effet avant le présage ou
/// après la conjuration.
pub fn avancer(h: &mut dyn ServerHost, joueur: PlayerRef, id: &str, voie: Voie, n: u32) {
    progresser(h, joueur, id, voie, |p, objectif| p.avancer(voie, n, objectif));
}

/// Pose le progrès d'une voie à `n`, en arrière aussi : un défi à tenir d'affilée. Au bout, comme `avancer`.
pub fn poser_le_progres(h: &mut dyn ServerHost, joueur: PlayerRef, id: &str, voie: Voie, n: u32) {
    progresser(h, joueur, id, voie, |p, objectif| {
        if n >= objectif {
            return p.avancer(voie, objectif, objectif);
        }
        p.montrer(voie, n, objectif);
        false
    });
}

/// Note un lieu sur une faveur en jeu, que le carnet montre (« Le bon cap » doublé). Vrai si c'est fait.
pub(crate) fn noter_le_lieu(id: &str, lieu: Lieu) -> bool {
    modifier_monde(|m| {
        let c = m.en_jeu.iter_mut().find(|c| c.id == id && c.genre() == Some(Genre::Faveur));
        c.map(|c| c.lieux[0] = Some(lieu)).is_some()
    }) == Some(true)
}

pub(crate) fn progresser(h: &mut dyn ServerHost, joueur: PlayerRef, id: &str, voie: Voie, f: impl FnOnce(&mut Progres, u32) -> bool) {
    let Some(m) = monde() else { return };
    let Some(c) = m.trouver(id).filter(|c| c.ouverte()) else { return };
    let (Some(carte), rang) = (c.carte(), c.rang()) else { return };
    let Some(defi) = carte.defi(voie) else { return };
    let objectif = defi.objectif(rang);
    // Le joueur suit la carte dès cet instant, même si sa seconde n'est pas encore passée.
    let suivie = modifier_joueur(h, joueur.uuid(), |j| {
        j.caler(&m, annee());
        j.suivi(id).is_some_and(|s| !s.conjuree)
    });
    if suivie != Some(true) {
        return;
    }
    let resultat = if carte.genre == Genre::Corps {
        modifier_joueur(h, joueur.uuid(), |j| {
            let s = j.suivi_mut(id)?;
            let reussie = f(&mut s.progres, objectif);
            Some((reussie, s.progres.gagne(rang)))
        })
        .flatten()
    } else {
        modifier_monde(|m| {
            let c = m.en_jeu.iter_mut().find(|c| c.id == id)?;
            let reussie = f(&mut c.progres, objectif);
            Some((reussie, c.progres.gagne(rang)))
        })
        .flatten()
    };
    match resultat {
        Some((true, true)) => conjurer(h, Some(joueur), id),
        // Rang III : une voie sur deux.
        Some((true, false)) => eau::ecrire(h, joueur, "cartes_une_voie", vec![nom(id)]),
        _ => {}
    }
}

/// Conjure une carte. Une épreuve du corps : ce joueur seulement (tous les connectés, sans joueur) ;
/// une épreuve du domaine ou un fléau : tout le monde, et le joueur qui a réussi reçoit la carte.
pub fn conjurer(h: &mut dyn ServerHost, joueur: Option<PlayerRef>, id: &str) {
    let Some(m) = monde() else { return };
    let Some(genre) = m.trouver(id).filter(|c| c.ouverte()).and_then(CarteEnJeu::genre) else { return };
    let (jour, _) = aujourd_hui();
    if genre == Genre::Corps {
        for j in joueur.map_or_else(|| joueurs(h), |j| vec![j]) {
            let fait = modifier_joueur(h, j.uuid(), |s| {
                s.caler(&m, annee());
                let Some(suivi) = s.suivi_mut(id).filter(|s| !s.conjuree) else { return false };
                suivi.conjuree = true;
                s.noter_victoire(id, annee());
                true
            });
            if fait == Some(true) {
                // Le premier joueur fait monter le rang de la carte et compte pour la faveur.
                modifier_monde(|m| m.conjurer(id, jour));
                recompenser(h, j, id);
                eau::ecrire(h, j, "cartes_conjuree", vec![nom(id)]);
                prevenir(h, &Evenement::Conjuree { id: id.into(), joueur: Some(j.uuid()) });
            }
        }
        return;
    }
    if modifier_monde(|m| m.conjurer(id, jour)) != Some(true) {
        return;
    }
    let apres = monde();
    let vainqueur = joueur.and_then(|j| j.name(h));
    for j in joueurs(h) {
        if let Some(m) = &apres {
            modifier_joueur(h, j.uuid(), |s| s.caler(m, annee()));
        }
        match &vainqueur {
            Some(n) if joueur.map(|v| v.uuid()) != Some(j.uuid()) => {
                eau::ecrire(h, j, "cartes_conjuree_par", vec![Text::literal(n.clone()), nom(id)]);
            }
            _ => eau::ecrire(h, j, "cartes_conjuree", vec![nom(id)]),
        }
    }
    if let Some(j) = joueur {
        recompenser(h, j, id);
    }
    prevenir(h, &Evenement::Conjuree { id: id.into(), joueur: None });
}

/// La vraie carte, à mettre dans un cadre ; un fléau vaincu laisse aussi sa relique. Un joueur sur l'écran de mort ne
/// reçoit rien du jeu : les siennes l'attendent (contre-revue du 28/12/2026, M4).
fn recompenser(h: &mut dyn ServerHost, joueur: PlayerRef, id: &str) {
    let annee = annee();
    if !remettre(h, joueur, id, annee) {
        modifier_joueur(h, joueur.uuid(), |j| j.a_remettre.push((id.into(), annee)));
    }
}

/// Faux si le joueur ne peut rien recevoir : rien n'est donné. Mort, le jeu le dit `Stale` en solo (essai du 29/12/2026),
/// `Dead` ailleurs.
fn remettre(h: &mut dyn ServerHost, joueur: PlayerRef, id: &str, annee: i64) -> bool {
    let souvenir = regles::carte(id).and_then(|c| c.souvenir).and_then(lieux::pile_souvenir);
    for pile in [pile_carte(id, annee), souvenir].into_iter().flatten() {
        match joueur.give_stack(h, pile) {
            Ok(()) => {}
            // Un objet que le jeu refuse ne passera pas plus tard.
            Err(e @ PlayerDataRefusal::Stack(_)) => serveur::journal(&format!("cartes : la récompense de {id} ne se donne pas ({e:?})")),
            Err(_) => return false,
        }
    }
    eau::son(h, joueur, "minecraft:ui.toast.challenge_complete");
    true
}

/// Ce que le joueur a gagné pendant qu'il était mort.
fn remettre_les_attentes(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let Some(attentes) = joueur_connu(joueur.uuid()).map(|j| j.a_remettre.clone()).filter(|a| !a.is_empty()) else { return };
    for (id, annee) in attentes {
        if !remettre(h, joueur, &id, annee) {
            return;
        }
        modifier_joueur(h, joueur.uuid(), |j| drop(j.a_remettre.remove(0)));
    }
}

/// L'objet « carte de saison » d'une carte : son image, son nom, l'année de la victoire. Pas de reflet
/// d'objet enchanté : il couvrirait l'image ; celle d'un fléau a sa tranche dorée (`outils/cartes_dessins.py`).
pub fn pile_carte(id: &str, annee: i64) -> Option<ItemStack> {
    let carte = regles::carte(id)?;
    let traduit = |cle: String, args: Vec<Tag>| {
        let mut c = Compound::new();
        c.insert("translate".into(), Tag::String(cle.as_str().into()));
        if !args.is_empty() {
            c.insert("with".into(), Tag::List(args));
        }
        Tag::Compound(c)
    };
    let saison = crate::jeu::langue::cle_saison("saison_", carte.saison);
    let message = |cle: &str| format!("message.realistic_survival.{cle}");
    let genre = traduit(message(&format!("cartes_genre_{}", carte.genre.cle())), vec![]);
    let date = traduit(
        message("cartes_objet_date"),
        vec![traduit(message(&saison), vec![]), Tag::String((annee + 1).to_string().as_str().into())],
    );
    let mut donnees = Compound::new();
    donnees.insert("realistic_survival:carte".into(), Tag::String(id.into()));
    let mut p = Compound::new();
    p.insert("minecraft:item_model".into(), Tag::String(format!("realistic_survival:card/{id}").as_str().into()));
    p.insert("minecraft:item_name".into(), traduit(format!("carte.realistic_survival.{id}.nom"), vec![]));
    p.insert("minecraft:lore".into(), Tag::List(vec![genre, date]));
    p.insert("minecraft:custom_data".into(), Tag::Compound(donnees));
    let mut pile = lieux::pile(objets::CARTE)?;
    pile.apply_components(&p).ok()?;
    Some(pile)
}

// ---------------------------------------------------------------- seconde d'un joueur

/// Chaque seconde d'un joueur : le présage à lui dire, les défis simples, ce que son carnet montre.
pub fn seconde(h: &mut dyn ServerHost, joueur: PlayerRef) {
    if !actif() || serveur::en_arrivee(joueur.uuid()) {
        return;
    }
    let Some(m) = monde() else { return };
    let uuid = joueur.uuid();
    if modifier_joueur(h, uuid, |j| j.caler(&m, annee())).is_none() {
        return;
    }
    dire_le_presage(h, joueur, &m);
    dire_le_bilan(h, joueur, &m);
    if !joueur.is_spectator(h).unwrap_or(false) && joueur.entity().is_alive(h).unwrap_or(true) {
        remettre_les_attentes(h, joueur);
        suivre_les_defis(h, joueur, &m);
    }
    montrer(h, joueur);
}

/// Le présage, une fois par main et par joueur, même arrivé plus tard : les cartes, puis de quoi
/// rentrer.
fn dire_le_presage(h: &mut dyn ServerHost, joueur: PlayerRef, m: &CartesMonde) {
    let Some(saison) = m.en_jeu.iter().filter(|c| c.exposee).map(|c| c.saison).max() else { return };
    if modifier_joueur(h, joueur.uuid(), |j| j.presage_dit.replace(saison) != Some(saison)) != Some(true) {
        return;
    }
    let (jour, jps) = aujourd_hui();
    let reste = saison * i64::from(jps) - jour;
    let nom_saison = eau::message(&crate::jeu::langue::cle_saison("saison_de_", regles::saison_de(saison)), vec![]);
    let titre = match reste {
        ..=0 => eau::message("cartes_presage_ouvert", vec![]),
        1 => eau::message("cartes_presage_demain", vec![nom_saison]),
        n => eau::message("cartes_presage", vec![nom_saison, Text::literal(n.to_string())]),
    };
    let _ = joueur.tell(h, titre);
    let mut main: Vec<&CarteEnJeu> = m.en_jeu.iter().filter(|c| c.saison == saison && c.exposee).collect();
    main.sort_by_key(|c| c.genre());
    let mal = main.iter().any(|c| c.genre().is_some_and(Genre::mal));
    let conjuree = |id: &str| joueur_connu(joueur.uuid()).is_some_and(|j| j.conjuree(id));
    for c in main {
        let Some(g) = c.genre() else { continue };
        // Déjà en cours : l'annonce de son effet la nomme, sans la redire dans la liste.
        if c.en_cours() && !conjuree(&c.id) {
            dire_le_debut(h, joueur, c);
            continue;
        }
        let genre = eau::message(&format!("cartes_genre_{}", g.cle()), vec![]);
        eau::ecrire(h, joueur, "cartes_presage_ligne", vec![genre, nom(&c.id)]);
    }
    eau::ecrire(h, joueur, "cartes_presage_carnet", vec![]);
    eau::son(h, joueur, "minecraft:item.book.page_turn");
    // Avant de l'envoyer au loin, de quoi rentrer (le module du retour dit lui-même ce qu'il donne).
    if mal && etat::reglages().cartes_retour_garanti {
        crate::jeu::boussole::garantir(h, joueur, true);
    }
}

/// Le bilan de l'année passée, une fois, au printemps, une minute après les messages de la saison.
fn dire_le_bilan(h: &mut dyn ServerHost, joueur: PlayerRef, m: &CartesMonde) {
    let Some(b) = m.bilan_passe.filter(|b| b.annee + 1 == m.bilan.annee && b.jours > 0) else { return };
    if joueur_connu(joueur.uuid()).is_none_or(|j| j.bilan_dit == Some(b.annee)) {
        return;
    }
    let maintenant = etat::game_time();
    let depuis = *etat::verrou(&BILANS).entry(joueur.uuid()).or_insert(maintenant);
    if (0..ATTENTE_DU_BILAN).contains(&(maintenant - depuis)) {
        return;
    }
    etat::verrou(&BILANS).remove(&joueur.uuid());
    if modifier_joueur(h, joueur.uuid(), |j| j.bilan_dit.replace(b.annee) != Some(b.annee)) != Some(true) {
        return;
    }
    let n = |v: u32| Text::literal(v.to_string());
    let an = Text::literal((b.annee + 1).to_string());
    eau::ecrire(h, joueur, "cartes_bilan", vec![an, n(b.jours), n(b.conjurees), n(b.traversees), n(b.betes_perdues)]);
    // Les vivres qui restent, et la page du carnet (partie « voyage »).
    crate::jeu::voyage::bilan(h, joueur, &b);
}

/// Combien d'objets du défi le joueur porte ; `ids` séparés par « | ».
fn combien(h: &dyn Host, sac: &[ItemStack], ids: &str, saison: i64) -> u32 {
    sac.iter().filter(|p| ids.split('|').any(|id| lieux::objet_vaut(h, p, id, saison))).map(ItemStack::count).sum()
}

/// Le suivi des défis que rien d'autre ne code : être quelque part, rapporter, prendre. `Vaincre` et
/// `Utiliser` passent par `mort` et `clic_objet`.
fn suivre_les_defis(h: &mut dyn ServerHost, joueur: PlayerRef, m: &CartesMonde) {
    let uuid = joueur.uuid();
    let Some(j) = joueur_connu(uuid) else { return };
    let mut sac: Option<Vec<ItemStack>> = None;
    let chez_soi = {
        let pos = joueur.entity().block_position(h);
        let surface = joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::SURFACE);
        surface && pos.zip(maison(h, joueur)).is_some_and(|(p, m)| geo::distance(p, m) <= RAYON_DE_LA_MAISON)
    };
    for c in m.en_jeu.iter().filter(|c| c.ouverte()) {
        let Some(suivi) = j.suivi(&c.id).filter(|s| !s.conjuree) else { continue };
        let Some(carte) = c.carte() else { continue };
        let progres = if carte.genre == Genre::Corps { suivi.progres } else { c.progres };
        for voie in Voie::TOUTES {
            let Some(defi) = carte.defi(voie).filter(|_| !progres.voies[voie.index()]) else { continue };
            let distance = lieux::pres_du_lieu(h, joueur, &c.id, voie);
            let y_est = distance.is_some_and(|d| d <= RAYON_DE_VISITE);
            let visite = suivi.visite[voie.index()] || y_est;
            if y_est && !suivi.visite[voie.index()] {
                modifier_joueur(h, uuid, |j| {
                    if let Some(s) = j.suivi_mut(&c.id) {
                        s.visite[voie.index()] = true;
                    }
                });
            }
            if let Some(d) = distance.filter(|_| defi.but.a_chercher()) {
                approcher(h, joueur, c, voie, d);
            }
            match defi.sorte {
                Sorte::Etre if y_est => avancer(h, joueur, &c.id, voie, 1),
                Sorte::Rapporter(ids) if visite => {
                    let sac = sac.get_or_insert_with(|| joueur.inventory(h).unwrap_or_default());
                    let n = combien(h, sac, ids, c.saison);
                    let objectif = defi.objectif(c.rang());
                    if n >= objectif && chez_soi {
                        progresser(h, joueur, &c.id, voie, |p, o| p.avancer(voie, o, o));
                    } else if n > 0 || carte.genre == Genre::Corps {
                        // Au domaine, le progrès est commun : on montre le mieux garni.
                        let deja = if carte.genre == Genre::Corps { 0 } else { progres.fait[voie.index()] };
                        progresser(h, joueur, &c.id, voie, |p, o| {
                            p.montrer(voie, n.max(deja), o);
                            false
                        });
                    }
                }
                Sorte::Prendre(id) => {
                    let sac = sac.get_or_insert_with(|| joueur.inventory(h).unwrap_or_default());
                    if combien(h, sac, id, c.saison) > 0 {
                        avancer(h, joueur, &c.id, voie, defi.objectif(c.rang()));
                    }
                }
                _ => {}
            }
        }
    }
}

/// Près d'un lieu : le dire une fois, et s'assurer que sa relique s'y trouve (toutes les cinq
/// secondes).
fn approcher(h: &mut dyn ServerHost, joueur: PlayerRef, c: &CarteEnJeu, voie: Voie, distance: f32) {
    if distance <= RAYON_D_APPROCHE
        && retour_garanti(h, joueur)
        && etat::verrou(&APPROCHES).insert((joueur.uuid(), c.id.clone(), c.saison, voie))
    {
        let lieu = c.lieu(voie, false).map(|l| lieux::nom_du_lieu(&l.id, l.construction)).unwrap_or_else(|| nom(&c.id));
        // Dit une seule fois : dans la discussion, où cela se relit.
        eau::ecrire(h, joueur, "cartes_approche", vec![lieu]);
    }
    if distance <= RAYON_DE_CHASSE && etat::game_time() / 20 % 5 == 0 {
        lieux::approche(h, joueur, c, voie);
    }
}

/// Hook `living_death` : un monstre vaincu près du lieu d'un défi ; il laisse la relique de cette voie.
pub fn mort(h: &mut dyn ServerHost, entite: u32, kind: &str, source: &HurtSource<'_>) {
    let Some(m) = monde() else { return };
    let voulus: Vec<(String, Voie)> = m
        .en_jeu
        .iter()
        .filter(|c| c.ouverte())
        .flat_map(|c| Voie::TOUTES.map(|v| (c, v)))
        .filter(|(c, v)| c.carte().and_then(|x| x.defi(*v)).is_some_and(|d| matches!(d.sorte, Sorte::Vaincre(k) if k == kind)))
        .map(|(c, v)| (c.id.clone(), v))
        .collect();
    if voulus.is_empty() {
        return;
    }
    let Some(joueur) = joueurs(h).into_iter().find(|j| i64::from(j.entity().id()) == i64::from(source.causing)) else { return };
    for (id, voie) in voulus {
        if lieux::pres_du_lieu(h, joueur, &id, voie).is_some_and(|d| d <= RAYON_DE_CHASSE) {
            // Avant le progrès, qui peut finir le défi.
            laisser_la_relique(h, joueur, entite, &m, &id, voie);
            avancer(h, joueur, &id, voie, 1);
        }
    }
}

/// La relique d'un monstre vaincu tombe à sa place, pour un joueur dont le défi est encore à relever.
fn laisser_la_relique(h: &mut dyn ServerHost, joueur: PlayerRef, entite: u32, m: &CartesMonde, id: &str, voie: Voie) {
    if joueur_connu(joueur.uuid()).is_some_and(|j| j.conjuree(id)) {
        return;
    }
    let Some(c) = m.trouver(id) else { return };
    let relique = c.carte().and_then(|x| x.defi(voie)).and_then(|d| d.relique);
    let Some(pile) = relique.and_then(|r| lieux::pile_relique(r, c.saison)) else { return };
    let place = h.entity(entite).or(Some(joueur.entity())).and_then(|e| e.position(h));
    if let (Some(level), Some(p)) = (joueur.level(h), place) {
        let _ = level.spawn_item(h, p[0], p[1] + 0.3, p[2], pile, 10);
    }
}

/// Clic droit avec l'objet d'un défi (`Sorte::Utiliser`) : vrai s'il a servi.
pub fn clic_objet(h: &mut dyn ServerHost, joueur: PlayerRef, main: Hand, pile: &ItemStack) -> bool {
    let Some(m) = monde() else { return false };
    if joueur.is_spectator(h).unwrap_or(false) {
        return false;
    }
    let uuid = joueur.uuid();
    for c in m.en_jeu.iter().filter(|c| c.ouverte()) {
        let Some(carte) = c.carte() else { continue };
        let Some(suivi) = joueur_connu(uuid).and_then(|j| j.suivi(&c.id).cloned()).filter(|s| !s.conjuree) else { continue };
        for voie in Voie::TOUTES {
            let Some(defi) = carte.defi(voie) else { continue };
            let Sorte::Utiliser(id, ou, consomme) = defi.sorte else { continue };
            if !lieux::objet_vaut(h, pile, id, c.saison) {
                continue;
            }
            // Une même relique peut servir deux voies (la jarre) : la première encore ouverte compte.
            let progres = if carte.genre == Genre::Corps { suivi.progres } else { c.progres };
            if progres.voies[voie.index()] {
                continue;
            }
            if !bien_place(h, joueur, c, voie, ou) {
                eau::dire(h, joueur, cle_mauvais_endroit(ou), vec![]);
                return true;
            }
            if consomme && !joueur.is_creative(h).unwrap_or(false) {
                let _ = LivingRef::new(joueur.entity()).set_hand_item(h, main, pile.clone().shrink(1));
            }
            eau::son(h, joueur, "minecraft:block.amethyst_block.chime");
            avancer(h, joueur, &c.id, voie, 1);
            return true;
        }
    }
    false
}

fn cle_mauvais_endroit(ou: Ou) -> &'static str {
    match ou {
        Ou::Chez => "cartes_pas_chez_soi",
        _ => "cartes_pas_au_lieu",
    }
}

fn bien_place(h: &dyn Host, joueur: PlayerRef, c: &CarteEnJeu, voie: Voie, ou: Ou) -> bool {
    let Some(pos) = joueur.entity().block_position(h) else { return false };
    let surface = joueur.dimension(h).is_some_and(|d| d.to_string() == lieux::SURFACE);
    match ou {
        Ou::Partout => true,
        _ if !surface => false,
        Ou::Chez => maison(h, joueur).is_some_and(|m| geo::distance(m, pos) <= RAYON_DE_LA_MAISON),
        Ou::Biome(mot) => joueur.level(h).and_then(|l| l.biome_at(h, pos)).is_some_and(|b| b.contains(mot)),
        Ou::Lieu => {
            let deux = c.carte().and_then(|x| x.defi(voie)).is_some_and(Defi::deux_lieux);
            let d = if deux { lieux::pres_de_la_suite(h, joueur, &c.id, voie) } else { lieux::pres_du_lieu(h, joueur, &c.id, voie) };
            d.is_some_and(|d| d <= RAYON_DE_VISITE)
        }
    }
}

// ---------------------------------------------------------------- vue du client

/// Envoie au client ce que son carnet montre, quand cela change.
fn montrer(h: &mut dyn ServerHost, joueur: PlayerRef) {
    let uuid = joueur.uuid();
    let (Some(m), Some(j)) = (monde(), joueur_connu(uuid)) else { return };
    let boussole = retour_garanti(h, joueur);
    let chez = maison(h, joueur);
    let ici = joueur
        .dimension(h)
        .filter(|d| d.to_string() == lieux::SURFACE)
        .and_then(|_| joueur.entity().block_position(h));
    // L'horloge avance de 1 000 tics réels par heure du ciel : 50 s.
    let minutes = etat::monde().ciel_du_jour().duree() * 50.0 / 60.0;
    let hote: &dyn Host = h;
    // « Le bon cap » donne la distance exacte.
    let exacte = m.faveur("boncap").is_some();
    let lieu_vu = |c: &CarteEnJeu, voie: Voie, suivi: &regles::SuiviJoueur| {
        let suite = c.relique_sortie(voie, Some(suivi)) && suivi.visite[voie.index()] && c.lieu(voie, true).is_some();
        let (l, chez) = (c.lieu(voie, suite)?, chez?);
        let d = geo::distance(chez, l.pos);
        Some(LieuVu {
            id: l.id.clone(),
            construction: l.construction,
            direction: geo::direction(chez, l.pos),
            marche: (jours_de_marche(d, minutes) * 100.0).round() as u32,
            blocs: if exacte { d.round() as u32 } else { 0 },
            proche: ici.is_some_and(|p| geo::distance(p, l.pos) <= RAYON_D_APPROCHE),
            nuit: crate::jeu::voyage::nuit_au_lieu(hote, l),
        })
    };
    let mut cartes: Vec<CarteVue> = m
        .en_jeu
        .iter()
        .filter(|c| c.exposee)
        .filter_map(|c| {
            let suivi = j.suivis.iter().find(|s| s.id == c.id && s.saison == c.saison)?;
            let genre = c.genre()?;
            Some(CarteVue {
                id: c.id.clone(),
                debut: c.debut,
                fin: c.fin,
                conjurations: c.conjurations,
                commencee: c.commencee,
                conjuree: suivi.conjuree || c.levee(),
                atteint: if genre == Genre::Corps && c.en_cours() && !suivi.conjuree { atteint(uuid, &c.id) } else { None },
                doublee: m.faveur(&c.id) == Some(true),
                progres: if genre == Genre::Corps { suivi.progres } else { c.progres },
                lieux: Voie::TOUTES.map(|v| if boussole { lieu_vu(c, v, suivi) } else { None }),
            })
        })
        .collect();
    // Les cartes de la main la plus récente d'abord, dans l'ordre fléau, corps, domaine, faveur.
    let ordre = |id: &str| m.trouver(id).map(|c| (std::cmp::Reverse(c.saison), c.genre()));
    cartes.sort_by(|a, b| ordre(&a.id).cmp(&ordre(&b.id)));
    let vue = VueCartes { actif: true, boussole, cartes };
    let (vue_neuve, collection_neuve) = {
        let mut e = etat::verrou(&ENVOYE);
        let avant = e.get(&uuid);
        let neuf = (avant.is_none_or(|a| a.0 != vue), avant.is_none_or(|a| a.1 != j.collection));
        if neuf.0 || neuf.1 {
            e.insert(uuid, (vue.clone(), j.collection.clone()));
        }
        neuf
    };
    if vue_neuve {
        serveur::ecrire(h, &VUE_CARTES, Holder::Player(uuid), vue);
    }
    if collection_neuve {
        serveur::ecrire(h, &COLLECTION, Holder::Player(uuid), j.collection.clone());
    }
}

/// Un joueur arrive : sur un serveur aux cartes coupées, la main gardée de sa dernière partie s'efface.
pub fn arrivee(h: &mut dyn ServerHost, uuid: u128) {
    if !etat::reglages().modules.cartes_des_saisons()
        && VUE_CARTES.presente(h.attachments(), Holder::Player(uuid)).is_ok_and(|v| v.is_some_and(|v| v.actif))
    {
        serveur::ecrire(h, &VUE_CARTES, Holder::Player(uuid), VueCartes::default());
    }
}

// ---------------------------------------------------------------- client

static CLIENT: LazyLock<RwLock<Arc<(VueCartes, Collection)>>> = LazyLock::new(|| RwLock::new(Arc::default()));

/// Deux fois par seconde, au tic client : la main et la collection reçues du serveur, pour les hooks
/// de dessin.
pub fn tic_client(h: &mut dyn ClientHost) {
    static TICS: AtomicU32 = AtomicU32::new(0);
    // Sans regarder la configuration d'ici : ce sont les cartes du serveur (`VueCartes::actif`).
    if !TICS.fetch_add(1, Ordering::Relaxed).is_multiple_of(10) {
        return;
    }
    let Some(j) = h.local_player() else { return };
    let holder = Holder::Player(j.uuid());
    let store = h.attachments();
    let vue = VUE_CARTES.key().get_existing(store, holder).ok().flatten().unwrap_or_default();
    let collection = COLLECTION.key().get_existing(store, holder).ok().flatten().unwrap_or_default();
    let avant = vue_client();
    if avant.0 != vue || avant.1 != collection {
        *CLIENT.write().unwrap_or_else(|e| e.into_inner()) = Arc::new((vue, collection));
    }
}

/// Ce que le client sait des cartes.
pub(crate) fn vue_client() -> Arc<(VueCartes, Collection)> {
    lire_verrou(&CLIENT)
}

/// Côté client : l'effet de cette carte court-il pour le joueur de la fenêtre ?
pub fn active_client(id: &str) -> bool {
    vue_client().0.active(id)
}

pub fn oublier_client() {
    *CLIENT.write().unwrap_or_else(|e| e.into_inner()) = Arc::default();
}

// ---------------------------------------------------------------- oublis

/// Un joueur s'en va : son état est déjà écrit.
pub fn oublier(uuid: u128) {
    JOUEURS.write().unwrap_or_else(|e| e.into_inner()).remove(&uuid);
    etat::verrou(&ENVOYE).remove(&uuid);
    etat::verrou(&APPROCHES).retain(|(u, ..)| *u != uuid);
    etat::verrou(&BILANS).remove(&uuid);
    lieux::oublier(uuid);
}

/// Le joueur renaît : ses pièces jointes le suivent (`copy_on_death`), sa vue repart au client.
pub fn renaissance(uuid: u128) {
    etat::verrou(&ENVOYE).remove(&uuid);
}

pub fn oublier_le_monde() {
    ACTIF.store(false, Ordering::Relaxed);
    ILLISIBLE.store(false, Ordering::Relaxed);
    A_ECRIRE.store(false, Ordering::Relaxed);
    *MONDE.write().unwrap_or_else(|e| e.into_inner()) = None;
    JOUEURS.write().unwrap_or_else(|e| e.into_inner()).clear();
    etat::verrou(&ENVOYE).clear();
    etat::verrou(&APPROCHES).clear();
    etat::verrou(&BILANS).clear();
    *etat::verrou(&TIRAGE) = None;
    lieux::oublier_le_monde();
}

// ---------------------------------------------------------------- commandes

/// Une réponse courte à une commande d'essai.
fn reponse(cle: &str, args: Vec<Text>) -> Vec<Text> {
    vec![eau::message(cle, args)]
}

/// `/survie cartes` : la main en cours et les progrès du joueur ; pour un opérateur, les jours et les
/// positions des lieux.
pub fn lignes_etat(h: &dyn Host, joueur: Option<PlayerRef>, operateur: bool) -> Vec<Text> {
    let Some(m) = monde() else { return reponse("cmd_cartes_coupees", vec![]) };
    let mut lignes = Vec::new();
    let suivis = joueur.and_then(|j| joueur_connu(j.uuid()));
    let mut main: Vec<&CarteEnJeu> = m.en_jeu.iter().filter(|c| c.exposee || operateur).collect();
    main.sort_by_key(|c| (c.saison, c.genre()));
    if main.is_empty() {
        lignes.push(eau::message("cmd_cartes_aucune", vec![]));
    }
    for c in main {
        let (Some(carte), Some(genre)) = (c.carte(), c.genre()) else { continue };
        let suivi = suivis.as_ref().and_then(|j| j.suivi(&c.id));
        let conjuree = c.levee() || suivi.is_some_and(|s| s.conjuree);
        let etat = if conjuree {
            eau::message("cmd_cartes_conjuree", vec![])
        } else if c.commencee {
            let cle = if m.faveur(&c.id) == Some(true) { "cmd_cartes_doublee" } else { "cmd_cartes_en_cours" };
            eau::message(cle, vec![Text::literal((c.fin).to_string())])
        } else {
            eau::message("cmd_cartes_a_venir", vec![Text::literal((c.debut + 1).to_string())])
        };
        let genre_dit = eau::message(&format!("cartes_genre_{}", genre.cle()), vec![]);
        lignes.push(eau::message("cmd_cartes_ligne", vec![genre_dit, nom(&c.id), Text::literal(c.rang().chiffre()), etat]));
        let progres = if genre == Genre::Corps { suivi.map(|s| s.progres).unwrap_or_default() } else { c.progres };
        for voie in Voie::TOUTES {
            if let Some(d) = carte.defi(voie).filter(|_| !conjuree) {
                let n = |v: u32| Text::literal(v.to_string());
                let fait = n(progres.fait[voie.index()]);
                let args = vec![Text::literal(voie.cle().to_uppercase()), unite(d), fait, n(d.objectif(c.rang()))];
                lignes.push(eau::message("cmd_cartes_progres", args));
            }
        }
        if operateur && genre.mal() {
            let origine = joueur.and_then(|j| maison(h, j)).unwrap_or_default();
            lignes.extend(lignes_des_lieux(c, origine));
        }
    }
    if etat::verrou(&TIRAGE).is_some() {
        lignes.push(eau::message("cmd_cartes_tirage", vec![]));
    }
    lignes
}

/// L'unité d'un progrès, traduite : « soufre », « nuits ».
fn unite(d: &Defi) -> Text {
    eau::message(&format!("cartes_unite_{}", d.unite), vec![])
}

/// Les lieux d'une carte, pour un opérateur : nom, position, distance.
fn lignes_des_lieux(c: &CarteEnJeu, origine: [i32; 3]) -> Vec<Text> {
    let mut lignes = Vec::new();
    for voie in Voie::TOUTES {
        let Some(d) = c.carte().and_then(|x| x.defi(voie)) else { continue };
        for (but, suite) in [(d.but, false), (d.suite, true)] {
            let lettre = Text::literal(voie.cle().to_uppercase());
            match c.lieu(voie, suite) {
                Some(l) => {
                    let n = |v: i32| Text::literal(v.to_string());
                    let blocs = n(geo::distance(origine, l.pos).round() as i32);
                    lignes.push(eau::message(
                        "cmd_cartes_lieu",
                        vec![lettre, lieux::nom_du_lieu(&l.id, l.construction), n(l.pos[0]), n(l.pos[2]), blocs],
                    ));
                }
                None if but.a_chercher() => lignes.push(eau::message("cmd_cartes_sans_lieu", vec![lettre])),
                None if but == But::Aucun && suite => {}
                None => lignes.push(eau::message("cmd_cartes_libre", vec![lettre])),
            }
        }
    }
    lignes
}

/// `/survie cartes tirer` : une autre main pour la saison en cours, tout de suite.
pub fn commande_tirer(h: &dyn Host, joueur: Option<PlayerRef>) -> Vec<Text> {
    let Some(origine) = origine_d_essai(h, joueur) else { return reponse("cmd_cartes_coupees", vec![]) };
    let (jour, jps) = aujourd_hui();
    // L'heure du monde change la main à chaque demande.
    let paisible = h.level(lieux::SURFACE).is_some_and(|l| paisible(h, l));
    tirer_la_main(regles::saison_absolue(jour, jps), origine, etat::game_time().unsigned_abs().max(1), paisible);
    reponse("cmd_cartes_tire", vec![])
}

fn origine_d_essai(h: &dyn Host, joueur: Option<PlayerRef>) -> Option<[i32; 3]> {
    monde()?;
    match joueur {
        Some(j) => maison(h, j),
        None => h.level(lieux::SURFACE)?.respawn_data(h).map(|d| d.pos),
    }
}

/// `/survie cartes poser <id> [id] [id]` : ces cartes à la place de la main en cours, de n'importe
/// quelle saison.
pub fn commande_poser(h: &dyn Host, joueur: Option<PlayerRef>, ids: &[String]) -> Vec<Text> {
    let Some(origine) = origine_d_essai(h, joueur) else { return reponse("cmd_cartes_coupees", vec![]) };
    let (jour, jps) = aujourd_hui();
    let saison = regles::saison_absolue(jour, jps);
    let (m, suivis) = (monde(), joueur.and_then(|j| joueur_connu(j.uuid())));
    let mut places = Vec::new();
    for id in ids {
        match regles::carte(id) {
            // Reposée, elle resterait conjurée pour qui l'a levée.
            Some(_) if m.as_ref().is_some_and(|m| m.deja_conjuree(id, saison, suivis.as_deref())) => {
                return reponse("cmd_cartes_deja_conjuree", vec![nom(id)]);
            }
            Some(c) => places.push(vec![c]),
            None => return reponse("cmd_cartes_inconnue", vec![Text::literal(id.clone())]),
        }
    }
    *etat::verrou(&TIRAGE) = Some(Tirage::nouveau(Usage::Pose, saison, jps, origine, places));
    reponse("cmd_cartes_posees", vec![])
}

/// `/survie cartes commencer` : les effets de la main commencent aujourd'hui.
pub fn commande_commencer() -> Vec<Text> {
    // La main demandée n'est pas encore là : commencer celle qu'elle remplace n'aurait pas de sens.
    if etat::verrou(&TIRAGE).as_ref().is_some_and(Tirage::remplace_la_main) {
        return reponse("cmd_cartes_pas_encore", vec![]);
    }
    let (jour, _) = aujourd_hui();
    let n = modifier_monde(|m| {
        let mut n = 0;
        for c in m.en_jeu.iter_mut().filter(|c| c.exposee && !c.commencee) {
            c.debut = c.debut.min(jour);
            n += 1;
        }
        n
    });
    match n {
        None => reponse("cmd_cartes_coupees", vec![]),
        Some(0) => reponse("cmd_cartes_rien_a_commencer", vec![]),
        Some(n) => reponse("cmd_cartes_commencent", vec![Text::literal(n.to_string())]),
    }
}

/// `/survie cartes conjurer <id>` : la carte est conjurée, récompense comprise.
pub fn commande_conjurer(h: &mut dyn ServerHost, joueur: Option<PlayerRef>, id: &str) -> Vec<Text> {
    let Some(m) = monde() else { return reponse("cmd_cartes_coupees", vec![]) };
    if regles::carte(id).is_none() {
        return reponse("cmd_cartes_inconnue", vec![Text::literal(id.to_string())]);
    }
    if !m.trouver(id).is_some_and(CarteEnJeu::ouverte) {
        return reponse("cmd_cartes_pas_en_jeu", vec![nom(id)]);
    }
    conjurer(h, joueur, id);
    reponse("cmd_cartes_conjurer_fait", vec![nom(id)])
}

/// `/survie cartes lieu <id>` : les lieux de la carte en jeu, ou une recherche pour une autre.
pub fn commande_lieu(h: &dyn Host, joueur: Option<PlayerRef>, id: &str) -> Vec<Text> {
    let Some(origine) = origine_d_essai(h, joueur) else { return reponse("cmd_cartes_coupees", vec![]) };
    let Some(carte) = regles::carte(id) else { return reponse("cmd_cartes_inconnue", vec![Text::literal(id.to_string())]) };
    if let Some(c) = monde().as_ref().and_then(|m| m.trouver(id)) {
        return lignes_des_lieux(c, origine);
    }
    let (Some(j), true) = (joueur, carte.defis.is_some()) else { return reponse("cmd_cartes_pas_en_jeu", vec![nom(id)]) };
    let mut t = etat::verrou(&TIRAGE);
    if t.is_some() {
        return reponse("cmd_cartes_tirage", vec![]);
    }
    let (jour, jps) = aujourd_hui();
    *t = Some(Tirage::nouveau(Usage::Lieu(j.uuid()), regles::saison_absolue(jour, jps), jps, origine, vec![vec![carte]]));
    reponse("cmd_cartes_cherche", vec![nom(id)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domaine::cartes::{CARTES, Rang};

    #[test]
    fn des_cartes_chargees_en_plein_jour_refont_le_ciel() {
        let neuf = || etat::ContexteMonde { jour_meteo: 90, jour_du_ciel: 90, ..Default::default() };
        let mut m = neuf();
        refaire_le_jour(&mut m, false);
        assert_eq!((m.jour_meteo, m.jour_du_ciel), (i64::MIN, 90), "sans longue nuit, le ciel figé reste");
        let mut m = neuf();
        refaire_le_jour(&mut m, true);
        assert_eq!((m.jour_meteo, m.jour_du_ciel), (i64::MIN, i64::MIN));
    }

    fn lieu_factice() -> Lieu {
        Lieu { pos: [500, 0, 0], id: "minecraft:igloo".into(), construction: true }
    }

    fn places(ids: &[&[&str]]) -> Vec<Vec<&'static Carte>> {
        ids.iter().map(|p| p.iter().map(|id| regles::carte(id).unwrap()).collect()).collect()
    }

    /// Mène un tirage jusqu'au bout ; `trouve` dit si un but a un lieu.
    fn mener(mut t: Tirage, rang: Rang, trouve: impl Fn(usize) -> bool) -> (Vec<String>, usize) {
        let mut recherches = 0;
        for _ in 0..1000 {
            let r = t.pas(&|_| rang, &mut |_| {
                recherches += 1;
                Some(trouve(recherches).then(lieu_factice))
            });
            if r.is_none() {
                return (t.main.iter().map(|c| c.id.clone()).collect(), recherches);
            }
        }
        panic!("le tirage ne finit pas");
    }

    fn tirage(usage: Usage, p: &[&[&str]]) -> Tirage {
        Tirage::nouveau(usage, 3, 28, [0, 64, 0], places(p))
    }

    #[test]
    fn une_carte_sans_lieu_cede_sa_place() {
        // La grippe a deux lieux à chercher : aucun trouvé, la suivante prend sa place.
        let (main, _) = mener(tirage(Usage::Main, &[&["grippe", "engelures"], &["boissec"]]), Rang::I, |n| n > 2);
        assert_eq!(main, ["engelures", "boissec"]);
        // Un seul des deux suffit ; au rang III il faut les deux.
        let (main, _) = mener(tirage(Usage::Main, &[&["grippe", "engelures"]]), Rang::I, |n| n == 2);
        assert_eq!(main, ["grippe"]);
        let (main, _) = mener(tirage(Usage::Main, &[&["grippe", "engelures"]]), Rang::III, |n| n != 2);
        assert_eq!(main, ["engelures"]);
        // Rien nulle part : la place reste vide, la faveur vient quand même.
        let (main, _) = mener(tirage(Usage::Main, &[&["grippe"], &["boissec"]]), Rang::I, |_| false);
        assert_eq!(main, ["boissec"]);
        // Une carte dont une voie se fait partout ne dépend d'aucun lieu.
        let (main, _) = mener(tirage(Usage::Main, &[&["toux"]]), Rang::I, |_| false);
        assert_eq!(main, ["toux"]);
    }

    #[test]
    fn les_cartes_incompatibles_et_les_cartes_posees() {
        assert!(tirage(Usage::Main, &[]).remplace_la_main() && tirage(Usage::Pose, &[]).remplace_la_main());
        assert!(!tirage(Usage::Lieu(1), &[]).remplace_la_main());
        let (main, _) = mener(tirage(Usage::Main, &[&["gel"], &["engelures", "scorbut"]]), Rang::I, |_| true);
        assert_eq!(main, ["gel", "scorbut"]);
        // Un opérateur pose ce qu'il veut, même sans lieu.
        let (main, _) = mener(tirage(Usage::Pose, &[&["gel"], &["engelures"]]), Rang::I, |_| false);
        assert_eq!(main, ["gel", "engelures"]);
        // Deux lieux par voie pour les mauvais rêves : l'épave, puis le temple.
        let (_, n) = mener(tirage(Usage::Main, &[&["reves"]]), Rang::I, |_| true);
        assert_eq!(n, 2);
    }

    /// Un risque s'évite : son déclencheur ne peut pas être une date.
    #[test]
    fn l_annonce_dit_un_risque_ou_un_mal_qui_vaut_pour_tous() {
        let t = crate::jeu::langue::essais::table("fr_fr");
        for c in CARTES.iter().filter(|c| matches!(c.genre, Genre::Corps | Genre::Domaine)) {
            let quand = &t[&format!("carte.realistic_survival.{}.declencheur", c.id)];
            let date = ["Dès ", "Entre ", "Trois dates", "Du soir "].iter().any(|d| quand.starts_with(d));
            assert_eq!(c.annonce(), if date { regles::Annonce::PourTous } else { regles::Annonce::Risque }, "{} : {quand}", c.id);
        }
        assert_eq!((regles::carte("gel").unwrap().annonce(), regles::carte("boissec").unwrap().annonce()), (regles::Annonce::Fleau, regles::Annonce::Faveur));
    }

    #[test]
    fn chaque_cle_des_cartes_a_son_texte() {
        for langue in ["fr_fr", "en_us"] {
            let t = crate::jeu::langue::essais::table(langue);
            for c in &CARTES {
                let mut champs = vec!["nom", "effet"];
                champs.extend(if c.genre.mal() {
                    &["declencheur", "parade", "lien", "defi", "voie_a", "voie_b"][..]
                } else {
                    &["doublee"][..]
                });
                for champ in champs {
                    let cle = format!("carte.realistic_survival.{}.{champ}", c.id);
                    assert!(t.get(&cle).is_some_and(|s| !s.is_empty()), "{langue} : {cle}");
                }
                for d in c.defis.iter().flatten() {
                    let cle = format!("message.realistic_survival.cartes_unite_{}", d.unite);
                    assert!(t.contains_key(&cle), "{langue} : {cle}");
                }
                assert!(t.contains_key(&format!("message.realistic_survival.cartes_genre_{}", c.genre.cle())));
            }
            for (cle, n) in [("cartes_risque", 3), ("cartes_est_la", 2), ("cartes_commence", 2), ("cartes_commence_faveur", 2)] {
                let s = &t[&format!("message.realistic_survival.{cle}")];
                assert_eq!(s.matches("%").count(), n, "{langue} : {cle}");
            }
            for code in [include_str!("cartes.rs"), include_str!("cartes_depots.rs"), include_str!("lieux.rs")] {
                let code = code.split("#[cfg(test)]").next().unwrap_or_default();
                for s in code.split('"').skip(1).step_by(2) {
                    let cle = (s.starts_with("cartes_") || s.starts_with("cmd_cartes_"))
                        && s.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                        && !s.ends_with('_');
                    assert!(!cle || t.contains_key(&format!("message.realistic_survival.{s}")), "{langue} : {s}");
                }
            }
        }
    }

    #[test]
    fn sans_monde_charge_rien_n_agit() {
        assert!(!active("grippe") && !active_pour(1, "grippe"));
        assert_eq!((force("grippe"), faveur("boissec"), lieu("grippe", Voie::A)), (1.0, None, None));
        assert!(!active_client("grippe"));
    }
}
