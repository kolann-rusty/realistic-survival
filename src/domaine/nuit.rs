//! La nuit qui compte (lot « partir et revenir ») : ce que le corps d'un dormeur vit pendant la nuit
//! sautée, avec la formule du jour (`corps`), l'isolation des vêtements et du couchage, et ce que la
//! chambre lui fait au réveil.

use super::climat::effet_mouillure;
use super::corps::{self, Activite};
use super::couchage::Couchage;
use super::reglages::Reglages;
use super::vetements::{Equipement, isolation_utile};

/// Vêtements, couchage et doublure ensemble n'isolent pas plus.
pub const ISOLATION_MAX: f32 = 25.0;
/// On ne meurt pas en dormant : le corps qui descend jusque-là réveille le dormeur.
pub const T_REVEIL: f32 = 34.0;
/// Au plus chaud, le dormeur se réveille à cette distance du coup de chaleur.
const MARGE_CHAUD: f32 = 0.5;
/// Les vêtements sèchent dans une chambre au moins à cette température ; plus froide, ils restent mouillés.
pub const T_SECHAGE: f32 = 8.0;
/// Part de mouillure perdue par seconde au sec : celle du corps au repos (`corps::mouillure`).
const SECHAGE: f32 = 0.01;
/// Longueur d'une étape, en secondes : une minute de jeu, comme la nuit des pièces.
pub const PAS: f32 = 60.0;
pub const ETAPES_MAX: usize = 30;

/// Une étape de la nuit, telle que l'adaptateur la lit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Etape {
    pub dt: f32,
    /// L'air de la chambre, ou du lieu à la belle étoile.
    pub chambre: f32,
    /// Ce que la peau sent sans la mouillure (air, vent, feux).
    pub ressenti: f32,
}

/// Le dormeur au coucher.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dormeur {
    pub t_corps: f32,
    pub acclimatation: f32,
    pub fievre: f32,
    /// Ni soif ni faim : le corps revient de lui-même vers 37 °C.
    pub homeostasie: bool,
    pub vetements: Equipement,
    pub mouillure: f32,
    pub couchage: Option<Couchage>,
    /// Il pleut sur le lit.
    pub pluie: bool,
}

/// Le dormeur au réveil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bilan {
    pub t_corps: f32,
    pub chambre: f32,
    pub mouillure: f32,
    pub secondes: f32,
    /// Le froid l'a réveillé avant la fin de la nuit.
    pub reveille: bool,
}

/// Isolation du dormeur : vêtements, couchage et doublure, plafonnée.
pub fn isolation(vetements: &Equipement, couchage: Option<Couchage>, mouillure: f32) -> f32 {
    let lit = couchage.map_or(0.0, |c| c.isolation_utile(mouillure));
    (isolation_utile(vetements, mouillure) + lit).min(ISOLATION_MAX)
}

/// La nuit du dormeur, étape par étape. Elle s'arrête quand le corps descend à `T_REVEIL`.
pub fn passer(d: &Dormeur, etapes: &[Etape], r: &Reglages) -> Bilan {
    let mut t = if d.t_corps.is_finite() { d.t_corps } else { 37.0 };
    let mut m = if d.mouillure.is_finite() { d.mouillure.clamp(0.0, 1.0) } else { 0.0 };
    // Sous la pluie, un lit sans enduit trempe le dormeur ; l'enduit garde la literie au sec.
    let trempe = d.pluie && !d.couchage.is_some_and(|c| c.enduit);
    if trempe {
        m = 1.0;
    }
    let plafond = (r.seuil_coup_de_chaleur - MARGE_CHAUD).max(t);
    let mut b = Bilan { t_corps: t, chambre: 20.0, mouillure: m, secondes: 0.0, reveille: false };
    for e in etapes {
        if !(e.dt.is_finite() && e.chambre.is_finite() && e.ressenti.is_finite()) || e.dt <= 0.0 {
            continue;
        }
        let equipement = Equipement {
            isolation: isolation(&d.vetements, d.couchage, m),
            ventilation: d.vetements.ventilation,
            ..Equipement::default()
        };
        // L'isolation utile compte déjà la mouillure : la formule la reçoit sèche.
        let t_res = e.ressenti + effet_mouillure(e.ressenti, m);
        let cible = corps::cible(t_res, d.acclimatation, Activite::default(), &equipement, 0.0, r) + d.fievre;
        let suivant = corps::pas(t, cible, &equipement, 0.0, e.dt, d.homeostasie, r).min(plafond);
        b.chambre = e.chambre;
        if suivant < T_REVEIL && suivant < t {
            // L'instant du passage, au prorata de l'étape ; déjà plus froid, le dormeur ne tient pas une étape.
            let part = if t > T_REVEIL { ((t - T_REVEIL) / (t - suivant)).clamp(0.0, 1.0) } else { 0.0 };
            b.t_corps = t.min(T_REVEIL);
            b.mouillure = m;
            b.secondes += (e.dt * part).max(1.0);
            b.reveille = true;
            return b;
        }
        t = suivant;
        if !trempe && e.chambre >= T_SECHAGE {
            m = (m - SECHAGE * e.dt).max(0.0);
        }
        b.secondes += e.dt;
        b.t_corps = t;
        b.mouillure = m;
    }
    b
}

/// Ce que la chambre fait au réveil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chambre {
    /// 16 °C et plus : un cœur doré, dix minutes.
    Chaude,
    /// 8 à 16 °C : rien.
    Fraiche,
    /// 0 à 8 °C : lenteur, une minute.
    Froide,
    /// Sous 0 °C : la température du corps, avec ses effets.
    Gelee,
}

pub fn chambre(t: f32) -> Chambre {
    if t >= 16.0 {
        Chambre::Chaude
    } else if t >= 8.0 {
        Chambre::Fraiche
    } else if t >= 0.0 {
        Chambre::Froide
    } else {
        Chambre::Gelee
    }
}

/// Ce qu'une nuit prend au corps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Couts {
    pub soif: f32,
    pub faim: i32,
    /// Points retirés à chaque groupe de la nutrition.
    pub nutrition: f32,
}

/// Une chambre plus chaude que cela fait transpirer sous une doublure.
const T_DOUBLURE_DE_TROP: f32 = 26.0;

/// Les coûts d'une nuit dont on a dormi `part` (0 à 1) : -2 de soif, -1 de faim, -3 par groupe pour
/// une nuit entière ; une doublure en pleine chaleur coûte un point de soif de plus.
pub fn couts(part: f32, chambre: f32, double: bool) -> Couts {
    let part = if part.is_finite() { part.clamp(0.0, 1.0) } else { 0.0 };
    let sueur = if double && chambre > T_DOUBLURE_DE_TROP { 1.0 } else { 0.0 };
    Couts { soif: (2.0 + sueur) * part, faim: part.round() as i32, nutrition: 3.0 * part }
}

/// Découpe `secondes` en étapes d'une minute au plus.
pub fn decouper(secondes: f32) -> Vec<f32> {
    if !secondes.is_finite() || secondes <= 0.0 {
        return Vec::new();
    }
    let n = ((secondes / PAS).ceil() as usize).clamp(1, ETAPES_MAX);
    vec![secondes / n as f32; n]
}

#[cfg(test)]
mod tests {
    use super::super::couchage::{Garniture, Sorte};
    use super::*;

    /// Une nuit d'hiver : 770 s, à température constante.
    fn nuit(t: f32) -> Vec<Etape> {
        decouper(770.0).into_iter().map(|dt| Etape { dt, chambre: t, ressenti: t }).collect()
    }

    fn dormeur(couchage: Couchage) -> Dormeur {
        Dormeur {
            t_corps: 37.0,
            acclimatation: 0.0,
            fievre: 0.0,
            homeostasie: true,
            vetements: Equipement::default(),
            mouillure: 0.0,
            couchage: Some(couchage),
            pluie: false,
        }
    }

    fn double(sorte: Sorte, g: Garniture) -> Couchage {
        Couchage { garniture: Some(g), ..Couchage::nu(sorte) }
    }

    /// Le tableau de `regles.md`, « Une nuit à -30 °C dans une grotte de glace ».
    #[test]
    fn la_nuit_en_grotte_de_glace_suit_le_tableau() {
        let r = Reglages::default();
        let n = nuit(-30.0);
        let fin = |d: Dormeur| passer(&d, &n, &r).t_corps;
        let sac = dormeur(Couchage::nu(Sorte::Sac));
        let proche = |t: f32, attendu: f32| assert!((t - attendu).abs() < 0.1, "{t} au lieu de {attendu}");
        proche(fin(dormeur(Couchage::nu(Sorte::Lit))), 35.1);
        proche(fin(dormeur(double(Sorte::Lit, Garniture::Fourrure))), 35.9);
        proche(fin(sac), 36.4);
        proche(fin(Dormeur { t_corps: 36.0, ..sac }), 35.7);
        proche(fin(dormeur(double(Sorte::Sac, Garniture::Fourrure))), 36.7);
        proche(fin(Dormeur { vetements: Equipement { isolation: 12.0, ..Equipement::default() }, ..sac }), 37.0);
    }

    /// Le sac trempé : réveil dans la nuit, défi manqué.
    #[test]
    fn un_sac_trempe_reveille_avant_l_aube() {
        let r = Reglages::default();
        let d = Dormeur { mouillure: 1.0, ..dormeur(Couchage::nu(Sorte::Sac)) };
        let b = passer(&d, &nuit(-30.0), &r);
        assert!((b.t_corps - 34.0).abs() < 0.3, "{b:?}");
        // Un peu plus froid, il se réveille avant la fin, à 34 °C juste, et pas plus tôt que de raison.
        let b = passer(&d, &nuit(-40.0), &r);
        assert!(b.reveille && b.t_corps == 34.0 && b.secondes > 120.0 && b.secondes < 770.0, "{b:?}");
        assert_eq!(b.mouillure, 1.0, "rien ne sèche dans le gel");
    }

    /// « Lit nu, chambre à 0 °C, corps à 37 °C : 36,7 °C et le message de chambre froide ».
    #[test]
    fn un_lit_nu_dans_une_chambre_a_zero() {
        let b = passer(&dormeur(Couchage::nu(Sorte::Lit)), &nuit(0.0), &Reglages::default());
        assert!((b.t_corps - 36.7).abs() < 0.1, "{b:?}");
        assert!(!b.reveille && chambre(b.chambre) == Chambre::Froide);
    }

    #[test]
    fn une_chambre_tiede_garde_trente_sept_degres_et_seche() {
        let r = Reglages::default();
        let d = Dormeur { mouillure: 0.8, ..dormeur(Couchage::nu(Sorte::Lit)) };
        let b = passer(&d, &nuit(18.0), &r);
        assert!((b.t_corps - 37.0).abs() < 0.2 && b.mouillure == 0.0, "{b:?}");
        assert_eq!(chambre(b.chambre), Chambre::Chaude);
        assert!((b.secondes - 770.0).abs() < 0.5);
    }

    #[test]
    fn la_pluie_trempe_un_sac_sans_enduit() {
        let r = Reglages::default();
        let sec = Dormeur { pluie: true, ..dormeur(Couchage { enduit: true, ..Couchage::nu(Sorte::Sac) }) };
        let mouille = Dormeur { pluie: true, ..dormeur(Couchage::nu(Sorte::Sac)) };
        let n = nuit(2.0);
        assert_eq!(passer(&sec, &n, &r).mouillure, 0.0);
        assert_eq!(passer(&mouille, &n, &r).mouillure, 1.0);
        assert!(passer(&sec, &n, &r).t_corps > passer(&mouille, &n, &r).t_corps);
    }

    #[test]
    fn l_isolation_est_plafonnee() {
        let vetements = Equipement { isolation: 23.0, ..Equipement::default() };
        assert_eq!(isolation(&vetements, Some(double(Sorte::Sac, Garniture::Duvet)), 0.0), ISOLATION_MAX);
        assert_eq!(isolation(&Equipement::default(), None, 0.0), 0.0);
    }

    #[test]
    fn on_ne_meurt_pas_en_dormant() {
        let r = Reglages::default();
        // Déjà gelé : il ne tient pas une étape, et son corps ne refroidit pas plus.
        let d = Dormeur { t_corps: 31.0, ..dormeur(Couchage::nu(Sorte::Lit)) };
        let b = passer(&d, &nuit(-60.0), &r);
        assert!(b.reveille && b.t_corps == 31.0 && b.secondes <= 1.0, "{b:?}");
        // Là où le lit le réchauffe quand même, il dort, et se réveille moins gelé.
        let b = passer(&d, &nuit(-30.0), &r);
        assert!(!b.reveille && b.t_corps > 31.0, "{b:?}");
        // Une fournaise ne donne pas le coup de chaleur.
        let b = passer(&dormeur(Couchage::nu(Sorte::Lit)), &nuit(80.0), &r);
        assert!(b.t_corps < r.seuil_coup_de_chaleur, "{b:?}");
        // Rien de lisible : rien ne change.
        let b = passer(&dormeur(Couchage::nu(Sorte::Lit)), &[Etape { dt: 60.0, chambre: f32::NAN, ressenti: 0.0 }], &r);
        assert_eq!((b.t_corps, b.secondes), (37.0, 0.0));
    }

    #[test]
    fn les_couts_suivent_la_part_de_nuit() {
        assert_eq!(couts(1.0, 10.0, true), Couts { soif: 2.0, faim: 1, nutrition: 3.0 });
        assert_eq!(couts(1.0, 28.0, true).soif, 3.0);
        assert_eq!(couts(1.0, 28.0, false).soif, 2.0);
        let demi = couts(0.25, 10.0, false);
        assert_eq!((demi.soif, demi.faim, demi.nutrition), (0.5, 0, 0.75));
        assert_eq!(couts(f32::NAN, 10.0, false).soif, 0.0);
    }

    #[test]
    fn la_nuit_se_decoupe_en_minutes() {
        assert_eq!(decouper(770.0).len(), 13);
        assert!((decouper(770.0).iter().sum::<f32>() - 770.0).abs() < 0.01);
        assert!(decouper(0.0).is_empty() && decouper(f32::NAN).is_empty());
        assert_eq!(decouper(1.0e6).len(), ETAPES_MAX);
    }
}
