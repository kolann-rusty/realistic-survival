//! Couchages (lot « partir et revenir ») : lit, paillasse et sac de couchage, la doublure et l'enduit
//! qu'on y pose, ce qu'ils isolent, secs ou trempés, et le froid qu'ils laissent supporter.

use super::corps::DECALAGE_ISOLATION;
use super::reglages::Reglages;

/// Ce sur quoi l'on dort.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sorte {
    /// Un lit du jeu, ou d'un autre mod.
    Lit,
    /// La paillasse du mod, et le lit de paille du jeu, qui ne sert qu'une nuit.
    Paillasse,
    Sac,
}

/// La doublure d'un couchage. Les mêmes objets que ceux des vêtements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Garniture {
    Laine,
    Fourrure,
    Duvet,
}

impl Garniture {
    pub const TOUTES: [Garniture; 3] = [Garniture::Laine, Garniture::Fourrure, Garniture::Duvet];

    /// Le nom gardé dans les données (objet et chunk), et dans les clés de langue.
    pub fn nom(self) -> &'static str {
        match self {
            Garniture::Laine => "laine",
            Garniture::Fourrure => "fourrure",
            Garniture::Duvet => "duvet",
        }
    }

    /// La doublure d'un nom gardé ; un nom inconnu n'en est pas une.
    pub fn depuis_nom(nom: &str) -> Option<Garniture> {
        Self::TOUTES.into_iter().find(|g| g.nom() == nom)
    }

    /// L'objet qui la pose.
    pub fn objet(self) -> &'static str {
        match self {
            Garniture::Laine => "realistic_survival:wool_lining",
            Garniture::Fourrure => "realistic_survival:fur_lining",
            Garniture::Duvet => "realistic_survival:down_lining",
        }
    }

    pub fn de_l_objet(id: &str) -> Option<Garniture> {
        Self::TOUTES.into_iter().find(|g| g.objet() == id)
    }

    /// Points d'isolation ajoutés au couchage.
    pub fn isolation(self) -> f32 {
        match self {
            Garniture::Laine => 2.0,
            Garniture::Fourrure | Garniture::Duvet => 3.0,
        }
    }

    /// Part de son isolation gardée trempée : la laine reste chaude, le duvet s'effondre.
    pub fn garde_trempee(self) -> f32 {
        match self {
            Garniture::Laine => 0.6,
            Garniture::Fourrure => 0.3,
            Garniture::Duvet => 0.0,
        }
    }
}

/// Part de l'isolation d'un couchage sans doublure gardée trempée (la règle des vêtements).
pub const GARDE_TREMPE: f32 = 0.3;

/// Ce qu'on pose sur un couchage, ou qu'une cisaille en reprend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ajout {
    Garniture(Garniture),
    Enduit,
}

pub const ENDUIT: &str = "realistic_survival:waterproof_coating";

impl Ajout {
    pub fn de_l_objet(id: &str) -> Option<Ajout> {
        if id == ENDUIT { Some(Ajout::Enduit) } else { Garniture::de_l_objet(id).map(Ajout::Garniture) }
    }

    pub fn objet(self) -> &'static str {
        match self {
            Ajout::Garniture(g) => g.objet(),
            Ajout::Enduit => ENDUIT,
        }
    }
}

/// Un couchage et ses couches : une doublure au plus, un enduit au plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Couchage {
    pub sorte: Sorte,
    pub garniture: Option<Garniture>,
    pub enduit: bool,
}

impl Couchage {
    pub const fn nu(sorte: Sorte) -> Couchage {
        Couchage { sorte, garniture: None, enduit: false }
    }

    /// Le couchage d'un bloc d'après son nom ; `None` pour ce qui n'est pas un lit.
    pub fn du_bloc(nom: &str) -> Option<Couchage> {
        let sorte = match nom {
            SAC => Sorte::Sac,
            PAILLASSE | LIT_DE_PAILLE => Sorte::Paillasse,
            n if n.ends_with("_bed") => Sorte::Lit,
            _ => return None,
        };
        Some(Couchage::nu(sorte))
    }

    pub fn est_nu(self) -> bool {
        self.garniture.is_none() && !self.enduit
    }

    /// Le couchage après avoir posé `ajout` ; `None` si la place est prise.
    pub fn poser(self, ajout: Ajout) -> Option<Couchage> {
        match ajout {
            Ajout::Garniture(g) if self.garniture.is_none() => Some(Couchage { garniture: Some(g), ..self }),
            Ajout::Enduit if !self.enduit => Some(Couchage { enduit: true, ..self }),
            _ => None,
        }
    }

    /// La cisaille reprend une couche à la fois : la doublure, puis l'enduit.
    pub fn reprendre(self) -> Option<(Couchage, Ajout)> {
        if let Some(g) = self.garniture {
            Some((Couchage { garniture: None, ..self }, Ajout::Garniture(g)))
        } else if self.enduit {
            Some((Couchage { enduit: false, ..self }, Ajout::Enduit))
        } else {
            None
        }
    }

    /// Isolation sans doublure.
    pub fn isolation_nue(self) -> f32 {
        match self.sorte {
            Sorte::Lit => 4.0,
            Sorte::Paillasse => 2.0,
            Sorte::Sac => 10.0,
        }
    }

    /// Isolation sèche, doublure comprise.
    pub fn isolation(self) -> f32 {
        self.isolation_nue() + self.garniture.map_or(0.0, Garniture::isolation)
    }

    /// Isolation à cette mouillure (0 à 1) : chaque matière perd sa part.
    pub fn isolation_utile(self, mouillure: f32) -> f32 {
        let m = if mouillure.is_finite() { mouillure.clamp(0.0, 1.0) } else { 0.0 };
        let reste = |garde: f32| 1.0 - (1.0 - garde) * m;
        self.isolation_nue() * reste(GARDE_TREMPE)
            + self.garniture.map_or(0.0, |g| g.isolation() * reste(g.garde_trempee()))
    }

    /// Le froid supporté sec, sans vêtement chaud : le corps y garde ses 37 °C.
    pub fn froid_supporte(self, r: &Reglages) -> f32 {
        r.confort_bas - self.isolation() * DECALAGE_ISOLATION
    }
}

pub const SAC: &str = "realistic_survival:sleeping_bag";
pub const PAILLASSE: &str = "realistic_survival:straw_mattress";
/// Le lit de paille du jeu : il se défait au réveil, on n'y pose rien.
pub const LIT_DE_PAILLE: &str = "minecraft:straw_bed";

/// La tête d'un lit d'après l'état d'une de ses moitiés, dont la position est `pos` : la direction
/// d'un lit va du pied vers la tête.
pub fn tete_du_lit(pos: [i32; 3], moitie: &str, direction: &str) -> [i32; 3] {
    if moitie != "foot" {
        return pos;
    }
    let [dx, dz] = pas_vers(direction);
    [pos[0].saturating_add(dx), pos[1], pos[2].saturating_add(dz)]
}

/// Le pied d'un lit d'après la position de sa tête.
pub fn pied_du_lit(tete: [i32; 3], direction: &str) -> [i32; 3] {
    let [dx, dz] = pas_vers(direction);
    [tete[0].saturating_sub(dx), tete[1], tete[2].saturating_sub(dz)]
}

fn pas_vers(direction: &str) -> [i32; 2] {
    match direction {
        "north" => [0, -1],
        "south" => [0, 1],
        "west" => [-1, 0],
        "east" => [1, 0],
        _ => [0, 0],
    }
}

/// Peut-on dormir à cette heure de l'horloge du jeu (0 à 24 000) ? La règle du jeu : la nuit, ou par
/// l'orage. Hors de là, un clic sur le sac le range au lieu d'essayer d'y dormir.
pub fn heure_de_dormir(day_time: i64, orage: bool) -> bool {
    orage || (12_542..=23_459).contains(&day_time.rem_euclid(24_000))
}

/// Les couchages d'un chunk, en nombres pour la sauvegarde : sorte, doublure (0 : aucune), enduit.
pub type Nombres = (u8, u8, u8);

impl Couchage {
    pub fn vers_nombres(self) -> Nombres {
        let sorte = match self.sorte {
            Sorte::Lit => 0,
            Sorte::Paillasse => 1,
            Sorte::Sac => 2,
        };
        let g = self.garniture.map_or(0, |g| 1 + Garniture::TOUTES.iter().position(|x| *x == g).unwrap_or(0) as u8);
        (sorte, g, u8::from(self.enduit))
    }

    /// `None` pour des nombres que le mod ne connaît pas.
    pub fn depuis_nombres((sorte, garniture, enduit): Nombres) -> Option<Couchage> {
        let sorte = match sorte {
            0 => Sorte::Lit,
            1 => Sorte::Paillasse,
            2 => Sorte::Sac,
            _ => return None,
        };
        let garniture = match garniture {
            0 => None,
            n => Some(*Garniture::TOUTES.get(n as usize - 1)?),
        };
        Some(Couchage { sorte, garniture, enduit: enduit != 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn avec(sorte: Sorte, g: Garniture) -> Couchage {
        Couchage { garniture: Some(g), ..Couchage::nu(sorte) }
    }

    /// Le tableau de `hiver.md`, « Le couchage ».
    #[test]
    fn les_isolations_sont_celles_du_tableau() {
        for (sorte, valeurs) in [
            (Sorte::Lit, [4.0, 6.0, 7.0, 7.0]),
            (Sorte::Paillasse, [2.0, 4.0, 5.0, 5.0]),
            (Sorte::Sac, [10.0, 12.0, 13.0, 13.0]),
        ] {
            assert_eq!(Couchage::nu(sorte).isolation(), valeurs[0]);
            for (i, g) in Garniture::TOUTES.into_iter().enumerate() {
                assert_eq!(avec(sorte, g).isolation(), valeurs[i + 1], "{sorte:?} {g:?}");
            }
        }
    }

    /// Le tableau de `regles.md`, « Doubler son couchage ».
    #[test]
    fn le_froid_supporte_est_celui_du_tableau() {
        let r = Reglages::default();
        assert_eq!(Couchage::nu(Sorte::Lit).froid_supporte(&r), 5.0);
        assert_eq!(avec(Sorte::Lit, Garniture::Laine).froid_supporte(&r), 0.0);
        assert_eq!(avec(Sorte::Lit, Garniture::Duvet).froid_supporte(&r), -2.5);
        assert_eq!(Couchage::nu(Sorte::Sac).froid_supporte(&r), -10.0);
        assert_eq!(avec(Sorte::Sac, Garniture::Laine).froid_supporte(&r), -15.0);
        assert_eq!(avec(Sorte::Sac, Garniture::Fourrure).froid_supporte(&r), -17.5);
    }

    #[test]
    fn trempe_chaque_matiere_perd_sa_part() {
        assert!((Couchage::nu(Sorte::Sac).isolation_utile(1.0) - 3.0).abs() < 1e-5);
        assert!((avec(Sorte::Sac, Garniture::Laine).isolation_utile(1.0) - 4.2).abs() < 1e-5);
        assert!((avec(Sorte::Sac, Garniture::Fourrure).isolation_utile(1.0) - 3.9).abs() < 1e-5);
        assert!((avec(Sorte::Sac, Garniture::Duvet).isolation_utile(1.0) - 3.0).abs() < 1e-5);
        assert_eq!(avec(Sorte::Sac, Garniture::Duvet).isolation_utile(0.0), 13.0);
        assert_eq!(Couchage::nu(Sorte::Lit).isolation_utile(f32::NAN), 4.0);
    }

    #[test]
    fn une_doublure_au_plus_et_la_cisaille_la_reprend() {
        let nu = Couchage::nu(Sorte::Lit);
        let double = nu.poser(Ajout::Garniture(Garniture::Laine)).unwrap();
        assert_eq!(double.poser(Ajout::Garniture(Garniture::Duvet)), None);
        let complet = double.poser(Ajout::Enduit).unwrap();
        assert_eq!(complet.poser(Ajout::Enduit), None);
        let (reste, ote) = complet.reprendre().unwrap();
        assert_eq!(ote, Ajout::Garniture(Garniture::Laine));
        let (reste, ote) = reste.reprendre().unwrap();
        assert_eq!(ote, Ajout::Enduit);
        assert!(reste.est_nu() && reste.reprendre().is_none());
    }

    #[test]
    fn les_blocs_et_les_objets_se_reconnaissent() {
        assert_eq!(Couchage::du_bloc("minecraft:red_bed").map(|c| c.sorte), Some(Sorte::Lit));
        assert_eq!(Couchage::du_bloc(LIT_DE_PAILLE).map(|c| c.sorte), Some(Sorte::Paillasse));
        assert_eq!(Couchage::du_bloc(PAILLASSE).map(|c| c.sorte), Some(Sorte::Paillasse));
        assert_eq!(Couchage::du_bloc(SAC).map(|c| c.sorte), Some(Sorte::Sac));
        assert_eq!(Couchage::du_bloc("minecraft:bedrock"), None);
        for g in Garniture::TOUTES {
            assert_eq!(Ajout::de_l_objet(g.objet()), Some(Ajout::Garniture(g)));
            assert_eq!(Garniture::depuis_nom(g.nom()), Some(g));
        }
        assert_eq!(Ajout::de_l_objet(ENDUIT), Some(Ajout::Enduit));
        assert_eq!(Ajout::de_l_objet("minecraft:stone"), None);
    }

    #[test]
    fn les_nombres_font_l_aller_retour() {
        for sorte in [Sorte::Lit, Sorte::Paillasse, Sorte::Sac] {
            for garniture in [None, Some(Garniture::Laine), Some(Garniture::Fourrure), Some(Garniture::Duvet)] {
                for enduit in [false, true] {
                    let c = Couchage { sorte, garniture, enduit };
                    assert_eq!(Couchage::depuis_nombres(c.vers_nombres()), Some(c));
                }
            }
        }
        assert_eq!(Couchage::depuis_nombres((9, 0, 0)), None);
        assert_eq!(Couchage::depuis_nombres((0, 9, 0)), None);
    }

    #[test]
    fn la_tete_et_le_pied_se_retrouvent() {
        for d in ["north", "south", "east", "west"] {
            let tete = tete_du_lit([3, 64, -7], "foot", d);
            assert_ne!(tete, [3, 64, -7]);
            assert_eq!(pied_du_lit(tete, d), [3, 64, -7]);
            assert_eq!(tete_du_lit(tete, "head", d), tete);
        }
        assert_eq!(tete_du_lit([0, 0, 0], "foot", "north"), [0, 0, -1]);
    }

    #[test]
    fn on_ne_dort_que_la_nuit_ou_par_l_orage() {
        assert!(!heure_de_dormir(6_000, false));
        assert!(heure_de_dormir(6_000, true));
        assert!(heure_de_dormir(24_000 * 7 + 18_000, false));
        assert!(!heure_de_dormir(23_900, false));
    }
}
