//! L'état gardé dans la sauvegarde (pièces jointes) et l'état partagé en mémoire.
//! Seul ce fichier déclare des `AttachmentType` (règle 3 de l'architecture).

use std::collections::HashMap;
use std::any::Any;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use mod_api::{AttachmentCodec, AttachmentError, AttachmentStore, AttachmentType, Compound, Holder, OwnerAttachmentType, Tag};

use crate::domaine::hydratation::Soif;
use crate::domaine::maladie::Maladie;
use crate::domaine::meteo::{Ciel, MeteoJour};
use crate::domaine::nutrition::Nutrition;
use crate::domaine::reglages::Reglages;
use crate::domaine::saisons::Famille;

pub const MOD_ID: &str = "realistic_survival";

/// Borne des jours lus d'une sauvegarde (environ 2,7 millions d'années de jeu) : pas de débordement.
pub const MAX_JOURS: i64 = 1_000_000_000;
/// Et tant de tics : un écart entre deux dates d'une sauvegarde abîmée ne déborde jamais.
const MAX_TICS: i64 = MAX_JOURS * 24_000;

// ---------------------------------------------------------------- lecture et écriture des compounds

fn ecrire_f32(c: &mut Compound, cle: &str, v: f32) {
    c.insert(cle.into(), Tag::Float(v.to_bits()));
}

fn ecrire_i64(c: &mut Compound, cle: &str, v: i64) {
    c.insert(cle.into(), Tag::Long(v));
}

/// Lit un nombre ; une valeur absente, NaN ou infinie (sauvegarde retouchée) redonne le défaut.
fn lire_f32(c: &Compound, cle: &str, defaut: f32) -> f32 {
    let v = match c.get(&cle.into()) {
        Some(Tag::Float(b)) => f32::from_bits(*b),
        Some(Tag::Double(b)) => f64::from_bits(*b) as f32,
        Some(Tag::Int(i)) => *i as f32,
        _ => defaut,
    };
    if v.is_finite() { v } else { defaut }
}

/// Lit un nombre borné.
fn lire_borne(c: &Compound, cle: &str, defaut: f32, min: f32, max: f32) -> f32 {
    lire_f32(c, cle, defaut).clamp(min, max)
}

fn lire_i64(c: &Compound, cle: &str, defaut: i64) -> i64 {
    match c.get(&cle.into()) {
        Some(Tag::Long(v)) => *v,
        Some(Tag::Int(v)) => *v as i64,
        _ => defaut,
    }
}

// ---------------------------------------------------------------- joueur

/// Version du format de `EtatJoueur`.
const VERSION_JOUEUR: i64 = 1;

/// Le compound vient d'une version plus récente du mod : il se lit comme l'état par défaut. Le
/// client s'en sert pour ne rien montrer plutôt qu'un état inventé.
pub(crate) fn format_joueur_inconnu(c: &Compound) -> bool {
    lire_i64(c, "v", 0) > VERSION_JOUEUR
}

/// Tout ce que le mod sait d'un joueur. Calculé par le serveur, copié au client.
#[derive(Clone, Debug, PartialEq)]
pub struct EtatJoueur {
    pub t_corps: f32,
    pub mouillure: f32,
    pub acclimatation: f32,
    pub soif: Soif,
    pub nutrition: Nutrition,
    /// Maladie de l'eau souillée (§9.4).
    pub maladie: Maladie,
    /// Jour du dernier soin par une nuit au lit (-1 : jamais) : un seul par jour de jeu.
    pub jour_soin_lit: i64,
    /// Chaleur (ou fraîcheur) interne à rendre au corps, en °C, sur 60 s.
    pub chaleur_interne: f32,
    // Valeurs affichées, recalculées chaque seconde.
    pub t_amb: f32,
    pub t_res: f32,
    pub abri: bool,
    /// Dernière température intérieure connue (pièce fermée), NaN sinon.
    pub t_interieur: f32,
    // Calendrier et météo, pour le client.
    pub jour: i64,
    pub ciel: u8,
    pub vent: f32,
    pub vague: f32,
    /// Air que le corps sent, en % (100 : rien à montrer) : le client en tire les bulles et le
    /// souffle.
    pub air: u8,
    /// Famille de climat et « sous terre » du lieu du joueur, calculés par le serveur : le client ne
    /// lit pas les biomes (G-F1).
    pub famille: u8,
    pub sous_terre: bool,
    /// Le mod a déjà dit à ce joueur que la glace se récolte à la pioche (une fois par joueur).
    pub conseil_pioche: bool,
    /// Part du sol couvert de neige autour du joueur, 0 à 100 %, comptée par le serveur (`jeu::sol`) :
    /// le client en tire la réverbération (§7.4 c, lot « sol »).
    pub neige_sol: u8,
    /// Il neige chez le joueur d'après l'air du mod (`climat::neige_ici`) alors que le jeu y
    /// dessinerait de la pluie : le client montre des flocons et atténue la pluie (arbitrage C1).
    pub neige_dessinee: bool,
    /// Le mod a déjà dit à ce joueur quand la neige tient (première neige posée près de lui, E7).
    pub conseil_neige: bool,
    /// Le ciel du jour, tel que le serveur le règle (D5 du lot « jour ») : le client dessine le même
    /// jour que celui de l'horloge, quels que soient ses propres réglages.
    pub jour_actif: bool,
    /// `amplitude_jour` du serveur, en % (0 à 100).
    pub amplitude_jour: u8,
    pub jours_par_saison: u32,
    /// « La longue nuit » court (cartes de l'hiver) : le client dessine le même soleil bas.
    pub longue_nuit: bool,
    /// Décalage du calendrier (`/survie saison fixer`), en jours.
    pub decalage: i64,
    /// Le mod a déjà dit à ce joueur que les nuits d'hiver sont longues (E2).
    pub conseil_nuit: bool,
    /// La pluie des tropiques chez le joueur, calculée par le serveur (lot « amplitudes », revue S1,
    /// F5) : un octet de drapeaux `TROPIQUES_*` et `PLUIE_MASQUEE`. Le client dessine d'après lui,
    /// pas d'après ses propres réglages.
    pub tropiques: u8,
    /// Le dernier jour du monde où le mod a annoncé l'hiver à ce joueur (revue E5) : une annonce
    /// par jour au plus. `i64::MIN` : jamais.
    pub annonce_hiver: i64,
}

/// `EtatJoueur::tropiques` : la règle des tropiques vaut chez le joueur (famille tropicale, module
/// Météo allumé sur le serveur, `meteo::tropiques`).
pub const TROPIQUES_ACTIFS: u8 = 1;
/// Les saisons du serveur sont allumées : la mousson existe.
pub const TROPIQUES_MOUSSON: u8 = 2;
/// Le mod a déjà présenté au joueur la pluie des tropiques (revue E5), une fois.
pub const TROPIQUES_CONSEIL: u8 = 0x80;
/// Lieu sec où le jeu dessinerait la pluie (rivière ou plage d'un désert ou d'une savane,
/// `climat::famille_du_lieu`) : le client la masque. Le bit 4 (gouttes de la savane) n'existe plus
/// depuis que la savane est sèche (16/12/2026) : il s'efface à la lecture.
pub const PLUIE_MASQUEE: u8 = 8;
/// Les saisons du serveur sont allumées, partout (revue S6) : le client colore la végétation
/// d'après elles, pas d'après ses propres réglages. Le bit 4 reste libre (voir `PLUIE_MASQUEE`).
pub const SAISONS_DU_SERVEUR: u8 = 0x20;
/// Le voyage (tente, réchaud, page Route) et les cartes agissent sur ce serveur : la configuration du mod n'est pas
/// synchronisée, le client suit ces bits et non la sienne (contre-revue du 28/12/2026, M5).
pub const VOYAGE_DU_SERVEUR: u8 = 0x10;
pub const CARTES_DU_SERVEUR: u8 = 0x40;
const MODULES_DU_SERVEUR: u8 = SAISONS_DU_SERVEUR | VOYAGE_DU_SERVEUR | CARTES_DU_SERVEUR;
const TROPIQUES_BITS: u8 = TROPIQUES_ACTIFS | TROPIQUES_MOUSSON | PLUIE_MASQUEE | MODULES_DU_SERVEUR | TROPIQUES_CONSEIL;

/// `EtatJoueur::tropiques` avec les modules allumés sur ce serveur, le reste gardé.
pub fn avec_les_modules(tropiques: u8, m: &crate::domaine::reglages::Modules) -> u8 {
    let bit = |allume: bool, b: u8| if allume { b } else { 0 };
    (tropiques & !MODULES_DU_SERVEUR)
        | bit(m.saisons, SAISONS_DU_SERVEUR)
        | bit(m.voyage, VOYAGE_DU_SERVEUR)
        | bit(m.cartes_des_saisons(), CARTES_DU_SERVEUR)
}

/// Le code de `EtatJoueur::tropiques` pour un lieu, le conseil déjà donné gardé.
pub fn code_tropiques(avant: u8, actifs: bool, saisons: bool, sec: bool) -> u8 {
    let mut c = avant & (TROPIQUES_CONSEIL | VOYAGE_DU_SERVEUR | CARTES_DU_SERVEUR);
    if saisons {
        c |= SAISONS_DU_SERVEUR;
    }
    if sec && !actifs {
        c |= PLUIE_MASQUEE;
    }
    if actifs {
        c |= TROPIQUES_ACTIFS;
        if saisons {
            c |= TROPIQUES_MOUSSON;
        }
    }
    c
}

impl EtatJoueur {
    /// Le réglage du ciel envoyé par le serveur.
    pub fn reglage_jour(&self) -> crate::domaine::jour::ReglageJour {
        crate::domaine::jour::ReglageJour {
            actif: self.jour_actif,
            amplitude: self.amplitude_jour.min(100) as f32 / 100.0,
            jours_par_saison: self.jours_par_saison.clamp(1, 10_000),
            longue_nuit: self.longue_nuit,
        }
    }
}

/// Toutes les familles de climat, dans l'ordre de leur code (`Famille as u8`). Un test vérifie que
/// la liste suit l'énumération (contre-revue passe 5, AMP-B1 : un plafond `.min(6)` changeait la
/// savane en End).
pub const FAMILLES: [crate::domaine::saisons::Famille; 8] = {
    use crate::domaine::saisons::Famille;
    [
        Famille::Temperee,
        Famille::Froide,
        Famille::Aride,
        Famille::Tropicale,
        Famille::Ocean,
        Famille::Nether,
        Famille::End,
        Famille::Savane,
    ]
};

/// La famille d'un code connu ; `None` pour un code qu'aucune famille ne porte (sauvegarde abîmée,
/// version plus récente).
pub fn famille_connue(code: u8) -> Option<crate::domaine::saisons::Famille> {
    FAMILLES.get(code as usize).copied()
}

/// La famille de climat d'un code de `EtatJoueur::famille` : un code inconnu compte pour tempéré.
pub fn famille_depuis(code: u8) -> crate::domaine::saisons::Famille {
    famille_connue(code).unwrap_or(crate::domaine::saisons::Famille::Temperee)
}

impl Default for EtatJoueur {
    fn default() -> Self {
        EtatJoueur {
            t_corps: 37.0,
            mouillure: 0.0,
            acclimatation: 0.0,
            soif: Soif::default(),
            nutrition: Nutrition::default(),
            maladie: Maladie::default(),
            jour_soin_lit: -1,
            chaleur_interne: 0.0,
            t_amb: 20.0,
            t_res: 20.0,
            abri: false,
            t_interieur: f32::NAN,
            jour: 0,
            ciel: 0,
            vent: 0.0,
            vague: 0.0,
            famille: 0,
            sous_terre: false,
            conseil_pioche: false,
            air: 100,
            neige_sol: 0,
            neige_dessinee: false,
            conseil_neige: false,
            jour_actif: false,
            amplitude_jour: 100,
            jours_par_saison: 28,
            longue_nuit: false,
            decalage: 0,
            conseil_nuit: false,
            tropiques: 0,
            annonce_hiver: i64::MIN,
        }
    }
}

impl EtatJoueur {
    /// État du corps, avec la règle « graisses basses : frissons plus tôt » si la nutrition est active.
    /// Seule source de cette règle (serveur, commande et HUD l'appellent).
    pub fn etat_corps(&self, r: &Reglages) -> crate::domaine::corps::EtatCorps {
        crate::domaine::corps::etat(self.t_corps, r, self.graisses_basses(r))
    }

    /// Les graisses manquent, module nutrition actif : les frissons viennent plus tôt.
    pub fn graisses_basses(&self, r: &Reglages) -> bool {
        crate::domaine::nutrition::graisses_basses(r.modules.nutrition, &self.nutrition.jauges)
    }

    pub fn meteo(&self) -> MeteoJour {
        MeteoJour {
            ciel: Ciel::depuis_code(self.ciel),
            vent_moyen: self.vent,
            vague: self.vague,
            ..MeteoJour::default()
        }
    }

    /// Remise à neuf à la réapparition : le corps et la soif repartent, l'acclimatation et les
    /// habitudes alimentaires restent.
    pub fn reapparition(&mut self) {
        let garde = (self.acclimatation, self.nutrition.derniers.clone());
        // Le calendrier, la météo et le lieu restent : sinon le HUD et le ciel passent une seconde
        // au premier jour du printemps (G-F15).
        *self = EtatJoueur {
            acclimatation: garde.0,
            jour: self.jour,
            ciel: self.ciel,
            vent: self.vent,
            vague: self.vague,
            t_amb: self.t_amb,
            t_res: self.t_res,
            famille: self.famille,
            sous_terre: self.sous_terre,
            conseil_pioche: self.conseil_pioche,
            neige_sol: self.neige_sol,
            neige_dessinee: self.neige_dessinee,
            conseil_neige: self.conseil_neige,
            jour_actif: self.jour_actif,
            amplitude_jour: self.amplitude_jour,
            jours_par_saison: self.jours_par_saison,
            longue_nuit: self.longue_nuit,
            decalage: self.decalage,
            conseil_nuit: self.conseil_nuit,
            tropiques: self.tropiques,
            annonce_hiver: self.annonce_hiver,
            ..EtatJoueur::default()
        };
        self.nutrition.derniers = garde.1;
    }
}

fn encoder_joueur(e: &EtatJoueur) -> Result<Compound, AttachmentError> {
    let mut c = Compound::new();
    ecrire_i64(&mut c, "v", VERSION_JOUEUR);
    ecrire_f32(&mut c, "t_corps", e.t_corps);
    ecrire_f32(&mut c, "mouillure", e.mouillure);
    ecrire_f32(&mut c, "acclimatation", e.acclimatation);
    ecrire_f32(&mut c, "soif", e.soif.niveau);
    ecrire_f32(&mut c, "soif_reserve", e.soif.reserve);
    for (i, j) in e.nutrition.jauges.iter().enumerate() {
        ecrire_f32(&mut c, &format!("nutrition{i}"), *j);
    }
    let repas: Vec<Tag> = e
        .nutrition
        .derniers
        .iter()
        .map(|d| Tag::String(d.as_str().into()))
        .collect();
    c.insert("repas".into(), Tag::List(repas));
    ecrire_f32(&mut c, "gravite", e.maladie.gravite);
    ecrire_f32(&mut c, "incubation", e.maladie.incubation);
    ecrire_f32(&mut c, "calme", e.maladie.calme);
    ecrire_f32(&mut c, "apaise", e.maladie.apaise);
    ecrire_f32(&mut c, "minute_maladie", e.maladie.minute);
    ecrire_i64(&mut c, "maladie_avarie", e.maladie.avarie as i64);
    ecrire_i64(&mut c, "jour_soin_lit", e.jour_soin_lit);
    ecrire_f32(&mut c, "chaleur_interne", e.chaleur_interne);
    ecrire_f32(&mut c, "t_amb", e.t_amb);
    ecrire_f32(&mut c, "t_res", e.t_res);
    c.insert("abri".into(), Tag::Byte(e.abri as i8));
    ecrire_f32(&mut c, "t_interieur", e.t_interieur);
    ecrire_i64(&mut c, "jour", e.jour);
    c.insert("ciel".into(), Tag::Byte(e.ciel as i8));
    ecrire_f32(&mut c, "vent", e.vent);
    ecrire_f32(&mut c, "vague", e.vague);
    c.insert("famille".into(), Tag::Byte(e.famille as i8));
    c.insert("sous_terre".into(), Tag::Byte(e.sous_terre as i8));
    c.insert("conseil_pioche".into(), Tag::Byte(e.conseil_pioche as i8));
    c.insert("air".into(), Tag::Byte(e.air.min(100) as i8));
    c.insert("neige_sol".into(), Tag::Byte(e.neige_sol.min(100) as i8));
    c.insert("neige_dessinee".into(), Tag::Byte(e.neige_dessinee as i8));
    c.insert("conseil_neige".into(), Tag::Byte(e.conseil_neige as i8));
    c.insert("jour_actif".into(), Tag::Byte(e.jour_actif as i8));
    c.insert("amplitude_jour".into(), Tag::Byte(e.amplitude_jour.min(100) as i8));
    ecrire_i64(&mut c, "jours_par_saison", e.jours_par_saison as i64);
    c.insert("longue_nuit".into(), Tag::Byte(e.longue_nuit as i8));
    ecrire_i64(&mut c, "decalage_ciel", e.decalage);
    ecrire_i64(&mut c, "annonce_hiver", e.annonce_hiver);
    c.insert("conseil_nuit".into(), Tag::Byte(e.conseil_nuit as i8));
    c.insert("tropiques".into(), Tag::Byte(e.tropiques as i8));
    Ok(c)
}

fn decoder_joueur(c: &Compound) -> Result<EtatJoueur, AttachmentError> {
    let d = EtatJoueur::default();
    // Un format plus récent que celui du mod redonne l'état par défaut plutôt que de casser.
    if format_joueur_inconnu(c) {
        return Ok(d);
    }
    let mut jauges = d.nutrition.jauges;
    for (i, j) in jauges.iter_mut().enumerate() {
        *j = lire_f32(c, &format!("nutrition{i}"), *j).clamp(0.0, 100.0);
    }
    let derniers = match c.get(&"repas".into()) {
        Some(Tag::List(l)) => l
            .iter()
            .filter_map(|t| match t {
                Tag::String(s) => s.to_string().ok(),
                _ => None,
            })
            // Un identifiant d'objet tient en moins de 96 octets ; le reste est ignoré.
            .filter(|s| s.len() <= 96)
            .take(5)
            .collect(),
        _ => Vec::new(),
    };
    let octet = |cle: &str| match c.get(&cle.into()) {
        Some(Tag::Byte(b)) => *b as u8,
        _ => 0,
    };
    Ok(EtatJoueur {
        t_corps: lire_f32(c, "t_corps", d.t_corps).clamp(20.0, 45.0),
        mouillure: lire_f32(c, "mouillure", 0.0).clamp(0.0, 1.0),
        acclimatation: lire_f32(c, "acclimatation", 0.0).clamp(-1.0, 1.0),
        soif: Soif {
            niveau: lire_f32(c, "soif", d.soif.niveau).clamp(0.0, 20.0),
            reserve: lire_f32(c, "soif_reserve", d.soif.reserve).clamp(0.0, 20.0),
        },
        nutrition: Nutrition { jauges, derniers },
        maladie: lire_maladie(c),
        jour_soin_lit: lire_i64(c, "jour_soin_lit", -1).clamp(-1, MAX_JOURS),
        chaleur_interne: lire_borne(c, "chaleur_interne", 0.0, -5.0, 5.0),
        t_amb: lire_borne(c, "t_amb", d.t_amb, -80.0, 120.0),
        t_res: lire_borne(c, "t_res", d.t_res, -80.0, 120.0),
        abri: octet("abri") != 0,
        // NaN veut dire « pas de pièce fermée » : seule valeur non finie admise.
        t_interieur: match c.get(&"t_interieur".into()) {
            Some(Tag::Float(b)) if f32::from_bits(*b).is_finite() => {
                f32::from_bits(*b).clamp(-80.0, 120.0)
            }
            _ => f32::NAN,
        },
        jour: lire_i64(c, "jour", 0).clamp(-MAX_JOURS, MAX_JOURS),
        ciel: octet("ciel").min(3),
        vent: lire_borne(c, "vent", 0.0, 0.0, 200.0),
        vague: lire_borne(c, "vague", 0.0, -20.0, 20.0),
        // Un code inconnu est refusé : tempéré (0), jamais une autre famille par troncature (AMP-B1).
        famille: famille_connue(octet("famille")).map_or(0, |f| f as u8),
        sous_terre: octet("sous_terre") != 0,
        conseil_pioche: octet("conseil_pioche") != 0,
        // Absent d'un état d'avant ce champ : un air bon, pas une asphyxie.
        air: if c.contains_key(&"air".into()) { octet("air").min(100) } else { 100 },
        neige_sol: octet("neige_sol").min(100),
        neige_dessinee: octet("neige_dessinee") != 0,
        conseil_neige: octet("conseil_neige") != 0,
        jour_actif: octet("jour_actif") != 0,
        amplitude_jour: match c.get(&"amplitude_jour".into()) {
            Some(Tag::Byte(b)) => (*b as u8).min(100),
            _ => 100,
        },
        jours_par_saison: lire_i64(c, "jours_par_saison", 28).clamp(1, 10_000) as u32,
        longue_nuit: octet("longue_nuit") != 0,
        decalage: lire_i64(c, "decalage_ciel", 0).clamp(-MAX_JOURS, MAX_JOURS),
        annonce_hiver: lire_i64(c, "annonce_hiver", i64::MIN),
        conseil_nuit: octet("conseil_nuit") != 0,
        tropiques: octet("tropiques") & TROPIQUES_BITS,
    })
}

/// La maladie lue d'une sauvegarde. Avant elle, le mod gardait des secondes de « contamination » :
/// un joueur sauvé malade le reste, au premier stade, sans incubation.
fn lire_maladie(c: &Compound) -> Maladie {
    if c.get(&"gravite".into()).is_none() {
        let ancienne = lire_borne(c, "contamination", 0.0, 0.0, 600.0);
        return if ancienne > 0.0 {
            Maladie {
                gravite: 10.0,
                ..Maladie::default()
            }
        } else {
            Maladie::default()
        };
    }
    let m = Maladie {
        gravite: lire_borne(c, "gravite", 0.0, 0.0, 100.0),
        incubation: lire_borne(c, "incubation", 0.0, 0.0, 600.0),
        calme: lire_borne(c, "calme", 0.0, 0.0, 600.0),
        apaise: lire_borne(c, "apaise", 0.0, 0.0, 600.0),
        minute: lire_borne(c, "minute_maladie", 0.0, 0.0, 60.0),
        avarie: lire_i64(c, "maladie_avarie", 0) == 1,
    };
    if m.gravite > 0.0 {
        m
    } else {
        Maladie::default()
    }
}

/// Une pièce jointe telle que `serveur::lire` et `serveur::ecrire` la prennent. Un `AttachmentType` synchronisé
/// part à tous les clients qui voient le porteur ; un `OwnerAttachmentType` ne part qu'au client du joueur qui la
/// porte. Toute pièce d'un joueur qui va au client est de la seconde sorte : son corps, sa maison, ses haltes et ses
/// cartes ne regardent que lui.
pub trait Piece<T: 'static> {
    /// La pièce ordinaire de même identifiant : pour son nom, son codec, et la lecture côté client.
    fn cle(&self) -> &AttachmentType<T>;
    /// La valeur, posée à son défaut si elle manque.
    fn prendre(&'static self, store: &mut dyn AttachmentStore, holder: Holder) -> Result<T, AttachmentError>;
    /// La valeur, si elle est là.
    fn presente(&'static self, store: &mut dyn AttachmentStore, holder: Holder) -> Result<Option<T>, AttachmentError>;
    fn mettre(&'static self, store: &mut dyn AttachmentStore, holder: Holder, v: T) -> Result<(), AttachmentError>;
}

impl<T: Clone + Send + Sync + 'static> Piece<T> for AttachmentType<T> {
    fn cle(&self) -> &AttachmentType<T> {
        self
    }
    fn prendre(&'static self, store: &mut dyn AttachmentStore, holder: Holder) -> Result<T, AttachmentError> {
        self.get(store, holder)
    }
    fn presente(&'static self, store: &mut dyn AttachmentStore, holder: Holder) -> Result<Option<T>, AttachmentError> {
        self.get_existing(store, holder)
    }
    fn mettre(&'static self, store: &mut dyn AttachmentStore, holder: Holder, v: T) -> Result<(), AttachmentError> {
        self.set(store, holder, v)
    }
}

fn joueur_de(holder: Holder) -> Result<u128, AttachmentError> {
    match holder {
        Holder::Player(uuid) => Ok(uuid),
        _ => Err(AttachmentError::MissingHolder),
    }
}

impl<T: Clone + Send + Sync + 'static> Piece<T> for OwnerAttachmentType<T> {
    fn cle(&self) -> &AttachmentType<T> {
        self.key()
    }
    fn prendre(&'static self, store: &mut dyn AttachmentStore, holder: Holder) -> Result<T, AttachmentError> {
        let uuid = joueur_de(holder)?;
        if envois_retenus(uuid) {
            return Ok(self.presente(store, holder)?.unwrap_or_else(self.key().default));
        }
        self.get(store, uuid)
    }
    fn presente(&'static self, store: &mut dyn AttachmentStore, holder: Holder) -> Result<Option<T>, AttachmentError> {
        let uuid = joueur_de(holder)?;
        if !envois_retenus(uuid) {
            return self.get_existing(store, uuid);
        }
        // Ce qui attend, sinon ce qui est gardé ; lu par la pièce ordinaire, qui n'envoie rien.
        let attend = verrou(&RETENUES).get(&uuid).and_then(|p| p.get(self.key().name)?.valeur.downcast_ref::<T>().cloned());
        if attend.is_some() { Ok(attend) } else { self.key().get_existing(store, holder) }
    }
    fn mettre(&'static self, store: &mut dyn AttachmentStore, holder: Holder, v: T) -> Result<(), AttachmentError> {
        let uuid = joueur_de(holder)?;
        if let Some(p) = verrou(&RETENUES).get_mut(&uuid) {
            let ecrire = move |store: &mut dyn AttachmentStore, v: Box<dyn Any>| match v.downcast::<T>() {
                Ok(v) => self.set(store, uuid, *v),
                Err(_) => Err(AttachmentError::TypeMismatch),
            };
            p.insert(self.key().name, Retenue { valeur: Box::new(v), ecrire: Box::new(ecrire) });
            return Ok(());
        }
        self.set(store, uuid, v)
    }
}

type Ecriture = Box<dyn FnOnce(&mut dyn AttachmentStore, Box<dyn Any>) -> Result<(), AttachmentError> + Send>;

/// Une valeur qui attend que le client puisse la recevoir.
struct Retenue {
    valeur: Box<dyn Any + Send>,
    ecrire: Ecriture,
}

/// Les joueurs dont le client charge encore le monde, et ce que le serveur a écrit pour eux entre-temps, par nom de
/// pièce : le corps vit, rien ne part. Une sauvegarde faite pendant cette minute au plus garde l'état d'avant.
static RETENUES: LazyLock<Mutex<HashMap<u128, HashMap<&'static str, Retenue>>>> = LazyLock::new(Mutex::default);

/// Les pièces d'un joueur qui vont à son client, et à lui seul.
fn pieces_privees() -> [&'static str; 8] {
    [
        JOUEUR.key().name,
        VENT.key().name,
        CONTENEUR.key().name,
        MUSIQUE.key().name,
        VUE_CARTES.key().name,
        COLLECTION.key().name,
        HIVER_VOILE.key().name,
        ROUTE.key().name,
    ]
}

/// À la connexion, avant que les envois soient retenus : ce qu'un monde de l'alpha.4 gardait pour tous les témoins ne
/// va plus qu'au joueur. Retenue, une pièce se lit et s'écrit sans passer par `OwnerAttachmentType`, qui le ferait ; et
/// une pièce que rien ne réécrit resterait à tous (contre-revue du 28/12/2026, M3). Rend les erreurs.
pub fn rendre_privees(store: &mut dyn AttachmentStore, uuid: u128) -> Vec<(&'static str, AttachmentError)> {
    pieces_privees()
        .into_iter()
        .filter_map(|nom| match store.sync_to_owner(Holder::Player(uuid), MOD_ID, nom, false) {
            Ok(()) | Err(AttachmentError::ReadOnlyHolder) => None,
            Err(e) => Some((nom, e)),
        })
        .collect()
}

/// Retient ce que le serveur écrit pour ce joueur.
pub fn retenir_les_envois(uuid: u128) {
    verrou(&RETENUES).entry(uuid).or_default();
}

pub fn envois_retenus(uuid: u128) -> bool {
    verrou(&RETENUES).contains_key(&uuid)
}

/// Écrit, donc envoie, ce qui attendait pour ce joueur ; rend les erreurs.
pub fn liberer_les_envois(store: &mut dyn AttachmentStore, uuid: u128) -> Vec<(&'static str, AttachmentError)> {
    let Some(p) = verrou(&RETENUES).remove(&uuid) else { return Vec::new() };
    p.into_iter().filter_map(|(nom, r)| (r.ecrire)(store, r.valeur).err().map(|e| (nom, e))).collect()
}

/// Les joueurs dont quelque chose attend peut-être.
pub fn joueurs_retenus() -> Vec<u128> {
    verrou(&RETENUES).keys().copied().collect()
}

/// Le joueur est parti : ce qui restait à écrire l'a été à son départ (`liberer_les_envois`).
pub fn oublier_les_envois(uuid: u128) {
    verrou(&RETENUES).remove(&uuid);
}


/// L'état du corps et du calendrier d'un joueur, que son client affiche.
pub static JOUEUR: OwnerAttachmentType<EtatJoueur> = OwnerAttachmentType::new(
    MOD_ID,
    "joueur",
    EtatJoueur::default,
    AttachmentCodec {
        encode: encoder_joueur,
        decode: decoder_joueur,
    },
)
.copy_on_death();

// ---------------------------------------------------------------- calendrier (niveau principal)

/// Décalage du calendrier fixé par `/survie saison fixer`, gardé sur le niveau principal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Calendrier {
    pub decalage_jours: i64,
}

pub static CALENDRIER: AttachmentType<Calendrier> = AttachmentType {
    namespace: MOD_ID,
    name: "calendrier",
    default: Calendrier::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            ecrire_i64(&mut m, "decalage", c.decalage_jours);
            Ok(m)
        },
        decode: |m| {
            if lire_i64(m, "v", 0) > 1 {
                return Ok(Calendrier::default());
            }
            Ok(Calendrier {
                decalage_jours: lire_i64(m, "decalage", 0).clamp(-MAX_JOURS, MAX_JOURS),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Marque de l'horloge (D7 du lot « jour ») : le mod a posé une vitesse de l'horloge dans ce monde.
/// Sans elle, le mod ne touche pas à une vitesse posée par un autre (module coupé, arrêt).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Horloge {
    pub posee_par_le_mod: bool,
}

pub static HORLOGE: AttachmentType<Horloge> = AttachmentType {
    namespace: MOD_ID,
    name: "horloge",
    default: Horloge::default,
    codec: Some(AttachmentCodec {
        encode: |h| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            ecrire_i64(&mut m, "posee", h.posee_par_le_mod as i64);
            Ok(m)
        },
        decode: |m| {
            if lire_i64(m, "v", 0) > 1 {
                return Ok(Horloge::default());
            }
            Ok(Horloge { posee_par_le_mod: lire_i64(m, "posee", 0) == 1 })
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- bêtes

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EtatBete {
    pub stress: f32,
    /// Moment (game_time) du dernier calcul ; 0 : jamais.
    pub dernier: i64,
    /// Dégâts dus au stress, accumulés jusqu'à un cœur entier (G-F9).
    pub degats: f32,
    /// Nourrie (râtelier ou main) jusqu'à ce tic du calendrier (A1 du lot E).
    pub nourrie_jusqua: i64,
    /// Les causes de son stress au dernier calcul (`elevage::CAUSE_*`), pour son état au clic (E1).
    pub causes: u8,
    /// Jour du calendrier où son éleveur a été prévenu de sa souffrance (E1) ; `i64::MIN` : jamais.
    pub dit_jour: i64,
    /// Tic du calendrier de sa dernière traite, ou tic du jeu de sa dernière ponte ; `None` : jamais.
    pub traite: Option<i64>,
    /// Tic du calendrier de sa dernière tonte, mue, soupe ou de son dernier brossage (lot
    /// « animaux ») ; `None` : jamais. Une espèce n'en a qu'un.
    pub soin: Option<i64>,
    /// Tic du calendrier de son dernier fumier, ou de son arrivée sur une litière ; `None` : jamais.
    pub fumier: Option<i64>,
}

/// Version du format de `EtatBete` (2 : nourriture, causes et avertissement, lot E après revue). La
/// traite, le soin et le fumier s'y ajoutent sans changer de version : absents, la bête n'a jamais été
/// traite, tondue ni brossée, et une version plus ancienne du mod relit le reste.
const VERSION_BETE: i64 = 2;

pub static BETE: AttachmentType<EtatBete> = AttachmentType {
    namespace: MOD_ID,
    name: "bete",
    default: || EtatBete { dit_jour: i64::MIN, ..EtatBete::default() },
    codec: Some(AttachmentCodec {
        encode: |b| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_BETE);
            ecrire_f32(&mut m, "stress", b.stress);
            ecrire_i64(&mut m, "dernier", b.dernier);
            ecrire_f32(&mut m, "degats", b.degats);
            ecrire_i64(&mut m, "nourrie", b.nourrie_jusqua);
            ecrire_i64(&mut m, "causes", b.causes as i64);
            ecrire_i64(&mut m, "dit", b.dit_jour);
            for (cle, date) in [("traite", b.traite), ("soin", b.soin), ("fumier", b.fumier)] {
                if let Some(t) = date {
                    ecrire_i64(&mut m, cle, t);
                }
            }
            Ok(m)
        },
        decode: |m| {
            // Un format plus récent que celui du mod repart de l'état par défaut (G-F15) ; la
            // version 1 n'avait que le stress, la date et les dégâts.
            if lire_i64(m, "v", 0) > VERSION_BETE {
                return Ok(EtatBete { dit_jour: i64::MIN, ..EtatBete::default() });
            }
            let date = |cle: &str| Some(lire_i64(m, cle, i64::MIN)).filter(|t| *t != i64::MIN);
            Ok(EtatBete {
                stress: lire_f32(m, "stress", 0.0).clamp(0.0, 100.0),
                dernier: lire_i64(m, "dernier", 0).max(0),
                degats: lire_f32(m, "degats", 0.0).clamp(0.0, 2.0),
                nourrie_jusqua: lire_i64(m, "nourrie", 0),
                causes: lire_i64(m, "causes", 0).clamp(0, u8::MAX as i64) as u8,
                dit_jour: lire_i64(m, "dit", i64::MIN),
                traite: date("traite"),
                soin: date("soin"),
                fumier: date("fumier"),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Le jour du calendrier où le stress des bêtes s'est allumé dans ce monde (A2 du lot E), gardé sur
/// le niveau principal : trois jours de grâce le suivent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Elevage {
    pub depuis: Option<i64>,
}

pub static ELEVAGE: AttachmentType<Elevage> = AttachmentType {
    namespace: MOD_ID,
    name: "elevage",
    default: Elevage::default,
    codec: Some(AttachmentCodec {
        encode: |e| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            if let Some(d) = e.depuis {
                ecrire_i64(&mut m, "depuis", d);
            }
            Ok(m)
        },
        decode: |m| {
            // Une version inconnue garde la grâce passée : le stress reste allumé.
            if lire_i64(m, "v", 0) > 1 {
                return Ok(Elevage { depuis: Some(i64::MIN) });
            }
            Ok(Elevage {
                depuis: m.get(&"depuis".into()).map(|_| lire_i64(m, "depuis", 0).min(MAX_JOURS)),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

fn plats_vides() -> crate::domaine::conservation::Plats {
    crate::domaine::conservation::Plats {
        id: String::new(),
        n: 0,
        crus: 0,
        etat: crate::domaine::conservation::Vieilli::FRAIS,
        vu: 0,
    }
}

/// Les plats de la sortie d'un four, gardés sur le four (`jeu::fours`).
pub static PLATS: AttachmentType<crate::domaine::conservation::Plats> = AttachmentType {
    namespace: MOD_ID,
    name: "plats",
    default: plats_vides,
    codec: Some(AttachmentCodec {
        encode: |p| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            m.insert("id".into(), Tag::String(p.id.as_str().into()));
            ecrire_i64(&mut m, "n", p.n as i64);
            ecrire_i64(&mut m, "crus", p.crus as i64);
            ecrire_i64(&mut m, "vu", p.vu);
            ecrire_f32(&mut m, "age", p.etat.age);
            ecrire_f32(&mut m, "gel", p.etat.gel);
            ecrire_f32(&mut m, "degel", p.etat.degel);
            Ok(m)
        },
        decode: |m| {
            // Une version inconnue : rien de retenu, les plats comptent depuis le prochain regard.
            if lire_i64(m, "v", 0) > 1 {
                return Ok(plats_vides());
            }
            let nombre = |cle| lire_i64(m, cle, 0).clamp(0, 99) as u32;
            Ok(crate::domaine::conservation::Plats {
                id: match m.get(&"id".into()) {
                    Some(Tag::String(s)) => s.to_string_lossy().to_string(),
                    _ => String::new(),
                },
                n: nombre("n"),
                crus: nombre("crus"),
                vu: lire_i64(m, "vu", 0),
                etat: crate::domaine::conservation::Vieilli {
                    age: lire_f32(m, "age", 0.0),
                    gel: lire_f32(m, "gel", 0.0),
                    degel: lire_f32(m, "degel", 0.0),
                },
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- cultures (par chunk)

/// Au plus tant d'entrées par chunk : au-delà, une culture de plus n'est pas suivie.
pub const MAX_CULTURES_PAR_CHUNK: usize = 1024;

/// Pour chaque culture du chunk privée de ciel : le moment (game_time) où elle l'a perdu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CulturesSansCiel {
    pub depuis: HashMap<[i32; 3], i64>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle et réécrite à
    /// l'identique ; le mod n'y écrit rien (revue de la passe 5, P5-C-M1).
    pub inconnu: Option<Compound>,
}

pub static CULTURES: AttachmentType<CulturesSansCiel> = AttachmentType {
    namespace: MOD_ID,
    name: "cultures",
    default: CulturesSansCiel::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(brut) = &c.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            let mut liste = Vec::new();
            for (p, t) in &c.depuis {
                liste.push(Tag::LongArray(vec![
                    p[0] as i64,
                    p[1] as i64,
                    p[2] as i64,
                    *t,
                ]));
            }
            m.insert("depuis".into(), Tag::List(liste));
            Ok(m)
        },
        decode: |m| {
            let mut c = CulturesSansCiel::default();
            if lire_i64(m, "v", 0) > 1 {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            if let Some(Tag::List(l)) = m.get(&"depuis".into()) {
                for t in l {
                    if c.depuis.len() >= MAX_CULTURES_PAR_CHUNK {
                        break;
                    }
                    if let Tag::LongArray(v) = t
                        && v.len() == 4
                        && v[3] >= 0
                    {
                        let p = [v[0], v[1], v[2]]
                            .map(|x| x.clamp(i32::MIN as i64, i32::MAX as i64) as i32);
                        c.depuis.insert(p, v[3]);
                    }
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- eau sur le feu (par niveau)

/// Au plus tant de bouilloires et de chaudrons qui chauffent par dimension : au-delà, un de plus
/// ne bout pas, et le journal le dit une fois (lot B).
pub const MAX_EAUX_SUR_LE_FEU: usize = 512;
/// Au plus tant de chaudrons dont le mod garde l'eau par dimension : au-delà, le plus ancien d'un
/// chunk déchargé laisse sa place (revue F13).
pub const MAX_CHAUDRONS_SUIVIS: usize = 4096;
/// Version du format de `EauxSurLeFeu`.
/// Version 3 : la date de pluie d'un chaudron est un tic du calendrier, plus un tic de jeu
/// (P5-B-m4) ; une date lue d'une version 2 est oubliée.
const VERSION_EAUX: i64 = 3;

/// L'eau des bouilloires et des chaudrons d'une dimension que le mod suit (`jeu::bouilloire`) :
/// les eaux qui chauffent et leurs secondes de feu ; les chaudrons dont l'eau est connue, avec le
/// tic où le mod l'a vue pour la dernière fois.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EauxSurLeFeu {
    pub feu: HashMap<[i32; 3], f32>,
    pub chaudrons: HashMap<[i32; 3], (crate::domaine::eau::Chaudron, i64)>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle et réécrite à
    /// l'identique ; le mod ne suit rien dans cette dimension (revue S11).
    pub inconnu: Option<Compound>,
}

/// Un chaudron d'eau de pluie lu d'une version 2 : croupi, comme une pluie trop ancienne.
fn migrer_pluie_v2(c: crate::domaine::eau::Chaudron) -> crate::domaine::eau::Chaudron {
    c.a_jour(i64::MAX)
}

fn position(v: &[i64]) -> [i32; 3] {
    [v[0], v[1], v[2]].map(|x| x.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}

fn provenance_lue(i: i64) -> Option<crate::domaine::maladie::Provenance> {
    usize::try_from(i).ok().and_then(|i| crate::domaine::maladie::Provenance::TOUTES.get(i).copied())
}

pub static EAUX: AttachmentType<EauxSurLeFeu> = AttachmentType {
    namespace: MOD_ID,
    name: "eaux_sur_le_feu",
    default: EauxSurLeFeu::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(brut) = &c.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_EAUX);
            let feu = c
                .feu
                .iter()
                .map(|(p, chauffe)| {
                    let chauffe = if chauffe.is_finite() { (chauffe * 1000.0) as i64 } else { 0 };
                    Tag::LongArray(vec![p[0] as i64, p[1] as i64, p[2] as i64, chauffe])
                })
                .collect();
            m.insert("feu".into(), Tag::List(feu));
            let chaudrons = c
                .chaudrons
                .iter()
                .map(|(p, (e, vu))| {
                    let i = crate::domaine::maladie::Provenance::TOUTES
                        .iter()
                        .position(|x| *x == e.provenance)
                        .unwrap_or(0) as i64;
                    Tag::LongArray(vec![
                        p[0] as i64,
                        p[1] as i64,
                        p[2] as i64,
                        i,
                        e.niveau as i64,
                        e.pluie.unwrap_or(i64::MIN),
                        *vu,
                    ])
                })
                .collect();
            m.insert("chaudrons".into(), Tag::List(chaudrons));
            Ok(m)
        },
        decode: |m| {
            use crate::domaine::eau::Chaudron;
            use crate::domaine::maladie::Provenance;
            let mut c = EauxSurLeFeu::default();
            let version = lire_i64(m, "v", 0);
            if version > VERSION_EAUX {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            let liste = |cle: &str| match m.get(&cle.into()) {
                Some(Tag::List(l)) => l.clone(),
                _ => Vec::new(),
            };
            if version <= 1 {
                // Version 1 (lot B, première livraison) : [x, y, z, chauffe, bouillie].
                for t in liste("eaux") {
                    if let Tag::LongArray(v) = t
                        && v.len() == 5
                    {
                        if v[4] != 0 {
                            if c.chaudrons.len() < MAX_CHAUDRONS_SUIVIS {
                                let pure = Chaudron { provenance: Provenance::Pure, niveau: 0, pluie: None };
                                c.chaudrons.insert(position(&v), (pure, 0));
                            }
                        } else if c.feu.len() < MAX_EAUX_SUR_LE_FEU {
                            c.feu.insert(position(&v), (v[3].clamp(0, 10_000_000) as f32) / 1000.0);
                        }
                    }
                }
                return Ok(c);
            }
            for t in liste("feu") {
                if let Tag::LongArray(v) = t
                    && v.len() == 4
                    && c.feu.len() < MAX_EAUX_SUR_LE_FEU
                {
                    c.feu.insert(position(&v), (v[3].clamp(0, 10_000_000) as f32) / 1000.0);
                }
            }
            for t in liste("chaudrons") {
                if let Tag::LongArray(v) = t
                    && v.len() == 7
                    && c.chaudrons.len() < MAX_CHAUDRONS_SUIVIS
                    && let Some(provenance) = provenance_lue(v[3])
                {
                    let pluie = (v[5] != i64::MIN).then_some(v[5]);
                    let e = Chaudron { provenance, niveau: v[4].clamp(0, 3) as u8, pluie };
                    // Version 2 : la date de pluie est un tic de jeu, que le calendrier ne sait pas
                    // relire. L'eau de pluie est comptée croupie, à faire bouillir : le sens prudent,
                    // le même pour tous les mondes (P5-B-m4).
                    let e = if version < 3 && pluie.is_some() { migrer_pluie_v2(e) } else { e };
                    c.chaudrons.insert(position(&v), (e, v[6]));
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Une glace entamée notée avant la revue « frigo » (version 3 et avant) : sa réserve était de
/// 50 MJ (glace), 200 MJ (compactée) ou 800 MJ (bleue). Elle prend la réserve d'aujourd'hui en
/// gardant la part déjà absorbée (`total × nouvelle / ancienne`) : une glace entamée ne repart pas
/// pleine, et sans conversion sa réserve ne serait plus reconnue, ce qui la remettrait à neuf. L'eau
/// qui gèle (réserve négative) n'a pas changé.
fn migrer_glace_v3(total: i64, reserve: i64) -> (i64, i64) {
    use crate::domaine::thermique::{RESERVE_GLACE, RESERVE_GLACE_AVANT_FRIGO};
    for facteur in [1.0f64, 4.0, 16.0] {
        let ancienne = (RESERVE_GLACE_AVANT_FRIGO as f64 * facteur).round() as i64;
        if reserve == ancienne {
            let nouvelle = (RESERVE_GLACE as f64 * facteur).round() as i64;
            let total = (total as f64 * nouvelle as f64 / ancienne as f64).round() as i64;
            return (total, nouvelle);
        }
    }
    (total, reserve)
}

/// Au plus tant de blocs de glace suivis par chunk : au-delà, un bloc de plus ne fond pas.
pub const MAX_GLACES_PAR_CHUNK: usize = 4096;

/// Pour chaque bloc de glace du chunk qui a commencé à fondre, ou source d'eau qui a commencé à
/// geler : ce qu'il a échangé et sa réserve, en joules (réserve négative pour l'eau qui gèle), et le
/// tic de jeu de la dernière note. Un bloc d'une autre sorte posé au même endroit repart de zéro.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlaceEntamee {
    pub absorbe: HashMap<[i32; 3], (i64, i64, i64)>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle et réécrite à
    /// l'identique ; le mod n'y écrit rien (revue de la passe 5, P5-C-M1).
    pub inconnu: Option<Compound>,
}

pub static GLACE: AttachmentType<GlaceEntamee> = AttachmentType {
    namespace: MOD_ID,
    name: "glace",
    default: GlaceEntamee::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(brut) = &c.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 4);
            let liste = c
                .absorbe
                .iter()
                .map(|(p, (j, r, t))| {
                    Tag::LongArray(vec![p[0] as i64, p[1] as i64, p[2] as i64, *j, *r, *t])
                })
                .collect();
            m.insert("absorbe".into(), Tag::List(liste));
            Ok(m)
        },
        decode: |m| {
            let mut c = GlaceEntamee::default();
            // Version 1 (kilojoules, sans réserve) : la fonte repart de zéro. Version 2 : sans date,
            // comptée du tic zéro. Versions 2 et 3 : réserves d'avant la revue « frigo », converties
            // en gardant la part déjà fondue (`migrer_glace_v3`).
            let version = lire_i64(m, "v", 0);
            if version > 4 {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            if !(2..=4).contains(&version) {
                return Ok(c);
            }
            let longueur = if version == 2 { 5 } else { 6 };
            if let Some(Tag::List(l)) = m.get(&"absorbe".into()) {
                for t in l {
                    if c.absorbe.len() >= MAX_GLACES_PAR_CHUNK {
                        break;
                    }
                    if let Tag::LongArray(v) = t
                        && v.len() == longueur
                        && v[3] >= 0
                        && v[4] != 0
                    {
                        let p = [v[0], v[1], v[2]]
                            .map(|x| x.clamp(i32::MIN as i64, i32::MAX as i64) as i32);
                        let (total, reserve) = if version < 4 {
                            migrer_glace_v3(v[3], v[4])
                        } else {
                            (v[3], v[4])
                        };
                        c.absorbe
                            .insert(p, (total, reserve, v.get(5).copied().unwrap_or(0)));
                    }
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- sol des saisons (lot « sol »)

/// Une rangée jamais visitée, un chunk où il ne neige pas.
pub const JAMAIS: i64 = i64::MIN;

/// Ce que le sol des saisons garde d'un chunk, de taille fixe (arbitrages C2, C4, C7, C9) : pour
/// chaque rangée (z local), le tic de jeu du dernier passage ; pour chaque colonne (bit x local de
/// la rangée), la neige et la litière que le mod y a posées, et la litière qu'un joueur a nettoyée ;
/// le jour où ces nettoyages cessent de compter (premier jour de l'automne suivant) ; le tic où la
/// neige a commencé à tomber sur le chunk.
#[derive(Clone, Debug, PartialEq)]
pub struct SolDuChunk {
    pub vu: [i64; 16],
    /// Le jour du calendrier du dernier passage de chaque rangée : un saut de date se rattrape.
    pub jour_vu: [i64; 16],
    pub neige: [u16; 16],
    pub litiere: [u16; 16],
    pub nettoye: [u16; 16],
    /// Les rangées dont la litière en place a été adoptée (un bit par rangée) : 0 pour un chunk vu
    /// avant l'adoption, qui l'adopte une fois (décision de Kolann du 16/12/2026).
    pub adoptee: u16,
    /// Les rangées dont la litière sous les branches a été adoptée (un bit par rangée). Avant la
    /// lecture sous les branches (16/12/2026), ces colonnes n'étaient pas lues : un chunk déjà vu
    /// adopte une fois leur litière, même si sa rangée est déjà adoptée.
    pub adoptee_sous_branches: u16,
    /// Les colonnes où le mod a posé la neige au sol sous la cime d'un feuillu caduc (revue E2).
    /// Absent d'une sauvegarde plus ancienne : aucune.
    pub neige_sous_feuillus: [u16; 16],
    pub nettoye_jusqu_a: i64,
    pub neige_depuis: i64,
}

impl Default for SolDuChunk {
    fn default() -> Self {
        SolDuChunk {
            vu: [JAMAIS; 16],
            jour_vu: [JAMAIS; 16],
            neige: [0; 16],
            litiere: [0; 16],
            nettoye: [0; 16],
            adoptee: 0,
            adoptee_sous_branches: 0,
            neige_sous_feuillus: [0; 16],
            nettoye_jusqu_a: JAMAIS,
            neige_depuis: JAMAIS,
        }
    }
}

fn seize<T: Copy + Default>(m: &Compound, cle: &str, lire: impl Fn(i64) -> T) -> [T; 16] {
    let mut r = [T::default(); 16];
    if let Some(Tag::LongArray(v)) = m.get(&cle.into())
        && v.len() == 16
    {
        for (i, x) in v.iter().enumerate() {
            r[i] = lire(*x);
        }
    }
    r
}

pub static SOL: AttachmentType<SolDuChunk> = AttachmentType {
    namespace: MOD_ID,
    name: "sol",
    default: SolDuChunk::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            m.insert("vu".into(), Tag::LongArray(c.vu.to_vec()));
            m.insert("jour_vu".into(), Tag::LongArray(c.jour_vu.to_vec()));
            for (cle, masque) in [
                ("neige", &c.neige),
                ("litiere", &c.litiere),
                ("nettoye", &c.nettoye),
                ("neige_sous_feuillus", &c.neige_sous_feuillus),
            ] {
                m.insert(cle.into(), Tag::LongArray(masque.iter().map(|&b| b as i64).collect()));
            }
            ecrire_i64(&mut m, "nettoye_jusqu_a", c.nettoye_jusqu_a);
            ecrire_i64(&mut m, "adoptee", c.adoptee as i64);
            ecrire_i64(&mut m, "adoptee_sous_branches", c.adoptee_sous_branches as i64);
            ecrire_i64(&mut m, "neige_depuis", c.neige_depuis);
            Ok(m)
        },
        decode: |m| {
            // Une version inconnue ou une sauvegarde abîmée repart de rien : le mod reverra le chunk.
            if lire_i64(m, "v", 0) != 1 {
                return Ok(SolDuChunk::default());
            }
            let masque = |x: i64| x.clamp(0, u16::MAX as i64) as u16;
            // Une date absente (sauvegarde d'avant le champ) ou abîmée vaut « jamais ».
            let dates = |cle: &str| match m.get(&cle.into()) {
                Some(Tag::LongArray(v)) if v.len() == 16 => seize(m, cle, |x| x),
                _ => [JAMAIS; 16],
            };
            let (vu, jour_vu) = (dates("vu"), dates("jour_vu"));
            Ok(SolDuChunk {
                vu,
                jour_vu,
                neige: seize(m, "neige", masque),
                litiere: seize(m, "litiere", masque),
                nettoye: seize(m, "nettoye", masque),
                neige_sous_feuillus: seize(m, "neige_sous_feuillus", masque),
                adoptee: lire_i64(m, "adoptee", 0).clamp(0, u16::MAX as i64) as u16,
                adoptee_sous_branches: lire_i64(m, "adoptee_sous_branches", 0).clamp(0, u16::MAX as i64) as u16,
                nettoye_jusqu_a: lire_i64(m, "nettoye_jusqu_a", JAMAIS),
                neige_depuis: lire_i64(m, "neige_depuis", JAMAIS),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- air des pièces et foyers (lot C)

/// Au plus tant de cases d'air gardées par dimension dans la sauvegarde : au-delà, les suivantes ne
/// sont pas écrites (le journal le dit, `jeu::thermique`).
pub const MAX_CASES_D_AIR: usize = 65_536;

/// L'air des pièces closes d'une dimension qui diffère de l'air du lieu (revue F4, S2) : position,
/// air et air du dehors, en centièmes de pour cent. Une base de l'End remplie de bouteilles le reste
/// après une reconnexion ou un redémarrage.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AirDesPieces {
    pub cases: Vec<([i32; 3], f32, f32)>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle et réécrite à
    /// l'identique ; le mod n'y écrit rien (revue de la passe 5, P5-C-M1).
    pub inconnu: Option<Compound>,
}

fn centiemes(v: f32) -> i32 {
    if v.is_finite() { (v.clamp(0.0, 100.0) * 100.0).round() as i32 } else { 10_000 }
}

pub static AIR_DES_PIECES: AttachmentType<AirDesPieces> = AttachmentType {
    namespace: MOD_ID,
    name: "air_des_pieces",
    default: AirDesPieces::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(brut) = &c.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            let liste = c
                .cases
                .iter()
                .take(MAX_CASES_D_AIR)
                .map(|(p, a, d)| Tag::IntArray(vec![p[0], p[1], p[2], centiemes(*a), centiemes(*d)]))
                .collect();
            m.insert("cases".into(), Tag::List(liste));
            Ok(m)
        },
        decode: |m| {
            let mut c = AirDesPieces::default();
            let version = lire_i64(m, "v", 0);
            if version > 1 {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            if version != 1 {
                return Ok(c);
            }
            if let Some(Tag::List(l)) = m.get(&"cases".into()) {
                for t in l.iter().take(MAX_CASES_D_AIR) {
                    if let Tag::IntArray(v) = t
                        && v.len() == 5
                    {
                        let air = v[3].clamp(0, 10_000) as f32 / 100.0;
                        let dehors = v[4].clamp(0, 10_000) as f32 / 100.0;
                        c.cases.push(([v[0], v[1], v[2]], air, dehors));
                    }
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Les foyers allumés suivis d'un niveau et les secondes déjà brûlées de leur charge en cours
/// (revue F2, S5) : un redémarrage ne rend pas une charge entière.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FoyersSuivis {
    pub foyers: Vec<([i32; 3], u32)>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle et réécrite à
    /// l'identique ; le mod n'y écrit rien (revue de la passe 5, P5-C-M1).
    pub inconnu: Option<Compound>,
}

pub static FOYERS: AttachmentType<FoyersSuivis> = AttachmentType {
    namespace: MOD_ID,
    name: "foyers",
    default: FoyersSuivis::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(brut) = &c.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            let liste = c
                .foyers
                .iter()
                .map(|(p, b)| Tag::IntArray(vec![p[0], p[1], p[2], (*b).min(i32::MAX as u32) as i32]))
                .collect();
            m.insert("foyers".into(), Tag::List(liste));
            Ok(m)
        },
        decode: |m| {
            let mut c = FoyersSuivis::default();
            let version = lire_i64(m, "v", 0);
            if version > 1 {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            if version != 1 {
                return Ok(c);
            }
            if let Some(Tag::List(l)) = m.get(&"foyers".into()) {
                for t in l.iter().take(crate::domaine::chauffage::MAX_FOYERS) {
                    if let Tag::IntArray(v) = t
                        && v.len() == 4
                    {
                        c.foyers.push(([v[0], v[1], v[2]], v[3].max(0) as u32));
                    }
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Les blocs de réserve d'un niveau (lot E) : tonneaux, séchoirs, râteliers et litières, et ce
/// qu'ils contiennent. Chaque entrée : position et `reserves::Nombres`.
///
/// Rien ne se perd à la relecture (revue F10) : une entrée illisible (format ancien, au-delà du
/// plafond) est gardée telle quelle dans `illisibles` et réécrite ; une table d'une version plus
/// récente du mod est gardée entière dans `inconnu`, et le mod ne touche alors à rien.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReservesSuivies {
    pub blocs: Vec<([i32; 3], crate::domaine::reserves::Nombres)>,
    pub illisibles: Vec<Tag>,
    pub inconnu: Option<Compound>,
}

/// Entrées relues au plus par niveau ; les suivantes restent illisibles, gardées.
pub const MAX_RESERVES_LUES: usize = 16_384;

fn reserve_lue(t: &Tag, version: i64) -> Option<([i32; 3], crate::domaine::reserves::Nombres)> {
    let Tag::IntArray(v) = t else { return None };
    if v.len() != 9 {
        return None;
    }
    let octet = |x: i32| u8::try_from(x).ok();
    let d = ((v[6] as i64) << 32) | (v[7] as u32 as i64);
    let f = f32::from_bits(v[8] as u32);
    let nombres = (octet(v[3])?, octet(v[4])?, octet(v[5])?, d, f);
    use crate::domaine::reserves::Reserve;
    // Version 2 : le lait et la viande crue n'ont pas de date ; relus, ils en reçoivent une
    // inconnue, réécrite en version 3 (revue de la passe 5).
    let r = if version == 2 { Reserve::depuis_nombres_v2(nombres)? } else { Reserve::depuis_nombres(nombres)? };
    Some(([v[0], v[1], v[2]], r.vers_nombres()))
}

pub static RESERVES: AttachmentType<ReservesSuivies> = AttachmentType {
    namespace: MOD_ID,
    name: "reserves",
    default: ReservesSuivies::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(m) = &c.inconnu {
                return Ok(m.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", crate::domaine::reserves::VERSION_RESERVES);
            let liste: Vec<Tag> = c
                .blocs
                .iter()
                .map(|(p, (sorte, a, b, d, f))| {
                    Tag::IntArray(vec![
                        p[0],
                        p[1],
                        p[2],
                        *sorte as i32,
                        *a as i32,
                        *b as i32,
                        (*d >> 32) as i32,
                        *d as i32,
                        f.to_bits() as i32,
                    ])
                })
                .collect();
            m.insert("blocs".into(), Tag::List(liste));
            if !c.illisibles.is_empty() {
                m.insert("illisibles".into(), Tag::List(c.illisibles.clone()));
            }
            Ok(m)
        },
        decode: |m| {
            let mut c = ReservesSuivies::default();
            let version = lire_i64(m, "v", 0);
            if version > crate::domaine::reserves::VERSION_RESERVES {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            if let Some(Tag::List(l)) = m.get(&"illisibles".into()) {
                c.illisibles.extend(l.iter().cloned());
            }
            if let Some(Tag::List(l)) = m.get(&"blocs".into()) {
                for t in l.iter() {
                    // Le format 1 (lot E avant revue) ne gardait ni la source ni l'âge : gardé tel quel.
                    let lisible = version == 2 || version == crate::domaine::reserves::VERSION_RESERVES;
                    match reserve_lue(t, version).filter(|_| lisible) {
                        Some(r) if c.blocs.len() < MAX_RESERVES_LUES => c.blocs.push(r),
                        _ => c.illisibles.push(t.clone()),
                    }
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- eau de mer (par chunk)

/// Version de la règle de conversion des océans : un chunk marqué d'une version plus ancienne se
/// convertit de nouveau (`jeu::mer`).
pub const VERSION_MER: i64 = 1;

/// Le chunk a vu l'eau de ses océans changée en eau de mer, selon la règle de cette version (0 :
/// jamais). La marque reste : une eau douce posée plus tard par un joueur reste douce.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MerConvertie {
    pub version: i64,
}

pub static MER: AttachmentType<MerConvertie> = AttachmentType {
    namespace: MOD_ID,
    name: "mer",
    default: MerConvertie::default,
    codec: Some(AttachmentCodec {
        encode: |m| {
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            ecrire_i64(&mut c, "conversion", m.version);
            Ok(c)
        },
        decode: |c| {
            // Un format plus récent que celui du mod repart de zéro : la conversion se refait, et
            // ne change que l'eau douce restée sous le niveau de la mer.
            if lire_i64(c, "v", 0) > 1 {
                return Ok(MerConvertie::default());
            }
            Ok(MerConvertie {
                version: lire_i64(c, "conversion", 0).clamp(0, VERSION_MER),
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- couchages posés (par chunk)

/// Au plus tant de couchages gardés par chunk : au-delà, une doublure de plus n'est pas posée.
pub const MAX_COUCHAGES_PAR_CHUNK: usize = 128;

/// Les lits doublés ou enduits et les sacs de couchage déroulés d'un chunk, à la position de leur tête
/// (lot « partir et revenir »).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CouchagesPoses {
    pub lits: HashMap<[i32; 3], crate::domaine::couchage::Couchage>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle, jamais réécrite.
    pub inconnu: Option<Compound>,
}

pub static COUCHAGES: AttachmentType<CouchagesPoses> = AttachmentType {
    namespace: MOD_ID,
    name: "couchages",
    default: CouchagesPoses::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(brut) = &c.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            let mut lits: Vec<_> = c.lits.iter().map(|(p, l)| (*p, l.vers_nombres())).collect();
            lits.sort();
            let liste = lits
                .into_iter()
                .map(|(p, (s, g, e))| Tag::IntArray(vec![p[0], p[1], p[2], s as i32, g as i32, e as i32]))
                .collect();
            m.insert("lits".into(), Tag::List(liste));
            Ok(m)
        },
        decode: |m| {
            let mut c = CouchagesPoses::default();
            if lire_i64(m, "v", 0) > 1 {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            if let Some(Tag::List(l)) = m.get(&"lits".into()) {
                for t in l.iter().take(MAX_COUCHAGES_PAR_CHUNK) {
                    if let Tag::IntArray(v) = t
                        && v.len() == 6
                        && let (Ok(s), Ok(g), Ok(e)) = (u8::try_from(v[3]), u8::try_from(v[4]), u8::try_from(v[5]))
                        && let Some(lit) = crate::domaine::couchage::Couchage::depuis_nombres((s, g, e))
                    {
                        c.lits.insert([v[0], v[1], v[2]], lit);
                    }
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- retour garanti (joueur et niveau)

/// Ce que le mod sait du retour d'un joueur (lot « partir et revenir »). Gardé à la mort.
#[derive(Clone, Debug, PartialEq)]
pub struct EtatRetour {
    /// Un présage (ou la commande) a vérifié son retour : la boussole perdue se remplace.
    pub suivi: bool,
    /// La dernière magnétite reliée connue, dans la Surface.
    pub maison: Option<[i32; 3]>,
    /// Numéro de la magnétite et de la boussole du présage en cours : les plus anciennes ne valent plus.
    pub lot_magnetite: i32,
    pub lot_boussole: i32,
    /// La boussole reliée retirée du butin de la mort : ses composants, à rendre à la réapparition.
    pub garde: Option<Compound>,
    /// Le portail du Nether par lequel il est entré, côté Nether.
    pub portail: Option<[i32; 3]>,
    /// Dernier jour du calendrier vu : la boussole perdue se remplace au lever du suivant.
    pub jour_vu: i64,
    /// Jour du dernier avertissement de demi-tour.
    pub demi_tour_dit: i64,
    /// Tic de jeu du dernier paquet donné, à redonner s'il a disparu au sol ; `None` : rien n'attend.
    pub donne_le: Option<i64>,
    /// La saison du dernier remplacement d'une boussole perdue : un seul par saison (`retour::perte`).
    pub remplace: Option<i64>,
    /// La saison où le mod a dit qu'il ne la remplacerait pas : une fois suffit.
    pub refus_dit: Option<i64>,
}

impl Default for EtatRetour {
    fn default() -> Self {
        EtatRetour {
            suivi: false,
            maison: None,
            lot_magnetite: 0,
            lot_boussole: 0,
            garde: None,
            portail: None,
            jour_vu: i64::MIN,
            demi_tour_dit: i64::MIN,
            donne_le: None,
            remplace: None,
            refus_dit: None,
        }
    }
}

fn ecrire_position(c: &mut Compound, cle: &str, p: Option<[i32; 3]>) {
    if let Some(p) = p {
        c.insert(cle.into(), Tag::IntArray(p.to_vec()));
    }
}

fn lire_position(c: &Compound, cle: &str) -> Option<[i32; 3]> {
    match c.get(&cle.into()) {
        Some(Tag::IntArray(v)) => <[i32; 3]>::try_from(v.as_slice()).ok(),
        _ => None,
    }
}

pub static RETOUR: AttachmentType<Garde<EtatRetour>> = AttachmentType {
    namespace: MOD_ID,
    name: "retour",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let e = &g.val;
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            ecrire_i64(&mut c, "suivi", e.suivi as i64);
            ecrire_position(&mut c, "maison", e.maison);
            ecrire_i64(&mut c, "lot_magnetite", e.lot_magnetite as i64);
            ecrire_i64(&mut c, "lot_boussole", e.lot_boussole as i64);
            if let Some(g) = &e.garde {
                c.insert("garde".into(), Tag::Compound(g.clone()));
            }
            ecrire_position(&mut c, "portail", e.portail);
            ecrire_i64(&mut c, "jour_vu", e.jour_vu);
            ecrire_i64(&mut c, "demi_tour_dit", e.demi_tour_dit);
            if let Some(t) = e.donne_le {
                ecrire_i64(&mut c, "donne_le", t);
            }
            ecrire_date(&mut c, "remplace", e.remplace);
            ecrire_date(&mut c, "refus_dit", e.refus_dit);
            Ok(c)
        },
        decode: |c| {
            if let Some(g) = trop_recent(c, 1) {
                return Ok(g);
            }
            let lot = |cle: &str| lire_i64(c, cle, 0).clamp(0, i32::MAX as i64) as i32;
            Ok(Garde::de(EtatRetour {
                suivi: lire_i64(c, "suivi", 0) == 1,
                maison: lire_position(c, "maison"),
                lot_magnetite: lot("lot_magnetite"),
                lot_boussole: lot("lot_boussole"),
                garde: match c.get(&"garde".into()) {
                    Some(Tag::Compound(g)) => Some(g.clone()),
                    _ => None,
                },
                portail: lire_position(c, "portail"),
                jour_vu: lire_jour_ou_jamais(c, "jour_vu"),
                demi_tour_dit: lire_jour_ou_jamais(c, "demi_tour_dit"),
                donne_le: lire_date(c, "donne_le"),
                remplace: lire_jour(c, "remplace"),
                refus_dit: lire_jour(c, "refus_dit"),
            }))
        },
    }),
    copy_on_death: true,
    sync: false,
};

/// Au plus tant de magnétites du présage suivies par niveau.
pub const MAX_MAGNETITES: usize = 4096;

/// Les magnétites du présage posées dans un niveau : position, joueur et numéro.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MagnetitesPosees {
    pub blocs: Vec<([i32; 3], u128, i32)>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle, jamais réécrite.
    pub inconnu: Option<Compound>,
}

pub static MAGNETITES: AttachmentType<MagnetitesPosees> = AttachmentType {
    namespace: MOD_ID,
    name: "magnetites",
    default: MagnetitesPosees::default,
    codec: Some(AttachmentCodec {
        encode: |c| {
            if let Some(brut) = &c.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            let liste = c
                .blocs
                .iter()
                .map(|(p, u, lot)| {
                    Tag::LongArray(vec![p[0] as i64, p[1] as i64, p[2] as i64, (*u >> 64) as i64, *u as i64, *lot as i64])
                })
                .collect();
            m.insert("blocs".into(), Tag::List(liste));
            Ok(m)
        },
        decode: |m| {
            let mut c = MagnetitesPosees::default();
            if lire_i64(m, "v", 0) > 1 {
                c.inconnu = Some(m.clone());
                return Ok(c);
            }
            if let Some(Tag::List(l)) = m.get(&"blocs".into()) {
                for t in l.iter().take(MAX_MAGNETITES) {
                    if let Tag::LongArray(v) = t
                        && v.len() == 6
                    {
                        let u = ((v[3] as u64 as u128) << 64) | v[4] as u64 as u128;
                        c.blocs.push((position(v), u, v[5].clamp(0, i32::MAX as i64) as i32));
                    }
                }
            }
            Ok(c)
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- vent qui pousse (par joueur)

/// Le vent chez le joueur (lot « vent ») : calculé chaque seconde par le serveur (`jeu::vent`),
/// copié au client, qui pousse le joueur. Une pièce à part de `JOUEUR` : le vent se coupe et se
/// relit sans toucher à l'état du corps.
pub static VENT: OwnerAttachmentType<crate::domaine::vent::VentJoueur> = OwnerAttachmentType::new(
    MOD_ID,
    "vent",
    crate::domaine::vent::VentJoueur::default,
    AttachmentCodec {
        encode: |v| {
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            ecrire_f32(&mut c, "force", v.force);
            ecrire_f32(&mut c, "kmh", v.kmh);
            ecrire_f32(&mut c, "cap", v.cap);
            ecrire_i64(&mut c, "abri", v.abri as i64);
            ecrire_i64(&mut c, "graine", v.graine as i64);
            ecrire_i64(&mut c, "en_selle", v.en_selle as i64);
            ecrire_f32(&mut c, "filet", v.filet);
            Ok(c)
        },
        decode: |c| {
            // Un format plus récent, ou une valeur hors bornes : pas de vent plutôt qu'un vent inventé.
            if lire_i64(c, "v", 0) > 1 {
                return Ok(crate::domaine::vent::VentJoueur::default());
            }
            Ok(crate::domaine::vent::VentJoueur {
                force: lire_borne(c, "force", 0.0, 0.0, crate::domaine::vent::FORCE_MAX),
                kmh: lire_borne(c, "kmh", 0.0, 0.0, crate::domaine::vent::TEMPETE_MAX_KMH),
                cap: lire_f32(c, "cap", 0.0).rem_euclid(360.0),
                abri: lire_i64(c, "abri", 0) != 0,
                graine: lire_i64(c, "graine", 0) as u32,
                en_selle: lire_i64(c, "en_selle", 0) != 0,
                filet: lire_borne(c, "filet", 0.0, 0.0, 1.0),
            })
        },
    },
);

// ---------------------------------------------------------------- température du conteneur ouvert

/// La température du conteneur que le joueur vient d'ouvrir (règles du froid, 17/12/2026) : posée
/// par le serveur à l'ouverture, ôtée à la fermeture, copiée au client qui l'écrit dans le titre
/// (`fraicheur::titre_du_conteneur`). Une valeur illisible ou d'un format plus récent : rien.
pub static CONTENEUR: OwnerAttachmentType<Option<f32>> = OwnerAttachmentType::new(
    MOD_ID,
    "conteneur",
    || None,
    AttachmentCodec {
        encode: |t| {
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            if let Some(t) = t.filter(|t| t.is_finite()) {
                ecrire_f32(&mut c, "t", t);
            }
            Ok(c)
        },
        decode: |c| {
            if lire_i64(c, "v", 0) > 1 {
                return Ok(None);
            }
            let t = lire_f32(c, "t", f32::NAN);
            Ok(t.is_finite().then_some(t.clamp(-100.0, 100.0)))
        },
    },
);

// ---------------------------------------------------------------- musique d'ambiance (par joueur)

/// Drapeaux météo/lieu synchronisés pour la musique d'ambiance (`ActiviteMusique::drapeaux`).
pub const MUSIQUE_NEIGE: u8 = 1;
pub const MUSIQUE_ORAGE: u8 = 2;
pub const MUSIQUE_CIEL: u8 = 4;
pub const MUSIQUE_FEU_CAMP: u8 = 8;
const MUSIQUE_DRAPEAUX: u8 = MUSIQUE_NEIGE | MUSIQUE_ORAGE | MUSIQUE_CIEL | MUSIQUE_FEU_CAMP;

/// Signaux musicaux détectés par le serveur et synchronisés au client (`jeu::musique`).
/// Une pièce à part de `JOUEUR` : légère, sans toucher à l'état du corps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiviteMusique {
    /// Identifiant de session serveur : tout changement resynchronise le client sans faux signal.
    pub generation: u32,
    /// Incrémenté à chaque événement de combat (coup reçu/donné ou monstre hostile à portée).
    pub combat_seq: u32,
    /// Incrémenté à chaque geste de jardinage (houe, semis, récolte).
    pub jardinage_seq: u32,
    /// Incrémenté à chaque bûche coupée.
    pub bucheronnage_seq: u32,
    /// Drapeaux `MUSIQUE_*` (neige, orage, ciel visible, feu de camp allumé proche).
    pub drapeaux: u8,
}

pub static MUSIQUE: OwnerAttachmentType<ActiviteMusique> = OwnerAttachmentType::new(
    MOD_ID,
    "musique",
    ActiviteMusique::default,
    AttachmentCodec {
        encode: |m| {
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            ecrire_i64(&mut c, "gen", i64::from(m.generation));
            ecrire_i64(&mut c, "combat", i64::from(m.combat_seq));
            ecrire_i64(&mut c, "jardinage", i64::from(m.jardinage_seq));
            ecrire_i64(&mut c, "bucheronnage", i64::from(m.bucheronnage_seq));
            c.insert("drapeaux".into(), Tag::Byte((m.drapeaux & MUSIQUE_DRAPEAUX) as i8));
            Ok(c)
        },
        decode: |c| {
            if lire_i64(c, "v", 0) > 1 {
                return Ok(ActiviteMusique::default());
            }
            let drapeaux = match c.get(&"drapeaux".into()) {
                Some(Tag::Byte(b)) => (*b as u8) & MUSIQUE_DRAPEAUX,
                _ => 0,
            };
            Ok(ActiviteMusique {
                generation: lire_i64(c, "gen", 0).clamp(0, i64::from(u32::MAX)) as u32,
                combat_seq: lire_i64(c, "combat", 0).clamp(0, i64::from(u32::MAX)) as u32,
                jardinage_seq: lire_i64(c, "jardinage", 0).clamp(0, i64::from(u32::MAX)) as u32,
                bucheronnage_seq: lire_i64(c, "bucheronnage", 0).clamp(0, i64::from(u32::MAX)) as u32,
                drapeaux,
            })
        },
    },
);

// ---------------------------------------------------------------- cartes des saisons

/// Un état gardé entier quand il vient d'une version plus récente du mod : le mod n'y touche pas et le
/// réécrit à l'identique ; `val` est alors vide.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Garde<T> {
    pub val: T,
    pub inconnu: Option<Compound>,
}

impl<T> Garde<T> {
    /// Un état de cette version du mod.
    pub fn de(val: T) -> Garde<T> {
        Garde { val, inconnu: None }
    }

    /// L'état, ou rien s'il vient d'une version plus récente.
    pub fn connu(self) -> Option<T> {
        self.inconnu.is_none().then_some(self.val)
    }
}

/// Lit la version d'un état gardé : au-delà de `version`, il se garde tel quel.
fn trop_recent<T: Default>(c: &Compound, version: i64) -> Option<Garde<T>> {
    (lire_i64(c, "v", 0) > version).then(|| Garde { val: T::default(), inconnu: Some(c.clone()) })
}

const VERSION_CARTES: i64 = 1;
/// Bornes de ce qui se lit d'une sauvegarde : jamais plus de cartes que la table n'en compte.
const MAX_CARTES_LUES: usize = 64;

fn ecrire_texte(c: &mut Compound, cle: &str, v: &str) {
    c.insert(cle.into(), Tag::String(v.into()));
}

fn lire_texte(c: &Compound, cle: &str) -> Option<String> {
    match c.get(&cle.into()) {
        Some(Tag::String(s)) => s.to_string().ok().filter(|s| s.len() <= 96),
        _ => None,
    }
}

fn lire_u32(c: &Compound, cle: &str) -> u32 {
    lire_i64(c, cle, 0).clamp(0, i64::from(u32::MAX)) as u32
}

fn lire_jour(c: &Compound, cle: &str) -> Option<i64> {
    c.contains_key(&cle.into()).then(|| lire_i64(c, cle, 0).clamp(-MAX_JOURS, MAX_JOURS))
}

fn compounds<'a>(c: &'a Compound, cle: &str) -> impl Iterator<Item = &'a Compound> {
    let liste: &[Tag] = match c.get(&cle.into()) {
        Some(Tag::List(l)) => l,
        _ => &[],
    };
    liste.iter().take(MAX_CARTES_LUES).filter_map(|t| if let Tag::Compound(c) = t { Some(c) } else { None })
}

/// L'identifiant d'une carte du jeu ; une carte inconnue (retirée, écrite à la main) ne se lit pas.
fn lire_carte(c: &Compound) -> Option<String> {
    lire_texte(c, "id").filter(|id| crate::domaine::cartes::carte(id).is_some())
}

/// Deux booléens en un nombre.
fn bits(b: [bool; 2]) -> i64 {
    i64::from(b[0]) | (i64::from(b[1]) << 1)
}

fn lire_bits(c: &Compound, cle: &str) -> [bool; 2] {
    let b = lire_i64(c, cle, 0);
    [b & 1 != 0, b & 2 != 0]
}

fn ecrire_progres(m: &mut Compound, p: &crate::domaine::cartes::Progres) {
    ecrire_i64(m, "fait_a", i64::from(p.fait[0]));
    ecrire_i64(m, "fait_b", i64::from(p.fait[1]));
    ecrire_i64(m, "voies", bits(p.voies));
}

fn lire_progres(m: &Compound) -> crate::domaine::cartes::Progres {
    crate::domaine::cartes::Progres { fait: [lire_u32(m, "fait_a"), lire_u32(m, "fait_b")], voies: lire_bits(m, "voies") }
}

fn encoder_carte_en_jeu(c: &crate::domaine::cartes::CarteEnJeu) -> Compound {
    let mut m = Compound::new();
    ecrire_texte(&mut m, "id", &c.id);
    ecrire_i64(&mut m, "saison", c.saison);
    ecrire_i64(&mut m, "debut", c.debut);
    ecrire_i64(&mut m, "fin", c.fin);
    ecrire_i64(&mut m, "conjurations", i64::from(c.conjurations));
    ecrire_progres(&mut m, &c.progres);
    if let Some(j) = c.conjuree {
        ecrire_i64(&mut m, "conjuree", j);
    }
    ecrire_i64(&mut m, "etapes", bits([c.exposee, c.commencee]));
    ecrire_i64(&mut m, "reliques", bits(c.reliques));
    let lieux = c.lieux.iter().enumerate().filter_map(|(k, l)| {
        let l = l.as_ref()?;
        let mut m = Compound::new();
        ecrire_i64(&mut m, "place", k as i64);
        ecrire_texte(&mut m, "id", &l.id);
        ecrire_i64(&mut m, "construction", i64::from(l.construction));
        m.insert("pos".into(), Tag::IntArray(l.pos.to_vec()));
        Some(Tag::Compound(m))
    });
    m.insert("lieux".into(), Tag::List(lieux.collect()));
    m
}

fn decoder_carte_en_jeu(m: &Compound) -> Option<crate::domaine::cartes::CarteEnJeu> {
    let mut lieux = [const { None }; 4];
    for l in compounds(m, "lieux") {
        let place = lire_i64(l, "place", -1);
        if let (Some(id), Some(Tag::IntArray(p)), Ok(k @ 0..=3)) = (lire_texte(l, "id"), l.get(&"pos".into()), usize::try_from(place))
            && let [x, y, z] = p[..]
        {
            lieux[k] = Some(crate::domaine::lieux::Lieu { pos: [x, y, z], id, construction: lire_i64(l, "construction", 0) != 0 });
        }
    }
    let [exposee, commencee] = lire_bits(m, "etapes");
    Some(crate::domaine::cartes::CarteEnJeu {
        id: lire_carte(m)?,
        saison: lire_jour(m, "saison")?,
        debut: lire_jour(m, "debut")?,
        fin: lire_jour(m, "fin")?,
        lieux,
        conjurations: lire_u32(m, "conjurations"),
        progres: lire_progres(m),
        conjuree: lire_jour(m, "conjuree"),
        exposee,
        commencee,
        reliques: lire_bits(m, "reliques"),
    })
}

fn encoder_bilan(b: &crate::domaine::cartes::Bilan) -> Tag {
    let mut m = Compound::new();
    ecrire_i64(&mut m, "annee", b.annee);
    for (cle, v) in
        [("jours", b.jours), ("conjurees", b.conjurees), ("traversees", b.traversees), ("betes", b.betes_perdues)]
    {
        ecrire_i64(&mut m, cle, i64::from(v));
    }
    Tag::Compound(m)
}

fn decoder_bilan(c: &Compound, cle: &str) -> Option<crate::domaine::cartes::Bilan> {
    let Some(Tag::Compound(m)) = c.get(&cle.into()) else { return None };
    Some(crate::domaine::cartes::Bilan {
        annee: lire_jour(m, "annee")?,
        jours: lire_u32(m, "jours"),
        conjurees: lire_u32(m, "conjurees"),
        traversees: lire_u32(m, "traversees"),
        betes_perdues: lire_u32(m, "betes"),
    })
}

/// Les cartes du monde : la main, les lieux, les progrès communs, les rangs, le bilan de l'année.
/// Gardées sur l'Overworld. Un monde d'avant les cartes les lit vides : son premier tirage vient au
/// prochain changement de saison (`CartesMonde::journee`).
pub static CARTES_MONDE: AttachmentType<Garde<crate::domaine::cartes::CartesMonde>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_monde",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let c = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_CARTES);
            if let Some(s) = c.saison_tiree {
                ecrire_i64(&mut m, "saison_tiree", s);
            }
            m.insert("en_jeu".into(), Tag::List(c.en_jeu.iter().map(|c| Tag::Compound(encoder_carte_en_jeu(c))).collect()));
            let passees = c.passees.iter().map(|p| {
                let mut m = Compound::new();
                ecrire_texte(&mut m, "id", &p.id);
                ecrire_i64(&mut m, "saison", p.saison);
                ecrire_i64(&mut m, "sort", bits([p.levee, p.subie]));
                Tag::Compound(m)
            });
            m.insert("passees".into(), Tag::List(passees.collect()));
            let conjurations = c.conjurations.iter().map(|(id, n)| {
                let mut m = Compound::new();
                ecrire_texte(&mut m, "id", id);
                ecrire_i64(&mut m, "n", i64::from(*n));
                Tag::Compound(m)
            });
            m.insert("conjurations".into(), Tag::List(conjurations.collect()));
            if let Some(a) = c.annee_fleau {
                ecrire_i64(&mut m, "annee_fleau", a);
            }
            ecrire_i64(&mut m, "climat", i64::from(c.climat));
            m.insert("bilan".into(), encoder_bilan(&c.bilan));
            if let Some(b) = &c.bilan_passe {
                m.insert("bilan_passe".into(), encoder_bilan(b));
            }
            Ok(m)
        },
        decode: |m| {
            if lire_i64(m, "v", 0) > VERSION_CARTES {
                return Ok(Garde { inconnu: Some(m.clone()), ..Garde::default() });
            }
            let passees = compounds(m, "passees").filter_map(|p| {
                let [levee, subie] = lire_bits(p, "sort");
                Some(crate::domaine::cartes::CartePassee { id: lire_carte(p)?, saison: lire_jour(p, "saison")?, levee, subie })
            });
            Ok(Garde {
                val: crate::domaine::cartes::CartesMonde {
                    saison_tiree: lire_jour(m, "saison_tiree"),
                    en_jeu: compounds(m, "en_jeu").filter_map(decoder_carte_en_jeu).collect(),
                    passees: passees.collect(),
                    conjurations: compounds(m, "conjurations").filter_map(|c| Some((lire_carte(c)?, lire_u32(c, "n")))).collect(),
                    annee_fleau: lire_jour(m, "annee_fleau"),
                    climat: famille_connue(lire_i64(m, "climat", 0).clamp(0, 255) as u8).map_or(0, |f| f as u8),
                    bilan: decoder_bilan(m, "bilan").unwrap_or_default(),
                    bilan_passe: decoder_bilan(m, "bilan_passe"),
                },
                inconnu: None,
            })
        },
    }),
    copy_on_death: false,
    sync: false,
};

fn encoder_collection(c: &crate::domaine::cartes::Collection) -> Tag {
    let liste = c.iter().map(|(id, s)| {
        let mut m = Compound::new();
        ecrire_texte(&mut m, "id", id);
        ecrire_i64(&mut m, "traversees", i64::from(s.traversees));
        ecrire_i64(&mut m, "conjurees", i64::from(s.conjurees));
        ecrire_i64(&mut m, "annee", i64::from(s.annee));
        Tag::Compound(m)
    });
    Tag::List(liste.collect())
}

fn decoder_collection(m: &Compound) -> crate::domaine::cartes::Collection {
    compounds(m, "collection")
        .filter_map(|c| {
            let s = crate::domaine::cartes::Souvenir {
                traversees: lire_u32(c, "traversees"),
                conjurees: lire_u32(c, "conjurees"),
                annee: lire_u32(c, "annee"),
            };
            Some((lire_carte(c)?, s))
        })
        .collect()
}

/// Les cartes d'un joueur : ses progrès sur les épreuves du corps, les lieux où il est passé, sa
/// collection. Non synchronisé : `VUE_CARTES` et `COLLECTION` disent au client ce qu'il montre.
pub static CARTES_JOUEUR: AttachmentType<Garde<crate::domaine::cartes::CartesJoueur>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_joueur",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let j = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_CARTES);
            let suivis = j.suivis.iter().map(|s| {
                let mut m = Compound::new();
                ecrire_texte(&mut m, "id", &s.id);
                ecrire_i64(&mut m, "saison", s.saison);
                ecrire_progres(&mut m, &s.progres);
                ecrire_i64(&mut m, "visite", bits(s.visite));
                ecrire_i64(&mut m, "reliques", bits(s.reliques));
                ecrire_i64(&mut m, "sort", bits([s.conjuree, s.subie]));
                Tag::Compound(m)
            });
            m.insert("suivis".into(), Tag::List(suivis.collect()));
            m.insert("collection".into(), encoder_collection(&j.collection));
            if !j.a_remettre.is_empty() {
                let liste = j.a_remettre.iter().map(|(id, annee)| {
                    let mut m = Compound::new();
                    ecrire_texte(&mut m, "id", id);
                    ecrire_i64(&mut m, "annee", *annee);
                    Tag::Compound(m)
                });
                m.insert("a_remettre".into(), Tag::List(liste.collect()));
            }
            for (cle, v) in [("presage_dit", j.presage_dit), ("bilan_dit", j.bilan_dit)] {
                if let Some(v) = v {
                    ecrire_i64(&mut m, cle, v);
                }
            }
            Ok(m)
        },
        decode: |m| {
            if lire_i64(m, "v", 0) > VERSION_CARTES {
                return Ok(Garde { inconnu: Some(m.clone()), ..Garde::default() });
            }
            let suivis = compounds(m, "suivis").filter_map(|s| {
                let [conjuree, subie] = lire_bits(s, "sort");
                Some(crate::domaine::cartes::SuiviJoueur {
                    id: lire_carte(s)?,
                    saison: lire_jour(s, "saison")?,
                    progres: lire_progres(s),
                    visite: lire_bits(s, "visite"),
                    reliques: lire_bits(s, "reliques"),
                    conjuree,
                    subie,
                })
            });
            Ok(Garde {
                val: crate::domaine::cartes::CartesJoueur {
                    suivis: suivis.collect(),
                    collection: decoder_collection(m),
                    presage_dit: lire_jour(m, "presage_dit"),
                    bilan_dit: lire_jour(m, "bilan_dit"),
                    a_remettre: compounds(m, "a_remettre").filter_map(|c| Some((lire_carte(c)?, lire_jour(c, "annee")?))).collect(),
                },
                inconnu: None,
            })
        },
    }),
    copy_on_death: true,
    sync: false,
};

/// La main telle que le joueur la voit, recalculée par le serveur (`jeu::cartes`) et copiée au client :
/// les lieux n'y sont que quand sa boussole montre la maison.
pub static VUE_CARTES: OwnerAttachmentType<crate::domaine::cartes::VueCartes> = OwnerAttachmentType::new(
    MOD_ID,
    "cartes_vue",
    crate::domaine::cartes::VueCartes::default,
    AttachmentCodec {
        encode: |v| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_CARTES);
            ecrire_i64(&mut m, "actif", bits([v.actif, v.boussole]));
            let cartes = v.cartes.iter().map(|c| {
                let mut m = Compound::new();
                ecrire_texte(&mut m, "id", &c.id);
                ecrire_i64(&mut m, "debut", c.debut);
                ecrire_i64(&mut m, "fin", c.fin);
                ecrire_i64(&mut m, "conjurations", i64::from(c.conjurations));
                ecrire_i64(&mut m, "sort", bits([c.commencee, c.conjuree]));
                ecrire_i64(&mut m, "doublee", i64::from(c.doublee));
                if let Some(a) = c.atteint {
                    ecrire_i64(&mut m, "atteint", i64::from(a));
                }
                ecrire_progres(&mut m, &c.progres);
                let lieux = c.lieux.iter().enumerate().filter_map(|(k, l)| {
                    let l = l.as_ref()?;
                    let mut m = Compound::new();
                    ecrire_i64(&mut m, "voie", k as i64);
                    ecrire_texte(&mut m, "id", &l.id);
                    ecrire_i64(&mut m, "sorte", bits([l.construction, l.proche]));
                    ecrire_i64(&mut m, "direction", i64::from(l.direction));
                    ecrire_i64(&mut m, "marche", i64::from(l.marche));
                    ecrire_i64(&mut m, "blocs", i64::from(l.blocs));
                    if let Some(t) = l.nuit {
                        ecrire_i64(&mut m, "nuit", i64::from(t));
                    }
                    Some(Tag::Compound(m))
                });
                m.insert("lieux".into(), Tag::List(lieux.collect()));
                Tag::Compound(m)
            });
            m.insert("cartes".into(), Tag::List(cartes.collect()));
            Ok(m)
        },
        decode: |m| {
            use crate::domaine::cartes::{CarteVue, LieuVu, VueCartes};
            if lire_i64(m, "v", 0) > VERSION_CARTES {
                return Ok(VueCartes::default());
            }
            let carte = |c: &Compound| {
                let mut lieux = [const { None }; 2];
                for l in compounds(c, "lieux") {
                    if let (Some(id), Ok(k @ 0..=1)) = (lire_texte(l, "id"), usize::try_from(lire_i64(l, "voie", -1))) {
                        let [construction, proche] = lire_bits(l, "sorte");
                        lieux[k] = Some(LieuVu {
                            id,
                            construction,
                            direction: lire_i64(l, "direction", 0).clamp(0, 7) as u8,
                            marche: lire_u32(l, "marche"),
                            blocs: lire_u32(l, "blocs"),
                            proche,
                            nuit: l.contains_key(&"nuit".into()).then(|| lire_i64(l, "nuit", 0).clamp(-100, 150) as i32),
                        });
                    }
                }
                let [commencee, conjuree] = lire_bits(c, "sort");
                Some(CarteVue {
                    id: lire_carte(c)?,
                    debut: lire_jour(c, "debut")?,
                    fin: lire_jour(c, "fin")?,
                    conjurations: lire_u32(c, "conjurations"),
                    commencee,
                    conjuree,
                    atteint: c.contains_key(&"atteint".into()).then(|| lire_i64(c, "atteint", 0) != 0),
                    doublee: lire_i64(c, "doublee", 0) != 0,
                    progres: lire_progres(c),
                    lieux,
                })
            };
            let [actif, boussole] = lire_bits(m, "actif");
            Ok(VueCartes { actif, boussole, cartes: compounds(m, "cartes").filter_map(carte).collect() })
        },
    },
)
.copy_on_death();

/// La collection du joueur, copiée au client pour la page de l'album : à part de `VUE_CARTES`, elle ne
/// repart que quand une carte y entre.
pub static COLLECTION: OwnerAttachmentType<crate::domaine::cartes::Collection> = OwnerAttachmentType::new(
    MOD_ID,
    "cartes_collection",
    crate::domaine::cartes::Collection::new,
    AttachmentCodec {
        encode: |c| {
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_CARTES);
            m.insert("collection".into(), encoder_collection(c));
            Ok(m)
        },
        decode: |m| {
            Ok(if lire_i64(m, "v", 0) > VERSION_CARTES { Default::default() } else { decoder_collection(m) })
        },
    },
)
.copy_on_death();

// ---------------------------------------------------------------- cartes de l'hiver

fn ecrire_date(c: &mut Compound, cle: &str, d: Option<i64>) {
    if let Some(d) = d {
        ecrire_i64(c, cle, d);
    }
}

/// Un tic du jeu ou du calendrier ; zéro s'il manque.
fn lire_tic(c: &Compound, cle: &str) -> i64 {
    borner_le_tic(lire_i64(c, cle, 0))
}

fn borner_le_tic(t: i64) -> i64 {
    t.clamp(-MAX_TICS, MAX_TICS)
}

/// Un jour, où `i64::MIN` veut dire « jamais ».
fn lire_jour_ou_jamais(c: &Compound, cle: &str) -> i64 {
    match lire_i64(c, cle, i64::MIN) {
        i64::MIN => i64::MIN,
        j => j.clamp(-MAX_JOURS, MAX_JOURS),
    }
}

/// Une date, en tics ou en jours, si elle est là.
fn lire_date(c: &Compound, cle: &str) -> Option<i64> {
    c.contains_key(&cle.into()).then(|| lire_tic(c, cle))
}

/// La grippe, les engelures et le scorbut d'un joueur ; gardés à la mort.
pub static HIVER_JOUEUR: AttachmentType<Garde<crate::domaine::cartes_hiver::CorpsHiver>> = AttachmentType {
    namespace: MOD_ID,
    name: "hiver_joueur",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let e = &g.val;
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            let (g, s) = (&e.grippe, &e.scorbut);
            ecrire_i64(&mut c, "g_jour", g.jour);
            ecrire_f32(&mut c, "g_froid", g.froid);
            ecrire_f32(&mut c, "g_contact", g.contact);
            ecrire_date(&mut c, "g_prise", g.prise);
            ecrire_i64(&mut c, "g_soins", bits([g.tisane, g.lit_chaud]));
            ecrire_i64(&mut c, "g_dite", i64::from(g.dite));
            ecrire_f32(&mut c, "e_secondes", e.engelures.secondes);
            ecrire_i64(&mut c, "e_coeurs", i64::from(e.engelures.coeurs));
            ecrire_date(&mut c, "s_vegetal", s.vegetal);
            ecrire_i64(&mut c, "s_etat", bits([s.malade, s.prevenu]));
            ecrire_i64(&mut c, "s_repas", i64::from(s.repas));
            ecrire_date(&mut c, "s_dernier", s.dernier_repas);
            ecrire_i64(&mut c, "s_cueillies", i64::from(s.cueillies));
            ecrire_i64(&mut c, "s_baies", i64::from(s.baies));
            ecrire_date(&mut c, "s_repas_baies", s.repas_de_baies);
            Ok(c)
        },
        decode: |c| {
            if let Some(g) = trop_recent(c, 1) {
                return Ok(g);
            }
            use crate::domaine::cartes_hiver::{CorpsHiver, ENGELURES_MAX, Engelures, Grippe, Scorbut};
            let ([tisane, lit_chaud], [malade, prevenu]) = (lire_bits(c, "g_soins"), lire_bits(c, "s_etat"));
            Ok(Garde::de(CorpsHiver {
                grippe: Grippe {
                    jour: lire_tic(c, "g_jour"),
                    froid: lire_borne(c, "g_froid", 0.0, 0.0, 3_600.0),
                    contact: lire_borne(c, "g_contact", 0.0, 0.0, 3_600.0),
                    prise: lire_date(c, "g_prise"),
                    tisane,
                    lit_chaud,
                    dite: lire_i64(c, "g_dite", 0) == 1,
                },
                engelures: Engelures {
                    secondes: lire_borne(c, "e_secondes", 0.0, 0.0, 3_600.0),
                    coeurs: lire_i64(c, "e_coeurs", 0).clamp(0, i64::from(ENGELURES_MAX)) as u8,
                },
                scorbut: Scorbut {
                    vegetal: lire_date(c, "s_vegetal"),
                    malade,
                    prevenu,
                    repas: lire_i64(c, "s_repas", 0).clamp(0, 100) as u8,
                    dernier_repas: lire_date(c, "s_dernier"),
                    cueillies: lire_u32(c, "s_cueillies").min(1_000),
                    baies: lire_u32(c, "s_baies").min(1_000),
                    repas_de_baies: lire_date(c, "s_repas_baies"),
                },
            }))
        },
    }),
    copy_on_death: true,
    sync: false,
};

fn ecrire_uuid(c: &mut Compound, cle: &str, u: u128) {
    c.insert(cle.into(), Tag::LongArray(vec![(u >> 64) as i64, u as i64]));
}

/// Zéro, qui n'est personne, si la clé manque.
fn lire_uuid(c: &Compound, cle: &str) -> u128 {
    match c.get(&cle.into()) {
        Some(Tag::LongArray(v)) => v.chunks_exact(2).next().map_or(0, |v| (u128::from(v[0] as u64) << 64) | u128::from(v[1] as u64)),
        _ => 0,
    }
}

/// Le voile blanc de « La neige aveugle » sur l'écran du joueur, en dixièmes.
pub static HIVER_VOILE: OwnerAttachmentType<u8> = OwnerAttachmentType::new(
    MOD_ID,
    "hiver_voile",
    || 0,
    AttachmentCodec {
        encode: |v| {
            let mut c = Compound::new();
            ecrire_i64(&mut c, "voile", i64::from(*v));
            Ok(c)
        },
        decode: |c| Ok(lire_i64(c, "voile", 0).clamp(0, 10) as u8),
    },
);

/// Le grand hiver, le bûcher, la meute, le convoi et le colporteur, gardés sur l'Overworld.
pub static HIVER_MONDE: AttachmentType<Garde<crate::domaine::cartes_hiver::MondeHiver>> = AttachmentType {
    namespace: MOD_ID,
    name: "hiver_monde",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let m = &g.val;
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            ecrire_f32(&mut c, "froid", m.froid.part);
            ecrire_f32(&mut c, "froid_force", m.froid.force);
            ecrire_date(&mut c, "froid_vu", m.froid.vu);
            if let Some(b) = &m.bucher {
                ecrire_position(&mut c, "bucher", Some(b.pos));
                ecrire_uuid(&mut c, "bucher_qui", b.qui);
                for (cle, v) in [("bucher_brule", b.brule), ("bucher_heure", b.heure), ("bucher_tic", b.tic), ("bucher_eau", i64::from(b.eau))] {
                    ecrire_i64(&mut c, cle, v);
                }
            }
            ecrire_date(&mut c, "meute", m.meute);
            ecrire_date(&mut c, "offrande", m.offrandes.derniere);
            ecrire_i64(&mut c, "offrandes", i64::from(m.offrandes.suite));
            ecrire_i64(&mut c, "convoi", i64::from(m.convoi));
            ecrire_date(&mut c, "colporteur", m.colporteur);
            Ok(c)
        },
        decode: |c| {
            use crate::domaine::cartes_hiver::{Bucher, Froid, MondeHiver, Offrandes};
            if lire_i64(c, "v", 0) > 1 {
                return Ok(Garde { inconnu: Some(c.clone()), ..Garde::default() });
            }
            let val = MondeHiver {
                froid: Froid {
                    part: lire_borne(c, "froid", 0.0, 0.0, 1.0),
                    force: lire_borne(c, "froid_force", 1.0, 1.0, 2.0),
                    vu: lire_date(c, "froid_vu"),
                },
                bucher: lire_position(c, "bucher").map(|pos| Bucher {
                    pos,
                    qui: lire_uuid(c, "bucher_qui"),
                    brule: lire_i64(c, "bucher_brule", 0).clamp(0, 24_000),
                    heure: lire_tic(c, "bucher_heure"),
                    tic: lire_tic(c, "bucher_tic"),
                    eau: lire_u32(c, "bucher_eau"),
                }),
                meute: lire_date(c, "meute"),
                offrandes: Offrandes { derniere: lire_date(c, "offrande"), suite: lire_u32(c, "offrandes").min(1_000) },
                convoi: lire_i64(c, "convoi", 0) == 1,
                colporteur: lire_date(c, "colporteur"),
            };
            Ok(Garde { val, inconnu: None })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// La toux d'une bête et le lieu où un joueur l'a prise. Écrite seulement quand il y a de quoi.
pub static HIVER_BETE: AttachmentType<Garde<crate::domaine::cartes_hiver::BeteHiver>> = AttachmentType {
    namespace: MOD_ID,
    name: "hiver_bete",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let b = &g.val;
            let mut c = Compound::new();
            ecrire_i64(&mut c, "v", 1);
            ecrire_date(&mut c, "toux", b.toux);
            ecrire_i64(&mut c, "contagion", b.contagion);
            ecrire_position(&mut c, "origine", b.origine);
            Ok(c)
        },
        decode: |c| {
            if let Some(g) = trop_recent(c, 1) {
                return Ok(g);
            }
            Ok(Garde::de(crate::domaine::cartes_hiver::BeteHiver {
                toux: lire_date(c, "toux"),
                contagion: lire_tic(c, "contagion"),
                origine: lire_position(c, "origine"),
            }))
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- cartes du printemps

/// Ce que les cartes du printemps gardent d'un joueur (`jeu::cartes_printemps`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrintempsJoueur {
    /// La saison absolue des comptes qui suivent ; `pays_dormis` les traverse.
    pub saison: i64,
    /// Bouteilles de miel prises dans un pays où il n'a jamais dormi, pas encore bues.
    pub miel: u32,
    /// Orges et seigles mûrs récoltés dans un pays froid, pas encore ressemés.
    pub epis: u32,
    /// Le tic du calendrier où une tique l'a piqué.
    pub piqure: Option<i64>,
    /// Les biomes où il a dormi ou habité.
    pub pays_dormis: Vec<String>,
}

/// Plus que le jeu ne compte de biomes de surface.
const MAX_PAYS_DORMIS: usize = 96;

impl PrintempsJoueur {
    pub fn noter_un_pays(&mut self, biome: String) {
        if self.pays_dormis.len() < MAX_PAYS_DORMIS && !self.pays_dormis.contains(&biome) {
            self.pays_dormis.push(biome);
        }
    }
}

pub static PRINTEMPS_JOUEUR: AttachmentType<Garde<PrintempsJoueur>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_printemps",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let p = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            ecrire_i64(&mut m, "saison", p.saison);
            ecrire_i64(&mut m, "miel", i64::from(p.miel));
            ecrire_i64(&mut m, "epis", i64::from(p.epis));
            if let Some(t) = p.piqure {
                ecrire_i64(&mut m, "piqure", t);
            }
            m.insert("pays".into(), Tag::List(p.pays_dormis.iter().map(|b| Tag::String(b.as_str().into())).collect()));
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, 1) {
                return Ok(g);
            }
            let mut p = PrintempsJoueur {
                saison: lire_tic(m, "saison"),
                miel: lire_u32(m, "miel").min(64),
                epis: lire_u32(m, "epis").min(64),
                piqure: lire_date(m, "piqure"),
                pays_dormis: Vec::new(),
            };
            if let Some(Tag::List(l)) = m.get(&"pays".into()) {
                for t in l.iter().take(MAX_PAYS_DORMIS) {
                    if let Tag::String(s) = t {
                        p.noter_un_pays(s.to_string_lossy().to_string());
                    }
                }
            }
            Ok(Garde::de(p))
        },
    }),
    copy_on_death: true,
    sync: false,
};

/// Les places semées du grain ancien (« La rouille des blés »), sur l'Overworld.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrintempsMonde {
    pub grain_ancien: Vec<[i32; 3]>,
}

pub static PRINTEMPS_MONDE: AttachmentType<Garde<PrintempsMonde>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_printemps_monde",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let p = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            m.insert("grain".into(), Tag::List(p.grain_ancien.iter().map(|q| Tag::IntArray(q.to_vec())).collect()));
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, 1) {
                return Ok(g);
            }
            let grains: &[Tag] = match m.get(&"grain".into()) {
                Some(Tag::List(l)) => l,
                _ => &[],
            };
            let place = |t: &Tag| match t {
                Tag::IntArray(p) => <[i32; 3]>::try_from(p.as_slice()).ok(),
                _ => None,
            };
            Ok(Garde::de(PrintempsMonde { grain_ancien: grains.iter().take(256).filter_map(place).collect() }))
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- cartes de l'été

const VERSION_ETE: i64 = 1;
/// Bornes des listes lues d'une sauvegarde.
pub const MAX_FEUX_LUS: usize = 64;

fn ecrire_positions<'a>(m: &mut Compound, cle: &str, l: impl IntoIterator<Item = &'a [i32; 3]>) {
    m.insert(cle.into(), Tag::LongArray(l.into_iter().flatten().map(|v| i64::from(*v)).collect()));
}

/// Des nombres rangés par paquets de `n`, au plus `max` paquets ; un reste incomplet est ignoré.
fn lire_paquets(c: &Compound, cle: &str, n: usize, max: usize) -> Vec<Vec<i64>> {
    match c.get(&cle.into()) {
        Some(Tag::LongArray(v)) => v.chunks_exact(n).take(max).map(<[i64]>::to_vec).collect(),
        _ => Vec::new(),
    }
}

/// Ce que les cartes de l'été gardent d'un joueur : soleil, fièvre, traversée, chambre.
pub static ETE_JOUEUR: AttachmentType<Garde<crate::domaine::cartes_ete::EteJoueur>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_ete_joueur",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let e = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_ETE);
            ecrire_f32(&mut m, "expose", e.soleil.expose);
            ecrire_f32(&mut m, "ombre", e.soleil.ombre);
            ecrire_i64(&mut m, "soleil", bits([e.soleil.malade, e.soleil.bu]));
            ecrire_i64(&mut m, "traversee_jour", e.traversee.jour);
            ecrire_f32(&mut m, "traversee", e.traversee.blocs);
            ecrire_date(&mut m, "fievre", e.fievre);
            ecrire_i64(&mut m, "fievre_coupee", e.fievre_coupee);
            if let Some((p, jour)) = &e.chambre {
                ecrire_positions(&mut m, "chambre", [p]);
                ecrire_i64(&mut m, "chambre_jour", *jour);
            }
            ecrire_i64(&mut m, "pierres_nuit", e.pierres.0);
            ecrire_i64(&mut m, "pierres", i64::from(e.pierres.1));
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, VERSION_ETE) {
                return Ok(g);
            }
            use crate::domaine::cartes_ete::{EteJoueur, Soleil, Traversee};
            let [malade, bu] = lire_bits(m, "soleil");
            let jour = lire_tic(m, "chambre_jour");
            Ok(Garde::de(EteJoueur {
                soleil: Soleil {
                    expose: lire_borne(m, "expose", 0.0, 0.0, 600.0),
                    ombre: lire_borne(m, "ombre", 0.0, 0.0, 3_600.0),
                    malade,
                    bu,
                },
                traversee: Traversee { jour: lire_tic(m, "traversee_jour"), blocs: lire_borne(m, "traversee", 0.0, 0.0, 1e6) },
                fievre: lire_date(m, "fievre"),
                fievre_coupee: lire_tic(m, "fievre_coupee"),
                chambre: lire_paquets(m, "chambre", 3, 1).first().map(|p| (position(p), jour)),
                pierres: (lire_tic(m, "pierres_nuit"), lire_u32(m, "pierres")),
            }))
        },
    }),
    copy_on_death: true,
    sync: false,
};

/// Ce que les cartes de l'été gardent du monde, sur le niveau principal.
pub static ETE_MONDE: AttachmentType<Garde<crate::domaine::cartes_ete::EteMonde>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_ete_monde",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let e = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_ETE);
            ecrire_date(&mut m, "chaleur_debut", e.chaleur.debut);
            ecrire_date(&mut m, "chaleur_fin", e.chaleur.fin);
            ecrire_f32(&mut m, "chaleur", e.chaleur.ecart);
            ecrire_positions(&mut m, "mares", &e.mares);
            let feux = e.feux_de_pierre.iter().flat_map(|f| f.centre.map(i64::from).into_iter().chain([f.fin]));
            m.insert("feux_de_pierre".into(), Tag::LongArray(feux.collect()));
            ecrire_i64(&mut m, "eclats", i64::from(e.eclats));
            ecrire_i64(&mut m, "breeze", i64::from(e.breeze));
            ecrire_i64(&mut m, "feux_jour", e.feux.jour);
            ecrire_positions(&mut m, "feux", &e.feux.collines);
            let fontes = e.fontes.iter().flat_map(|f| {
                f.pos.map(i64::from).into_iter().chain([(f.joueur >> 64) as i64, f.joueur as i64, f.quand])
            });
            m.insert("fontes".into(), Tag::LongArray(fontes.collect()));
            ecrire_positions(&mut m, "glaces", &e.glaciere.glaces);
            ecrire_i64(&mut m, "glaciere_froid", e.glaciere.froid);
            ecrire_date(&mut m, "glaciere_vu", e.glaciere.vu);
            ecrire_date(&mut m, "derniere_malade", e.derniere_malade);
            ecrire_date(&mut m, "pluie", e.pluie);
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, VERSION_ETE) {
                return Ok(g);
            }
            use crate::domaine::cartes_ete::{self as ete, Chaleur, EteMonde, FeuDePierre, Feux, Fonte, Glaciere};
            let positions = |cle: &str, max: usize| -> Vec<[i32; 3]> { lire_paquets(m, cle, 3, max).iter().map(|v| position(v)).collect() };
            Ok(Garde::de(EteMonde {
                chaleur: Chaleur {
                    debut: lire_date(m, "chaleur_debut"),
                    fin: lire_date(m, "chaleur_fin"),
                    ecart: lire_borne(m, "chaleur", 0.0, 0.0, ete::CANICULE_MAX),
                },
                mares: positions("mares", ete::MARES_RETENUES),
                feux_de_pierre: lire_paquets(m, "feux_de_pierre", 4, ete::FEUX_SUIVIS)
                    .iter()
                    .map(|v| FeuDePierre { centre: position(v), fin: borner_le_tic(v[3]) })
                    .collect(),
                eclats: lire_u32(m, "eclats"),
                breeze: lire_i64(m, "breeze", 0) != 0,
                feux: Feux { jour: lire_tic(m, "feux_jour"), collines: positions("feux", 8) },
                fontes: lire_paquets(m, "fontes", 6, MAX_FEUX_LUS)
                    .iter()
                    .map(|v| Fonte { pos: position(v), joueur: (u128::from(v[3] as u64) << 64) | u128::from(v[4] as u64), quand: borner_le_tic(v[5]) })
                    .collect(),
                glaciere: Glaciere {
                    glaces: positions("glaces", ete::GLACES_DE_LA_GLACIERE),
                    froid: lire_tic(m, "glaciere_froid").max(0),
                    vu: lire_date(m, "glaciere_vu"),
                },
                derniere_malade: lire_date(m, "derniere_malade"),
                pluie: lire_date(m, "pluie"),
            }))
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// « Le mal du troupeau » : la maladie d'une bête.
pub static ETE_BETE: AttachmentType<Garde<crate::domaine::cartes_ete::MalDeBete>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_ete_bete",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let b = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_ETE);
            ecrire_date(&mut m, "depuis", b.depuis);
            ecrire_i64(&mut m, "soins", i64::from(b.soins));
            ecrire_i64(&mut m, "soignee", b.soignee_jusqua);
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, VERSION_ETE) {
                return Ok(g);
            }
            use crate::domaine::cartes_ete::MalDeBete;
            Ok(Garde::de(MalDeBete { depuis: lire_date(m, "depuis"), soins: lire_u32(m, "soins"), soignee_jusqua: lire_tic(m, "soignee") }))
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- état partagé en mémoire

/// Ce que le serveur sait du monde à cet instant, pour les hooks qui ne lisent pas le temps.
#[derive(Clone, Copy, Debug)]
pub struct ContexteMonde {
    pub game_time: i64,
    pub day_time: i64,
    pub decalage_jours: i64,
    pub graine: u64,
    pub meteo: MeteoJour,
    pub meteo_demain: MeteoJour,
    /// Jour (avec décalage) de la météo calculée.
    pub jour_meteo: i64,
    pub pret: bool,
    /// Décalage fixé par `/survie saison fixer`, à écrire sur l'Overworld au prochain tick du niveau
    /// principal : la commande peut venir du Nether ou de l'End (G-F4).
    pub decalage_en_attente: Option<i64>,
    /// Jour où le stress des bêtes s'est allumé dans ce monde (A2 du lot E) ; `None` : pas encore lu.
    pub elevage_depuis: Option<i64>,
    /// Le ciel du jour du calendrier `jour_du_ciel`, figé du lever au lever (D4 du lot « jour ») :
    /// `serveur::tick_niveau` le recalcule au lever (ou quand le calendrier saute), avec les
    /// réglages de ce moment, gardés dans `reglage_ciel`.
    pub ciel: crate::domaine::jour::CielDuJour,
    pub reglage_ciel: crate::domaine::jour::ReglageJour,
    pub jour_du_ciel: i64,
    /// Le jour où l'arrivée de la mousson a été annoncée : la météo d'un jour peut se retirer plusieurs fois.
    pub mousson_dite: i64,
}

impl Default for ContexteMonde {
    fn default() -> Self {
        ContexteMonde {
            game_time: 0,
            day_time: 0,
            decalage_jours: 0,
            graine: 0,
            meteo: MeteoJour::default(),
            meteo_demain: MeteoJour::default(),
            jour_meteo: i64::MIN,
            pret: false,
            decalage_en_attente: None,
            elevage_depuis: None,
            ciel: crate::domaine::jour::CielDuJour::DU_JEU,
            reglage_ciel: crate::domaine::jour::ReglageJour::DU_JEU,
            jour_du_ciel: i64::MIN,
            mousson_dite: i64::MIN,
        }
    }
}

impl ContexteMonde {
    /// Faut-il annoncer la mousson ce jour-là ? Une seule fois par jour.
    pub fn mousson_a_dire(&mut self, jour: i64, demain: bool) -> bool {
        demain && std::mem::replace(&mut self.mousson_dite, jour) != jour
    }

    /// Jour du calendrier (jour du monde + décalage).
    pub fn jour(&self) -> i64 {
        self.jour_a(self.day_time)
    }

    /// Jour du calendrier qui contient `day_time`.
    pub fn jour_a(&self, day_time: i64) -> i64 {
        crate::domaine::jour::jour_de(day_time)
            .saturating_add(self.decalage_jours)
            .clamp(-MAX_JOURS, MAX_JOURS)
    }

    pub fn fraction_jour(&self) -> f32 {
        self.day_time.rem_euclid(24_000) as f32 / 24_000.0
    }

    /// Tient le ciel du jour : recalculé seulement quand le jour du calendrier change (au lever, où
    /// l'horloge avance à 1, ou par un saut du calendrier), avec les réglages du moment (D4).
    pub fn caler_ciel(&mut self, r: &Reglages) {
        let jour = self.jour();
        // « La longue nuit » commence ou finit au lever : les cartes avancent juste après ce calcul.
        let longue_nuit = crate::jeu::cartes_hiver::longue_nuit();
        let au_lever = self.day_time.rem_euclid(24_000) < 200;
        if jour != self.jour_du_ciel || (au_lever && longue_nuit != self.reglage_ciel.longue_nuit) {
            self.reglage_ciel = crate::domaine::jour::ReglageJour { longue_nuit, ..crate::domaine::jour::ReglageJour::de(r) };
            self.ciel = crate::domaine::jour::CielDuJour::du_jour(jour, &self.reglage_ciel);
            self.jour_du_ciel = jour;
        }
    }

    /// Le ciel du jour du calendrier (`domaine::jour`) : lever, coucher, vitesse de l'horloge.
    pub fn ciel_du_jour(&self) -> crate::domaine::jour::CielDuJour {
        self.ciel_a(self.day_time)
    }

    /// Le ciel du jour qui contient `day_time` : celui du jour, figé, ou celui d'un autre jour avec
    /// les mêmes réglages.
    pub fn ciel_a(&self, day_time: i64) -> crate::domaine::jour::CielDuJour {
        let jour = self.jour_a(day_time);
        if jour == self.jour_du_ciel {
            self.ciel
        } else {
            crate::domaine::jour::CielDuJour::du_jour(jour, &self.reglage_ciel)
        }
    }

    /// Tics réels (`jour::tics_reels`) à `day_time`, sans le décalage du calendrier : pour mesurer
    /// le temps réel entre deux heures du jeu (nuit dormie).
    pub fn tics_reels(&self, day_time: i64) -> i64 {
        crate::domaine::jour::tics_reels(day_time, &self.ciel_a(day_time))
    }
}

/// Climat d'une colonne de chunk, relevé autour des joueurs, pour les hooks de cultures qui ne
/// lisent pas le biome.
#[derive(Clone, Debug)]
pub struct ClimatChunk {
    pub biome: String,
    pub t_vanilla: f32,
    pub humidite: f32,
    /// La famille de climat de la colonne (`climat::famille_du_lieu` : une rivière ou une plage a
    /// celle des terres voisines).
    pub famille: Famille,
    /// Climat moyen lissé sur les biomes voisins (moyenne, saisons, écart du jour).
    pub profil: crate::domaine::climat::Profil,
}

/// Ce que le client a lu au dernier tick, pour les hooks de dessin qui n'ont pas d'hôte mutable.
#[derive(Clone, Debug)]
pub struct VueClient {
    pub etat: EtatJoueur,
    pub famille: Famille,
    pub sous_terre: bool,
    pub y: f64,
    pub pret: bool,
}

impl Default for VueClient {
    fn default() -> Self {
        VueClient {
            etat: EtatJoueur::default(),
            famille: Famille::Temperee,
            sous_terre: false,
            y: 64.0,
            pret: false,
        }
    }
}

/// Par joueur, côté serveur : ce qui sert entre deux calculs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Memoire {
    /// Valeur de givre à maintenir chaque tick.
    pub givre: i32,
    /// Sprint interdit (soif, chaleur).
    pub sprint_interdit: bool,
    /// Le joueur a cassé un bloc depuis le dernier calcul.
    pub minage: bool,
    /// Dernière pièce fermée trouvée (recherche toutes les 5 s).
    pub abri: Option<crate::domaine::abri::Abri>,
    /// Somme des sources proches et feu à moins de 3 blocs, à la dernière recherche.
    pub sources: f32,
    pub feu_proche: bool,
    /// La recherche a déjà été faite au moins une fois.
    pub cherche: bool,
    /// Dernier avertissement montré dans la barre d'action (0 : aucun), pour ne le dire qu'au changement.
    pub avertissement: u8,
    /// Dernier stade de la maladie annoncé au joueur (`Stade as u8`), pour dire chaque changement une fois.
    pub stade_dit: u8,
    /// Le ressenti poste par poste, au dernier calcul, pour `/survie`.
    pub ressenti: crate::domaine::climat::DetailRessenti,
}

/// Un verrou, même empoisonné par une panique ailleurs : la donnée reste utilisable et le poison
/// est levé, au lieu d'éteindre la fonction sans bruit jusqu'au redémarrage (G-C6).
pub fn verrou<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| {
        m.clear_poison();
        e.into_inner()
    })
}

/// Section verticale d'une clé de cache : les biomes sont en 3D (grottes luxuriantes sous une
/// plaine), une grotte et la surface n'ont pas le même climat (G-F8). 32 blocs par section.
pub fn section(y: i32) -> i32 {
    y >> 5
}

pub struct Partage {
    pub reglages: RwLock<Arc<Reglages>>,
    pub monde: Mutex<ContexteMonde>,
    pub climats: Mutex<HashMap<(String, i32, i32, i32), ClimatChunk>>,
    pub client: Mutex<VueClient>,
    pub memoire: Mutex<HashMap<u128, Memoire>>,
}

pub static PARTAGE: LazyLock<Partage> = LazyLock::new(|| Partage {
    reglages: RwLock::new(Arc::new(Reglages::default())),
    monde: Mutex::new(ContexteMonde::default()),
    climats: Mutex::new(HashMap::new()),
    client: Mutex::new(VueClient::default()),
    memoire: Mutex::new(HashMap::new()),
});

/// Réglages partagés : une copie du pointeur, jamais un verrou gardé pendant un appel au jeu.
pub fn reglages() -> Arc<Reglages> {
    let g = PARTAGE.reglages.read().unwrap_or_else(|e| {
        PARTAGE.reglages.clear_poison();
        e.into_inner()
    });
    Arc::clone(&g)
}

/// Un monde se ferme (serveur arrêté) : ce qui en venait part, pour que le monde suivant ouvert dans
/// le même processus (solo) ne reprenne ni ses biomes, ni sa météo, ni ses joueurs (G-F3).
pub fn oublier_le_monde() {
    *verrou(&PARTAGE.monde) = ContexteMonde::default();
    verrou(&PARTAGE.climats).clear();
    verrou(&PARTAGE.memoire).clear();
    verrou(&RETENUES).clear();
    GAME_TIME.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Le client quitte un monde ou un serveur : sa vue repart de zéro au suivant (G-F3).
pub fn oublier_la_vue_client() {
    *verrou(&PARTAGE.client) = VueClient::default();
}

/// Réglages rechargés : les climats retenus (calculés avec les anciens réglages) et la météo du jour
/// sont recalculés (G-F3).
pub fn reglages_changes() {
    verrou(&PARTAGE.climats).clear();
    verrou(&PARTAGE.monde).jour_meteo = i64::MIN;
}

/// Temps du monde, lisible sans verrou par les hooks appelés très souvent (bêtes, cultures).
pub static GAME_TIME: AtomicI64 = AtomicI64::new(0);

pub fn game_time() -> i64 {
    GAME_TIME.load(Ordering::Relaxed)
}

/// Oublie un joueur déconnecté.
pub fn oublier(uuid: u128) {
    {
        let mut m = verrou(&PARTAGE.memoire);
        m.remove(&uuid);
    }
}

pub fn monde() -> ContexteMonde {
    *verrou(&PARTAGE.monde)
}

/// Les tics du calendrier, la base des saisons, de la fraîcheur et des réserves : jours entiers du
/// monde et décalage du calendrier, plus le temps **réel** écoulé depuis le lever
/// (`jour::tics_reels`) : avec le jour des saisons, l'horloge du jeu avance plus ou moins vite, et
/// une nuit d'hiver dormie compte ses 15 h (A6 du lot E, lot « jour »). `None` tant que le monde n'a
/// pas été lu (S10) : rien ne vieillit.
pub fn calendrier() -> Option<i64> {
    let m = monde();
    m.pret.then(|| {
        m.tics_reels(m.day_time)
            .saturating_add(m.decalage_jours.clamp(-MAX_JOURS, MAX_JOURS).saturating_mul(24_000))
    })
}

pub fn vue_client() -> VueClient {
    verrou(&PARTAGE.client).clone()
}

/// Côté client : ce module agit-il sur le serveur où est le joueur ? `bit` : un des bits `*_DU_SERVEUR`. Faux tant que
/// l'état n'est pas arrivé.
pub fn du_serveur(bit: u8) -> bool {
    let v = verrou(&PARTAGE.client);
    v.pret && v.etat.tropiques & bit != 0
}

pub fn memoire(uuid: u128) -> Memoire {
    verrou(&PARTAGE.memoire)
        .get(&uuid)
        .copied()
        .unwrap_or_default()
}

pub fn modifier_memoire(uuid: u128, f: impl FnOnce(&mut Memoire)) {
    {
        let mut m = verrou(&PARTAGE.memoire);
        f(m.entry(uuid).or_default());
    }
}

// ---------------------------------------------------------------- voyage (partie « voyage » des cartes)

const VERSION_VOYAGE: i64 = 1;

/// La page « Route » d'un joueur : haltes, relevé de la maison, repas, bilan. Gardée à la mort, copiée à son
/// client, qui la montre au carnet.
pub static ROUTE: OwnerAttachmentType<Garde<crate::domaine::voyage::Route>> = OwnerAttachmentType::new(
    MOD_ID,
    "route",
    Garde::default,
    AttachmentCodec {
        encode: |g: &Garde<crate::domaine::voyage::Route>| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let r = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_VOYAGE);
            ecrire_position(&mut m, "maison", r.maison);
            let haltes = r.haltes.iter().map(|h| {
                let mut m = Compound::new();
                ecrire_position(&mut m, "pos", Some(h.pos));
                ecrire_texte(&mut m, "biome", &h.biome);
                ecrire_i64(&mut m, "vue", h.vue);
                Tag::Compound(m)
            });
            m.insert("haltes".into(), Tag::List(haltes.collect()));
            if let Some(x) = &r.releve {
                let mut c = Compound::new();
                ecrire_i64(&mut c, "jour", x.jour);
                ecrire_f32(&mut c, "vivres", x.vivres);
                if let Some(f) = x.foin {
                    ecrire_f32(&mut c, "foin", f);
                }
                ecrire_f32(&mut c, "bois", x.bois);
                m.insert("releve".into(), Tag::Compound(c));
            }
            let p = &r.repas;
            ecrire_i64(&mut m, "chaud", p.chaud_jusqua);
            ecrire_i64(&mut m, "minage", p.minage_jusqua);
            ecrire_i64(&mut m, "jour_repas", p.jour);
            ecrire_i64(&mut m, "groupes", i64::from(p.groupes));
            if let Some(b) = &r.bilan {
                let mut c = Compound::new();
                for (cle, v) in
                    [("annee", b.annee), ("jours", b.jours), ("conjurees", b.conjurees), ("traversees", b.traversees), ("betes", b.betes)]
                {
                    ecrire_i64(&mut c, cle, i64::from(v));
                }
                if let Some(v) = b.vivres {
                    ecrire_i64(&mut c, "vivres", i64::from(v));
                }
                m.insert("bilan".into(), Tag::Compound(c));
            }
            ecrire_i64(&mut m, "almanach", i64::from(r.almanach));
            Ok(m)
        },
        decode: |m| {
            use crate::domaine::voyage::{BilanVu, HALTES_MAX, Halte, JOURS_MAX, Releve, Repas, Route};
            if lire_i64(m, "v", 0) > VERSION_VOYAGE {
                return Ok(Garde { inconnu: Some(m.clone()), ..Garde::default() });
            }
            let halte = |c: &Compound| {
                Some(Halte { pos: lire_position(c, "pos")?, biome: lire_texte(c, "biome")?, vue: lire_jour(c, "vue")? })
            };
            let sous = |cle: &str| match m.get(&cle.into()) {
                Some(Tag::Compound(c)) => Some(c),
                _ => None,
            };
            let jours = |c: &Compound, cle: &str| lire_borne(c, cle, 0.0, 0.0, JOURS_MAX);
            let releve = sous("releve").and_then(|c| {
                Some(Releve {
                    jour: lire_jour(c, "jour")?,
                    vivres: jours(c, "vivres"),
                    foin: c.contains_key(&"foin".into()).then(|| jours(c, "foin")),
                    bois: jours(c, "bois"),
                })
            });
            let bilan = sous("bilan").map(|c| BilanVu {
                annee: lire_u32(c, "annee"),
                jours: lire_u32(c, "jours"),
                conjurees: lire_u32(c, "conjurees"),
                traversees: lire_u32(c, "traversees"),
                betes: lire_u32(c, "betes"),
                vivres: c.contains_key(&"vivres".into()).then(|| lire_u32(c, "vivres")),
            });
            Ok(Garde {
                val: Route {
                    maison: lire_position(m, "maison"),
                    haltes: compounds(m, "haltes").filter_map(halte).take(HALTES_MAX).collect(),
                    releve,
                    repas: Repas {
                        chaud_jusqua: lire_tic(m, "chaud"),
                        minage_jusqua: lire_tic(m, "minage"),
                        jour: lire_tic(m, "jour_repas"),
                        groupes: (lire_i64(m, "groupes", 0) & 0b1111) as u8,
                    },
                    bilan,
                    almanach: lire_i64(m, "almanach", 0) != 0,
                },
                inconnu: None,
            })
        },
    },
)
.copy_on_death();

/// Au plus tant de réchauds garnis par niveau.
pub const MAX_RECHAUDS: usize = 256;

/// Ce qui chauffe sur les réchauds d'un niveau : la bouteille ou la gourde telle que posée, et ses secondes de feu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Popotes {
    pub popotes: Vec<([i32; 3], Popote)>,
    /// Pièce jointe d'une version plus récente du mod : gardée telle quelle, jamais réécrite.
    pub inconnu: Option<Compound>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Popote {
    pub objet: String,
    pub composants: Compound,
    pub secondes: u32,
}

pub static RECHAUDS: AttachmentType<Popotes> = AttachmentType {
    namespace: MOD_ID,
    name: "rechauds",
    default: Popotes::default,
    codec: Some(AttachmentCodec {
        encode: |p| {
            if let Some(brut) = &p.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_VOYAGE);
            let liste = p.popotes.iter().map(|(pos, x)| {
                let mut c = Compound::new();
                ecrire_position(&mut c, "pos", Some(*pos));
                ecrire_texte(&mut c, "objet", &x.objet);
                c.insert("composants".into(), Tag::Compound(x.composants.clone()));
                ecrire_i64(&mut c, "secondes", i64::from(x.secondes));
                Tag::Compound(c)
            });
            m.insert("popotes".into(), Tag::List(liste.collect()));
            Ok(m)
        },
        decode: |m| {
            if lire_i64(m, "v", 0) > VERSION_VOYAGE {
                return Ok(Popotes { inconnu: Some(m.clone()), ..Popotes::default() });
            }
            let liste: &[Tag] = match m.get(&"popotes".into()) {
                Some(Tag::List(l)) => l,
                _ => &[],
            };
            let popote = |t: &Tag| {
                let Tag::Compound(c) = t else { return None };
                let composants = match c.get(&"composants".into()) {
                    Some(Tag::Compound(x)) => x.clone(),
                    _ => Compound::new(),
                };
                Some((lire_position(c, "pos")?, Popote { objet: lire_texte(c, "objet")?, composants, secondes: lire_u32(c, "secondes") }))
            };
            Ok(Popotes { popotes: liste.iter().take(MAX_RECHAUDS).filter_map(popote).collect(), inconnu: None })
        },
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------- cartes de l'automne

/// Au plus tant de bûches et de champignons posés, retenus par chunk : au-delà, les plus anciens sortent.
pub const MAX_POSES_PAR_CHUNK: usize = 4096;
/// Pousses arrosées gardées (le rang III en demande 16).
const MAX_POUSSES: usize = 64;

/// Ce que l'automne garde sur l'Overworld : le feu où brûle la souche mère, les pousses déjà arrosées
/// (« Le mal du bois »), le jour de la dernière patrouille (« Les pillards »).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EtatAutomne {
    pub brasier: Option<[i32; 3]>,
    pub pousses: Vec<[i32; 3]>,
    pub patrouille: Option<i64>,
}

fn positions(m: &Compound, cle: &str, max: usize) -> Vec<[i32; 3]> {
    match m.get(&cle.into()) {
        Some(Tag::IntArray(v)) => v.chunks_exact(3).take(max).map(|p| [p[0], p[1], p[2]]).collect(),
        _ => Vec::new(),
    }
}

pub static AUTOMNE: AttachmentType<Garde<EtatAutomne>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_automne",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", VERSION_CARTES);
            ecrire_position(&mut m, "brasier", g.val.brasier);
            m.insert("pousses".into(), Tag::IntArray(g.val.pousses.iter().flatten().copied().collect()));
            if let Some(j) = g.val.patrouille {
                ecrire_i64(&mut m, "patrouille", j);
            }
            Ok(m)
        },
        decode: |m| {
            if lire_i64(m, "v", 0) > VERSION_CARTES {
                return Ok(Garde { inconnu: Some(m.clone()), ..Garde::default() });
            }
            let val = EtatAutomne {
                brasier: lire_position(m, "brasier"),
                pousses: positions(m, "pousses", MAX_POUSSES),
                patrouille: lire_jour(m, "patrouille"),
            };
            Ok(Garde { val, inconnu: None })
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Une bûche ou un champignon posé, et par qui (0 : on ne sait pas).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pose {
    pub pos: [i32; 3],
    pub qui: u128,
}

/// Les bûches et les champignons qu'un joueur a posés dans un chunk, du plus ancien au plus récent : une
/// bûche posée reste saine, un champignon posé ne se multiplie pas, et un bûcher ne prend que les bûches de celui
/// qui l'allume. Chaque joueur n'est écrit qu'une fois : `qui` est son rang dans `joueurs`.
pub static POSES: AttachmentType<Garde<Vec<Pose>>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_poses",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let l = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            m.insert("blocs".into(), Tag::IntArray(l.iter().flat_map(|p| p.pos).collect()));
            let mut joueurs: Vec<u128> = Vec::new();
            let rang = |p: &Pose| {
                joueurs.iter().position(|u| *u == p.qui).unwrap_or_else(|| {
                    joueurs.push(p.qui);
                    joueurs.len() - 1
                }) as i32
            };
            let rangs = l.iter().map(rang).collect();
            m.insert("qui".into(), Tag::IntArray(rangs));
            m.insert("joueurs".into(), Tag::LongArray(joueurs.iter().flat_map(|u| [(*u >> 64) as i64, *u as i64]).collect()));
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, 1) {
                return Ok(g);
            }
            let joueurs: Vec<u128> = lire_paquets(m, "joueurs", 2, MAX_POSES_PAR_CHUNK)
                .iter()
                .map(|v| (u128::from(v[0] as u64) << 64) | u128::from(v[1] as u64))
                .collect();
            let rangs: &[i32] = match m.get(&"qui".into()) {
                Some(Tag::IntArray(v)) => v,
                _ => &[],
            };
            let qui = |k: usize| rangs.get(k).and_then(|r| joueurs.get(usize::try_from(*r).ok()?)).copied().unwrap_or(0);
            Ok(Garde::de(positions(m, "blocs", MAX_POSES_PAR_CHUNK).into_iter().enumerate().map(|(k, pos)| Pose { pos, qui: qui(k) }).collect()))
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// Les repères d'un joueur (`domaine::debut`) : les chunks où il a semé, l'avis de sa première bête.
pub static REPERES: AttachmentType<Garde<crate::domaine::debut::Reperes>> = AttachmentType {
    namespace: MOD_ID,
    name: "reperes",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            m.insert("champs".into(), Tag::IntArray(g.val.champs.iter().flatten().copied().collect()));
            ecrire_i64(&mut m, "elevage", i64::from(g.val.elevage_dit));
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, 1) {
                return Ok(g);
            }
            let champs = match m.get(&"champs".into()) {
                Some(Tag::IntArray(v)) => v.chunks_exact(2).take(crate::domaine::debut::CHAMPS_MAX).map(|c| [c[0], c[1]]).collect(),
                _ => Vec::new(),
            };
            Ok(Garde::de(crate::domaine::debut::Reperes { champs, elevage_dit: lire_i64(m, "elevage", 0) != 0 }))
        },
    }),
    copy_on_death: true,
    sync: false,
};

/// La lumière du jour reçue par un joueur (« Le mal du noir »), sa dernière aube et son dernier mât.
pub static NOIR: AttachmentType<Garde<crate::domaine::cartes_automne::Noir>> = AttachmentType {
    namespace: MOD_ID,
    name: "cartes_noir",
    default: Garde::default,
    codec: Some(AttachmentCodec {
        encode: |g| {
            if let Some(brut) = &g.inconnu {
                return Ok(brut.clone());
            }
            let n = &g.val;
            let mut m = Compound::new();
            ecrire_i64(&mut m, "v", 1);
            ecrire_i64(&mut m, "jour", n.jour);
            for (cle, v) in [("lumiere", n.lumiere), ("presence", n.presence), ("sombres", n.sombres)] {
                ecrire_i64(&mut m, cle, i64::from(v));
            }
            ecrire_date(&mut m, "aube", n.aube);
            ecrire_date(&mut m, "mat", n.mat);
            Ok(m)
        },
        decode: |m| {
            if let Some(g) = trop_recent(m, 1) {
                return Ok(g);
            }
            Ok(Garde::de(crate::domaine::cartes_automne::Noir {
                jour: lire_jour(m, "jour").unwrap_or(0),
                lumiere: lire_u32(m, "lumiere"),
                presence: lire_u32(m, "presence"),
                sombres: lire_u32(m, "sombres"),
                aube: lire_jour(m, "aube"),
                mat: lire_jour(m, "mat"),
            }))
        },
    }),
    copy_on_death: true,
    sync: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Pendant que le client charge, le corps change sans rien envoyer ; puis le dernier état part, une fois.
    #[test]
    fn les_envois_attendent_le_chargement_du_client() {
        use mod_api::Attachments;
        let (uuid, moi) = (0x6E_u128, Holder::Player(0x6E));
        let mut m = Attachments::default();
        JOUEUR.mettre(&mut m, moi, EtatJoueur { air: 90, ..EtatJoueur::default() }).unwrap();
        m.take_owner_sync_changes();
        retenir_les_envois(uuid);
        assert_eq!(JOUEUR.prendre(&mut m, moi).unwrap().air, 90, "ce qui était gardé se lit");
        for air in [80, 70] {
            JOUEUR.mettre(&mut m, moi, EtatJoueur { air, ..EtatJoueur::default() }).unwrap();
            assert_eq!(JOUEUR.prendre(&mut m, moi).unwrap().air, air);
        }
        assert_eq!(HIVER_VOILE.prendre(&mut m, moi), Ok(0), "une pièce absente se lit à son défaut");
        assert_eq!(HIVER_VOILE.presente(&mut m, moi), Ok(None), "sans être posée");
        assert!(m.take_owner_sync_changes().is_empty() && m.take_sync_changes().is_empty());
        assert!(joueurs_retenus().contains(&uuid));
        assert!(liberer_les_envois(&mut m, uuid).is_empty());
        assert!(!envois_retenus(uuid));
        assert_eq!(m.take_owner_sync_changes().len(), 1);
        assert_eq!(JOUEUR.presente(&mut m, moi).unwrap().unwrap().air, 70);
    }

    /// L'état d'un joueur ne part qu'à lui, y compris celui qu'un monde de l'alpha.4 gardait pour tous les témoins.
    #[test]
    fn l_etat_d_un_joueur_ne_part_qu_a_lui() {
        use mod_api::Attachments;
        static AVANT: AttachmentType<EtatJoueur> = AttachmentType {
            namespace: MOD_ID,
            name: "joueur",
            default: EtatJoueur::default,
            codec: Some(AttachmentCodec { encode: encoder_joueur, decode: decoder_joueur }),
            copy_on_death: true,
            sync: true,
        };
        let moi = Holder::Player(1);
        let mut alpha4 = Attachments::default();
        AVANT.set(&mut alpha4, moi, EtatJoueur { air: 42, ..EtatJoueur::default() }).unwrap();
        let mut m = Attachments::from_nbt(alpha4.to_nbt());
        assert_eq!(m.synced().len(), 1, "l'ancien partait à tous");
        assert_eq!(JOUEUR.presente(&mut m, moi).unwrap().unwrap().air, 42, "rien ne se perd");
        assert!(m.synced().is_empty());
        assert_eq!(m.owner_synced().len(), 1);

        // Pendant l'arrivée, les envois sont retenus : la pièce de l'alpha.4 est déjà privée, sans lecture ni écriture.
        let tard = 0x4a3_u128;
        let mut a = Attachments::default();
        AVANT.set(&mut a, Holder::Player(tard), EtatJoueur::default()).unwrap();
        let mut a = Attachments::from_nbt(a.to_nbt());
        assert_eq!(a.synced().len(), 1);
        assert!(rendre_privees(&mut a, tard).is_empty());
        retenir_les_envois(tard);
        JOUEUR.prendre(&mut a, Holder::Player(tard)).unwrap();
        assert!(a.synced().is_empty());
        assert_eq!(a.owner_synced().len(), 1);
        oublier_les_envois(tard);
        // Aucune pièce privée n'est oubliée de la liste.
        let privees = include_str!("etat.rs")
            .lines()
            .filter(|l| l.starts_with("pub static") && l.trim_end().ends_with("= OwnerAttachmentType::new("));
        assert_eq!(privees.count(), pieces_privees().len());

        let lieu = crate::domaine::voyage::Route { maison: Some([10, 64, -20]), ..Default::default() };
        ROUTE.mettre(&mut m, moi, Garde { val: lieu.clone(), inconnu: None }).unwrap();
        VUE_CARTES.mettre(&mut m, moi, Default::default()).unwrap();
        COLLECTION.mettre(&mut m, moi, Default::default()).unwrap();
        HIVER_VOILE.mettre(&mut m, moi, 3).unwrap();
        MUSIQUE.mettre(&mut m, moi, Default::default()).unwrap();
        CONTENEUR.mettre(&mut m, moi, None).unwrap();
        VENT.mettre(&mut m, moi, Default::default()).unwrap();
        assert!(m.synced().is_empty(), "aucun témoin ne reçoit la maison ni les cartes");
        let envoyes = m.owner_synced();
        assert_eq!(envoyes.len(), 8);
        // Le client lit sa copie sous le même identifiant.
        let recu = envoyes.iter().find(|s| s.name == "route".into()).unwrap();
        let codec = ROUTE.key().codec.as_ref().unwrap();
        assert_eq!((codec.decode)(recu.value.as_ref().unwrap()).unwrap().val, lieu);
        assert_eq!(ROUTE.presente(&mut m, Holder::Level), Err(AttachmentError::MissingHolder));
    }

    #[test]
    fn les_etats_de_l_hiver_font_l_aller_retour() {
        use crate::domaine::cartes_hiver::*;
        fn tour<T: Clone>(t: &AttachmentType<T>, v: &T) -> T {
            let c = t.codec.as_ref().unwrap();
            (c.decode)(&(c.encode)(v).unwrap()).unwrap()
        }
        let mut e = CorpsHiver::default();
        e.grippe = Grippe { jour: 90, froid: 12.0, contact: 3.0, prise: Some(-5), tisane: true, lit_chaud: false, dite: true };
        e.engelures = Engelures { secondes: 4.0, coeurs: 2 };
        e.scorbut = Scorbut {
            vegetal: Some(7), malade: true, prevenu: true, repas: 2, dernier_repas: Some(8), cueillies: 5, baies: 3, repas_de_baies: None,
        };
        let e = Garde::de(e);
        assert_eq!(tour(&HIVER_JOUEUR, &e), e);
        let m = MondeHiver {
            froid: Froid { part: 0.5, force: 1.5, vu: Some(3) },
            bucher: Some(Bucher { pos: [1, 70, -3], qui: u128::MAX - 7, brule: 500, heure: 13_000, tic: 9, eau: 2 }),
            meute: Some(92),
            offrandes: Offrandes { derniere: Some(91), suite: 2 },
            convoi: true,
            colporteur: None,
        };
        let g = Garde { val: m, inconnu: None };
        assert_eq!(tour(&HIVER_MONDE, &g), g);
        let b = BeteHiver { toux: Some(3), contagion: 44, origine: Some([5, 6, 7]) };
        let b = Garde::de(b);
        assert_eq!(tour(&HIVER_BETE, &b), b);
        assert_eq!(tour(HIVER_VOILE.key(), &7), 7);
        // Un état vide (monde de l'alpha.4) se lit comme un hiver sans rien.
        let vide = Compound::new();
        assert_eq!((HIVER_JOUEUR.codec.as_ref().unwrap().decode)(&vide).unwrap(), Garde::default());
        assert_eq!((HIVER_MONDE.codec.as_ref().unwrap().decode)(&vide).unwrap().val.froid.ecart(), 0.0);
        // Une version plus récente est gardée telle quelle.
        let mut neuf = Compound::new();
        ecrire_i64(&mut neuf, "v", 9);
        let lu = (HIVER_MONDE.codec.as_ref().unwrap().decode)(&neuf).unwrap();
        assert_eq!((HIVER_MONDE.codec.as_ref().unwrap().encode)(&lu).unwrap(), neuf);
    }

    #[test]
    fn l_etat_du_joueur_fait_l_aller_retour() {
        let mut e = EtatJoueur {
            t_corps: 35.2,
            ciel: 2,
            famille: 3,
            sous_terre: true,
            conseil_pioche: true,
            neige_sol: 64,
            neige_dessinee: true,
            conseil_neige: true,
            ..EtatJoueur::default()
        };
        e.soif.niveau = 7.5;
        e.nutrition.derniers = vec!["minecraft:bread".into()];
        let c = encoder_joueur(&e).unwrap();
        let d = decoder_joueur(&c).unwrap();
        assert_eq!(d.t_corps, 35.2);
        assert_eq!((d.famille, d.sous_terre), (3, true), "la famille et « sous terre » vont au client (G-F1)");
        assert_eq!(d.neige_sol, 64, "la neige au sol va au client (lot « sol »)");
        assert_eq!(decoder_joueur(&Compound::new()).unwrap().air, 100, "un état sans air n'est pas une asphyxie");
        let vicie = encoder_joueur(&EtatJoueur { air: 42, ..EtatJoueur::default() }).unwrap();
        assert_eq!(decoder_joueur(&vicie).unwrap().air, 42, "l'air montré va au client");
        let mut abime = c.clone();
        abime.insert("neige_sol".into(), Tag::Byte(-1));
        assert_eq!(decoder_joueur(&abime).unwrap().neige_sol, 100, "une part hors bornes est ramenée à 100");
        assert_eq!(d.soif.niveau, 7.5);
        assert_eq!(d.nutrition.derniers, vec!["minecraft:bread".to_string()]);
        assert_eq!(d.ciel, 2);
        assert!(d.t_interieur.is_nan());
        assert!(d.conseil_pioche, "le conseil de la pioche ne se redit pas");
        assert!(!decoder_joueur(&Compound::new()).unwrap().conseil_pioche);
        let mut mort = d.clone();
        mort.reapparition();
        assert!(mort.conseil_pioche, "la mort ne fait pas redire le conseil");
        assert!(d.neige_dessinee, "la neige dessinée va au client (C1)");
        assert!(mort.conseil_neige, "ni celui de la neige (E7)");
        assert!(!decoder_joueur(&Compound::new()).unwrap().conseil_neige);
    }

    #[test]
    fn l_octet_des_tropiques_garde_le_conseil_et_fait_l_aller_retour() {
        let code = code_tropiques(0, true, true, false);
        assert_eq!(code, TROPIQUES_ACTIFS | TROPIQUES_MOUSSON | SAISONS_DU_SERVEUR);
        let mut r = crate::domaine::reglages::Reglages::default();
        let plein = avec_les_modules(code, &r.modules);
        assert_eq!(plein, code | VOYAGE_DU_SERVEUR | CARTES_DU_SERVEUR);
        assert_eq!(code_tropiques(plein, true, true, false), plein, "le lieu ne change pas les modules");
        r.modules.saisons = false;
        assert_eq!(avec_les_modules(plein, &r.modules), TROPIQUES_ACTIFS | TROPIQUES_MOUSSON | VOYAGE_DU_SERVEUR);
        // Hors des tropiques, seul le conseil déjà donné reste, avec les saisons du serveur (S6).
        assert_eq!(
            code_tropiques(code | TROPIQUES_CONSEIL, false, true, false),
            TROPIQUES_CONSEIL | SAISONS_DU_SERVEUR
        );
        // Sans saisons, pas de mousson ni de couleurs des saisons.
        assert_eq!(code_tropiques(0, true, false, false), TROPIQUES_ACTIFS);
        // Une rivière du désert ou de la savane : la pluie du jeu masquée.
        assert_eq!(
            code_tropiques(TROPIQUES_CONSEIL, false, true, true),
            PLUIE_MASQUEE | TROPIQUES_CONSEIL | SAISONS_DU_SERVEUR
        );
        // L'ancien bit des gouttes de la savane (4) s'efface à la lecture.
        let mut ancien = encoder_joueur(&EtatJoueur { tropiques: 4 | TROPIQUES_ACTIFS, ..EtatJoueur::default() }).unwrap();
        ancien.insert("tropiques".into(), Tag::Byte(4 | TROPIQUES_ACTIFS as i8));
        assert_eq!(decoder_joueur(&ancien).unwrap().tropiques, TROPIQUES_ACTIFS);
        let e = EtatJoueur { tropiques: code | TROPIQUES_CONSEIL, ..EtatJoueur::default() };
        let c = encoder_joueur(&e).unwrap();
        assert_eq!(decoder_joueur(&c).unwrap().tropiques, e.tropiques);
        let mut abime = c.clone();
        abime.insert("tropiques".into(), Tag::Byte(-1));
        assert_eq!(decoder_joueur(&abime).unwrap().tropiques, TROPIQUES_BITS, "bits inconnus effacés");
        let mut mort = e.clone();
        mort.reapparition();
        assert_eq!(mort.tropiques, e.tropiques, "la mort ne fait pas redire le conseil");
        assert_eq!(decoder_joueur(&Compound::new()).unwrap().tropiques, 0);
    }

    #[test]
    fn une_sauvegarde_retouchee_reste_dans_les_bornes() {
        let mut c = Compound::new();
        c.insert("soif".into(), Tag::Double(f64::NAN.to_bits()));
        c.insert("t_corps".into(), Tag::Double(f64::INFINITY.to_bits()));
        ecrire_f32(&mut c, "chaleur_interne", 1.0e30);
        ecrire_i64(&mut c, "jour", i64::MAX);
        c.insert("t_interieur".into(), Tag::Float(f32::INFINITY.to_bits()));
        let d = decoder_joueur(&c).unwrap();
        assert_eq!(d.soif.niveau, 20.0);
        assert_eq!(d.t_corps, 37.0);
        assert_eq!(d.chaleur_interne, 5.0);
        assert_eq!(d.jour, MAX_JOURS);
        assert!(d.t_interieur.is_nan());
        let cal = (CALENDRIER.codec.as_ref().unwrap().decode)(&{
            let mut m = Compound::new();
            ecrire_i64(&mut m, "decalage", i64::MAX);
            m
        })
        .unwrap();
        let monde = ContexteMonde {
            day_time: i64::MAX,
            decalage_jours: cal.decalage_jours,
            ..ContexteMonde::default()
        };
        assert_eq!(monde.jour(), MAX_JOURS);
    }

    #[test]
    fn un_format_futur_redonne_le_defaut() {
        let mut c = Compound::new();
        ecrire_i64(&mut c, "v", 99);
        ecrire_f32(&mut c, "t_corps", 30.0);
        assert_eq!(decoder_joueur(&c).unwrap().t_corps, 37.0);
    }

    #[test]
    fn la_reapparition_garde_l_acclimatation() {
        let mut e = EtatJoueur {
            t_corps: 30.0,
            acclimatation: -0.6,
            ..EtatJoueur::default()
        };
        e.soif.niveau = 1.0;
        e.reapparition();
        assert_eq!(e.t_corps, 37.0);
        assert_eq!(e.soif.niveau, 20.0);
        assert_eq!(e.acclimatation, -0.6);
    }

    #[test]
    fn la_maladie_se_garde_et_l_ancienne_contamination_se_reprend() {
        let e = EtatJoueur {
            maladie: Maladie {
                gravite: 42.0,
                incubation: 0.0,
                calme: 30.0,
                apaise: 5.0,
                minute: 12.0,
                avarie: true,
            },
            jour_soin_lit: 7,
            ..EtatJoueur::default()
        };
        let relu = decoder_joueur(&encoder_joueur(&e).unwrap()).unwrap();
        assert_eq!(relu.maladie, e.maladie);
        assert_eq!(relu.jour_soin_lit, 7);
        // Ancien format : des secondes de « contamination ». Malade, il le reste au premier stade.
        let mut ancien = Compound::new();
        ecrire_f32(&mut ancien, "contamination", 120.0);
        let m = decoder_joueur(&ancien).unwrap().maladie;
        assert_eq!(m.gravite, 10.0);
        // Valeurs hors bornes ou non finies : ramenées dans les bornes.
        let mut faux = Compound::new();
        ecrire_f32(&mut faux, "gravite", 1e9);
        ecrire_f32(&mut faux, "incubation", f32::NAN);
        ecrire_f32(&mut faux, "calme", -5.0);
        let m = decoder_joueur(&faux).unwrap().maladie;
        assert!(m.gravite == 100.0 && m.incubation == 0.0 && m.calme == 0.0);
    }

    #[test]
    fn la_reapparition_garde_le_calendrier_et_la_meteo() {
        let mut e = EtatJoueur { jour: 40, ciel: 2, vent: 30.0, vague: -5.0, famille: 1, t_corps: 33.0, ..EtatJoueur::default() };
        e.reapparition();
        assert_eq!((e.jour, e.ciel, e.vent, e.vague, e.famille), (40, 2, 30.0, -5.0, 1), "G-F15");
        assert_eq!(e.t_corps, 37.0);
    }

    #[test]
    fn un_codec_plus_recent_repart_du_defaut() {
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 3);
        ecrire_f32(&mut m, "stress", 80.0);
        ecrire_i64(&mut m, "decalage", 30);
        assert_eq!((BETE.codec.as_ref().unwrap().decode)(&m).unwrap(), (BETE.default)(), "G-F15");
        assert_eq!((CALENDRIER.codec.as_ref().unwrap().decode)(&m).unwrap().decalage_jours, 0);
        assert!((CULTURES.codec.as_ref().unwrap().decode)(&m).unwrap().depuis.is_empty());
    }

    #[test]
    fn une_bete_de_la_version_1_se_relit_et_la_2_fait_l_aller_retour() {
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 1);
        ecrire_f32(&mut m, "stress", 40.0);
        let b = (BETE.codec.as_ref().unwrap().decode)(&m).unwrap();
        assert_eq!((b.stress, b.nourrie_jusqua, b.dit_jour, b.traite), (40.0, 0, i64::MIN, None));
        assert_eq!((b.soin, b.fumier), (None, None), "une bête d'avant le lot n'a eu ni soin ni fumier");
        let b = EtatBete {
            stress: 12.0,
            dernier: 5,
            degats: 1.0,
            nourrie_jusqua: 48_000,
            causes: 5,
            dit_jour: 3,
            traite: Some(24_000),
            soin: Some(-3),
            fumier: Some(48_000),
        };
        let c = BETE.codec.as_ref().unwrap();
        assert_eq!((c.decode)(&(c.encode)(&b).unwrap()).unwrap(), b);
    }

    #[test]
    fn les_reserves_ne_perdent_rien_a_la_relecture() {
        let c = RESERVES.codec.as_ref().unwrap();
        // Une version plus récente est gardée entière.
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 99);
        ecrire_i64(&mut m, "x", 7);
        let r = (c.decode)(&m).unwrap();
        assert_eq!((c.encode)(&r).unwrap(), m);
        // Le format 1 et une entrée cassée sont gardés tels quels, une entrée du format 2 est lue.
        let ancienne = Tag::IntArray(vec![0, 64, 0, 1, 2, 0, 0, 0, 0]);
        let cassee = Tag::IntArray(vec![1, 2]);
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 1);
        m.insert("blocs".into(), Tag::List(vec![ancienne.clone()]));
        let r = (c.decode)(&m).unwrap();
        assert_eq!((r.blocs.len(), r.illisibles.len()), (0, 1));
        let r2 = ReservesSuivies { blocs: vec![([1, 2, 3], (7, 0, 0, 0, 0.0))], illisibles: vec![ancienne, cassee], inconnu: None };
        let relu = (c.decode)(&(c.encode)(&r2).unwrap()).unwrap();
        assert_eq!(relu, r2);

        // Une table de version 2 : le lait (sorte 1) n'avait pas de date, il en reçoit une inconnue ;
        // le fromage (sorte 2) garde la sienne. Réécrite en version 3, la date inconnue fait
        // l'aller-retour (revue de la passe 5).
        use crate::domaine::reserves::{DEPUIS_INCONNU, VERSION_RESERVES};
        let lait = Tag::IntArray(vec![1, 2, 3, 1, 2, 0, 0, 0, 0.5f32.to_bits() as i32]);
        let fromage = Tag::IntArray(vec![4, 5, 6, 2, 2, 0, 0, 900, 0]);
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 2);
        m.insert("blocs".into(), Tag::List(vec![lait, fromage]));
        let r = (c.decode)(&m).unwrap();
        assert_eq!(r.blocs, vec![([1, 2, 3], (1, 2, 0, DEPUIS_INCONNU, 0.5)), ([4, 5, 6], (2, 2, 0, 900, 0.0))]);
        let ecrit = (c.encode)(&r).unwrap();
        assert_eq!(lire_i64(&ecrit, "v", 0), VERSION_RESERVES);
        assert_eq!((c.decode)(&ecrit).unwrap(), r);
    }

    #[test]
    fn les_couchages_et_le_retour_font_l_aller_retour() {
        use crate::domaine::couchage::{Couchage, Garniture, Sorte};
        let c = COUCHAGES.codec.as_ref().unwrap();
        let mut v = CouchagesPoses::default();
        v.lits.insert([1, -60, -3], Couchage { sorte: Sorte::Sac, garniture: Some(Garniture::Duvet), enduit: true });
        v.lits.insert([5, 70, 9], Couchage { sorte: Sorte::Lit, garniture: Some(Garniture::Laine), enduit: false });
        assert_eq!((c.decode)(&(c.encode)(&v).unwrap()).unwrap(), v);
        // Une version plus récente est gardée entière ; une entrée illisible ne casse pas les autres.
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 9);
        assert_eq!((c.encode)(&(c.decode)(&m).unwrap()).unwrap(), m);
        let mut m = (c.encode)(&v).unwrap();
        m.insert("lits".into(), Tag::List(vec![Tag::IntArray(vec![1]), Tag::IntArray(vec![0, 0, 0, 99, 0, 0])]));
        assert!((c.decode)(&m).unwrap().lits.is_empty());

        let c = RETOUR.codec.as_ref().unwrap();
        let mut garde = Compound::new();
        ecrire_i64(&mut garde, "x", 3);
        let e = EtatRetour {
            suivi: true,
            maison: Some([-12, 64, 900]),
            lot_magnetite: 2,
            lot_boussole: 5,
            garde: Some(garde),
            portail: Some([1, 2, 3]),
            jour_vu: 40,
            demi_tour_dit: 39,
            donne_le: Some(1_234),
            remplace: Some(12),
            refus_dit: None,
        };
        let e = Garde::de(e);
        assert_eq!((c.decode)(&(c.encode)(&e).unwrap()).unwrap(), e);
        assert_eq!((c.decode)(&Compound::new()).unwrap(), Garde::default(), "un monde d'avant le lot");

        let c = MAGNETITES.codec.as_ref().unwrap();
        let v = MagnetitesPosees { blocs: vec![([-5, 70, 8], u128::MAX - 7, 3)], inconnu: None };
        assert_eq!((c.decode)(&(c.encode)(&v).unwrap()).unwrap(), v);
    }

    #[test]
    fn le_sol_d_un_chunk_survit_a_la_fermeture_et_reste_borne() {
        let codec = SOL.codec.as_ref().unwrap();
        let mut c = SolDuChunk::default();
        c.vu[3] = 48_000;
        c.jour_vu[3] = 78;
        c.adoptee = 0b1000_0000_0000_1000;
        c.adoptee_sous_branches = 0b0100;
        c.neige[3] = 0b1010;
        c.neige_sous_feuillus[5] = 0b0110;
        c.litiere[15] = u16::MAX;
        c.nettoye[0] = 1;
        c.nettoye_jusqu_a = 168;
        c.neige_depuis = 47_000;
        assert_eq!((codec.decode)(&(codec.encode)(&c).unwrap()).unwrap(), c);
        // Rien de gardé : rien de vu, rien de posé.
        let vide = (codec.decode)(&Compound::new()).unwrap();
        assert_eq!(vide, SolDuChunk::default());
        // Une sauvegarde retouchée : masques ramenés à 16 bits, tableaux de mauvaise taille ignorés.
        let mut m = (codec.encode)(&c).unwrap();
        m.insert("neige".into(), Tag::LongArray(vec![-1; 16]));
        m.insert("vu".into(), Tag::LongArray(vec![5; 3]));
        let r = (codec.decode)(&m).unwrap();
        assert_eq!(r.neige, [0; 16]);
        assert_eq!(r.vu, [JAMAIS; 16]);
        assert_eq!(r.litiere[15], u16::MAX);
        assert_eq!(r.jour_vu[3], 78);
        // Une sauvegarde d'avant les dates du calendrier : jamais vue au calendrier.
        let mut ancien = (codec.encode)(&c).unwrap();
        ancien.remove(&"jour_vu".into());
        ancien.remove(&"adoptee".into());
        ancien.remove(&"adoptee_sous_branches".into());
        ancien.remove(&"neige_sous_feuillus".into());
        let relu = (codec.decode)(&ancien).unwrap();
        assert_eq!(relu.neige_sous_feuillus, [0; 16], "pas de neige sous les cimes avant la revue E2");
        assert_eq!(relu.neige[3], 0b1010);
        assert_eq!(relu.jour_vu, [JAMAIS; 16]);
        assert_eq!(relu.adoptee, 0, "un chunk d'avant l'adoption adopte sa litière une fois");
        assert_eq!(relu.adoptee_sous_branches, 0, "et celle de sous les branches, une fois aussi");
    }

    /// Revue « frigo » : une glace entamée d'une sauvegarde d'avant garde sa part fondue, quelle que
    /// soit sa sorte ; l'eau qui gèle et une réserve inconnue ne bougent pas.
    #[test]
    fn une_glace_entamee_d_avant_le_frigo_garde_sa_part_fondue() {
        use crate::domaine::thermique::RESERVE_GLACE;
        let codec = GLACE.codec.as_ref().unwrap();
        let mut v3 = Compound::new();
        ecrire_i64(&mut v3, "v", 3);
        v3.insert(
            "absorbe".into(),
            Tag::List(vec![
                Tag::LongArray(vec![0, 64, 0, 25_000_000, 50_000_000, 10]),
                Tag::LongArray(vec![1, 64, 0, 150_000_000, 200_000_000, 10]),
                Tag::LongArray(vec![2, 64, 0, 80_000_000, 800_000_000, 10]),
                Tag::LongArray(vec![3, 64, 0, 1_000_000, -6_250_000, 10]),
                Tag::LongArray(vec![4, 64, 0, 7, 123, 10]),
            ]),
        );
        let lu = (codec.decode)(&v3).unwrap();
        for (x, part, facteur) in [(0, 0.5, 1.0), (1, 0.75, 4.0), (2, 0.1, 16.0)] {
            let (total, reserve, _) = lu.absorbe[&[x, 64, 0]];
            assert_eq!(reserve, (RESERVE_GLACE * facteur).round() as i64);
            assert!(
                (total as f64 / reserve as f64 - part).abs() < 1e-6,
                "glace {x} : {total} / {reserve}"
            );
        }
        assert_eq!(lu.absorbe[&[3, 64, 0]], (1_000_000, -6_250_000, 10));
        assert_eq!(lu.absorbe[&[4, 64, 0]], (7, 123, 10));
        // Relue après écriture (version 4), elle n'est pas convertie une seconde fois.
        let relu = (codec.decode)(&(codec.encode)(&lu).unwrap()).unwrap();
        assert_eq!(relu, lu);
    }

    #[test]
    fn la_glace_entamee_survit_a_la_fermeture() {
        let mut g = GlaceEntamee::default();
        g.absorbe
            .insert([3, 64, -7], (28_750_000, 115_000_000, 48_000));
        g.absorbe
            .insert([4, 63, -7], (1_000_000, -6_250_000, 48_020));
        let codec = GLACE.codec.as_ref().unwrap();
        let m = (codec.encode)(&g).unwrap();
        assert_eq!((codec.decode)(&m).unwrap(), g);
        // Une sauvegarde de la version 2 (sans date) se relit, datée du tic zéro.
        let mut v2 = Compound::new();
        ecrire_i64(&mut v2, "v", 2);
        v2.insert(
            "absorbe".into(),
            Tag::List(vec![Tag::LongArray(vec![3, 64, -7, 12_500_000, 50_000_000])]),
        );
        // Ses réserves d'avant la revue « frigo » sont converties : un quart fondu le reste.
        assert_eq!(
            (codec.decode)(&v2).unwrap().absorbe.get(&[3, 64, -7]),
            Some(&(28_750_000, 115_000_000, 0))
        );
        let mut plus_recent = Compound::new();
        ecrire_i64(&mut plus_recent, "v", 5);
        assert!((codec.decode)(&plus_recent).unwrap().absorbe.is_empty());
    }

    #[test]
    fn l_eau_sur_le_feu_survit_a_la_fermeture() {
        use crate::domaine::eau::Chaudron;
        use crate::domaine::maladie::Provenance;
        let mut e = EauxSurLeFeu::default();
        e.feu.insert([1, 70, -3], 42.5);
        let pluie = Chaudron { provenance: Provenance::Pure, niveau: 2, pluie: Some(7) };
        e.chaudrons.insert([2, 64, 9], (pluie, 1234));
        let mer = Chaudron { provenance: Provenance::Mer, niveau: 3, pluie: None };
        e.chaudrons.insert([3, 64, 9], (mer, 5));
        let codec = EAUX.codec.as_ref().unwrap();
        assert_eq!((codec.decode)(&(codec.encode)(&e).unwrap()).unwrap(), e);
        // version 1 : une eau bouillie devient un chaudron pur, une eau qui chauffe reste au feu ;
        // une entrée mal formée est ignorée, une chauffe négative revient à zéro
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 1);
        m.insert(
            "eaux".into(),
            Tag::List(vec![
                Tag::LongArray(vec![1, 2]),
                Tag::LongArray(vec![0, 0, 0, -50, 0]),
                Tag::LongArray(vec![5, 5, 5, 120_000, 1]),
            ]),
        );
        let lu = (codec.decode)(&m).unwrap();
        assert_eq!(lu.feu.len(), 1);
        assert_eq!(lu.feu[&[0, 0, 0]], 0.0);
        assert_eq!(lu.chaudrons[&[5, 5, 5]].0.provenance, Provenance::Pure);
        // une provenance inconnue est ignorée
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 2);
        m.insert("chaudrons".into(), Tag::List(vec![Tag::LongArray(vec![0, 0, 0, 99, 1, 0, 0])]));
        assert!((codec.decode)(&m).unwrap().chaudrons.is_empty());
        // version 2 : une eau de pluie, datée en tics de jeu, est relue croupie (P5-B-m4) ; une eau
        // pure sans pluie reste pure
        let pure = Provenance::TOUTES.iter().position(|x| *x == Provenance::Pure).unwrap() as i64;
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 2);
        m.insert(
            "chaudrons".into(),
            Tag::List(vec![Tag::LongArray(vec![0, 0, 0, pure, 2, 500, 9]), Tag::LongArray(vec![1, 0, 0, pure, 1, i64::MIN, 9])]),
        );
        let lu = (codec.decode)(&m).unwrap();
        assert_eq!(lu.chaudrons[&[0, 0, 0]].0, Chaudron { provenance: Provenance::Lac, niveau: 2, pluie: None });
        assert_eq!(lu.chaudrons[&[1, 0, 0]].0, Chaudron { provenance: Provenance::Pure, niveau: 1, pluie: None });
        // une version plus récente est gardée telle quelle et jamais réécrite (revue S11)
        let mut plus_recent = Compound::new();
        ecrire_i64(&mut plus_recent, "v", VERSION_EAUX + 1);
        plus_recent.insert("autre".into(), Tag::Long(42));
        let lu = (codec.decode)(&plus_recent).unwrap();
        assert!(lu.feu.is_empty() && lu.chaudrons.is_empty());
        assert_eq!((codec.encode)(&lu).unwrap(), plus_recent);
    }

    #[test]
    fn une_table_plus_recente_n_est_jamais_effacee() {
        // Revue de la passe 5 (P5-C-M1) : l'air des pièces, les foyers, la glace et les cultures
        // d'une version plus récente du mod sont réécrits à l'identique.
        let mut m = Compound::new();
        ecrire_i64(&mut m, "v", 99);
        m.insert("autre".into(), Tag::Long(42));
        let air = AIR_DES_PIECES.codec.as_ref().unwrap();
        let lu = (air.decode)(&m).unwrap();
        assert!(lu.cases.is_empty() && lu.inconnu.is_some());
        assert_eq!((air.encode)(&lu).unwrap(), m);
        let foyers = FOYERS.codec.as_ref().unwrap();
        let lu = (foyers.decode)(&m).unwrap();
        assert!(lu.foyers.is_empty() && lu.inconnu.is_some());
        assert_eq!((foyers.encode)(&lu).unwrap(), m);
        let glace = GLACE.codec.as_ref().unwrap();
        let lu = (glace.decode)(&m).unwrap();
        assert!(lu.absorbe.is_empty() && lu.inconnu.is_some());
        assert_eq!((glace.encode)(&lu).unwrap(), m);
        let cultures = CULTURES.codec.as_ref().unwrap();
        let lu = (cultures.decode)(&m).unwrap();
        assert!(lu.depuis.is_empty() && lu.inconnu.is_some());
        assert_eq!((cultures.encode)(&lu).unwrap(), m);
        // La version courante fait l'aller-retour, sans `inconnu`.
        let f = FoyersSuivis { foyers: vec![([1, 2, 3], 40)], inconnu: None };
        assert_eq!((foyers.decode)(&(foyers.encode)(&f).unwrap()).unwrap(), f);
        // Une glace de version 1 (kilojoules) repart de zéro, sans être gardée.
        let mut v1 = Compound::new();
        ecrire_i64(&mut v1, "v", 1);
        assert_eq!((glace.decode)(&v1).unwrap(), GlaceEntamee::default());
    }

    #[test]
    fn la_marque_de_la_mer_survit_a_la_fermeture() {
        let codec = MER.codec.as_ref().unwrap();
        let fait = MerConvertie { version: VERSION_MER };
        assert_eq!((codec.decode)(&(codec.encode)(&fait).unwrap()).unwrap(), fait);
        let mut plus_recent = Compound::new();
        ecrire_i64(&mut plus_recent, "v", 2);
        ecrire_i64(&mut plus_recent, "conversion", 7);
        assert_eq!((codec.decode)(&plus_recent).unwrap(), MerConvertie::default());
    }

    #[test]
    fn un_verrou_empoisonne_se_reprend() {
        let m = std::sync::Arc::new(Mutex::new(5));
        let m2 = m.clone();
        let _ = std::thread::spawn(move || {
            let _g = m2.lock().unwrap();
            panic!("poison");
        })
        .join();
        assert!(m.is_poisoned());
        assert_eq!(*verrou(&m), 5);
        assert!(!m.is_poisoned(), "G-C6 : le poison est levé");
    }

    #[test]
    fn la_famille_se_relit_de_son_code() {
        use crate::domaine::saisons::Famille;
        // La liste suit l'énumération : un `match` sans joker refuse de compiler si une famille
        // s'ajoute, et chaque famille est à la place de son code.
        let rang = |f: Famille| match f {
            Famille::Temperee | Famille::Froide | Famille::Aride | Famille::Tropicale | Famille::Ocean => f as usize,
            Famille::Nether | Famille::End | Famille::Savane => f as usize,
        };
        for (i, &f) in FAMILLES.iter().enumerate() {
            assert_eq!(rang(f), i);
            assert_eq!(famille_depuis(f as u8), f);
        }
    }

    /// AMP-B1 : chaque famille fait l'aller-retour par la sauvegarde et la synchronisation ; un code
    /// inconnu redevient tempéré, sans devenir une autre famille.
    #[test]
    fn chaque_famille_fait_l_aller_retour_et_un_code_inconnu_est_refuse() {
        for f in FAMILLES {
            let e = EtatJoueur { famille: f as u8, ..EtatJoueur::default() };
            let relu = decoder_joueur(&encoder_joueur(&e).unwrap()).unwrap();
            assert_eq!(famille_depuis(relu.famille), f, "{f:?}");
        }
        for inconnu in [8u8, 9, 127, 200, 255] {
            let mut c = encoder_joueur(&EtatJoueur::default()).unwrap();
            c.insert("famille".into(), Tag::Byte(inconnu as i8));
            assert_eq!(decoder_joueur(&c).unwrap().famille, 0, "code {inconnu}");
        }
        assert_eq!(famille_connue(8), None);
    }

    #[test]
    fn la_temperature_du_conteneur_fait_l_aller_retour() {
        let codec = CONTENEUR.key().codec.as_ref().expect("codec");
        for t in [Some(3.0), Some(-6.5), None] {
            let c = (codec.encode)(&t).unwrap();
            assert_eq!((codec.decode)(&c).unwrap(), t);
        }
        // Illisible, d'un format plus récent ou hors bornes : rien, ou borné.
        let mut c = Compound::new();
        c.insert("t".into(), Tag::Float(f32::NAN.to_bits()));
        assert_eq!((codec.decode)(&c).unwrap(), None);
        c.insert("t".into(), Tag::Float(1e9f32.to_bits()));
        assert_eq!((codec.decode)(&c).unwrap(), Some(100.0));
        c.insert("v".into(), Tag::Long(2));
        assert_eq!((codec.decode)(&c).unwrap(), None);
    }

    #[test]
    fn l_activite_musique_fait_l_aller_retour_et_reste_bornee() {
        let codec = MUSIQUE.key().codec.as_ref().unwrap();
        let m = ActiviteMusique {
            generation: 77,
            combat_seq: 12,
            jardinage_seq: 5,
            bucheronnage_seq: 3,
            drapeaux: MUSIQUE_NEIGE | MUSIQUE_CIEL | MUSIQUE_FEU_CAMP,
        };
        let c = (codec.encode)(&m).unwrap();
        assert_eq!((codec.decode)(&c).unwrap(), m);
        let mut abime = c.clone();
        abime.insert("drapeaux".into(), Tag::Byte(-1));
        ecrire_i64(&mut abime, "combat", -50);
        let relu = (codec.decode)(&abime).unwrap();
        assert_eq!(relu.drapeaux, MUSIQUE_DRAPEAUX);
        assert_eq!(relu.combat_seq, 0);
        let mut futur = Compound::new();
        ecrire_i64(&mut futur, "v", 2);
        ecrire_i64(&mut futur, "combat", 9);
        assert_eq!((codec.decode)(&futur).unwrap(), ActiviteMusique::default());
    }

    #[test]
    fn les_cartes_font_l_aller_retour_et_un_vieux_monde_les_lit_vides() {
        use crate::domaine::cartes::*;
        use crate::domaine::lieux::Lieu;
        let lieu = Some(Lieu { pos: [-1200, 0, 640], id: "minecraft:igloo".into(), construction: true });
        let mut c = CarteEnJeu::nouvelle(carte("neigeaveugle").unwrap(), 3, 28, 1, [lieu, None, None, None]);
        c.progres = Progres { fait: [1, 2], voies: [true, false] };
        (c.exposee, c.reliques, c.conjuree) = (true, [true, false], Some(90));
        let mut m = CartesMonde { saison_tiree: Some(3), annee_fleau: Some(0), climat: 1, ..CartesMonde::default() };
        m.en_jeu = vec![c];
        m.passees = vec![CartePassee { id: "bois".into(), saison: 2, levee: false, subie: true }];
        m.conjurations.insert("grippe".into(), 2);
        m.bilan = Bilan { annee: 1, jours: 4, conjurees: 2, traversees: 1, betes_perdues: 3 };
        m.bilan_passe = Some(Bilan::default());
        let codec = CARTES_MONDE.codec.as_ref().unwrap();
        let g = Garde { val: m, inconnu: None };
        assert_eq!((codec.decode)(&(codec.encode)(&g).unwrap()).unwrap(), g);
        // Un monde de l'alpha.4 n'a rien : l'état neuf, sans main ni saison tirée.
        assert_eq!((codec.decode)(&Compound::new()).unwrap(), Garde::default());
        // Une carte inconnue est laissée de côté, le reste est lu.
        let mut abime = g.clone();
        abime.val.en_jeu[0].id = "carte_retiree".into();
        assert!((codec.decode)(&(codec.encode)(&abime).unwrap()).unwrap().val.en_jeu.is_empty());
        // Une version plus récente est réécrite à l'identique.
        let mut futur = Compound::new();
        ecrire_i64(&mut futur, "v", 99);
        ecrire_i64(&mut futur, "x", 7);
        let lu = (codec.decode)(&futur).unwrap();
        assert_eq!((codec.encode)(&lu).unwrap(), futur);

        let mut j = CartesJoueur { presage_dit: Some(3), bilan_dit: Some(0), ..CartesJoueur::default() };
        j.noter_victoire("grippe", 1);
        j.a_remettre.push(("grippe".into(), 1));
        j.collection.entry("bois".into()).or_default().traversees = 2;
        j.suivis.push(SuiviJoueur {
            id: "grippe".into(),
            saison: 3,
            progres: Progres { fait: [0, 1], voies: [false, true] },
            visite: [false, true],
            reliques: [true, false],
            conjuree: true,
            subie: true,
        });
        let codec = CARTES_JOUEUR.codec.as_ref().unwrap();
        let g = Garde { val: j.clone(), inconnu: None };
        assert_eq!((codec.decode)(&(codec.encode)(&g).unwrap()).unwrap(), g);
        assert_eq!((codec.decode)(&Compound::new()).unwrap(), Garde::default());
        let codec = COLLECTION.key().codec.as_ref().unwrap();
        assert_eq!((codec.decode)(&(codec.encode)(&j.collection).unwrap()).unwrap(), j.collection);

        let vu = LieuVu { id: "minecraft:ice_caves".into(), construction: false, direction: 3, marche: 250, blocs: 0, proche: true, nuit: Some(-30) };
        let v = VueCartes {
            actif: true,
            boussole: true,
            cartes: vec![CarteVue {
                id: "grippe".into(),
                debut: 84,
                fin: 112,
                conjurations: 1,
                commencee: true,
                conjuree: false,
                atteint: Some(false),
                doublee: false,
                progres: Progres::default(),
                lieux: [Some(vu), None],
            }],
        };
        let codec = VUE_CARTES.key().codec.as_ref().unwrap();
        assert_eq!((codec.decode)(&(codec.encode)(&v).unwrap()).unwrap(), v);
        assert_eq!((codec.decode)(&Compound::new()).unwrap(), VueCartes::default());
    }

    #[test]
    fn une_date_abimee_ne_fait_pas_deborder_un_ecart() {
        let abime = |cles: &[&str]| {
            let mut c = Compound::new();
            for (k, cle) in cles.iter().enumerate() {
                ecrire_i64(&mut c, cle, if k % 2 == 0 { i64::MIN } else { i64::MAX });
            }
            c
        };
        let ecart = |a: i64, b: i64| a.checked_sub(b).is_some() && b.checked_sub(a).is_some();
        let e = (RETOUR.codec.as_ref().unwrap().decode)(&abime(&["donne_le", "remplace", "jour_vu", "demi_tour_dit"])).unwrap().val;
        assert!(ecart(1_000_000_000_000, e.donne_le.unwrap()) && ecart(0, e.remplace.unwrap()));
        assert_eq!((e.jour_vu, e.demi_tour_dit), (i64::MIN, MAX_JOURS), "jamais vu reste jamais vu");
        let p = (PRINTEMPS_JOUEUR.codec.as_ref().unwrap().decode)(&abime(&["piqure"])).unwrap().val;
        assert!(ecart(1_000_000_000_000, p.piqure.unwrap()));
        let h = (HIVER_JOUEUR.codec.as_ref().unwrap().decode)(&abime(&["g_prise", "s_vegetal"])).unwrap().val;
        assert!(ecart(h.grippe.prise.unwrap(), h.scorbut.vegetal.unwrap()));
        let mut m = Compound::new();
        m.insert("feux_de_pierre".into(), Tag::LongArray(vec![1, 2, 3, i64::MIN]));
        let m = (ETE_MONDE.codec.as_ref().unwrap().decode)(&m).unwrap().val;
        assert!(ecart(1_000_000_000_000, m.feux_de_pierre[0].fin));
    }

    /// Un état d'une version plus récente traverse le mod sans y perdre une clé.
    #[test]
    fn un_etat_plus_recent_se_garde_tel_quel() {
        fn traverse<T: Clone + Default + PartialEq + std::fmt::Debug + 'static>(t: &AttachmentType<Garde<T>>) {
            let codec = t.codec.as_ref().unwrap();
            let mut futur = Compound::new();
            ecrire_i64(&mut futur, "v", 9);
            ecrire_i64(&mut futur, "cle_du_futur", 3);
            let lu = (codec.decode)(&futur).unwrap();
            assert_eq!(lu.val, T::default(), "{}", t.name);
            assert_eq!((codec.encode)(&lu).unwrap(), futur, "{}", t.name);
            assert_eq!(lu.connu(), None, "{}", t.name);
            // Celui de cette version se relit comme le sien.
            let sien = (codec.encode)(&Garde::de(T::default())).unwrap();
            assert!(sien.contains_key(&"v".into()), "{}", t.name);
            assert!((codec.decode)(&sien).unwrap().inconnu.is_none(), "{}", t.name);
        }
        traverse(&RETOUR);
        traverse(&HIVER_JOUEUR);
        traverse(&HIVER_MONDE);
        traverse(&HIVER_BETE);
        traverse(&PRINTEMPS_JOUEUR);
        traverse(&PRINTEMPS_MONDE);
        traverse(&ETE_JOUEUR);
        traverse(&ETE_MONDE);
        traverse(&ETE_BETE);
        traverse(&AUTOMNE);
        traverse(&POSES);
        traverse(&NOIR);
        traverse(&REPERES);
        traverse(&CARTES_MONDE);
        traverse(&CARTES_JOUEUR);
    }

    #[test]
    fn les_reperes_d_un_joueur_se_relisent() {
        let codec = REPERES.codec.as_ref().unwrap();
        let g = Garde::de(crate::domaine::debut::Reperes { champs: vec![[-3, 7], [12, -40]], elevage_dit: true });
        assert_eq!((codec.decode)(&(codec.encode)(&g).unwrap()).unwrap(), g);
        assert_eq!((codec.decode)(&Compound::new()).unwrap(), Garde::default());
    }

    #[test]
    fn les_poses_retiennent_leur_joueur() {
        let codec = POSES.codec.as_ref().unwrap();
        let l: Vec<Pose> = [(1, 7), (2, u128::MAX - 1), (3, 7), (4, 0)].map(|(x, qui)| Pose { pos: [x, 64, -x], qui }).to_vec();
        let l = Garde::de(l);
        let c = (codec.encode)(&l).unwrap();
        assert_eq!((codec.decode)(&c).unwrap(), l);
        // Un rang illisible ne désigne personne.
        let mut abime = c.clone();
        abime.insert("qui".into(), Tag::IntArray(vec![-1, 99]));
        assert!((codec.decode)(&abime).unwrap().val.iter().all(|p| p.qui == 0));
        assert_eq!((codec.decode)(&Compound::new()).unwrap(), Garde::default());
    }

    #[test]
    fn la_route_et_les_rechauds_font_l_aller_retour() {
        use crate::domaine::voyage::{BilanVu, Halte, Releve, Repas, Route};
        let codec = ROUTE.key().codec.as_ref().unwrap();
        let r = Route {
            maison: Some([-5, 70, 12]),
            haltes: vec![Halte { pos: [900, 64, -3], biome: "minecraft:taiga".into(), vue: 61 }],
            releve: Some(Releve { jour: 60, vivres: 14.5, foin: Some(9.0), bois: 6.25 }),
            repas: Repas { chaud_jusqua: 9_600, minage_jusqua: 0, jour: 60, groupes: 0b1010 },
            bilan: Some(BilanVu { annee: 1, jours: 63, conjurees: 2, traversees: 3, betes: 1, vivres: Some(14) }),
            almanach: true,
        };
        for val in [r.clone(), Route { releve: r.releve.map(|x| Releve { foin: None, ..x }), bilan: None, maison: None, ..r }] {
            let g = Garde { val, inconnu: None };
            assert_eq!((codec.decode)(&(codec.encode)(&g).unwrap()).unwrap(), g);
        }
        assert_eq!((codec.decode)(&Compound::new()).unwrap(), Garde::default(), "un monde d'avant");
        let mut futur = Compound::new();
        ecrire_i64(&mut futur, "v", 9);
        assert_eq!((codec.encode)(&(codec.decode)(&futur).unwrap()).unwrap(), futur);

        let codec = RECHAUDS.codec.as_ref().unwrap();
        let mut composants = Compound::new();
        ecrire_i64(&mut composants, "x", 3);
        let popote = Popote { objet: "minecraft:potion".into(), composants, secondes: 12 };
        let p = Popotes { popotes: vec![([1, -20, 3], popote)], inconnu: None };
        assert_eq!((codec.decode)(&(codec.encode)(&p).unwrap()).unwrap(), p);
        assert_eq!((codec.encode)(&(codec.decode)(&futur).unwrap()).unwrap(), futur);
    }

    #[test]
    fn les_cartes_du_printemps_font_l_aller_retour() {
        let c = PRINTEMPS_JOUEUR.codec.as_ref().unwrap();
        let mut p = PrintempsJoueur { saison: 8, miel: 1, epis: 5, piqure: Some(48_000), pays_dormis: vec![] };
        p.noter_un_pays("minecraft:plains".into());
        p.noter_un_pays("minecraft:plains".into());
        assert_eq!(p.pays_dormis.len(), 1);
        let p = Garde::de(p);
        assert_eq!((c.decode)(&(c.encode)(&p).unwrap()).unwrap(), p);
        assert_eq!((c.decode)(&Compound::new()).unwrap(), Garde::default());
        let c = PRINTEMPS_MONDE.codec.as_ref().unwrap();
        let g = Garde::de(PrintempsMonde { grain_ancien: vec![[1, 70, -4]] });
        assert_eq!((c.decode)(&(c.encode)(&g).unwrap()).unwrap(), g);
        let mut m = Compound::new();
        m.insert("grain".into(), Tag::List(vec![Tag::IntArray(vec![1])]));
        assert_eq!((c.decode)(&m).unwrap(), Garde::default());
    }

    #[test]
    fn la_mousson_s_annonce_une_fois() {
        let mut m = ContexteMonde::default();
        assert!(!m.mousson_a_dire(27, false));
        // La météo se retire au lever et au coucher : une annonce, pas deux.
        assert!(m.mousson_a_dire(27, true) && !m.mousson_a_dire(27, true));
        assert!(m.mousson_a_dire(139, true), "l'année d'après");
    }

    /// Le texte sans ses commentaires ni ses chaînes, lignes gardées.
    fn code_nu(texte: &str) -> String {
        let mut nu = String::with_capacity(texte.len());
        for ligne in texte.lines() {
            // Les caractères seuls qui tromperaient le compte : guillemet, accolades, parenthèses, barre.
            let mut ligne = ligne.replace("\\\"", "");
            for c in ['"', '{', '}', '(', ')', '[', ']', '/'] {
                ligne = ligne.replace(&format!("'{c}'"), "' '");
            }
            let (mut dedans, mut barre) = (false, false);
            for c in ligne.chars() {
                match c {
                    '"' => dedans = !dedans,
                    '/' if !dedans && barre => break,
                    _ if !dedans => nu.push(c),
                    _ => {}
                }
                barre = c == '/' && !dedans;
            }
            nu.push('\n');
        }
        nu
    }

    /// Les blocs qui tiennent un verrou pris dans leur condition et qui reprennent un verrou ou appellent
    /// le jeu.
    fn verrous_tenus(nom: &str, texte: &str) -> Vec<String> {
        const PRISES: [&str; 8] =
            ["verrou(&", ".lock()", ".read()", ".write()", "suivis()", "etat_sol()", "infos_lecture()", "infos_ecriture()"];
        const JEU: [&str; 8] = ["(h,", "(h)", "(host,", "(host)", "&mut *h", " h.", "(h.", " host."];
        // `lire_verrou` rend une copie : rien ne reste pris.
        let code = code_nu(texte).replace("lire_verrou(", "copie(");
        let mut fautes = Vec::new();
        let mots = ["if let ", "&& let ", "while let ", "match ", "for "];
        for (i, _) in code.char_indices().filter(|&(i, _)| mots.iter().any(|m| code[i..].starts_with(m))) {
            let avant = code[..i].chars().next_back().unwrap_or(' ');
            if avant.is_alphanumeric() || avant == '_' {
                continue;
            }
            // La condition va jusqu'à l'accolade du bloc, hors parenthèses.
            let (mut prof, mut debut) = (0, None);
            for (k, c) in code[i..].char_indices() {
                match c {
                    '(' | '[' => prof += 1,
                    ')' | ']' => prof -= 1,
                    '{' if prof == 0 => debut = Some(i + k),
                    ';' if prof == 0 => break,
                    _ => {}
                }
                if prof < 0 || debut.is_some() {
                    break;
                }
            }
            let Some(d) = debut.filter(|&d| PRISES.iter().any(|p| code[i..d].contains(p))) else { continue };
            let mut prof = 0;
            let fin = code[d..]
                .char_indices()
                .find(|(_, c)| {
                    prof += i32::from(*c == '{') - i32::from(*c == '}');
                    prof == 0
                })
                .map_or(code.len(), |(k, _)| d + k);
            if PRISES.iter().chain(&JEU).any(|p| code[d..fin].contains(p)) {
                fautes.push(format!("{nom}:{}", code[..i].matches('\n').count() + 1));
            }
        }
        fautes
    }

    /// Un verrou pris dans la condition d'un `if let`, `match`, `while let` ou `for` vit jusqu'à la fin du
    /// bloc : le reprendre dedans fige le serveur, et un appel au jeu peut rappeler le mod.
    #[test]
    fn aucun_verrou_ne_vit_pendant_un_bloc_qui_appelle_le_jeu() {
        let faute = "fn f() {\n    if let Some(x) = *verrou(&A) {\n        *verrou(&A) = None;\n    }\n}\n";
        assert_eq!(verrous_tenus("x.rs", faute), ["x.rs:2"]);
        assert_eq!(verrous_tenus("x.rs", "match a.lock().get() {\n    Some(e) => e.discard(h),\n    _ => {}\n}\n"), ["x.rs:1"]);
        assert!(verrous_tenus("x.rs", "let v = *verrou(&A);\nif let Some(x) = v {\n    *verrou(&A) = None;\n}\n").is_empty());
        let mut dossiers = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/jeu")];
        let (mut fautes, mut lus) = (Vec::new(), 0);
        while let Some(d) = dossiers.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dossiers.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let texte = std::fs::read_to_string(&p).unwrap();
                    let code = texte.split("#[cfg(test)]\r\nmod").next().unwrap_or_default();
                    let code = code.split("#[cfg(test)]\nmod").next().unwrap_or_default();
                    fautes.extend(verrous_tenus(&p.file_name().unwrap().to_string_lossy(), code));
                    lus += 1;
                }
            }
        }
        assert!(lus > 30, "les sources se lisent : {lus}");
        assert_eq!(fautes, Vec::<String>::new());
    }
}
