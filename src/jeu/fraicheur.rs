//! La fraîcheur des vivres en jeu (§10 C, lot E du 15/12/2026, revu après les trois revues). Les
//! règles sont dans `domaine::conservation` ; ici, la marque posée sur l'objet et les moments où on
//! la relit.
//!
//! Un aliment porte dans `minecraft:custom_data` son âge effectif (jours à vitesse 1), la date où il
//! a été vu (`vu`, tics du calendrier : une nuit dormie compte, A6), la température d'alors (`t`) et
//! ses heures passées sous 0 °C dans un conteneur (`gel`, A5 ; 6 heures ou plus : congelé), et
//! ses heures de dégel (`degel`, règles du 17/12/2026). Quand on le revoit, le temps passé
//! compte à la plus basse des deux températures, celle d'alors et celle de maintenant (E16) :
//! - dans l'inventaire du joueur, une fois par minute, à la température du joueur ; les deux mains
//!   ne le sont que rarement (l'objet tenu ne doit pas sauter à chaque minute, `tenu_a_reecrire`),
//!   et un aliment sans marque y est marqué une fois (F6) ;
//! - à la fermeture d'un conteneur, ce que le joueur en a sorti, mains comprises, une fois ;
//! - dans un coffre, un tonneau du jeu, un four… à son ouverture et à sa fermeture, à la
//!   température du lieu ;
//! - à la bouchée, pour savoir s'il est avarié ;
//! - au ramassage, un aliment sans marque est marqué frais (F6).
//!
//! Empilement (retour du 21/12/2026) : deux piles d'un même aliment ne s'empilent que si leurs marques
//! sont identiques, donc seulement si elles ont la même filiation (`Filiation` : le jour de prise, le
//! chemin des régimes de conservation traversés depuis, en conteneur ou non) et des âges voisins
//! (`se_reunissent` : un jour et demi d'écart au plus, jamais une bonne avec une avariée). Les piles d'un même
//! groupe prennent l'âge de la plus vieille, la durée de conservation la plus courte. Une pile qui
//! passe du sac à un conteneur d'un autre régime (un frigo), ou l'inverse, ouvre une branche et ne
//! rejoint plus ses sœurs ; un coffre à la température du sac ne sépare rien. Au
//! ramassage, l'aliment prend la marque de la pile du sac de même filiation et s'y empile aussitôt.
//! La passe de la minute ne réécrit que rarement les deux mains (`tenu_a_reecrire`) : leur pile ne se réunit qu'une fois rangée dans le sac.
//!
//! À la connexion, la date de chaque aliment du joueur repart de maintenant : un inventaire hors
//! ligne ne vieillit pas (S5). Module coupé, les dates avancent sans que rien vieillisse (F8).
//!
//! Un aliment congelé porte le reflet d'un objet enchanté (`minecraft:enchantment_glint_override`)
//! et une ligne « Congelé » dans son infobulle ; il ne se mange pas (`refuse_de_manger`). Quand on
//! ouvre un conteneur, son titre dit sa température (`montrer_temperature`, `titre_du_conteneur`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

use mod_api::{
    Compound, Host, HostTransaction, ItemEntityRef, ItemPlace, ItemResource, ItemStack, LevelRef, PlayerRef, ServerHost,
    Tag, Text,
};

use crate::domaine::conservation::{
    self, ECART_REECRITURE, Filiation, Lieu, Vieilli, comestible, gele, heures_lues, jours_affiches, jours_restants,
    par_ages_voisins, plus_vieux, se_reunissent, temperature_du_passage, vieillir,
};
use crate::jeu::eau::{composant, donnees_changees};
use crate::jeu::etat::{self, EtatJoueur, JOUEUR};
use crate::jeu::fours;
use crate::jeu::serveur::{self, journal_une_fois, lire};

/// Clé de la marque dans les données de l'objet.
const CLE: &str = "realistic_survival:frais";
/// Les emplacements du sac et de la barre.
pub const SAC: std::ops::Range<i32> = 0..36;
/// La main gauche.
pub const MAIN_GAUCHE: i32 = -106;
/// Une passe par minute dans l'inventaire de chaque joueur.
pub const PERIODE: i64 = 1200;
/// Emplacements d'un conteneur regardés à chaque passe (un mod peut en offrir des milliers) : la
/// fenêtre tourne d'une passe à l'autre (S8).
const EMPLACEMENTS_MAX: usize = 256;
/// Un conteneur revu moins de 30 s après sa dernière passe n'est pas revieilli (S11).
const REVU_APRES: i64 = 600;
const CONTENEURS_RETENUS: usize = 4096;

static PASSES: AtomicUsize = AtomicUsize::new(0);
/// Le tic de la dernière passe de chaque conteneur, par niveau et position.
type Vus = HashMap<(LevelRef, [i32; 3]), i64>;
static VUS: LazyLock<Mutex<Vus>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Le module conservation est-il allumé ?
pub fn module_actif() -> bool {
    etat::reglages().modules.conservation
}

/// La marque d'un aliment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marque {
    pub age: f32,
    pub vu: i64,
    /// La température notée au dernier passage.
    pub t: Option<f32>,
    /// Heures cumulées sous 0 °C dans un conteneur.
    pub gel: f32,
    /// Heures de dégel d'un aliment congelé (absentes des marques d'avant le 17/12/2026 : 0).
    pub degel: f32,
    /// D'où vient la pile (jour de marque, régimes traversés) : seules les piles de même filiation
    /// s'empilent (retour du 21/12/2026). Absente des marques d'avant : le jour de `vu`.
    pub filiation: Filiation,
    /// Tout juste sorti d'un frigo, ou d'un conteneur d'un autre régime : la branche et la température qu'il y avait,
    /// et la date de la sortie (celle de la marque avance à chaque passe).
    /// Rangé au même froid dans la minute, il les reprend (`retour_au_meme_lieu`).
    pub sortie: Option<(i32, f32, i64)>,
}

impl Marque {
    /// Une marque neuve : frais, vu `maintenant`, sans température notée.
    pub fn fraiche(maintenant: i64) -> Marque {
        Marque { age: 0.0, vu: maintenant, t: None, gel: 0.0, degel: 0.0, filiation: Filiation::du_jour(maintenant), sortie: None }
    }

    /// L'état de l'aliment que dit la marque.
    pub fn etat(&self) -> Vieilli {
        Vieilli { age: self.age, gel: self.gel, degel: self.degel }
    }

    /// La marque d'après un passage, vu `maintenant` à `t` °C.
    pub fn apres(v: Vieilli, filiation: Filiation, maintenant: i64, t: Option<f32>) -> Marque {
        Marque { age: v.age, vu: maintenant, t, gel: v.gel, degel: v.degel, filiation, sortie: None }
    }
}

fn nombre(m: &Compound, cle: &str) -> Option<f32> {
    match m.get(&cle.into()) {
        Some(Tag::Float(b)) => Some(f32::from_bits(*b)),
        Some(Tag::Double(b)) => Some(f64::from_bits(*b) as f32),
        // Une marque écrite à la main (`/give`) peut porter des entiers.
        Some(Tag::Int(v)) => Some(*v as f32),
        Some(Tag::Long(v)) => Some(*v as f32),
        Some(Tag::Short(v)) => Some(*v as f32),
        Some(Tag::Byte(v)) => Some(*v as f32),
        _ => None,
    }
    .filter(|v| v.is_finite())
}

/// La marque lue sur l'objet, s'il en porte une.
pub fn lu(stack: &ItemStack) -> Option<Marque> {
    let Some(Tag::Compound(d)) = composant(stack, "minecraft:custom_data") else { return None };
    let Some(Tag::Compound(m)) = d.get(&CLE.into()) else { return None };
    marque_lue(m)
}

/// La version des marques depuis les règles du froid (17/12/2026). Avant, `gel` ne retombait jamais :
/// un aliment passé 6 heures dans un coffre froid gardait `gel` à 6 ou plus une fois revenu au
/// chaud, et se mangeait.
const VERSION: i32 = 2;

/// La marque lue dans ses données ; `None` sans date. Les heures absentes (marque d'avant le dégel),
/// illisibles ou démesurées sont ramenées à une valeur sûre. Une marque d'avant la version 2 dont
/// `gel` dit « gelé » ne l'est restée que si sa température notée est sous 0 °C : sinon l'aliment
/// était revenu au chaud, il n'est pas congelé (rien ne se perd au chargement d'un vieux monde).
fn marque_lue(m: &Compound) -> Option<Marque> {
    let vu = match m.get(&"vu".into()) {
        Some(Tag::Long(v)) => *v,
        Some(Tag::Int(v)) => *v as i64,
        _ => return None,
    };
    let t = nombre(m, "t");
    let mut gel = heures_lues(nombre(m, "gel").unwrap_or(0.0));
    let version = match m.get(&"v".into()) {
        Some(Tag::Int(v)) => *v,
        _ => 1,
    };
    if version < VERSION && gele(gel) && !t.is_some_and(conservation::froid) {
        gel = 0.0;
    }
    Some(Marque {
        age: conservation::age_lu(nombre(m, "age").unwrap_or(0.0)),
        vu,
        t,
        gel,
        degel: conservation::degel_lu(nombre(m, "degel").unwrap_or(0.0)),
        filiation: Filiation {
            lot: match m.get(&"lot".into()) {
                Some(Tag::Long(v)) => *v,
                Some(Tag::Int(v)) => i64::from(*v),
                _ => Filiation::de_naissance(vu, nombre(m, "age").unwrap_or(0.0)).lot,
            },
            branche: match m.get(&"br".into()) {
                Some(Tag::Int(v)) => *v,
                _ => 0,
            },
            conteneur: matches!(m.get(&"cont".into()), Some(Tag::Byte(b)) if *b != 0),
        },
        sortie: match (m.get(&"av".into()), nombre(m, "tav"), m.get(&"vav".into())) {
            (Some(Tag::Int(b)), Some(t), Some(Tag::Long(quand))) => Some((*b, t, *quand)),
            _ => None,
        },
    })
}

/// Les données d'une marque, telles qu'on les écrit sur l'objet.
fn donnees_de(m: &Marque) -> Compound {
    let mut c = Compound::new();
    c.insert("v".into(), Tag::Int(VERSION));
    c.insert("age".into(), Tag::Float(conservation::age_lu(m.age).to_bits()));
    c.insert("vu".into(), Tag::Long(m.vu));
    c.insert("lot".into(), Tag::Long(m.filiation.lot));
    if m.filiation.branche != 0 {
        c.insert("br".into(), Tag::Int(m.filiation.branche));
    }
    if m.filiation.conteneur {
        c.insert("cont".into(), Tag::Byte(1));
    }
    if let Some(t) = m.t.filter(|t| t.is_finite()) {
        c.insert("t".into(), Tag::Float(t.to_bits()));
    }
    if let Some((branche, t, quand)) = m.sortie.filter(|s| s.1.is_finite()) {
        c.insert("av".into(), Tag::Int(branche));
        c.insert("tav".into(), Tag::Float(t.to_bits()));
        c.insert("vav".into(), Tag::Long(quand));
    }
    let gel = heures_lues(m.gel);
    if gel > 0.0 {
        c.insert("gel".into(), Tag::Float(gel.to_bits()));
    }
    let degel = conservation::degel_lu(m.degel);
    if degel > 0.0 {
        c.insert("degel".into(), Tag::Float(degel.to_bits()));
    }
    c
}

/// Le composant du jeu qui donne (ou retire) le reflet d'un objet enchanté.
const REFLET: &str = "minecraft:enchantment_glint_override";

/// L'objet porte-t-il le reflet que le mod lui donne quand il est congelé ?
fn a_le_reflet(stack: &ItemStack) -> bool {
    matches!(composant(stack, REFLET), Some(Tag::Byte(b)) if *b != 0)
}

/// Les composants d'un objet avec ou sans le reflet, les autres gardés. Sans reflet, le composant
/// est ôté (et non mis à faux), pour qu'un aliment décongelé s'empile avec un frais. `None` : rien
/// à changer.
fn patch_avec_reflet(patch: &Compound, reflet: bool) -> Option<Compound> {
    let actuel = patch.get(&REFLET.into());
    let retrait = format!("!{REFLET}");
    let deja = if reflet {
        matches!(actuel, Some(Tag::Byte(1))) && !patch.contains_key(&retrait.as_str().into())
    } else {
        actuel.is_none()
    };
    if deja {
        return None;
    }
    let mut p = patch.clone();
    if reflet {
        // Un retrait du reflet laissé par une commande ou un autre mod l'emporterait.
        p.remove(&retrait.as_str().into());
        p.insert(REFLET.into(), Tag::Byte(1));
    } else {
        p.remove(&REFLET.into());
    }
    Some(p)
}

/// L'objet portant cette marque, et le reflet d'un objet enchanté s'il est congelé (module allumé ;
/// coupé, le reflet part : rien ne dirait pourquoi l'aliment brille).
pub fn marque(stack: &ItemStack, m: &Marque) -> Option<ItemStack> {
    let mut s = donnees_changees(stack, |d| {
        // « Le bon sel » (cartes de l'automne) : noté à la première marque.
        crate::jeu::cartes_automne::saler(stack, d);
        d.insert(CLE.into(), Tag::Compound(donnees_de(m)));
    })?;
    let patch = s.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
    if let Some(p) = patch_avec_reflet(&patch, gele(m.gel) && module_actif()) {
        s.set_components(p).ok()?;
    }
    Some(s)
}

/// L'objet sans sa marque ni son reflet, tel que le jeu le cuit : ses données vides partent aussi, sinon
/// il ne s'empilerait plus.
pub fn sans_marque(stack: &ItemStack) -> Option<ItemStack> {
    const DONNEES: &str = "minecraft:custom_data";
    let mut p = stack.components().map(|c| c.as_nbt().clone()).unwrap_or_default();
    p.remove(&REFLET.into());
    if let Some(Tag::Compound(d)) = p.get(&DONNEES.into()) {
        let mut d = d.clone();
        d.remove(&CLE.into());
        crate::jeu::cartes_automne::dessaler(&mut d);
        if d.is_empty() {
            p.remove(&DONNEES.into());
        } else {
            p.insert(DONNEES.into(), Tag::Compound(d));
        }
    }
    let mut s = stack.clone();
    s.set_components(p).ok()?;
    Some(s)
}

/// La température que voit le joueur : la pièce où il est, sinon dehors (`None` : inconnue). La
/// seule lecture de cette température pour la fraîcheur (F14).
pub fn temperature_de(e: &EtatJoueur) -> Option<f32> {
    let t = if e.t_interieur.is_finite() { e.t_interieur } else { e.t_amb };
    t.is_finite().then_some(t)
}

pub fn temperature_du_joueur(host: &mut dyn ServerHost, uuid: u128) -> Option<f32> {
    lire(host, &JOUEUR, mod_api::Holder::Player(uuid)).and_then(|e| temperature_de(&e))
}

/// Ce que devient l'aliment `maintenant`, vu en `lieu` (sa température, conteneur ou non, feu
/// proche). `None` pour un objet qui ne s'abîme pas. Sans marque, il est frais.
fn passe(host: &dyn Host, stack: &ItemStack, maintenant: i64, lieu: Lieu) -> Option<Vieilli> {
    let id = stack.item().id(host);
    let m = lu(stack).unwrap_or(Marque::fraiche(maintenant));
    let lieu = Lieu { t: temperature_du_passage(m.t, lieu.t), ..lieu };
    let apres = vieillir(&id, m.etat(), maintenant.saturating_sub(m.vu), lieu)?;
    // « Les mouches », des deux côtés : l'infobulle dit le même âge que le serveur.
    let apres = crate::jeu::cartes_ete::avec_les_mouches(&id, m.etat(), m.vu, maintenant, apres, lieu);
    // « Le bon sel » : ce qui est salé, séché ou fumé cette saison vieillit moins vite.
    Some(crate::jeu::cartes_automne::ralentir(stack, m.age, apres))
}

/// L'âge de l'aliment tenu, maintenant, à la température `t` du joueur ; 0 sans calendrier.
pub fn age_actuel(host: &dyn Host, stack: &ItemStack, t: f32) -> f32 {
    etat::calendrier().and_then(|c| passe(host, stack, c, Lieu::inventaire(t))).map_or(0.0, |v| v.age)
}

/// L'aliment est-il avarié maintenant ? Faux si le module est coupé.
pub fn avarie(host: &dyn Host, stack: &ItemStack, t: f32) -> bool {
    module_actif() && conservation::avarie(&stack.item().id(host), age_actuel(host, stack, t))
}

/// L'objet rendu par un bloc de réserve, marqué de cet âge (A8 : l'âge du plus vieux morceau).
/// Sans module, sans calendrier ou pour un objet qui ne s'abîme pas : l'objet tel quel.
pub fn avec_age(host: &dyn Host, stack: ItemStack, age: f32) -> ItemStack {
    let Some(maintenant) = etat::calendrier() else { return stack };
    if !module_actif() || conservation::duree(&stack.item().id(host)).is_none() {
        return stack;
    }
    let filiation = Filiation::de_naissance(maintenant, age);
    marque(&stack, &Marque { age, filiation, ..Marque::fraiche(maintenant) }).unwrap_or(stack)
}

/// L'aliment est-il congelé, d'après sa marque et son reflet, que seul le serveur pose (et ôte
/// module coupé) ? Il ne se mange pas avant d'avoir dégelé (règles du 17/12/2026). Ne lit que
/// l'objet, pas les réglages, qu'un serveur dédié et son client lisent chacun chez soi : le client
/// et le serveur répondent pareil.
pub fn congele(stack: &ItemStack) -> bool {
    a_le_reflet(stack) && lu(stack).is_some_and(|m| gele(m.gel))
}

/// `living_entity_use_item_start` : un aliment congelé ne se mange pas. Le serveur le dit au
/// joueur ; le client refuse de même, pour ne pas montrer une bouchée que le serveur refuse.
pub fn refuse_de_manger(host: mod_api::HostSide, entite: Option<i32>, stack: &ItemStack) -> bool {
    if entite.is_some() || !congele(stack) {
        return false;
    }
    if let mod_api::HostSide::Server(h) = host
        && let Some(j) = h.players().acting_player()
    {
        crate::jeu::eau::dire(h, j, "aliment_congele", vec![]);
    }
    true
}

/// Les aliments de ces emplacements vieillis jusqu'à `maintenant` à `t` °C, puis réécrits (seulement
/// si leur âge a bougé d'au moins 0,01 jour, S11, ou s'il faut aligner des piles pour qu'elles
/// s'empilent). Les piles d'un même aliment de même filiation (prises le même jour, même chemin
/// depuis) prennent l'âge de la plus vieille : la durée de conservation la plus courte. Une pile qui
/// passe de l'inventaire à un conteneur (ou l'inverse) d'un autre régime de conservation (le froid d'un
/// frigo) ouvre une branche et ne rejoint plus ses sœurs. Module coupé (`actif` faux) : seule leur date avance
/// (F8). Rend les emplacements réécrits.
fn mettre_a_jour(
    host: &mut dyn ServerHost,
    places: &[ItemPlace],
    maintenant: i64,
    lieu: Lieu,
    t_joueur: Option<f32>,
    actif: bool,
) -> Vec<usize> {
    // (indice, identifiant, objet, marque d'avant, âge et gel d'après, filiation d'après)
    type Vivre = (usize, String, ItemStack, Option<Marque>, Vieilli, Filiation);
    let mut vivres: Vec<Vivre> = Vec::new();
    for (i, place) in places.iter().enumerate() {
        let Some(s) = place.stack(host) else { continue };
        let id = s.item().id(host).to_string();
        if let Some(v) = passe(host, &s, maintenant, lieu) {
            let avant = lu(&s);
            let filiation = match avant {
                Some(m) => retour_au_meme_lieu(&id, &m, lieu, maintenant)
                    .unwrap_or_else(|| filiation_apres(&id, &m, lieu, t_joueur)),
                // Sans marque (sorti du four, donné) : comme s'il venait du joueur.
                None => filiation_apres(&id, &Marque::fraiche(maintenant), lieu, t_joueur),
            };
            vivres.push((i, id, s, avant, v, filiation));
        }
    }
    // Les piles se rapprochent par sorte et par filiation, les congelées à part : un aliment congelé
    // garde son âge.
    let mut groupes: Vec<(&str, bool, Filiation)> = vivres.iter().map(|v| (v.1.as_str(), v.4.congele(), v.5)).collect();
    groupes.sort_unstable();
    groupes.dedup();
    // Les congelées gardent chacune son âge ; les autres se partagent encore par âges voisins.
    let mut lots: Vec<(&str, bool, Filiation, Vec<&Vivre>)> = Vec::new();
    for (id, congele, filiation) in groupes {
        let du_groupe: Vec<&Vivre> =
            vivres.iter().filter(|v| v.1 == id && v.4.congele() == congele && v.5 == filiation).collect();
        if congele {
            lots.push((id, congele, filiation, du_groupe));
            continue;
        }
        let ages: Vec<f32> = du_groupe.iter().map(|v| v.4.age).collect();
        for g in par_ages_voisins(id, &ages) {
            lots.push((id, congele, filiation, g.into_iter().map(|i| du_groupe[i]).collect()));
        }
    }
    let mut nouveaux: Vec<(usize, ItemStack)> = Vec::new();
    for (id, congele, filiation, du_groupe) in lots {
        let ages: Vec<f32> = du_groupe.iter().map(|v| v.4.age).collect();
        // Non congelées, les piles d'un groupe prennent l'âge de la plus vieille et le gel le plus
        // avancé, pour que leurs marques soient identiques.
        let (age_commun, gel_commun, degel_commun) = (
            plus_vieux(&ages),
            du_groupe.iter().map(|v| v.4.gel).fold(0.0, f32::max),
            du_groupe.iter().map(|v| v.4.degel).fold(0.0, f32::max),
        );
        let vieilli_de = |v: &Vivre| {
            if congele { v.4 } else { Vieilli { age: age_commun, gel: gel_commun, degel: degel_commun } }
        };
        // Des piles de même groupe aux marques différentes ne s'empilent pas : on les aligne. Les
        // congelées d'âge différent restent à part ; celles d'un même âge s'alignent.
        let aligner = actif
            && if congele {
                congeles_a_aligner(&du_groupe.iter().map(|v| (v.3, v.4)).collect::<Vec<_>>())
            } else {
                marques_a_aligner(&du_groupe.iter().map(|v| v.3).collect::<Vec<_>>())
            };
        // La sortie d'un frigo reste notée si tout le groupe a la même : ses marques restent identiques.
        let sortie_de = |v: &Vivre| v.3.and_then(|m| sortie_apres(&m, filiation, lieu, maintenant));
        let sortie = du_groupe.first().and_then(|v| sortie_de(v)).filter(|s| du_groupe.iter().all(|v| sortie_de(v) == Some(*s)));
        for v in du_groupe {
            let vieilli = vieilli_de(v);
            let nouvelle = match (actif, v.3) {
                // Module coupé : la date avance, et le reflet résiduel part même si `m.vu == maintenant` (FROID-m3).
                (false, Some(m)) if m.vu != maintenant || a_le_reflet(&v.2) => Marque { vu: maintenant, ..m },
                (false, _) => continue,
                (true, Some(m))
                    if !aligner
                        && m.filiation == filiation
                        && !sans_lot(&v.2)
                        && !a_reecrire(id, &m, &vieilli, lieu.t, a_le_reflet(&v.2), true) =>
                {
                    continue;
                }
                (true, _) => Marque { sortie, ..Marque::apres(vieilli, filiation, maintenant, Some(lieu.t)) },
            };
            if let Some(n) = marque(&v.2, &nouvelle) {
                nouveaux.push((v.0, n));
            }
        }
    }
    let mut ecrits = Vec::new();
    for (i, n) in nouveaux {
        if crate::jeu::eau::remplacer(host, &places[i], n) {
            ecrits.push(i);
        }
    }
    ecrits
}

/// La filiation d'une pile marquée après une passe en `lieu` : un changement entre l'inventaire et un
/// conteneur ouvre une branche si le régime de conservation de l'aliment n'est plus le même.
/// Un aliment qui vient du joueur se compare à `t_joueur`, la température qu'a maintenant le joueur qui
/// ouvre le conteneur : celle de sa marque peut manquer (ramassé, tenu en main), ou dater d'avant qu'il
/// ne rentre chez lui (revue de l'alpha.3, constat 2). Un aliment sorti d'un conteneur se compare à la
/// température notée là-bas. Ranger au frigo compte toujours : on entre dans une chambre froide, et le
/// joueur y a la même température que le coffre.
fn filiation_apres(id: &str, m: &Marque, lieu: Lieu, t_joueur: Option<f32>) -> Filiation {
    let avant = if m.filiation.conteneur { m.t } else { t_joueur.or(m.t) };
    // Déjà passé par un autre régime et resté au froid de ce frigo : le reposer n'ouvre rien de plus,
    // sinon chaque aller-retour de l'hiver séparerait les piles.
    let reste_au_frais = m.filiation.branche != 0
        && [m.t, avant].iter().all(|a| meme_regime(id, gele(m.gel), *a, lieu.t));
    let change = lieu.conteneur != m.filiation.conteneur
        && ((lieu.conteneur && au_frais(lieu.t) && !reste_au_frais)
            || avant.is_some_and(|a| !meme_regime(id, gele(m.gel), Some(a), lieu.t) && !a_un_cheveu(a, lieu.t)));
    m.filiation.apres_passage(lieu.conteneur, change.then(|| conservation::regime(lieu.t))).selon_la_chaleur(lieu.t)
}

/// Un aliment sorti d'un conteneur et rangé dans la minute au même régime reprend la filiation qu'il y
/// avait : rouvrir un frigo pour y reposer un reste ne sépare pas les piles.
fn retour_au_meme_lieu(id: &str, m: &Marque, lieu: Lieu, maintenant: i64) -> Option<Filiation> {
    let (branche, t, _) = m.sortie.filter(|s| recente(s.2, maintenant))?;
    (lieu.conteneur && !m.filiation.conteneur && meme_regime(id, gele(m.gel), Some(t), lieu.t))
        .then_some(Filiation { branche, conteneur: true, ..m.filiation })
}

/// Une sortie de moins d'une minute.
fn recente(quand: i64, maintenant: i64) -> bool {
    (0..=PERIODE).contains(&maintenant.saturating_sub(quand))
}

/// La sortie que note un aliment revu en `lieu`, sa filiation réglée : celle d'à présent s'il vient de
/// quitter un frigo ou un autre régime, sinon celle qu'il portait tant qu'elle est récente. Dans un
/// conteneur, aucune.
fn sortie_apres(m: &Marque, filiation: Filiation, lieu: Lieu, maintenant: i64) -> Option<(i32, f32, i64)> {
    if lieu.conteneur {
        None
    } else if m.filiation.conteneur {
        let ouverte = filiation.branche != m.filiation.branche;
        m.t.filter(|t| ouverte || au_frais(*t)).map(|t| (m.filiation.branche, t, maintenant))
    } else {
        m.sortie.filter(|s| recente(s.2, maintenant))
    }
}

/// L'aliment de marque `m` revu dans l'inventaire : son temps passé compte, puis sa filiation se règle
/// sur la température notée avant qu'elle ne change.
fn revoir(host: &dyn Host, stack: &ItemStack, m: &Marque, maintenant: i64, lieu: Lieu) -> Option<Marque> {
    let v = passe(host, stack, maintenant, lieu)?;
    let filiation = filiation_apres(&stack.item().id(host), m, lieu, None);
    let sortie = sortie_apres(m, filiation, lieu, maintenant);
    Some(Marque { sortie, ..Marque::apres(v, filiation, maintenant, Some(lieu.t)) })
}

/// Un frigo ou un congélateur : 8 °C ou moins.
fn au_frais(t: f32) -> bool {
    t <= conservation::REFRIGERATEUR_MAX
}

/// Moins d'un degré d'écart, du même côté de 0 °C : 13,9 et 14,1 °C ne séparent pas deux piles, même de
/// part et d'autre d'un seuil (revues des corrections de l'alpha.3).
fn a_un_cheveu(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0 && conservation::froid(a) == conservation::froid(b)
}

/// La marque d'une pile écrite avant la filiation (sans clé `lot`) : à réécrire une fois.
fn sans_lot(stack: &ItemStack) -> bool {
    let Some(Tag::Compound(d)) = composant(stack, "minecraft:custom_data") else { return false };
    let Some(Tag::Compound(m)) = d.get(&CLE.into()) else { return false };
    !m.contains_key(&"lot".into())
}

/// Au moins deux piles d'un même groupe aux marques différentes : elles ne s'empileraient pas.
fn marques_a_aligner(marques: &[Option<Marque>]) -> bool {
    marques.len() >= 2 && marques.iter().any(|m| m != &marques[0])
}

/// Vrai si au moins deux piles congelées de même sorte et même âge (sans dégel) portent des
/// marques `(vu, t, gel)` différentes qui empêcheraient `reunir_les_piles` de les fusionner (FROID-M2).
fn congeles_a_aligner(piles: &[(Option<Marque>, Vieilli)]) -> bool {
    if piles.len() < 2 {
        return false;
    }
    for i in 0..piles.len() {
        let Some(mi) = piles[i].0 else { continue };
        if piles[i].1.degel != 0.0 {
            continue;
        }
        for j in (i + 1)..piles.len() {
            let Some(mj) = piles[j].0 else { continue };
            if piles[j].1.degel != 0.0 {
                continue;
            }
            if (piles[i].1.age - piles[j].1.age).abs() < 1e-6
                && (mi.vu != mj.vu
                    || mi.t.map(f32::to_bits) != mj.t.map(f32::to_bits)
                    || mi.gel.to_bits() != mj.gel.to_bits())
            {
                return true;
            }
        }
    }
    false
}

/// La marque d'un aliment est-elle à réécrire ? Quand son âge a bougé d'au moins 0,01 jour (S11),
/// qu'il s'est congelé ou décongelé, ou que la température notée ne le fait plus vieillir de la même
/// façon que celle d'ici (P5-E-M1) : sans cela, un aliment sorti d'une glacière et rangé au désert
/// dans la minute garderait sa température de glacière ; et un aliment congelé sorti au chaud
/// garderait sa température de congélateur, sans jamais dégeler. Aussi quand son reflet ne dit plus
/// s'il est congelé (une marque d'avant le reflet). Avec `suivre_le_degel`, aussi à chaque pas du
/// dégel : sans cela, le dégel ne serait compté qu'à partir de la date notée, perdu à la reconnexion,
/// et le feu du moment vaudrait pour tout l'intervalle. Les mains ne le suivent pas (l'objet tenu
/// ne doit pas sauter à chaque minute) : leur dégel est noté au départ du joueur.
fn a_reecrire(id: &str, m: &Marque, apres: &Vieilli, t: f32, reflet: bool, suivre_le_degel: bool) -> bool {
    (apres.age - m.age).abs() >= ECART_REECRITURE
        || gele(m.gel) != apres.congele()
        || (apres.gel - m.gel).abs() >= 0.05
        || reflet != (apres.congele() && module_actif())
        || (suivre_le_degel && apres.degel != m.degel)
        || !meme_regime(id, apres.congele(), m.t, t)
}

/// La température notée `avant` et celle d'ici `t` font-elles vieillir cet aliment de la même façon
/// (`conservation::meme_regime`) ? Une marque sans température n'en a pas encore : non.
fn meme_regime(id: &str, congele: bool, avant: Option<f32>, t: f32) -> bool {
    let Some((famille, _)) = conservation::duree(id) else { return true };
    avant.is_some_and(|a| conservation::meme_regime(famille, congele, a, t))
}

/// Réunit les piles identiques parmi ces emplacements, la seconde dans la première.
fn reunir_les_piles(host: &mut dyn ServerHost, places: &[ItemPlace], parmi: &[usize]) {
    for (k, &i) in parmi.iter().enumerate() {
        for &j in &parmi[k + 1..] {
            let (Some(a), Some(b)) = (places[i].stack(host), places[j].stack(host)) else { continue };
            if !a.is_stackable_with(&b) {
                continue;
            }
            let max = host.max_stack_size(a.item()).unwrap_or(64);
            let n = max.saturating_sub(a.count()).min(b.count());
            if n == 0 {
                continue;
            }
            let r = ItemResource::of(&b);
            let _ = host.transaction(|h, tx| {
                if places[j].extract(h, tx, &r, n) != n || places[i].insert(h, tx, &r, n) != n {
                    return Err(());
                }
                Ok(())
            });
        }
    }
}

/// Les emplacements de la même sorte que ceux qui ont été réécrits (F12 : on ne réunit que les
/// piles des aliments réécrits).
fn de_meme_sorte(host: &mut dyn ServerHost, places: &[ItemPlace], ecrits: &[usize]) -> Vec<usize> {
    let mut id = |i: usize| places[i].stack(host).map(|s| s.item().id(host).to_string());
    let sortes: Vec<String> = ecrits.iter().filter_map(|&i| id(i)).collect();
    (0..places.len()).filter(|&i| id(i).is_some_and(|s| sortes.contains(&s))).collect()
}

/// Écart d'âge, en jours, au-delà duquel un aliment tenu est réécrit : cinq minutes environ.
const ECART_EN_MAIN: f32 = 0.25;

/// L'aliment tenu, non congelé, est-il à réécrire ? Quand le régime d'ici n'est plus celui noté, ou de
/// loin en loin : sinon des jours passés au chaud compteraient au froid du frigo d'où il sort, ou de
/// celui où on le range (contre-revue des corrections de l'alpha.3).
fn tenu_a_reecrire(id: &str, m: &Marque, age: f32, t: f32) -> bool {
    !meme_regime(id, false, m.t, t) || (age - m.age).abs() >= ECART_EN_MAIN
}

/// Les mains, que la passe de chaque minute ne réécrit pas (l'objet tenu ne doit pas sauter) : un
/// aliment sans marque y est marqué frais (F6) ; un aliment congelé y est réécrit quand il passe
/// 0 °C (sorti du froid, il note la température d'ici pour dégeler) et quand il a dégelé, pour qu'il
/// se mange et perde son reflet ; un autre, quand `tenu_a_reecrire` le dit. Module coupé (`actif` faux), seul le reflet y est ôté.
fn passer_les_mains(host: &mut dyn ServerHost, player: PlayerRef, maintenant: i64, lieu: Lieu, actif: bool) {
    let uuid = player.uuid();
    let tenu = player.selected_slot(host).map(|s| s as i32);
    for slot in tenu.into_iter().chain([MAIN_GAUCHE]) {
        let place = ItemPlace::PlayerSlot { player: uuid, slot };
        let Some(s) = place.stack(host) else { continue };
        let id = s.item().id(host);
        if conservation::duree(&id).is_none() {
            continue;
        }
        let nouvelle = match lu(&s) {
            Some(m) if !actif && a_le_reflet(&s) => m,
            _ if !actif => continue,
            None => Marque::fraiche(maintenant),
            Some(m) if gele(m.gel) || a_le_reflet(&s) => {
                let Some(v) = passe(host, &s, maintenant, lieu) else { continue };
                if !a_reecrire(&id, &m, &v, lieu.t, a_le_reflet(&s), false) {
                    continue;
                }
                let Some(n) = revoir(host, &s, &m, maintenant, lieu) else { continue };
                n
            }
            Some(m) => {
                let Some(n) = revoir(host, &s, &m, maintenant, lieu) else { continue };
                if !tenu_a_reecrire(&id, &m, n.age, lieu.t) {
                    continue;
                }
                n
            }
        };
        if let Some(n) = marque(&s, &nouvelle) {
            crate::jeu::eau::remplacer(host, &place, n);
        }
    }
}

/// Le lieu du joueur pour ses vivres : sa température, hors conteneur, et un feu à moins de 3 blocs
/// (que la chaleur du corps a déjà cherché) qui décongèle deux fois plus vite.
fn lieu_du_joueur(uuid: u128, t: f32) -> Lieu {
    Lieu { feu: etat::memoire(uuid).feu_proche, ..Lieu::inventaire(t) }
}

/// Un conteneur se ferme : les aliments que le joueur en a sortis, mains comprises, notent tout de suite
/// leur nouvelle filiation, à la température qu'il y fait. Attendre la passe de la minute les
/// comparerait à l'air d'un autre lieu, et manquerait un passage direct d'un conteneur à un autre
/// (revue de l'alpha.3, constats 1 et 2). Leur temps passé au froid compte jusqu'ici : gardés en main,
/// ils ne vieilliraient sinon qu'à la vitesse du frigo.
fn noter_les_sorties(host: &mut dyn ServerHost, player: PlayerRef) {
    if !module_actif() || player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let uuid = player.uuid();
    let Some(maintenant) = etat::calendrier() else { return };
    let Some(t) = temperature_du_joueur(host, uuid) else { return };
    let lieu = lieu_du_joueur(uuid, t);
    for slot in SAC.chain([MAIN_GAUCHE]) {
        let place = ItemPlace::PlayerSlot { player: uuid, slot };
        let Some(s) = place.stack(host) else { continue };
        let Some(m) = lu(&s).filter(|m| m.filiation.conteneur) else { continue };
        let Some(sorti) = revoir(host, &s, &m, maintenant, lieu) else { continue };
        if let Some(n) = marque(&s, &sorti) {
            crate::jeu::eau::remplacer(host, &place, n);
        }
    }
}

/// Une fois par minute pour chaque joueur : son sac et sa barre, sans les mains.
pub fn inventaire(host: &mut dyn ServerHost, player: PlayerRef) {
    if player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let Some(maintenant) = etat::calendrier() else { return };
    let actif = module_actif();
    let uuid = player.uuid();
    let Some(t) = temperature_du_joueur(host, uuid) else { return };
    let tenu = player.selected_slot(host).map(|s| s as i32);
    let places: Vec<ItemPlace> = SAC
        .filter(|s| Some(*s) != tenu)
        .map(|slot| ItemPlace::PlayerSlot { player: uuid, slot })
        .collect();
    let lieu = lieu_du_joueur(uuid, t);
    let ecrits = mettre_a_jour(host, &places, maintenant, lieu, None, actif);
    passer_les_mains(host, player, maintenant, lieu, actif);
    if !ecrits.is_empty() {
        let parmi = de_meme_sorte(host, &places, &ecrits);
        reunir_les_piles(host, &places, &parmi);
    }
}

/// Le joueur se connecte : ses aliments repartent de maintenant, sans vieillir du temps passé hors
/// ligne (E16, S5). Les deux mains ne sont pas revues chaque minute : un aliment tenu y vieillit
/// d'abord jusqu'au départ du joueur (P5-E-M1), que dit la dernière passe de son sac (la marque la
/// plus récente du sac, et sa température).
pub fn connexion(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(maintenant) = etat::calendrier() else { return };
    let actif = module_actif();
    let uuid = player.uuid();
    let tenu = player.selected_slot(host).map(|s| s as i32);
    // Tout le sac est rattrapé, pas seulement les mains : une pile sortie de la main juste avant un
    // arrêt brutal garde une date ancienne. Une pile déjà à jour ressort telle quelle.
    let mut lus: Vec<(ItemPlace, ItemStack, Marque, bool)> = Vec::new();
    for slot in SAC.chain([MAIN_GAUCHE]) {
        let place = ItemPlace::PlayerSlot { player: uuid, slot };
        let Some(s) = place.stack(host) else { continue };
        if let Some(m) = lu(&s) {
            let en_main = slot == MAIN_GAUCHE || Some(slot) == tenu;
            lus.push((place, s, m, en_main));
        }
    }
    let depart = depart_du_sac(lus.iter().filter(|l| !l.3).map(|l| l.2));
    for (place, s, m, _) in lus {
        let rattrape = if actif { rattraper(&s.item().id(host), m, depart) } else { m };
        let nouvelle = Marque { vu: maintenant, sortie: None, ..rattrape };
        if nouvelle != m
            && let Some(n) = marque(&s, &nouvelle)
        {
            crate::jeu::eau::remplacer(host, &place, n);
        }
    }
}

/// Le joueur s'en va : ses aliments, mains et sac (ce qui sort de la main n'a pas encore été repassé,
/// et la reconnexion effacerait ce temps), vieillissent jusqu'à maintenant, à la température du joueur (revue de la passe 5, P5-E-M1).
/// À appeler avant que l'état du joueur soit oublié. Sans cet appel (arrêt brutal), `connexion`
/// prend la dernière passe du sac pour départ.
pub fn deconnexion(host: &mut dyn ServerHost, joueur: u128) {
    if !module_actif() {
        return;
    }
    let Some(player) = host.player(joueur) else { return };
    solder_le_sac(host, player);
}

/// Les vivres du joueur, mains comprises, vieillissent jusqu'à maintenant à sa température. À son départ,
/// et quand il ouvre un conteneur : sinon le temps passé en main, rarement noté, compterait ensuite comme
/// passé dans le conteneur, et une pomme de terre tenue dehors l'hiver gèlerait d'un coup en y entrant.
pub fn solder_le_sac(host: &mut dyn ServerHost, player: PlayerRef) {
    if !module_actif() || player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let joueur = player.uuid();
    let Some(maintenant) = etat::calendrier() else { return };
    let Some(t) = temperature_du_joueur(host, joueur) else { return };
    for slot in SAC.chain([MAIN_GAUCHE]) {
        let place = ItemPlace::PlayerSlot { player: joueur, slot };
        let Some(s) = place.stack(host) else { continue };
        let Some(m) = lu(&s) else { continue };
        let lieu = lieu_du_joueur(joueur, t);
        let Some(nouvelle) = revoir(host, &s, &m, maintenant, lieu) else { continue };
        if nouvelle != m
            && let Some(n) = marque(&s, &nouvelle)
        {
            crate::jeu::eau::remplacer(host, &place, n);
        }
    }
}

/// Le départ du joueur, lu dans son sac : la date et la température de la marque la plus récente.
fn depart_du_sac(marques: impl Iterator<Item = Marque>) -> Option<(i64, Option<f32>)> {
    marques.max_by_key(|m| m.vu).map(|m| (m.vu, m.t))
}

/// La marque d'un aliment tenu, vieillie de sa date jusqu'au départ du joueur, à la plus basse de la
/// température qu'il porte et de celle du départ. Sans départ connu, ou déjà à jour, telle quelle.
fn rattraper(id: &str, m: Marque, depart: Option<(i64, Option<f32>)>) -> Marque {
    let Some((fin, t_depart)) = depart.filter(|(fin, _)| *fin > m.vu) else { return m };
    let t = temperature_du_passage(m.t, t_depart.unwrap_or(f32::NAN));
    match vieillir(id, m.etat(), fin.saturating_sub(m.vu), Lieu::inventaire(t)) {
        Some(v) => {
            let filiation = t_depart.map_or(m.filiation, |ici| filiation_apres(id, &m, Lieu::inventaire(ici), None));
            Marque::apres(v, filiation, fin, t.is_finite().then_some(t))
        }
        None => m,
    }
}

/// La marque que doit porter l'aliment ramassé pour s'empiler tout de suite avec une pile du joueur.
/// - Sans marque : frais, avec celle de la pile du jour qui n'a pas changé de régime (il prend son âge :
///   la plus vieille l'emporte), sinon neuve.
/// - Avec une marque (lâché par le joueur, tombé d'un conteneur) : tombé d'un conteneur, il ouvre une
///   branche si le régime de conservation d'ici n'est plus le sien ; il prend la marque de la première
///   pile de même filiation et d'âge voisin qui n'est pas plus jeune que lui. Congelé, ou laissé longtemps à terre
///   (le temps passé dehors compterait pour rien), il garde la sienne.
fn marque_au_ramassage(
    id: &str,
    a_terre: Option<Marque>,
    piles: &[Marque],
    maintenant: i64,
    t_joueur: Option<f32>,
) -> Marque {
    let Some(m) = a_terre else {
        let neuf = Marque::fraiche(maintenant);
        return piles
            .iter()
            .find(|p| {
                p.filiation.lot == neuf.filiation.lot
                    && p.filiation.branche == 0
                    && !gele(p.gel)
                    && !conservation::avarie(id, p.age)
            })
            .copied()
            .unwrap_or(neuf);
    };
    let filiation = match t_joueur {
        Some(t) => filiation_apres(id, &m, Lieu::inventaire(t), None),
        None => m.filiation.apres_passage(false, None),
    };
    let propre = Marque { filiation, ..m };
    // Les âges d'à présent, pas ceux notés : une pile tenue en main n'est pas réécrite.
    let age = |m: &Marque| age_a_present(id, m, maintenant, t_joueur);
    let le_sien = age(&propre);
    if gele(propre.gel) || maintenant.saturating_sub(m.vu) > 2 * PERIODE {
        return propre;
    }
    piles
        .iter()
        .find(|p| {
            !gele(p.gel) && p.filiation == propre.filiation && age(p) >= le_sien && se_reunissent(id, age(p), le_sien)
        })
        .copied()
        .unwrap_or(propre)
}

/// L'âge qu'a maintenant dans le sac un aliment de cette marque ; sans température connue, l'âge noté.
fn age_a_present(id: &str, m: &Marque, maintenant: i64, t_joueur: Option<f32>) -> f32 {
    let Some(t) = t_joueur else { return m.age };
    let lieu = Lieu::inventaire(temperature_du_passage(m.t, t));
    vieillir(id, m.etat(), maintenant.saturating_sub(m.vu), lieu).map_or(m.age, |v| v.age)
}

/// Le sac d'un joueur : (aliment, marque) de ses 36 emplacements, lu une fois par tic et par joueur
/// (le hook de ramassage tourne à chaque tic de contact, pour chaque objet au sol).
type Sac = Vec<(String, Marque)>;
static SACS: LazyLock<Mutex<HashMap<u128, (i64, Sac)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Les marques des piles de l'aliment `id` dans le sac du joueur, filtrées sous le verrou : rien
/// n'est copié que ces marques (revue Opus du 21/12/2026, constat 4).
fn piles_du_sac(host: &mut dyn ServerHost, joueur: u128, id: &str) -> Vec<Marque> {
    let tic = etat::game_time();
    if let Some((vu, sac)) = etat::verrou(&SACS).get(&joueur)
        && *vu == tic
    {
        return sac.iter().filter(|(i, _)| i == id).map(|(_, m)| *m).collect();
    }
    let sac = sac_du_joueur(host, joueur, tic);
    sac.iter().filter(|(i, _)| i == id).map(|(_, m)| *m).collect()
}

fn sac_du_joueur(host: &mut dyn ServerHost, joueur: u128, tic: i64) -> Sac {
    let mut sac = Sac::new();
    for slot in SAC {
        let Some(p) = (ItemPlace::PlayerSlot { player: joueur, slot }).stack(host) else { continue };
        if let Some(m) = lu(&p) {
            sac.push((p.item().id(host).to_string(), m));
        }
    }
    let mut sacs = etat::verrou(&SACS);
    sacs.insert(joueur, (tic, sac));
    sacs.get(&joueur).map(|(_, s)| s.clone()).unwrap_or_default()
}

/// Un aliment ramassé est marqué frais s'il ne l'était pas (F6) : sans cela, tenu en main, il ne
/// vieillirait jamais. Il prend aussi la marque d'une pile du joueur de même filiation, pour que le
/// jeu les empile au ramassage, sans attendre la passe de la minute (retour du 21/12/2026).
pub fn ramasse(host: &mut dyn ServerHost, joueur: u128, item: ItemEntityRef) {
    if !module_actif() {
        return;
    }
    let Some(maintenant) = etat::calendrier() else { return };
    let Some(s) = item.stack(host) else { return };
    let id = s.item().id(host).to_string();
    if conservation::duree(&id).is_none() {
        return;
    }
    let ici = lu(&s);
    let piles = piles_du_sac(host, joueur, &id);
    // Lue seulement si elle sert : ce hook tourne à chaque tic de contact.
    let t_joueur = if ici.is_some_and(|m| m.filiation.conteneur || !piles.is_empty()) {
        temperature_du_joueur(host, joueur)
    } else {
        None
    };
    let voulue = marque_au_ramassage(&id, ici, &piles, maintenant, t_joueur);
    if ici == Some(voulue) && !sans_lot(&s) {
        return;
    }
    if let Some(n) = marque(&s, &voulue) {
        let _ = item.set_stack(host, n);
    }
}

/// Un conteneur s'ouvre en `pos` : ses aliments vieillissent du temps passé dedans, à la plus basse
/// de la température notée et de celle du lieu, et la température du lieu est notée (E16). Ses piles
/// d'un même aliment se réunissent (E13).
pub fn conteneur(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3]) {
    // Un spectateur regarde sans toucher : le conteneur n'est pas réécrit (P5-E-m2).
    if player.is_spectator(host).unwrap_or(false) {
        return;
    }
    let Some(maintenant) = etat::calendrier() else { return };
    let actif = module_actif();
    let Some(level) = player.level(host) else { return };
    {
        let mut vus = etat::verrou(&VUS);
        let jeu = etat::game_time();
        if vus.get(&(level, pos)).is_some_and(|&v| jeu.saturating_sub(v) < REVU_APRES) {
            return;
        }
        if vus.len() >= CONTENEURS_RETENUS {
            vus.clear();
        }
        vus.insert((level, pos), jeu);
    }
    let Some(t) = temperature_du_conteneur(host, player, pos) else { return };
    let Some(taille) = level.capability(host, &mod_api::ITEMS, pos, None).map(|h| h.size(host)) else { return };
    let mut places = emplacements(level, pos, taille);
    // La sortie d'un four n'est pas marquée : la cuisson suivante, sans marque, ne s'y empilerait plus
    // et le four s'arrêterait. Le four retient depuis quand le plat est là (`fours`).
    if crate::jeu::lecture::bloc_a(host, level, pos).is_some_and(|b| fours::est_un_four(&b.nom)) {
        places.retain(|p| !matches!(p, ItemPlace::BlockEntity { slot: fours::SORTIE, .. }));
    }
    let t_joueur = temperature_du_joueur(host, player.uuid());
    // « La moisissure » (cartes de l'automne) : le temps de plus, avant la passe ordinaire.
    if actif {
        crate::jeu::cartes_automne::moisir(host, player, level, pos, &places, maintenant, t);
    }
    let ecrits = mettre_a_jour(host, &places, maintenant, Lieu::conteneur(t), t_joueur, actif);
    if !ecrits.is_empty() {
        let parmi = de_meme_sorte(host, &places, &ecrits);
        reunir_les_piles(host, &places, &parmi);
    }
}

/// La température du conteneur en `pos`, celle qui fait vieillir ce qu'il garde
/// (`serveur::temperature_de_stockage`) : la seule lecture pour la fraîcheur et pour son titre.
pub fn temperature_du_conteneur(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3]) -> Option<f32> {
    let level = player.level(host)?;
    let dimension = player.dimension(host).map(|d| d.to_string()).unwrap_or_default();
    serveur::temperature_de_stockage(host, level, &dimension, pos).filter(|t| t.is_finite())
}

/// Le conteneur dont chaque joueur a la température au titre.
static OUVERTS: LazyLock<Mutex<HashMap<u128, [i32; 3]>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Un menu s'ouvre (`pos` : son bloc, s'il en a un) : la température d'un conteneur à objets est
/// envoyée au client du joueur (`etat::CONTENEUR`), qui l'écrit dans le titre
/// (`titre_du_conteneur`) ; un autre menu efface celle d'avant. Module coupé, rien. Pendant
/// l'attente d'arrivée, rien ne s'écrit dans l'état synchronisé (`serveur::ATTENTE_D_ARRIVEE`).
pub fn montrer_temperature(host: &mut dyn ServerHost, player: PlayerRef, pos: Option<[i32; 3]>) {
    let uuid = player.uuid();
    if serveur::en_arrivee(uuid) {
        return;
    }
    let pos = pos.filter(|p| {
        module_actif() && player.level(host).is_some_and(|l| l.capability(host, &mod_api::ITEMS, *p, None).is_some())
    });
    let t = pos.and_then(|p| temperature_du_conteneur(host, player, p));
    match (pos, t) {
        (Some(p), Some(_)) => etat::verrou(&OUVERTS).insert(uuid, p),
        _ => etat::verrou(&OUVERTS).remove(&uuid),
    };
    ecrire_la_temperature(host, uuid, t);
}

/// La température du titre, écrite seulement si elle change, ou s'il y en a une à effacer : un
/// joueur qui n'a jamais ouvert de conteneur ne reçoit rien.
fn ecrire_la_temperature(host: &mut dyn ServerHost, uuid: u128, t: Option<f32>) {
    let holder = mod_api::Holder::Player(uuid);
    if t.is_none() && !matches!(etat::CONTENEUR.get_existing(host.attachments(), holder), Ok(Some(Some(_)))) {
        return;
    }
    serveur::ecrire_si_change(host, &etat::CONTENEUR, holder, t);
}

/// Le conteneur se ferme : la passe se refait (la mémoire des 30 s est oubliée pour lui), ce qui
/// note la température du lieu sur ce qu'on y a laissé ; son titre n'a plus de température (si
/// c'est bien lui qui l'avait : un menu ouvert par-dessus se ferme après l'ouverture du suivant).
pub fn conteneur_ferme(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3]) {
    if let Some(level) = player.level(host) {
        etat::verrou(&VUS).remove(&(level, pos));
    }
    let uuid = player.uuid();
    let le_sien = {
        let mut ouverts = etat::verrou(&OUVERTS);
        let le_sien = ouverts.get(&uuid) == Some(&pos);
        if le_sien {
            ouverts.remove(&uuid);
        }
        le_sien
    };
    if le_sien && !serveur::en_arrivee(uuid) {
        ecrire_la_temperature(host, uuid, None);
    }
    let partage = etat::verrou(&OUVERTS).values().any(|p| *p == pos);
    fours::revoir(host, player, pos, true, partage);
    noter_les_sorties(host, player);
    conteneur(host, player, pos);
}

/// Le joueur s'en va : son conteneur ouvert est oublié.
pub fn oublier(uuid: u128) {
    etat::verrou(&OUVERTS).remove(&uuid);
    etat::verrou(&SACS).remove(&uuid);
}

/// Efface une température de conteneur résiduelle (persistée après une déconnexion ou une mort
/// menu ouvert) ou lorsque le module fraîcheur est coupé pendant qu'un conteneur est ouvert
/// (contre-revue FROID-m4 / FROID-M4).
pub fn nettoyer_conteneur(host: &mut dyn ServerHost, uuid: u128) {
    if !module_actif() {
        etat::verrou(&OUVERTS).remove(&uuid);
        ecrire_la_temperature(host, uuid, None);
    } else if !etat::verrou(&OUVERTS).contains_key(&uuid) {
        ecrire_la_temperature(host, uuid, None);
    }
}

/// Les emplacements d'un conteneur, au plus `EMPLACEMENTS_MAX`, la fenêtre tournant d'une passe à
/// l'autre dans un grand conteneur (S8).
fn emplacements(level: LevelRef, pos: [i32; 3], taille: usize) -> Vec<ItemPlace> {
    let debut = if taille > EMPLACEMENTS_MAX {
        journal_une_fois(
            "conteneur trop grand",
            &format!("un conteneur de {taille} emplacements : {EMPLACEMENTS_MAX} vieillissent à chaque passe, à tour de rôle"),
        );
        PASSES.fetch_add(1, Ordering::Relaxed).wrapping_mul(EMPLACEMENTS_MAX) % taille
    } else {
        0
    };
    (0..taille.min(EMPLACEMENTS_MAX))
        .map(|k| ItemPlace::BlockEntity { level, pos, side: None, slot: (debut + k) % taille })
        .collect()
}

/// Le monde se ferme.
pub fn oublier_le_monde() {
    etat::verrou(&VUS).clear();
    etat::verrou(&SACS).clear();
    etat::verrou(&OUVERTS).clear();
}

/// La clé et les arguments de la ligne d'infobulle d'un aliment marqué. Sans marque, rien : le
/// serveur seul dit la fraîcheur (F15).
fn ligne(id: &str, m: Option<Marque>) -> Option<(&'static str, Vec<String>)> {
    let m = m?;
    let restant = jours_restants(id, m.age)?;
    if restant <= 0.0 {
        return Some((if comestible(id) { "fraicheur_avarie" } else { "fraicheur_compost" }, vec![]));
    }
    if restant < 1.0 {
        return Some(("fraicheur_moins_d_un_jour", vec![]));
    }
    let n = jours_affiches(id, restant)?;
    Some((if n == 1 { "fraicheur_jour" } else { "fraicheur_jours" }, vec![n.to_string()]))
}

/// La ligne d'infobulle d'un aliment : jours de fraîcheur par tranches (E13), avarié, ou gâté pour
/// ce qui ne se mange pas (A7). L'âge est celui de la dernière fois que le serveur l'a vu.
pub fn infobulle(host: &dyn Host, stack: &ItemStack) -> Option<Text> {
    if !module_actif() {
        return None;
    }
    let id = stack.item().id(host);
    let (cle, args) = crate::jeu::cartes_automne::ligne_de_fraicheur(&id, stack).or_else(|| ligne(&id, lu(stack)))?;
    Some(Text::translate(
        format!("infobulle.realistic_survival.{cle}"),
        args.into_iter().map(Text::literal).collect(),
    ))
}

/// La ligne d'une pile gardée à part : elle a changé de régime de conservation (frigo, puis sac) et
/// ne rejoint plus les piles restées ailleurs. Deux piles de même texte qui ne s'empilent pas :
/// c'est la raison.
pub fn infobulle_a_part(stack: &ItemStack) -> Option<Text> {
    if !module_actif() || lu(stack)?.filiation.branche == 0 {
        return None;
    }
    Some(Text::translate("infobulle.realistic_survival.fraicheur_a_part", vec![]))
}

/// La ligne « Congelé » de l'infobulle d'un aliment congelé, d'après sa marque.
pub fn infobulle_congele(host: &dyn Host, stack: &ItemStack) -> Option<Text> {
    if !congele(stack) {
        return None;
    }
    let cle = cle_congele(&stack.item().id(host), lu(stack)?.age);
    Some(Text::translate(format!("infobulle.realistic_survival.{cle}"), vec![]))
}

/// La ligne « Congelé » selon l'aliment : à dégeler avant de le manger, déjà avarié, ou ce qui ne se
/// mange pas (grain, œufs, citrouille).
fn cle_congele(id: &str, age: f32) -> &'static str {
    if !comestible(id) {
        "fraicheur_congele_garde"
    } else if conservation::avarie(id, age) {
        "fraicheur_congele_avarie"
    } else {
        "fraicheur_congele"
    }
}

// ---------------------------------------------------------------- température au titre du conteneur

/// La température du conteneur ouvert, reçue du serveur à chaque tic du joueur local.
static TEMPERATURE_RECUE: Mutex<Option<f32>> = Mutex::new(None);

/// `player_tick_pre`, côté client, pour le joueur local : la température du conteneur ouvert.
pub fn tic_client(host: &mut dyn mod_api::ClientHost, player: PlayerRef) {
    if host.local_player().map(|l| l.uuid()) != Some(player.uuid()) {
        return;
    }
    let recu = match etat::CONTENEUR.get_existing(host.attachments(), mod_api::Holder::Player(player.uuid())) {
        Ok(Some(t)) => t.filter(|t| t.is_finite()),
        _ => None,
    };
    *etat::verrou(&TEMPERATURE_RECUE) = recu;
}

/// Le joueur quitte le monde : plus de température reçue.
pub fn oublier_client() {
    *etat::verrou(&TEMPERATURE_RECUE) = None;
}

/// Les menus dont le jeu écrit le titre en haut à gauche (8, 6) : coffres, tonneaux, grands
/// coffres, boîtes de Shulker, entonnoirs. Les autres (four, distributeur) le centrent : le mod n'y
/// écrit rien.
fn titre_a_gauche(menu: &str) -> bool {
    menu.starts_with("minecraft:generic_9x") || matches!(menu, "minecraft:shulker_box" | "minecraft:hopper")
}

/// La clé du mot qui dit le régime d'un conteneur : congélation, réfrigéré, cave, tempéré, chaud.
fn cle_du_regime(t: f32) -> &'static str {
    match conservation::regime(t) {
        conservation::Regime::Congelation => "conteneur_congelation",
        conservation::Regime::Refrigerateur => "conteneur_refrigere",
        conservation::Regime::Cave => "conteneur_cave",
        conservation::Regime::Tempere => "conteneur_tempere",
        conservation::Regime::Chaud => "conteneur_chaud",
    }
}

/// La température affichée et ses chiffres après la virgule : aucun chiffre si l'arrondi au degré
/// reste dans le même régime ; une décimale sinon ; et dans les 0,05 °C d'un seuil ouvert (−0,03 °C,
/// 8,03 °C, 14,03 °C, 26,03 °C), on décale d'un dixième du bon côté pour ne jamais afficher un
/// chiffre qui contredit le régime (contre-revue FROID-m1).
fn affichage_temperature_titre(t: f32) -> (f32, usize) {
    let r = conservation::regime(t);
    if conservation::regime(t.round()) == r {
        return (t, 0);
    }
    let dix = (t * 10.0).round() / 10.0;
    if conservation::regime(dix) == r {
        return (dix, 1);
    }
    let decale = if r == conservation::Regime::Congelation { -0.1 } else { dix + 0.1 };
    (decale, 1)
}

/// `screen_render_foreground` : sur un coffre ouvert, sa température écrite après son titre, de la
/// couleur du titre du jeu (« Coffre · 3 °C · réfrigéré »). Quand le titre est trop long, le régime
/// (ou tout le texte) passe au bout de la ligne « Inventaire » ; et s'il ne tient pas là non plus,
/// rien ne s'écrit plutôt que de déborder du panneau.
pub fn titre_du_conteneur(host: &dyn mod_api::ClientHost, draw: &mut dyn mod_api::DrawContext, s: &mod_api::ScreenView<'_>) {
    let (Some(menu), Some(titre)) = (s.menu, s.title) else { return };
    if !titre_a_gauche(menu) {
        return;
    }
    let Some(t) = *etat::verrou(&TEMPERATURE_RECUE) else { return };
    let [ix, iy, largeur, hauteur] = s.rect;
    let Ok(w_titre) = host.text_width(titre) else { return };
    let (t_affichee, chiffres) = affichage_temperature_titre(t);
    let degres = Text::literal(crate::jeu::langue::client(host).nombre(t_affichee, chiffres));
    let regime = || Text::translate(format!("message.realistic_survival.{}", cle_du_regime(t)), vec![]);
    let cle = |c: &str| format!("message.realistic_survival.{c}");
    let largeur_de = |texte: &Text| host.text_width(texte).map_or(f32::INFINITY, |w| w as f32);
    let x_titre = ix + 8.0 + w_titre as f32;
    let place_titre = ix + largeur - 8.0 - x_titre;
    let y_inventaire = iy + hauteur - 94.0;
    let droite = ix + largeur - 8.0;
    let longue = Text::translate(cle("conteneur_titre"), vec![degres.clone(), regime()]);
    let courte = Text::translate(cle("conteneur_temperature"), vec![degres.clone()]);
    let mut ecrire = |texte: Text, x: f32, y: f32| {
        let _ = draw.gui_paint(&[mod_api::GuiDraw::Text { text: texte, x: x as i32, y: y as i32, color: 0xFF40_4040, shadow: false }]);
    };
    if largeur_de(&longue) <= place_titre {
        ecrire(longue, x_titre, iy + 6.0);
        return;
    }
    // Le libellé « Inventaire » occupe le début de sa ligne : on écrit au bout, s'il reste la place.
    let w_inventaire = largeur_de(&Text::translate("container.inventory", vec![]));
    let place_inventaire = largeur - 16.0 - w_inventaire - 8.0;
    if largeur_de(&courte) <= place_titre {
        ecrire(courte, x_titre, iy + 6.0);
        let mot = regime();
        let w = largeur_de(&mot);
        if w <= place_inventaire {
            ecrire(mot, droite - w, y_inventaire);
        }
        return;
    }
    let ligne = Text::translate(cle("conteneur_ligne"), vec![degres, regime()]);
    let w = largeur_de(&ligne);
    if w <= place_inventaire {
        ecrire(ligne, droite - w, y_inventaire);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(age: f32) -> Option<Marque> {
        Some(Marque { age, ..Marque::fraiche(0) })
    }

    fn pile(lot_tic: i64, age: f32, vu: i64) -> Marque {
        Marque { age, vu, t: Some(20.0), gel: 0.0, degel: 0.0, filiation: Filiation::du_jour(lot_tic), sortie: None }
    }

    #[test]
    fn l_aliment_ramasse_prend_la_marque_de_la_pile_du_meme_jour() {
        let jour = conservation::TICS_PAR_JOUR as i64;
        let maintenant = 5 * jour + 9_000;
        let du_jour = pile(5 * jour, 0.3, maintenant - 600);
        let marque = |a, piles: &[Marque]| marque_au_ramassage("minecraft:beef", a, piles, maintenant, Some(20.0));
        // Sans marque, même jour : il prend l'âge et la date de la pile, donc il s'y empile.
        assert_eq!(marque(None, &[du_jour]), du_jour);
        // Sans marque, la veille : il reste frais, à part.
        let veille = pile(4 * jour, 0.3, maintenant - 600);
        assert_eq!(marque(None, &[veille]), Marque::fraiche(maintenant));
        // Deux piles du jour : il prend celle qui n'a pas changé de régime, jamais l'autre.
        let mut du_frigo = du_jour;
        du_frigo.filiation.branche = 2;
        assert_eq!(marque(None, &[du_frigo, du_jour]), du_jour);
        assert_eq!(marque(None, &[du_frigo]), Marque::fraiche(maintenant));
        // Marqué, de même filiation : il s'y empile ; d'une autre branche : non.
        let sien = Marque { age: 0.1, ..du_jour };
        assert_eq!(marque(Some(sien), &[du_jour]), du_jour);
        assert_eq!(marque(Some(sien), &[du_frigo]), sien);
        // Plus vieux que la pile : il garde son âge (la plus vieille l'emporte à la passe).
        let plus_vieil = Marque { age: 0.5, ..du_jour };
        assert_eq!(marque(Some(plus_vieil), &[du_jour]), plus_vieil);
        // Même filiation, mais une pile bien plus vieille ou avariée : il garde sa marque.
        let vieille = Marque { age: 2.5, ..du_jour };
        assert_eq!(marque(Some(sien), &[vieille]), sien);
        // Notée bonne (2,97) il y a 1 100 tics, avariée depuis (3,02) : elle ne gâte pas celui-ci (2,5).
        let perimee = Marque { age: 2.97, vu: maintenant - 1_100, ..du_jour };
        let bon = Marque { age: 2.5, vu: maintenant, ..du_jour };
        assert_eq!(marque(Some(bon), &[perimee]), bon);
        let avariee = Marque { age: 20.0, ..du_jour };
        assert_eq!(marque(None, &[avariee]), Marque::fraiche(maintenant));
    }

    #[test]
    fn un_aliment_congele_ou_laisse_a_terre_garde_sa_marque() {
        let jour = conservation::TICS_PAR_JOUR as i64;
        let maintenant = 5 * jour + 9_000;
        let du_jour = pile(5 * jour, 0.3, maintenant - 600);
        let marque = |a, piles: &[Marque]| marque_au_ramassage("minecraft:beef", a, piles, maintenant, Some(20.0));
        let gele_ = Marque { gel: 6.0, age: 0.1, ..du_jour };
        assert_eq!(marque(Some(gele_), &[du_jour]), gele_);
        assert_eq!(marque(None, &[Marque { gel: 6.0, ..du_jour }]), Marque::fraiche(maintenant));
        let ancien = Marque { age: 0.1, vu: maintenant - 5 * PERIODE, ..du_jour };
        assert_eq!(marque(Some(ancien), &[du_jour]), ancien);
    }

    #[test]
    fn l_aliment_tombe_d_un_frigo_ouvre_une_branche() {
        let jour = conservation::TICS_PAR_JOUR as i64;
        let maintenant = 5 * jour + 9_000;
        let mut tombe = pile(5 * jour, 0.1, maintenant - 600);
        tombe.t = Some(4.0);
        tombe.filiation.conteneur = true;
        let m = marque_au_ramassage("minecraft:beef", Some(tombe), &[], maintenant, Some(20.0));
        assert!(m.filiation.branche > 0 && !m.filiation.conteneur);
        // Tombé d'un coffre à la température d'ici : rien ne change que le lieu.
        tombe.t = Some(19.0);
        let m = marque_au_ramassage("minecraft:beef", Some(tombe), &[], maintenant, Some(20.0));
        assert_eq!(m.filiation.branche, 0);
    }

    #[test]
    fn la_filiation_survit_a_l_ecriture_sur_l_objet() {
        let m = Marque {
            age: 0.4,
            vu: 123,
            t: Some(4.0),
            gel: 0.0,
            degel: 0.0,
            filiation: Filiation { lot: 7, branche: 2, conteneur: true },
            sortie: Some((1, 4.0, 100)),
        };
        assert_eq!(marque_lue(&donnees_de(&m)), Some(m));
        // Une marque d'avant : le lot est le jour de naissance (jour de `vu` moins l'âge), sans
        // branche, dans l'inventaire ; un lot écrit à la main en entier est lu aussi.
        let mut ancienne = Compound::new();
        ancienne.insert("vu".into(), Tag::Long(3 * 24_000 + 5));
        assert_eq!(marque_lue(&ancienne).map(|m| m.filiation), Some(Filiation { lot: 3, branche: 0, conteneur: false }));
        // Deux piles d'avant d'âges 1,5 et 0,1 jour, rafraîchies à la même minute : deux lots.
        let mut vieille = ancienne.clone();
        vieille.insert("age".into(), Tag::Float(1.5f32.to_bits()));
        let mut fraiche = ancienne.clone();
        fraiche.insert("age".into(), Tag::Float(0f32.to_bits()));
        let lot = |c: &Compound| marque_lue(c).map(|m| m.filiation.lot);
        assert_ne!(lot(&vieille), lot(&fraiche));
        ancienne.insert("lot".into(), Tag::Int(9));
        assert_eq!(marque_lue(&ancienne).map(|m| m.filiation.lot), Some(9));
    }

    #[test]
    fn un_coffre_chaud_ne_separe_pas_un_frigo_oui() {
        let m = Marque { t: Some(20.0), ..pile(0, 0.2, 0) };
        let coffre = |t| filiation_apres("minecraft:beef", &m, Lieu::conteneur(t), None);
        assert_eq!(coffre(21.0).branche, 0);
        assert!(coffre(4.0).branche > 0 && coffre(4.0) != coffre(12.0));
        // Dans la chambre froide avec le joueur : même air, mais c'est un frigo.
        let entre = Marque { t: Some(4.0), ..m };
        let cuit = filiation_apres("minecraft:beef", &Marque::fraiche(0), Lieu::conteneur(4.0), Some(4.0));
        assert_eq!(cuit, coffre(4.0), "sans marque, rangé au frigo");
        assert_eq!(filiation_apres("minecraft:beef", &entre, Lieu::conteneur(4.0), Some(4.0)), coffre(4.0));
        // De part et d'autre d'un seuil, à moins d'un degré : rien ; autour de 0 °C, si.
        let a_14 = Marque { t: Some(14.2), ..m };
        assert_eq!(filiation_apres("minecraft:beef", &a_14, Lieu::conteneur(13.9), None).branche, 0);
        let a_0 = Marque { t: Some(0.2), ..m };
        assert!(filiation_apres("minecraft:beef", &a_0, Lieu::conteneur(-0.2), None).branche > 0);
        // Dans l'inventaire, un air plus froid n'ouvre jamais de branche.
        assert_eq!(filiation_apres("minecraft:beef", &m, Lieu::inventaire(-5.0), None).branche, 0);
        // Sans température (ramassé, tenu en main) : celle du joueur décide, comme pour sa sœur.
        let sans_t = Marque { t: None, ..m };
        assert_eq!(filiation_apres("minecraft:beef", &sans_t, Lieu::conteneur(4.0), Some(20.0)), coffre(4.0));
        assert_eq!(filiation_apres("minecraft:beef", &sans_t, Lieu::conteneur(21.0), Some(20.0)).branche, 0);
        // Notée dehors à 5 °C, rangée au chaud à peine rentré : l'air de la pièce compte, pas celui de dehors.
        let de_dehors = Marque { t: Some(5.0), ..m };
        assert_eq!(filiation_apres("minecraft:beef", &de_dehors, Lieu::conteneur(20.0), Some(20.0)).branche, 0);
        assert_eq!(filiation_apres("minecraft:beef", &de_dehors, Lieu::conteneur(4.0), Some(20.0)), coffre(4.0));
        // Du frigo à la cave en passant par le sac : deux changements, le passage au sac étant noté.
        let au_frigo = Marque { t: Some(4.0), filiation: coffre(4.0), ..m };
        let sorti = Marque { filiation: filiation_apres("minecraft:beef", &au_frigo, Lieu::inventaire(20.0), None), ..au_frigo };
        assert!(sorti.filiation.branche != au_frigo.filiation.branche && !sorti.filiation.conteneur);
        assert_ne!(filiation_apres("minecraft:beef", &sorti, Lieu::conteneur(12.0), Some(20.0)), coffre(12.0));
    }

    #[test]
    fn le_froid_ne_dure_pas_en_main() {
        // Sorti du frigo dans la chambre froide (4 °C), puis tenu au chaud : réécrit dès la passe.
        let du_frigo = Marque { t: Some(4.0), ..pile(0, 0.2, 0) };
        assert!(tenu_a_reecrire("minecraft:beef", &du_frigo, 0.21, 20.0));
        // Au même air : de loin en loin seulement, pour que l'objet ne saute pas.
        let tenu = pile(0, 0.2, 0);
        assert!(!tenu_a_reecrire("minecraft:beef", &tenu, 0.3, 21.0));
        assert!(tenu_a_reecrire("minecraft:beef", &tenu, 0.46, 21.0));
    }

    #[test]
    fn un_reste_repose_au_frigo_dans_la_minute_retrouve_sa_pile() {
        let au_frigo = Filiation { lot: 0, branche: 3, conteneur: true };
        let sorti = Marque {
            t: Some(20.0),
            vu: 1_000,
            filiation: au_frigo.apres_passage(false, Some(conservation::Regime::Tempere)),
            sortie: Some((3, 4.0, 1_000)),
            ..pile(0, 0.2, 0)
        };
        let retour = |t, quand| retour_au_meme_lieu("minecraft:beef", &sorti, Lieu::conteneur(t), quand);
        assert_eq!(retour(5.0, 1_060), Some(au_frigo));
        assert_eq!(retour(12.0, 1_060), None, "à la cave : un autre lieu");
        assert_eq!(retour(5.0, 1_000 + PERIODE + 1), None, "trop tard : il a vraiment quitté le froid");
        assert_eq!(retour(5.0, 900), None, "horloge reculée");
        // La passe de la minute tombe entre les deux : la sortie garde sa date, puis s'oublie.
        let sac = Lieu::inventaire(20.0);
        assert_eq!(sortie_apres(&sorti, sorti.filiation, sac, 1_300), Some((3, 4.0, 1_000)));
        assert_eq!(sortie_apres(&sorti, sorti.filiation, sac, 1_000 + PERIODE + 1), None);
        // La passe tombe menu ouvert, avant la fermeture : elle note la sortie elle-même.
        let dedans = Marque { t: Some(4.0), filiation: au_frigo, sortie: None, ..sorti };
        assert_eq!(sortie_apres(&dedans, sorti.filiation, sac, 700), Some((3, 4.0, 700)));
        assert_eq!(sortie_apres(&dedans, au_frigo, Lieu::conteneur(4.0), 700), None);
        assert_eq!(retour_au_meme_lieu("minecraft:beef", &sorti, Lieu::inventaire(5.0), 1_060), None);
    }

    #[test]
    fn tenue_dehors_l_hiver_une_pomme_de_terre_ne_gele_pas_d_un_coup_au_coffre() {
        let id = "minecraft:potato";
        let six_heures = 6_000;
        let tenue = Marque { t: Some(-5.0), ..Marque::fraiche(0) };
        let gelee = |m: &Marque, quand: i64| {
            gele(vieillir(id, m.etat(), quand - m.vu, Lieu::conteneur(-5.0)).unwrap().gel)
        };
        assert!(gelee(&tenue, 2 * six_heures), "sans solde, le temps en main compte au coffre");
        let v = vieillir(id, tenue.etat(), 2 * six_heures, Lieu::inventaire(-5.0)).unwrap();
        let soldee = Marque::apres(v, tenue.filiation, 2 * six_heures, Some(-5.0));
        assert!(!gelee(&soldee, 2 * six_heures + 60));
    }

    #[test]
    fn l_hiver_un_aller_retour_au_coffre_froid_ne_separe_pas() {
        let id = "minecraft:beef";
        let frais = Marque { t: Some(5.0), ..Marque::fraiche(0) };
        let range = Marque { filiation: filiation_apres(id, &frais, Lieu::conteneur(5.0), Some(5.0)), ..frais };
        assert!(range.filiation.branche > 0, "la première fois compte");
        let repris = Marque { filiation: filiation_apres(id, &range, Lieu::inventaire(5.0), None), ..range };
        assert_eq!(filiation_apres(id, &repris, Lieu::conteneur(5.0), Some(5.0)), range.filiation);
        // Repris et réchauffé en route : il a quitté le froid.
        let chaud = Marque { t: Some(20.0), ..repris };
        assert_ne!(filiation_apres(id, &chaud, Lieu::conteneur(5.0), Some(5.0)), range.filiation);
        assert_ne!(filiation_apres(id, &repris, Lieu::conteneur(5.0), Some(20.0)), range.filiation);
        // Réchauffé, puis revu au froid avant le dépôt : ouvrir un conteneur solde le sac à l'air de la
        // chambre froide (contre-revue de l'alpha.4, A4-M3).
        let sac = |m: &Marque, t| Marque { t: Some(t), filiation: filiation_apres(id, m, Lieu::inventaire(t), None), ..*m };
        let solde = sac(&sac(&repris, 20.0), 5.0);
        assert_ne!(filiation_apres(id, &solde, Lieu::conteneur(5.0), Some(5.0)), range.filiation);
        let reste_au_froid = sac(&sac(&repris, 5.0), 4.0);
        assert_eq!(filiation_apres(id, &reste_au_froid, Lieu::conteneur(5.0), Some(5.0)), range.filiation);
    }

    #[test]
    fn seuls_les_fours_gardent_leur_sortie_sans_marque() {
        assert!(["furnace", "smoker", "blast_furnace"].iter().all(|n| fours::est_un_four(&format!("minecraft:{n}"))));
        assert!(!fours::est_un_four("minecraft:chest") && !fours::est_un_four("minecraft:barrel"));
    }

    #[test]
    fn des_marques_differentes_dans_un_groupe_s_alignent() {
        let a = Marque::fraiche(10);
        let b = Marque { vu: 20, ..a };
        assert!(!marques_a_aligner(&[Some(a), Some(a)]));
        assert!(marques_a_aligner(&[Some(a), Some(b)]));
        assert!(!marques_a_aligner(&[Some(a)]));
    }

    #[test]
    fn une_temperature_de_glaciere_ne_suit_pas_l_aliment_au_desert() {
        // P5-E-M1 : sorti de la glacière (-5 °C) et rangé au désert (40 °C) dans la minute.
        let glaciere = Marque { age: 1.0, t: Some(-5.0), ..Marque::fraiche(0) };
        let v = |age, gel| Vieilli { age, gel, degel: 0.0 };
        assert!(a_reecrire("minecraft:beef", &glaciere, &v(1.0, 0.0), 40.0, false, true), "la vitesse change");
        assert!(!a_reecrire("minecraft:beef", &glaciere, &v(1.0, 0.0), -2.0, false, true), "même régime, même âge");
        assert!(a_reecrire("minecraft:beef", &glaciere, &v(1.02, 0.0), -2.0, false, true), "l'âge a bougé");
        let tiede = Marque { t: Some(20.0), ..glaciere };
        assert!(!a_reecrire("minecraft:beef", &tiede, &v(1.0, 0.0), 22.0, false, true));
        assert!(a_reecrire("minecraft:beef", &Marque { t: None, ..glaciere }, &v(1.0, 0.0), 22.0, false, true));
        assert!(a_reecrire("minecraft:beef", &glaciere, &v(1.0, 7.0), -2.0, false, true), "il s'est congelé");
        // Même vitesse (réfrigérateur), mais sorti du froid : il doit noter la température pour dégeler.
        let congele = Marque { gel: 7.0, ..glaciere };
        assert!(a_reecrire("minecraft:beef", &congele, &v(1.0, 7.0), 3.0, true, true), "sorti du froid");
        assert!(!a_reecrire("minecraft:beef", &congele, &v(1.0, 7.0), -3.0, true, true), "toujours au froid");
        // Une marque d'avant le reflet : réécrite pour le prendre.
        assert!(a_reecrire("minecraft:beef", &congele, &v(1.0, 7.0), -3.0, false, true), "sans reflet");
        // Le dégel avance : noté dans le sac, pas dans les mains.
        let degele = Vieilli { age: 1.0, gel: 7.0, degel: 1.2 };
        let au_chaud = Marque { t: Some(20.0), ..congele };
        assert!(a_reecrire("minecraft:beef", &au_chaud, &degele, 20.0, true, true), "dégel du sac");
        assert!(!a_reecrire("minecraft:beef", &au_chaud, &degele, 20.0, true, false), "dégel des mains");
        // Congelé, passer de 20 à 12 °C ne réécrit rien : seul 0 °C compte.
        assert!(!a_reecrire("minecraft:beef", &au_chaud, &v(1.0, 7.0), 12.0, true, false));
    }

    #[test]
    fn un_aliment_tenu_vieillit_jusqu_au_depart_avant_la_reconnexion() {
        // P5-E-M1 : tenu deux jours (48 000 tics) à 20 °C, puis le joueur part.
        let tenu = Marque { age: 0.5, t: Some(20.0), ..Marque::fraiche(1_000) };
        let depart = depart_du_sac([Marque { vu: 49_000, ..tenu }, Marque { vu: 30_000, ..tenu }].into_iter());
        assert_eq!(depart, Some((49_000, Some(20.0))));
        let r = rattraper("minecraft:beef", tenu, depart);
        assert_eq!(r.vu, 49_000);
        assert!((r.age - 2.5).abs() < 1e-3, "{}", r.age);
        // sans départ connu, ou une marque plus récente que le départ : rien ne change
        assert_eq!(rattraper("minecraft:beef", tenu, None), tenu);
        assert_eq!(rattraper("minecraft:beef", tenu, Some((500, Some(20.0)))), tenu);
        // un aliment sans température notée prend celle du départ
        let sans_t = Marque { t: None, ..tenu };
        assert_eq!(rattraper("minecraft:beef", sans_t, depart).t, Some(20.0));
        // sorti d'un frigo et tenu jusqu'au départ : la sortie ouvre sa branche
        let du_frigo = Marque { t: Some(4.0), filiation: Filiation { lot: 0, branche: 1, conteneur: true }, ..tenu };
        let r = rattraper("minecraft:beef", du_frigo, depart);
        assert!(r.filiation.branche > 1 && !r.filiation.conteneur);
    }

    #[test]
    fn l_infobulle_ne_dit_que_ce_que_le_serveur_a_marque() {
        assert_eq!(ligne("minecraft:beef", None), None);
        assert_eq!(ligne("minecraft:beef", m(1.5)), Some(("fraicheur_jour", vec!["1".into()])));
        assert_eq!(ligne("minecraft:beef", m(0.0)), Some(("fraicheur_jours", vec!["3".into()])));
        assert_eq!(ligne("minecraft:beef", m(2.5)), Some(("fraicheur_moins_d_un_jour", vec![])));
        assert_eq!(ligne("minecraft:beef", m(9.0)), Some(("fraicheur_avarie", vec![])));
        assert_eq!(ligne("minecraft:wheat", m(90.0)), Some(("fraicheur_compost", vec![])));
        assert_eq!(ligne("realistic_survival:preserves", m(3.0)), Some(("fraicheur_jours", vec!["115".into()])));
        assert_eq!(ligne("minecraft:stone", m(0.0)), None);
    }

    #[test]
    fn une_marque_d_avant_le_degel_se_lit_et_se_reecrit() {
        // Une marque d'une sauvegarde d'avant le 17/12/2026 : `gel` sans `degel`.
        let mut c = Compound::new();
        c.insert("age".into(), Tag::Float(0.7f32.to_bits()));
        c.insert("vu".into(), Tag::Long(42));
        c.insert("t".into(), Tag::Float((-4.0f32).to_bits()));
        c.insert("gel".into(), Tag::Float(9.0f32.to_bits()));
        let m = marque_lue(&c).expect("marque lue");
        assert_eq!((m.age, m.vu, m.t, m.gel, m.degel), (0.7, 42, Some(-4.0), 9.0, 0.0));
        assert!(gele(m.gel));
        // Réécrite, elle garde tout et note le dégel ; relue, elle est la même.
        let n = Marque { degel: 1.5, ..m };
        assert_eq!(marque_lue(&donnees_de(&n)), Some(n));
        // Un aliment jamais froid n'écrit ni `gel` ni `degel`.
        let frais = donnees_de(&Marque::fraiche(3));
        assert!(!frais.contains_key(&"gel".into()) && !frais.contains_key(&"degel".into()));
        // Des heures hostiles (NaN, négatives, démesurées) se lisent et s'écrivent bornées.
        c.insert("gel".into(), Tag::Float(f32::NAN.to_bits()));
        c.insert("degel".into(), Tag::Float(1e30f32.to_bits()));
        let h = marque_lue(&c).unwrap();
        assert_eq!((h.gel, h.degel), (0.0, conservation::HEURES_POUR_DEGELER));
        let ecrite = marque_lue(&donnees_de(&Marque { gel: 1e30, degel: -3.0, ..m })).unwrap();
        assert!(ecrite.gel <= 10_000.0 && ecrite.degel == 0.0);
        // Une marque écrite à la main, en entiers, se lit.
        let mut e = Compound::new();
        e.insert("vu".into(), Tag::Int(5));
        e.insert("age".into(), Tag::Int(2));
        e.insert("gel".into(), Tag::Byte(8));
        e.insert("t".into(), Tag::Short(-3));
        let m_e = marque_lue(&e).unwrap();
        assert_eq!((m_e.age, m_e.gel, m_e.t), (2.0, 8.0, Some(-3.0)));
        // Sans date, pas de marque.
        c.remove(&"vu".into());
        assert_eq!(marque_lue(&c), None);
    }

    #[test]
    fn un_vieux_gel_revenu_au_chaud_n_est_pas_congele() {
        // Avant le 17/12/2026, `gel` ne retombait jamais : un aliment passé 6 heures au froid puis
        // revenu au chaud (température notée 20 °C) se mangeait. Il n'est pas congelé au chargement.
        let mut c = Compound::new();
        c.insert("vu".into(), Tag::Long(1));
        c.insert("t".into(), Tag::Float(20.0f32.to_bits()));
        c.insert("gel".into(), Tag::Float(8.0f32.to_bits()));
        assert_eq!(marque_lue(&c).unwrap().gel, 0.0);
        // Resté au froid (température notée sous 0 °C) : congelé.
        c.insert("t".into(), Tag::Float((-3.0f32).to_bits()));
        assert!(gele(marque_lue(&c).unwrap().gel));
        // Une marque de la version 2 garde son gel, quelle que soit sa température notée.
        c.insert("t".into(), Tag::Float(20.0f32.to_bits()));
        c.insert("v".into(), Tag::Int(VERSION));
        assert!(gele(marque_lue(&c).unwrap().gel));
        assert!(donnees_de(&Marque::fraiche(0)).contains_key(&"v".into()));
    }

    #[test]
    fn le_reflet_vient_avec_le_gel_et_part_sans_trace() {
        let mut p = Compound::new();
        p.insert("minecraft:custom_data".into(), Tag::Compound(Compound::new()));
        let avec = patch_avec_reflet(&p, true).expect("le reflet vient");
        assert_eq!(avec.get(&REFLET.into()), Some(&Tag::Byte(1)));
        assert!(avec.contains_key(&"minecraft:custom_data".into()));
        assert_eq!(patch_avec_reflet(&avec, true), None, "déjà là");
        let sans = patch_avec_reflet(&avec, false).expect("le reflet part");
        assert_eq!(sans, p, "plus aucune trace du reflet");
        assert_eq!(patch_avec_reflet(&p, false), None, "rien à ôter");
        // Un retrait du reflet posé ailleurs ne l'emporte pas sur le gel.
        let mut r = p.clone();
        r.insert(format!("!{REFLET}").as_str().into(), Tag::Compound(Compound::new()));
        r.insert(REFLET.into(), Tag::Byte(1));
        let corrige = patch_avec_reflet(&r, true).expect("le retrait part");
        assert!(!corrige.contains_key(&format!("!{REFLET}").as_str().into()));
    }

    #[test]
    fn la_ligne_congele_suit_l_aliment() {
        assert_eq!(cle_congele("minecraft:beef", 0.5), "fraicheur_congele");
        assert_eq!(cle_congele("minecraft:potato", 99.0), "fraicheur_congele_avarie");
        assert_eq!(cle_congele("minecraft:wheat", 0.0), "fraicheur_congele_garde");
    }

    #[test]
    fn le_titre_dit_la_temperature_et_le_regime() {
        assert_eq!(cle_du_regime(-6.0), "conteneur_congelation");
        assert_eq!(cle_du_regime(0.0), "conteneur_refrigere");
        assert_eq!(cle_du_regime(8.0), "conteneur_refrigere");
        assert_eq!(cle_du_regime(12.0), "conteneur_cave");
        assert_eq!(cle_du_regime(20.0), "conteneur_tempere");
        assert_eq!(cle_du_regime(30.0), "conteneur_chaud");
        // L'arrondi ne contredit jamais le régime : une décimale près d'un seuil, et jamais
        // « 0,0 °C · congélation » ni « 8,0 °C · cave » dans les 0,05 °C d'un seuil (FROID-m1).
        assert_eq!(affichage_temperature_titre(-6.2).1, 0);
        assert_eq!(affichage_temperature_titre(3.4).1, 0);
        assert_eq!(affichage_temperature_titre(7.6).1, 0);
        assert_eq!(affichage_temperature_titre(-0.3), (-0.3, 1));
        assert_eq!(affichage_temperature_titre(8.3), (8.3, 1));
        assert_eq!(affichage_temperature_titre(14.4), (14.4, 1));
        assert_eq!(affichage_temperature_titre(26.2), (26.2, 1));
        for &t in &[-0.03_f32, -0.001, 8.03, 14.03, 26.03] {
            let (affiche, chiffres) = affichage_temperature_titre(t);
            assert_eq!(chiffres, 1, "une décimale attendue pour {t}");
            assert_eq!(
                conservation::regime(affiche),
                conservation::regime(t),
                "la valeur affichée {affiche} doit rester dans le régime de {t}"
            );
        }
        assert!(titre_a_gauche("minecraft:generic_9x3") && titre_a_gauche("minecraft:generic_9x6"));
        assert!(titre_a_gauche("minecraft:shulker_box") && !titre_a_gauche("minecraft:furnace"));
    }

    #[test]
    fn deux_piles_congelees_a_dates_differentes_s_alignent_pour_s_empiler() {
        // Deux piles congelées avec le même âge mais des `(vu, t)` différents doivent être
        // détectées pour réécriture afin que leurs `donnees_de` coïncident (FROID-M2).
        let v = Vieilli { age: 0.05, gel: conservation::HEURES_POUR_GELER, degel: 0.0 };
        let m_a = Marque::apres(v, Filiation::du_jour(0), 6_000, Some(-5.1));
        let m_b = Marque::apres(v, Filiation::du_jour(0), 12_000, Some(-4.9));
        assert!(congeles_a_aligner(&[(Some(m_a), v), (Some(m_b), v)]));
        assert_ne!(donnees_de(&m_a), donnees_de(&m_b));

        // Une fois réécrites au même instant/lieu, les marques sont identiques et ne redéclenchent plus.
        let aligne_a = Marque::apres(v, Filiation::du_jour(0), 12_000, Some(-5.0));
        let aligne_b = Marque::apres(v, Filiation::du_jour(0), 12_000, Some(-5.0));
        assert_eq!(donnees_de(&aligne_a), donnees_de(&aligne_b));
        assert!(!congeles_a_aligner(&[(Some(aligne_a), v), (Some(aligne_b), v)]));

        // Deux âges distincts ne déclenchent pas d'alignement inutile.
        let v2 = Vieilli { age: 1.5, ..v };
        assert!(!congeles_a_aligner(&[(Some(m_a), v), (Some(Marque::apres(v2, Filiation::du_jour(0), 12_000, Some(-4.9))), v2)]));
    }

    #[test]
    fn les_heures_de_gel_partiel_declenchent_la_reecriture() {
        // Une heure dans un coffre à −5 °C vieillit l'aliment de moins de 0,01 jour (ECART_REECRITURE),
        // mais accumule 1 h de gel : la marque doit être réécrite pour ne pas la perdre (FROID-m2).
        let avant = Marque { age: 0.0, vu: 0, t: Some(-5.0), gel: 0.0, degel: 0.0, filiation: Filiation::du_jour(0), sortie: None };
        let apres = Vieilli { age: 0.008, gel: 1.0, degel: 0.0 };
        assert!(a_reecrire("minecraft:beef", &avant, &apres, -5.0, false, true));
        // Une fois congelé (gel plafonné à 6 h), pas de réécriture inutile au même régime.
        let f = Vieilli { age: 0.05, gel: conservation::HEURES_POUR_GELER, degel: 0.0 };
        let deja = Marque::apres(f, Filiation::du_jour(0), 6_000, Some(-5.0));
        assert!(!a_reecrire("minecraft:beef", &deja, &f, -5.0, module_actif(), true));
    }

    #[test]
    fn rattraper_ne_deborde_pas_sur_dates_extremes() {
        // Une marque hostile `vu = i64::MIN` ne doit pas paniquer en debug sur `fin - m.vu` (FROID-m5).
        let hostile = Marque { age: 0.0, vu: i64::MIN, t: Some(20.0), gel: 0.0, degel: 0.0, filiation: Filiation::du_jour(0), sortie: None };
        let r = rattraper("minecraft:beef", hostile, Some((1000, Some(20.0))));
        assert_eq!(r.vu, 1000);
        assert!(r.age.is_finite());
    }
}
