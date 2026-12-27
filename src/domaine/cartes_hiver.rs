//! Les règles des cartes de l'hiver (`docs/conception-cartes/`), sans dépendance au jeu.
//!
//! `force` est celle du rang de la carte : 1, 1,5 ou 2 (`cartes::Rang::force`). Les dates sont des tics
//! du calendrier (`etat::calendrier`), où une nuit dormie compte ; 24 000 font un jour.

use std::collections::HashSet;

use super::jour;
use super::meteo::Hasard;

pub const JOUR: i64 = 24_000;

/// Le temps écoulé depuis `avant`, en tics ; 0 si le calendrier a reculé.
fn ecoule(avant: i64, maintenant: i64) -> i64 {
    maintenant.saturating_sub(avant).max(0)
}

/// Une force lisible : au moins 1.
fn borne(force: f32) -> f32 {
    if force.is_finite() { force.clamp(1.0, 4.0) } else { 1.0 }
}

// ---------------------------------------------------------------- la grippe

/// Sous cette température, le corps prend froid.
pub const GRIPPE_T_CORPS: f32 = 36.5;
/// Secondes sous ce froid, dans une journée, qui donnent la grippe.
pub const GRIPPE_FROID: f32 = 300.0;
/// Une nuit dans une chambre plus froide la donne aussi, si le corps s'y est refroidi (`GRIPPE_T_CORPS`).
pub const GRIPPE_CHAMBRE: f32 = 8.0;
/// Secondes, dans une journée, à moins de `GRIPPE_DISTANCE` blocs d'un malade.
pub const GRIPPE_CONTACT: f32 = 300.0;
pub const GRIPPE_DISTANCE: f64 = 4.0;
const GRIPPE_INCUBATION: i64 = JOUR;
const GRIPPE_DUREE: f32 = 3.0;
/// On ne la prend qu'une fois tous les huit jours.
const GRIPPE_REPOS: i64 = 8 * JOUR;
/// La fièvre, en °C, et ce qu'elle multiplie de la soif au rang I.
pub const GRIPPE_FIEVRE: f32 = 1.0;
const GRIPPE_SOIF: f32 = 1.5;
/// Une chambre au moins aussi chaude soigne et réchauffe.
pub const CHAMBRE_CHAUDE: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EtatGrippe {
    Saine,
    /// Prise, elle couve un jour.
    Incubation,
    Fievre,
}

/// Comment on l'a prise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Froid,
    Nuit,
    Contact,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grippe {
    /// Le jour que mesurent les deux compteurs.
    pub jour: i64,
    /// Secondes passées trop froid, et près d'un malade.
    pub froid: f32,
    pub contact: f32,
    /// Tic du calendrier où elle a été prise ; gardé après la guérison, pour les huit jours de repos.
    pub prise: Option<i64>,
    /// Une tisane bue et une nuit au chaud pendant la fièvre : ensemble, un jour de moins.
    pub tisane: bool,
    pub lit_chaud: bool,
    /// Le joueur sait qu'il a la fièvre.
    pub dite: bool,
}

impl Grippe {
    pub fn etat(&self, maintenant: i64, force: f32) -> EtatGrippe {
        let Some(prise) = self.prise.filter(|p| *p <= maintenant) else { return EtatGrippe::Saine };
        let depuis = ecoule(prise, maintenant);
        if depuis < GRIPPE_INCUBATION {
            EtatGrippe::Incubation
        } else if depuis < GRIPPE_INCUBATION + self.duree(force) {
            EtatGrippe::Fievre
        } else {
            EtatGrippe::Saine
        }
    }

    /// Durée de la fièvre : trois jours, deux avec une tisane et un lit chaud. Le rang l'allonge ; la
    /// fièvre, elle, ne monte pas : à deux degrés, elle mènerait seule au coup de chaleur.
    fn duree(&self, force: f32) -> i64 {
        let jours = GRIPPE_DUREE * borne(force) - if self.tisane && self.lit_chaud { 1.0 } else { 0.0 };
        (jours * JOUR as f32) as i64
    }

    fn peut_la_prendre(&self, maintenant: i64) -> bool {
        // Une prise dans le futur : le calendrier a reculé, elle ne compte plus.
        self.prise.is_none_or(|p| p > maintenant || ecoule(p, maintenant) >= GRIPPE_REPOS)
    }

    fn prendre(&mut self, maintenant: i64, source: Source) -> Option<Source> {
        *self = Grippe { jour: self.jour, prise: Some(maintenant), ..Grippe::default() };
        Some(source)
    }

    /// Une seconde éveillée. Rend comment elle vient d'être prise.
    pub fn seconde(&mut self, maintenant: i64, t_corps: f32, pres_d_un_malade: bool) -> Option<Source> {
        let jour = maintenant.div_euclid(JOUR);
        if jour != self.jour {
            (self.jour, self.froid, self.contact) = (jour, 0.0, 0.0);
        }
        if !self.peut_la_prendre(maintenant) {
            return None;
        }
        if t_corps < GRIPPE_T_CORPS {
            self.froid += 1.0;
        }
        if pres_d_un_malade {
            self.contact += 1.0;
        }
        if self.froid >= GRIPPE_FROID {
            self.prendre(maintenant, Source::Froid)
        } else if self.contact >= GRIPPE_CONTACT {
            self.prendre(maintenant, Source::Contact)
        } else {
            None
        }
    }

    /// Une nuit dans une chambre à `chambre` °C, le corps à `t_corps` au réveil : elle soigne le malade au
    /// chaud ; au froid, elle la donne à qui s'est refroidi. Un bon couchage en protège donc.
    pub fn nuit(&mut self, maintenant: i64, chambre: f32, t_corps: f32, force: f32) -> Option<Source> {
        if self.etat(maintenant, force) == EtatGrippe::Fievre {
            self.lit_chaud |= chambre >= CHAMBRE_CHAUDE;
        }
        if chambre < GRIPPE_CHAMBRE && t_corps < GRIPPE_T_CORPS && self.peut_la_prendre(maintenant) {
            return self.prendre(maintenant, Source::Nuit);
        }
        None
    }
}

/// Ce que la grippe multiplie de la soif : 1,5 au rang I, la moitié en plus aux suivants.
pub fn soif_de_la_grippe(force: f32) -> f32 {
    1.0 + (GRIPPE_SOIF - 1.0) * borne(force)
}

/// Pourquoi une nuit bleue ne compte pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NuitBleue {
    Reussie,
    SansSac,
    /// Le froid a réveillé le dormeur, ou sa nuit n'a duré qu'un moment.
    Ecourtee,
    CorpsFroid,
    Feu,
}

/// Le corps au réveil d'une nuit réussie, au moins.
pub const NUIT_BLEUE_CORPS: f32 = 36.0;
/// Au-dessus de cette altitude, un sommet enneigé vaut la grotte de glace.
pub const NUIT_BLEUE_Y: i32 = 140;

/// Une vraie nuit, pas la fin d'une : quatre minutes dormies.
const NUIT_BLEUE_SECONDES: f32 = 240.0;

pub fn nuit_bleue(sac: bool, anticipe: bool, secondes: f32, t_corps: f32, feu: bool) -> NuitBleue {
    if !sac {
        NuitBleue::SansSac
    } else if feu {
        NuitBleue::Feu
    } else if anticipe || secondes < NUIT_BLEUE_SECONDES {
        NuitBleue::Ecourtee
    } else if t_corps >= NUIT_BLEUE_CORPS {
        NuitBleue::Reussie
    } else {
        NuitBleue::CorpsFroid
    }
}

// ---------------------------------------------------------------- les engelures

/// Une minute sous cette température coûte un cœur.
pub const ENGELURE_T_CORPS: f32 = 35.0;
const ENGELURE_SECONDES: f32 = 60.0;
pub const ENGELURES_MAX: u8 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Engelures {
    pub secondes: f32,
    /// Cœurs perdus.
    pub coeurs: u8,
}

impl Engelures {
    /// Une seconde ; vrai si un cœur vient d'être perdu.
    pub fn seconde(&mut self, t_corps: f32, force: f32) -> bool {
        if t_corps >= ENGELURE_T_CORPS || t_corps.is_nan() || self.coeurs >= ENGELURES_MAX {
            self.secondes = 0.0;
            return false;
        }
        self.secondes += 1.0;
        if self.secondes < ENGELURE_SECONDES / borne(force) {
            return false;
        }
        self.secondes = 0.0;
        self.coeurs += 1;
        true
    }

    /// Une nuit ; vrai si la chambre chaude rend un cœur.
    pub fn nuit(&mut self, chambre: f32) -> bool {
        let rend = chambre >= CHAMBRE_CHAUDE && self.coeurs > 0;
        self.coeurs -= u8::from(rend);
        rend
    }
}

// ---------------------------------------------------------------- le scorbut

const SCORBUT_JOURS: f32 = 5.0;
/// Le joueur est prévenu deux jours avant.
const SCORBUT_ANNONCE: i64 = 2 * JOUR;
/// Repas de végétaux qui guérissent.
pub const SCORBUT_REPAS: u8 = 3;
/// Deux bouchées plus proches que cela (cinq minutes) sont du même repas.
const ENTRE_DEUX_REPAS: i64 = 6_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvisScorbut {
    Bientot,
    Malade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Baie {
    /// Elle compte pour le défi.
    Comptee,
    /// Assez pour ce repas : le tiers du défi au plus.
    Assez,
    /// Elle ne vient pas d'une taïga.
    Autre,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scorbut {
    /// Dernier végétal avalé, ou début de la carte.
    pub vegetal: Option<i64>,
    pub malade: bool,
    pub prevenu: bool,
    /// Repas de végétaux pris depuis qu'il est malade, et le début du dernier.
    pub repas: u8,
    pub dernier_repas: Option<i64>,
    /// Baies cueillies en taïga et pas encore mangées ; celles comptées dans le repas en cours.
    pub cueillies: u32,
    pub baies: u32,
    pub repas_de_baies: Option<i64>,
}

/// La bouchée commence-t-elle un nouveau repas ?
fn nouveau_repas(dernier: Option<i64>, maintenant: i64) -> bool {
    dernier.is_none_or(|d| d > maintenant || ecoule(d, maintenant) >= ENTRE_DEUX_REPAS)
}

impl Scorbut {
    /// Une seconde : le manque qui s'annonce, puis la maladie.
    pub fn seconde(&mut self, maintenant: i64, force: f32) -> Option<AvisScorbut> {
        let depuis = *self.vegetal.get_or_insert(maintenant);
        if depuis > maintenant {
            self.vegetal = Some(maintenant);
            return None;
        }
        if self.malade {
            return None;
        }
        let limite = (SCORBUT_JOURS / borne(force) * JOUR as f32) as i64;
        let manque = ecoule(depuis, maintenant);
        if manque >= limite {
            (self.malade, self.repas, self.dernier_repas) = (true, 0, None);
            return Some(AvisScorbut::Malade);
        }
        if manque >= limite - SCORBUT_ANNONCE && !self.prevenu {
            self.prevenu = true;
            return Some(AvisScorbut::Bientot);
        }
        None
    }

    /// Un végétal avalé ; vrai si le joueur vient d'en guérir.
    pub fn manger_un_vegetal(&mut self, maintenant: i64) -> bool {
        self.vegetal = Some(maintenant);
        self.prevenu = false;
        if !self.malade || !nouveau_repas(self.dernier_repas, maintenant) {
            return false;
        }
        self.dernier_repas = Some(maintenant);
        self.repas += 1;
        if self.repas < SCORBUT_REPAS {
            return false;
        }
        self.malade = false;
        true
    }

    /// Une baie sucrée avalée, pour un défi de `objectif` baies en trois repas.
    pub fn manger_une_baie(&mut self, maintenant: i64, objectif: u32) -> Baie {
        if self.cueillies == 0 {
            return Baie::Autre;
        }
        if nouveau_repas(self.repas_de_baies, maintenant) {
            self.repas_de_baies = Some(maintenant);
            self.baies = 0;
        }
        if self.baies >= objectif.div_ceil(3) {
            return Baie::Assez;
        }
        self.cueillies -= 1;
        self.baies += 1;
        Baie::Comptee
    }
}

/// Le scorbut ne laisse passer qu'un soin naturel sur trois (moins encore aux rangs suivants). `n` :
/// le numéro du soin.
pub fn soin_passe(n: u32, force: f32) -> bool {
    n.is_multiple_of((3.0 * borne(force)).round() as u32)
}

/// L'épuisement qu'un repas coûte au malade : deux points de force à peu près (4 en retirent un).
pub fn epuisement_du_repas(force: f32) -> f32 {
    8.0 * borne(force)
}

// ---------------------------------------------------------------- la neige aveugle

/// Secondes tête nue sur la neige au soleil avant que la vue s'éteigne.
const NEIGE_AVEUGLE: f32 = 120.0;
/// Et pendant combien de temps.
pub const NEIGE_AVEUGLE_NOIR: i64 = 60;
/// Le voile blanc se montre après un quart de ce temps.
const VOILE_DEBUT: f32 = 0.25;

/// L'éblouissement après une seconde, en secondes : il monte à découvert, redescend deux fois plus vite.
pub fn eblouir(actuel: f32, expose: bool) -> f32 {
    if expose { actuel + 1.0 } else { (actuel - 2.0).max(0.0) }
}

pub fn aveugle(eblouissement: f32, force: f32) -> bool {
    eblouissement >= NEIGE_AVEUGLE / borne(force)
}

/// Le voile blanc de l'écran, en dixièmes.
pub fn voile(eblouissement: f32, force: f32) -> u8 {
    let part = eblouissement * borne(force) / NEIGE_AVEUGLE;
    (((part - VOILE_DEBUT) / (1.0 - VOILE_DEBUT)).clamp(0.0, 1.0) * 10.0).ceil() as u8
}

/// L'opacité que le client donne à ce voile : jamais tout à fait blanc.
pub fn opacite_du_voile(voile: u8) -> f32 {
    f32::from(voile.min(10)) / 10.0 * 0.8
}

// ---------------------------------------------------------------- la toux des étables

const TOUX_AIR: f32 = 80.0;
const TOUX_BETES: usize = 12;
const TOUX_STRESS: f32 = 6.0;

/// L'air de la pièce (en %, `None` s'il n'est pas suivi) ou le nombre des bêtes y donnent-ils la toux ?
pub fn etable_malsaine(air: Option<f32>, betes: usize) -> bool {
    betes > 0 && (betes > TOUX_BETES || air.is_some_and(|a| a < TOUX_AIR))
}

/// Points de stress d'une bête malade, par jour.
pub fn stress_de_la_toux(force: f32) -> f32 {
    TOUX_STRESS * borne(force)
}

/// Tics entre deux contagions d'une bête malade.
pub fn entre_deux_contagions(force: f32) -> i64 {
    (JOUR as f32 / borne(force)) as i64
}

/// Une bête à tant de blocs d'un foyer : c'est celui de son étable.
pub const FOYER_DE_L_ETABLE: f64 = 8.0;

// ---------------------------------------------------------------- les loups affamés

/// Sous cette lumière de bloc, une bête est dans le noir.
pub const LUMIERE_DE_L_ETABLE: i32 = 8;
/// Une meute qui n'a rien pris au bout de tant de secondes s'en va.
pub const MEUTE_SECONDES: i64 = 180;
/// Passé ce délai, elle trouve un passage dans la clôture.
pub const MEUTE_PASSAGE: i64 = 45;
/// Les heures (tics du jeu) où elle vient.
pub const MEUTE_HEURES: std::ops::Range<i64> = 14_000..21_000;

/// La meute vient-elle la nuit de ce jour ? Une nuit sur trois ; une sur deux au rang II, toutes au
/// rang III.
pub fn nuit_de_meute(graine: u64, jour: i64, force: f32) -> bool {
    let n = (3.0 / borne(force)).floor().max(1.0) as i64;
    (jour + (graine % 6) as i64).rem_euclid(n) == 0
}

/// Trois à cinq loups.
pub fn taille_de_la_meute(alea: f32) -> usize {
    3 + ((alea.clamp(0.0, 0.999) * 3.0) as usize)
}

/// La bête est-elle à prendre : dehors, ou dans le noir ?
pub fn a_prendre(dehors: bool, lumiere: i32) -> bool {
    dehors || lumiere < LUMIERE_DE_L_ETABLE
}

/// Viandes d'une offrande à la meute.
pub const OFFRANDE: u32 = 16;

/// Les offrandes, une nuit après l'autre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offrandes {
    pub derniere: Option<i64>,
    pub suite: u32,
}

impl Offrandes {
    /// Une offrande a-t-elle déjà été faite cette nuit ?
    pub fn faite(&self, nuit: i64) -> bool {
        self.derniere == Some(nuit)
    }

    /// Une offrande la nuit `nuit` ; rend combien de nuits de suite. Une nuit manquée fait repartir à un.
    pub fn deposer(&mut self, nuit: i64) -> u32 {
        if !self.faite(nuit) {
            self.suite = if self.derniere == Some(nuit - 1) { self.suite + 1 } else { 1 };
            self.derniere = Some(nuit);
        }
        self.suite
    }
}

/// Une viande, crue, cuite ou en réserve : ce que la meute mange.
pub fn est_une_viande(id: &str) -> bool {
    const VIANDES: [&str; 7] = ["beef", "porkchop", "mutton", "chicken", "rabbit", "goat_meat", "horse"];
    let Some((espace, nom)) = id.split_once(':') else { return false };
    match espace {
        "minecraft" | "realistic_survival" => {
            VIANDES.contains(&nom.strip_prefix("cooked_").unwrap_or(nom))
                || (espace == "realistic_survival" && matches!(nom, "salted_meat" | "smoked_meat" | "jerky"))
        }
        _ => false,
    }
}

// ---------------------------------------------------------------- la disette

pub fn est_un_poisson(id: &str) -> bool {
    matches!(id, "minecraft:cod" | "minecraft:salmon" | "minecraft:tropical_fish" | "minecraft:pufferfish")
}

/// Laisse-t-on venir ce gibier ? Un sur quatre au rang I. `alea` : de 0 à 1.
pub fn gibier_passe(alea: f32, force: f32) -> bool {
    alea < 1.0 / (4.0 * borne(force))
}

/// Un poisson sur deux au rang I, pêché ou vu nager.
pub fn poisson_passe(alea: f32, force: f32) -> bool {
    alea < 1.0 / (2.0 * borne(force))
}

/// Un tirage de 0 à 1 propre à un point et à un instant : le même s'ils sont les mêmes (les contrôles
/// d'apparition se rejouent).
pub fn alea_du_point(graine: u64, pos: [i32; 3], tic: i64) -> f32 {
    let mut h = Hasard::new(
        graine
            ^ (pos[0] as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (pos[2] as u32 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ ((pos[1] as u32 as u64) << 48)
            ^ (tic as u64).wrapping_mul(0x1656_67B1_9E37_79F9),
    );
    h.suivant();
    h.fraction()
}

/// Les villages plus proches de la maison que cela manquent aussi de vivres.
pub const DISETTE_VILLAGES: f32 = 800.0;
/// Les bêtes d'un autre pays viennent d'au moins aussi loin.
pub const BETE_DE_LOIN: f32 = 1_000.0;

/// Une bête de bât, pour le convoi.
pub fn porte_un_bat(kind: &str) -> bool {
    matches!(kind, "minecraft:mule" | "minecraft:donkey" | "minecraft:llama" | "minecraft:trader_llama")
}

// ---------------------------------------------------------------- le grand hiver

/// Ce que l'air de la Surface perd, en °C, au rang I.
pub const GRAND_HIVER: f32 = -15.0;
/// Il lui faut deux jours pour venir, et deux pour partir.
const GRAND_HIVER_VENUE: f32 = 2.0;

/// Le froid du grand hiver, qui vient et s'en va peu à peu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Froid {
    /// De 0 à 1.
    pub part: f32,
    /// La force de la carte, gardée quand elle s'en va.
    pub force: f32,
    /// Tic du calendrier du dernier calcul.
    pub vu: Option<i64>,
}

impl Froid {
    /// Avance jusqu'à `maintenant` ; `force` : celle de la carte si elle agit.
    pub fn avancer(&mut self, maintenant: i64, force: Option<f32>) {
        let jours = self.vu.map_or(0, |v| ecoule(v, maintenant)) as f32 / JOUR as f32;
        self.vu = Some(maintenant);
        let pas = jours / GRAND_HIVER_VENUE;
        self.part = match force {
            Some(f) => {
                self.force = borne(f);
                (self.part + pas).min(1.0)
            }
            None => (self.part - pas).max(0.0),
        };
    }

    /// L'écart de l'air, en °C.
    pub fn ecart(&self) -> f32 {
        if self.part <= 0.0 { 0.0 } else { GRAND_HIVER * borne(self.force) * self.part.min(1.0) }
    }
}

/// Bûches du bûcher ; un tas plus gros ne se compte pas au-delà de `BUCHER_LU`.
pub const BUCHER: usize = 64;
pub const BUCHER_LU: usize = 160;
/// La nuit d'un bûcher, en tics de l'horloge : du soir à l'aube, et ce qu'il faut en brûler.
const NUIT_DU_BUCHER: std::ops::Range<i64> = 13_000..23_000;
const BUCHER_A_BRULER: i64 = 9_000;
/// Les flammes que le mod garde sur le tas : la pluie et la neige les éteignent, il les ranime.
const FLAMMES: usize = 8;
/// À moins de tant de blocs du tas, son feu ne gagne rien : la forêt ne brûle pas autour.
const PARE_FEU: i32 = 3;

/// Est-ce le bord du bûcher, où son feu reste sans rien brûler ?
pub fn pres_du_bucher(buches: &HashSet<[i32; 3]>, pos: [i32; 3]) -> bool {
    buches.iter().any(|b| (0..3).all(|k| (b[k] - pos[k]).abs() <= PARE_FEU))
}

/// Cette case touche-t-elle une bûche du tas ?
pub fn touche_le_bucher(buches: &HashSet<[i32; 3]>, pos: [i32; 3]) -> bool {
    voisines(pos).any(|q| buches.contains(&q))
}

/// Les six cases qui touchent celle-ci.
pub fn voisines(p: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (0..3).flat_map(move |a| {
        [-1, 1].map(|d| {
            let mut q = p;
            q[a] += d;
            q
        })
    })
}

/// Où tenir les flammes : celles qui brûlent déjà (`feux`), puis les cases libres au-dessus d'une bûche, les plus
/// hautes d'abord, puis celles des côtés.
pub fn flammes_du_bucher(buches: &HashSet<[i32; 3]>, feux: &[[i32; 3]], libres: &[[i32; 3]]) -> Vec<[i32; 3]> {
    let rang = |p: &[i32; 3]| (!buches.contains(&[p[0], p[1] - 1, p[2]]), -p[1], (p[0] * 5 + p[2] * 3).rem_euclid(8), p[0], p[2]);
    let mut feux = feux.to_vec();
    let mut libres = libres.to_vec();
    feux.sort_by_key(rang);
    libres.sort_by_key(rang);
    feux.into_iter().chain(libres).take(FLAMMES).collect()
}

/// L'état du feu à poser en `p` : sur le bloc du dessous, sinon accroché aux bûches voisines.
pub fn flamme(buches: &HashSet<[i32; 3]>, p: [i32; 3]) -> String {
    if buches.contains(&[p[0], p[1] - 1, p[2]]) {
        return "minecraft:fire".into();
    }
    let tient = |dx, dy, dz| buches.contains(&[p[0] + dx, p[1] + dy, p[2] + dz]);
    format!(
        "minecraft:fire[east={},north={},south={},up={},west={}]",
        tient(1, 0, 0),
        tient(0, 0, -1),
        tient(0, 0, 1),
        tient(0, 1, 0),
        tient(-1, 0, 0)
    )
}

/// Les tics de nuit entre deux heures de l'horloge.
fn tics_de_nuit(avant: i64, apres: i64) -> i64 {
    // Au plus deux jours : l'horloge ne saute jamais plus loin en une fois.
    let premier = jour::jour_de(avant);
    (premier..=jour::jour_de(apres).min(premier + 2))
        .map(|j| {
            let (d, f) = (j * JOUR + NUIT_DU_BUCHER.start, j * JOUR + NUIT_DU_BUCHER.end);
            (apres.min(f) - avant.max(d)).max(0)
        })
        .sum()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuiteDuBucher {
    Attend,
    /// La nuit commence, bûcher dressé.
    NuitCommencee,
    /// L'aube est là, et il n'a pas brûlé assez longtemps : allumé trop tard, ou laissé sans témoin.
    NuitTropCourte,
    Brule,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bucher {
    /// La bûche allumée, d'où le tas se compte.
    pub pos: [i32; 3],
    /// Celui qui l'a dressé : seules les bûches qu'il a posées en sont, jamais les murs d'un voisin.
    pub qui: u128,
    /// Tics de nuit brûlés.
    pub brule: i64,
    /// Heure de l'horloge et tic de jeu du dernier regard.
    pub heure: i64,
    pub tic: i64,
    /// Les cases d'eau ou de glace qui touchaient déjà le tas quand il a été dressé : une de plus, et l'eau l'éteint.
    pub eau: u32,
}

/// Une fin de nuit est-elle passée entre ces deux heures de l'horloge ?
fn aube_passee(avant: i64, apres: i64) -> bool {
    let nuits = |t: i64| t.saturating_sub(NUIT_DU_BUCHER.end).div_euclid(JOUR);
    nuits(apres) > nuits(avant)
}

impl Bucher {
    /// `eau` : les cases d'eau qui touchent déjà le tas (un étang, un ruisseau).
    pub fn nouveau(pos: [i32; 3], qui: u128, heure: i64, tic: i64, eau: u32) -> Bucher {
        Bucher { pos, qui, brule: 0, heure, tic, eau }
    }

    /// De l'eau est-elle arrivée contre le tas ? Elle seule l'éteint, avec des bûches retirées.
    pub fn noye(&self, eau: u32) -> bool {
        eau > self.eau
    }

    /// Une aube est-elle passée depuis le dernier regard ? À dire même s'il n'y avait personne.
    pub fn aube_passee(&self, heure: i64) -> bool {
        aube_passee(self.heure, heure)
    }

    /// Un regard au bûcher, ses bûches en place. Une nuit dormie à côté compte : l'horloge saute, pas le tic.
    /// `temoin` : quelqu'un est auprès, chunk chargé.
    pub fn regarder(&mut self, heure: i64, tic: i64, temoin: bool) -> SuiteDuBucher {
        // Resté sans témoin (chunk déchargé) : ce temps-là ne compte pas.
        let suivi = temoin && ecoule(self.tic, tic) <= 400;
        let gagne = if suivi { tics_de_nuit(self.heure, heure) } else { 0 };
        let aube = self.aube_passee(heure);
        (self.heure, self.tic) = (heure, tic);
        let avant = self.brule;
        self.brule += gagne;
        if self.brule >= BUCHER_A_BRULER {
            SuiteDuBucher::Brule
        } else if aube {
            self.brule = 0;
            SuiteDuBucher::NuitTropCourte
        } else if avant == 0 && gagne > 0 {
            SuiteDuBucher::NuitCommencee
        } else {
            SuiteDuBucher::Attend
        }
    }
}

/// Une braise du Nether dure dix minutes, en tics de jeu.
pub const BRAISE: i64 = 10 * 60 * 20;

/// Minutes de braise qui restent, entamée comprise ; `None` : éteinte.
pub fn minutes_de_braise(fin: i64, tic: i64) -> Option<i64> {
    let reste = fin.saturating_sub(tic);
    (reste > 0).then(|| (reste + 1_199) / 1_200)
}

// ---------------------------------------------------------------- la longue nuit

/// Le soleil du fléau : cinq minutes par jour, soit six heures, la plus courte journée que l'horloge
/// tienne (`jour::DUREE_MIN`).
pub const LONGUE_NUIT_HEURES: f32 = 6.0;

/// L'heure où le soleil du jeu ne brûle plus les monstres.
const SANS_SOLEIL: i64 = 12_542;

/// Ce monstre sort-il dès que le soleil baisse, à cette heure du jeu ? Ceux que le soleil brûle attendent
/// qu'il se couche.
pub fn sort_dans_la_penombre(kind: &str, day_time: i64) -> bool {
    let h = day_time.rem_euclid(JOUR);
    match kind {
        "minecraft:creeper" | "minecraft:spider" | "minecraft:witch" => h >= 9_000,
        "minecraft:zombie" | "minecraft:skeleton" | "minecraft:stray" | "minecraft:husk" | "minecraft:zombie_villager" => {
            h >= SANS_SOLEIL
        }
        _ => false,
    }
}

// ---------------------------------------------------------------- les faveurs

/// « Le bois sec » : ce qui multiplie la durée d'une charge.
pub fn duree_du_bois(faveur: Option<bool>) -> f32 {
    match faveur {
        None => 1.0,
        Some(false) => 1.3,
        Some(true) => 1.6,
    }
}

/// Les secondes de combustible que prennent les `n` secondes qui suivent la seconde `debut` : une par
/// seconde sans la faveur, et le compte juste avec elle.
pub fn secondes_de_bois(debut: i64, n: u32, duree: f32) -> u32 {
    if duree <= 1.0 {
        return n;
    }
    // En dixièmes, pour un compte exact.
    let (a, dixiemes) = (debut.rem_euclid(1 << 20) as u64, (duree * 10.0).round() as u64);
    let usees = |s: u64| s * 10 / dixiemes;
    (usees(a + u64::from(n)) - usees(a)) as u32
}

/// « La neige douce » : le vent mord deux fois moins.
pub const PART_DU_VENT: f32 = 0.5;

/// Les points de vie dorés d'une nuit au chaud : un cœur ; deux sous « Le ciel de cristal », quatre s'il est doublé.
pub fn coeurs_dores(faveur: Option<bool>) -> f32 {
    match faveur {
        None => 2.0,
        Some(false) => 4.0,
        Some(true) => 8.0,
    }
}

/// « Le colporteur » passe tous les sept jours.
const PASSAGE: i64 = 7;

pub fn colporteur_attendu(dernier: Option<i64>, jour: i64) -> bool {
    dernier.is_none_or(|d| d > jour || jour - d >= PASSAGE)
}

// ---------------------------------------------------------------- états gardés

/// Ce que l'hiver garde d'un joueur.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CorpsHiver {
    pub grippe: Grippe,
    pub engelures: Engelures,
    pub scorbut: Scorbut,
}

/// Ce qu'il garde du monde.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MondeHiver {
    pub froid: Froid,
    pub bucher: Option<Bucher>,
    /// Le jour de la dernière meute : une par nuit au plus.
    pub meute: Option<i64>,
    pub offrandes: Offrandes,
    /// Le convoi a ses vivres : il reste à rentrer avec la bête.
    pub convoi: bool,
    /// Le jour du dernier passage du colporteur.
    pub colporteur: Option<i64>,
}

/// Et d'une bête.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BeteHiver {
    /// La saison absolue de la carte qui l'a rendue malade : un autre hiver, elle est guérie.
    pub toux: Option<i64>,
    /// Tic du calendrier de sa prochaine contagion.
    pub contagion: i64,
    /// Où un joueur l'a prise.
    pub origine: Option<[i32; 3]>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_grippe_vient_du_froid_couve_puis_passe() {
        let mut g = Grippe::default();
        let debut = 90 * JOUR;
        for s in 0..299 {
            assert_eq!(g.seconde(debut + s * 20, 36.4, false), None);
        }
        // Une autre journée repart de zéro.
        let mut lendemain = g;
        assert_eq!(lendemain.seconde(debut + JOUR, 36.4, false), None);
        assert_eq!(g.seconde(debut + 5_980, 36.4, false), Some(Source::Froid));
        let prise = debut + 5_980;
        assert_eq!(g.etat(prise, 1.0), EtatGrippe::Incubation);
        assert_eq!(g.etat(prise + JOUR, 1.0), EtatGrippe::Fievre);
        assert_eq!(g.etat(prise + 4 * JOUR - 1, 1.0), EtatGrippe::Fievre);
        assert_eq!(g.etat(prise + 4 * JOUR, 1.0), EtatGrippe::Saine);
        // Au rang II, elle dure moitié plus.
        assert_eq!(g.etat(prise + 5 * JOUR, 1.5), EtatGrippe::Fievre);
        // Une fois tous les huit jours.
        assert_eq!(g.nuit(prise + 6 * JOUR, -5.0, 36.0, 1.0), None);
        // Au chaud dans un sac doublé, l'air froid ne la donne pas ; ni une chambre tiède à un corps frais.
        assert_eq!(g.nuit(prise + 8 * JOUR, -5.0, 36.5, 1.0), None);
        assert_eq!(g.nuit(prise + 8 * JOUR, 8.0, 36.0, 1.0), None);
        assert_eq!(g.nuit(prise + 8 * JOUR, -5.0, 36.4, 1.0), Some(Source::Nuit));
    }

    #[test]
    fn une_tisane_et_un_lit_chaud_retirent_un_jour() {
        let mut g = Grippe { prise: Some(0), ..Grippe::default() };
        // Avant la fièvre, la chambre chaude ne compte pas encore.
        assert_eq!(g.nuit(JOUR / 2, 18.0, 37.0, 1.0), None);
        assert!(!g.lit_chaud);
        g.nuit(2 * JOUR, 18.0, 37.0, 1.0);
        assert!(g.lit_chaud);
        assert_eq!(g.etat(3 * JOUR, 1.0), EtatGrippe::Fievre, "le lit seul ne suffit pas");
        g.tisane = true;
        assert_eq!(g.etat(3 * JOUR, 1.0), EtatGrippe::Saine);
    }

    #[test]
    fn cinq_minutes_pres_d_un_malade_la_transmettent() {
        let mut g = Grippe::default();
        let mut prise = None;
        for s in 0..300 {
            prise = prise.or(g.seconde(s, 37.0, true));
        }
        assert_eq!(prise, Some(Source::Contact));
        assert_eq!((soif_de_la_grippe(1.0), soif_de_la_grippe(2.0)), (1.5, 2.0));
    }

    #[test]
    fn la_nuit_bleue_se_gagne_au_sac_sans_feu_et_sans_reveil() {
        assert_eq!(nuit_bleue(true, false, 770.0, 36.4, false), NuitBleue::Reussie);
        assert_eq!(nuit_bleue(false, false, 770.0, 36.4, false), NuitBleue::SansSac);
        assert_eq!(nuit_bleue(true, false, 770.0, 35.9, false), NuitBleue::CorpsFroid);
        assert_eq!(nuit_bleue(true, true, 300.0, 34.0, false), NuitBleue::Ecourtee);
        assert_eq!(nuit_bleue(true, false, 60.0, 36.9, false), NuitBleue::Ecourtee);
        assert_eq!(nuit_bleue(true, false, 770.0, 37.0, true), NuitBleue::Feu);
    }

    #[test]
    fn les_engelures_prennent_trois_coeurs_au_plus_et_une_nuit_chaude_en_rend_un() {
        let mut e = Engelures::default();
        let perdus = (0..600).filter(|_| e.seconde(34.0, 1.0)).count();
        assert_eq!((perdus, e.coeurs), (3, 3));
        assert!(!e.nuit(12.0) && e.nuit(16.0));
        assert_eq!(e.coeurs, 2);
        // Une minute de suite : se réchauffer l'efface.
        let mut e = Engelures::default();
        for _ in 0..5 {
            for _ in 0..59 {
                assert!(!e.seconde(34.9, 1.0));
            }
            e.seconde(35.0, 1.0);
        }
        assert_eq!(e.coeurs, 0);
        assert!((0..30).any(|_| e.seconde(34.0, 2.0)), "deux fois plus vite au rang III");
        assert!(!Engelures::default().nuit(20.0));
    }

    #[test]
    fn cinq_jours_sans_vegetal_donnent_le_scorbut_et_trois_repas_le_guerissent() {
        let mut s = Scorbut::default();
        assert_eq!(s.seconde(100, 1.0), None);
        assert_eq!(s.seconde(100 + 3 * JOUR, 1.0), Some(AvisScorbut::Bientot));
        assert_eq!(s.seconde(120 + 3 * JOUR, 1.0), None, "dit une fois");
        assert_eq!(s.seconde(100 + 5 * JOUR, 1.0), Some(AvisScorbut::Malade));
        let t = 100 + 5 * JOUR;
        assert!(!s.manger_un_vegetal(t));
        assert!(!s.manger_un_vegetal(t + 100), "le même repas");
        assert!(!s.manger_un_vegetal(t + 6_000));
        assert!(s.manger_un_vegetal(t + 12_000));
        assert!(!s.malade);
        assert_eq!(s.seconde(t + 13_000, 1.0), None);
        // Un soin sur trois ; un sur six au rang III.
        assert_eq!((0..12).filter(|n| soin_passe(*n, 1.0)).count(), 4);
        assert_eq!((0..12).filter(|n| soin_passe(*n, 2.0)).count(), 2);
    }

    #[test]
    fn seize_baies_de_taiga_demandent_trois_repas() {
        let mut s = Scorbut::default();
        assert_eq!(s.manger_une_baie(0, 16), Baie::Autre);
        s.cueillies = 20;
        let repas = |s: &mut Scorbut, t: i64| (0..20).filter(|_| s.manger_une_baie(t, 16) == Baie::Comptee).count();
        assert_eq!(repas(&mut s, 0), 6);
        assert_eq!(repas(&mut s, 3_000), 0);
        assert_eq!(repas(&mut s, 6_000), 6);
        assert_eq!(repas(&mut s, 12_000), 6);
        assert_eq!(s.cueillies, 2);
    }

    #[test]
    fn la_vue_blanchit_puis_s_eteint() {
        let mut e = 0.0;
        for _ in 0..30 {
            e = eblouir(e, true);
        }
        assert_eq!(voile(e, 1.0), 0);
        e += 45.0;
        assert_eq!(voile(e, 1.0), 5);
        assert!(!aveugle(e, 1.0) && aveugle(e, 2.0));
        assert!(aveugle(120.0, 1.0));
        assert_eq!(eblouir(1.0, false), 0.0);
        assert!(opacite_du_voile(200) < 1.0);
    }

    #[test]
    fn l_etable_malsaine_et_ses_betes() {
        assert!(etable_malsaine(Some(79.0), 2) && etable_malsaine(None, 13));
        assert!(!etable_malsaine(Some(80.0), 12) && !etable_malsaine(Some(10.0), 0));
        assert_eq!((stress_de_la_toux(1.0), stress_de_la_toux(1.5)), (6.0, 9.0));
        assert_eq!(entre_deux_contagions(2.0), JOUR / 2);
    }

    #[test]
    fn la_meute_vient_une_nuit_sur_trois() {
        let nuits = |f: f32| (0..60).filter(|j| nuit_de_meute(12_345, *j, f)).count();
        assert_eq!((nuits(1.0), nuits(1.5), nuits(2.0)), (20, 30, 60));
        assert_eq!((taille_de_la_meute(0.0), taille_de_la_meute(1.0)), (3, 5));
        assert!(a_prendre(true, 15) && a_prendre(false, 7) && !a_prendre(false, 8));
    }

    #[test]
    fn les_offrandes_se_suivent() {
        let mut o = Offrandes::default();
        assert_eq!((o.deposer(10), o.deposer(10), o.deposer(11)), (1, 1, 2));
        assert_eq!(o.deposer(13), 1, "une nuit manquée");
        assert!(est_une_viande("minecraft:cooked_beef") && est_une_viande("realistic_survival:salted_meat"));
        assert!(!est_une_viande("minecraft:cod") && !est_une_viande("autre:beef") && !est_une_viande("beef"));
    }

    #[test]
    fn la_disette_laisse_un_gibier_sur_quatre_et_un_poisson_sur_deux() {
        let part = |f: fn(f32, f32) -> bool, force: f32| {
            (0..4_000).filter(|i| f(alea_du_point(7, [*i, 64, -*i], 1_000 + i64::from(*i)), force)).count() as f32 / 4_000.0
        };
        assert!((part(gibier_passe, 1.0) - 0.25).abs() < 0.03);
        assert!((part(poisson_passe, 1.0) - 0.5).abs() < 0.03);
        assert!((part(gibier_passe, 2.0) - 0.125).abs() < 0.03);
        assert_eq!(alea_du_point(1, [2, 3, 4], 5), alea_du_point(1, [2, 3, 4], 5));
    }

    #[test]
    fn le_grand_hiver_vient_en_deux_jours_et_part_en_deux_jours() {
        let mut f = Froid::default();
        f.avancer(0, Some(1.0));
        assert_eq!(f.ecart(), 0.0);
        f.avancer(JOUR, Some(1.0));
        assert!((f.ecart() + 7.5).abs() < 0.01);
        f.avancer(5 * JOUR, Some(1.0));
        assert_eq!(f.ecart(), -15.0);
        f.avancer(6 * JOUR, None);
        assert!((f.ecart() + 7.5).abs() < 0.01);
        // Le calendrier recule : rien ne saute.
        f.avancer(0, None);
        assert!((f.ecart() + 7.5).abs() < 0.01);
        f.avancer(JOUR, None);
        assert_eq!(f.ecart(), 0.0);
        f.avancer(4 * JOUR, Some(1.5));
        assert_eq!(f.ecart(), -22.5);
    }

    #[test]
    fn le_bucher_brule_une_nuit_entiere_dormie_ou_veillee() {
        // Veillé : un regard toutes les cinq secondes.
        let mut b = Bucher::nouveau([0; 3], 1, 12_500, 0, 0);
        let mut suites = Vec::new();
        for i in 1..=120 {
            let s = b.regarder(12_500 + i * 100, i * 100, true);
            if s != SuiteDuBucher::Attend {
                suites.push((i, s));
            }
            if s == SuiteDuBucher::Brule {
                break;
            }
        }
        assert_eq!(suites, [(6, SuiteDuBucher::NuitCommencee), (95, SuiteDuBucher::Brule)]);
        // Dormi à côté : l'horloge saute d'un coup.
        let mut b = Bucher::nouveau([0; 3], 1, 12_600, 0, 0);
        assert_eq!(b.regarder(24_000, 100, true), SuiteDuBucher::Brule);
        // Allumé trop tard dans la nuit, ou laissé sans témoin : il faut une autre nuit.
        let mut b = Bucher::nouveau([0; 3], 1, 16_000, 0, 0);
        assert_eq!(b.regarder(24_000, 100, true), SuiteDuBucher::NuitTropCourte);
        assert_eq!((b.brule, b.regarder(24_100, 200, true)), (0, SuiteDuBucher::Attend), "dit une fois");
        let mut b = Bucher::nouveau([0; 3], 1, 12_600, 0, 0);
        assert_eq!(b.regarder(24_000, 11_400, true), SuiteDuBucher::NuitTropCourte);
        // Parti dormir ailleurs : la nuit perdue se sait à l'aube.
        let mut b = Bucher::nouveau([0; 3], 1, 12_600, 0, 0);
        assert!(!b.aube_passee(22_900) && b.aube_passee(23_000) && !b.aube_passee(6_000));
        assert_eq!(b.regarder(24_000, 100, false), SuiteDuBucher::NuitTropCourte);
        // La nuit suivante, gardée, compte.
        assert_eq!(b.regarder(36_000, 200, true), SuiteDuBucher::Attend);
        assert_eq!(b.regarder(48_000, 300, true), SuiteDuBucher::Brule);
    }

    #[test]
    fn seule_l_eau_versee_eteint_le_bucher() {
        let b = Bucher::nouveau([0; 3], 1, 12_500, 0, 3);
        assert!(!b.noye(0) && !b.noye(3), "l'eau d'à côté, là dès le début, n'y fait rien");
        assert!(b.noye(4));
    }

    #[test]
    fn le_mod_tient_les_flammes_sur_le_tas() {
        // Un tas de 4 × 4 × 4 : ses flammes se tiennent dessus.
        let tas: HashSet<[i32; 3]> = (0..64).map(|i| [i % 4, 70 + i / 16, i / 4 % 4]).collect();
        assert_eq!(tas.len(), BUCHER);
        let libres: Vec<[i32; 3]> =
            tas.iter().flat_map(|p| voisines(*p)).filter(|p| !tas.contains(p)).collect::<HashSet<_>>().into_iter().collect();
        assert_eq!(libres.len(), 96);
        let f = flammes_du_bucher(&tas, &[], &libres);
        assert!(f.len() == FLAMMES && f.iter().all(|p| p[1] == 74 && flamme(&tas, *p) == "minecraft:fire"), "{f:?}");
        // Un feu déjà pris reste ; sous un toit, elles s'accrochent aux côtés.
        assert_eq!(flammes_du_bucher(&tas, &[[-1, 70, 0]], &libres)[0], [-1, 70, 0]);
        assert_eq!(flamme(&tas, [-1, 70, 0]), "minecraft:fire[east=true,north=false,south=false,up=false,west=false]");
        assert!(touche_le_bucher(&tas, [-1, 70, 0]) && !touche_le_bucher(&tas, [-2, 70, 0]));
        assert!(pres_du_bucher(&tas, [-3, 70, 0]) && !pres_du_bucher(&tas, [-4, 70, 0]));
        assert!(!pres_du_bucher(&HashSet::new(), [0; 3]));
    }

    #[test]
    fn la_braise_dure_dix_minutes() {
        assert_eq!(minutes_de_braise(BRAISE, 0), Some(10));
        assert_eq!(minutes_de_braise(BRAISE, BRAISE - 1), Some(1));
        assert_eq!(minutes_de_braise(BRAISE, BRAISE), None);

    }

    #[test]
    fn les_monstres_sortent_des_que_le_soleil_baisse() {
        assert!(!sort_dans_la_penombre("minecraft:creeper", 6_000) && sort_dans_la_penombre("minecraft:creeper", 9_000));
        assert!(!sort_dans_la_penombre("minecraft:zombie", 11_000) && sort_dans_la_penombre("minecraft:zombie", 36_600));
        assert!(!sort_dans_la_penombre("minecraft:cow", 18_000));
    }

    #[test]
    fn le_bois_sec_dure_trente_pour_cent_de_plus() {
        let secondes = |d: f32| (0..1_300).map(|s| secondes_de_bois(s, 1, d)).sum::<u32>();
        assert_eq!((secondes(1.0), secondes(1.3)), (1_300, 1_000));
        assert_eq!(secondes_de_bois(0, 800, 1.6), 500);
        assert_eq!(coeurs_dores(None), 2.0);
        assert!(colporteur_attendu(None, 90) && !colporteur_attendu(Some(90), 96) && colporteur_attendu(Some(90), 97));
    }
}
