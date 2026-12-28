//! Le retour garanti (lot « partir et revenir ») : direction et durée du chemin jusqu'à la maison,
//! demi-tour à temps, et ce qui manque à un joueur pour être sûr de rentrer.

/// Une des huit directions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Nord,
    NordEst,
    Est,
    SudEst,
    Sud,
    SudOuest,
    Ouest,
    NordOuest,
}

impl Cap {
    pub const TOUS: [Cap; 8] =
        [Cap::Nord, Cap::NordEst, Cap::Est, Cap::SudEst, Cap::Sud, Cap::SudOuest, Cap::Ouest, Cap::NordOuest];

    /// La clé de langue : « cap_sud_ouest » (« sud-ouest »).
    pub fn cle(self) -> &'static str {
        match self {
            Cap::Nord => "cap_nord",
            Cap::NordEst => "cap_nord_est",
            Cap::Est => "cap_est",
            Cap::SudEst => "cap_sud_est",
            Cap::Sud => "cap_sud",
            Cap::SudOuest => "cap_sud_ouest",
            Cap::Ouest => "cap_ouest",
            Cap::NordOuest => "cap_nord_ouest",
        }
    }
}

/// La direction de `de` vers `vers`, à plat. Au même endroit : le nord.
pub fn cap(de: [i32; 3], vers: [i32; 3]) -> Cap {
    let dx = vers[0] as f64 - de[0] as f64;
    let dz = vers[2] as f64 - de[2] as f64;
    if dx == 0.0 && dz == 0.0 {
        return Cap::Nord;
    }
    // L'angle depuis le nord (-Z), dans le sens des aiguilles d'une montre.
    let tour = dx.atan2(-dz).to_degrees().rem_euclid(360.0);
    Cap::TOUS[((tour / 45.0).round() as usize) % 8]
}

/// Distance à plat, en blocs.
pub fn distance(a: [i32; 3], b: [i32; 3]) -> f32 {
    let dx = a[0] as f64 - b[0] as f64;
    let dz = a[2] as f64 - b[2] as f64;
    dx.hypot(dz) as f32
}

/// Vitesse de marche du jeu, en blocs par seconde.
pub const MARCHE: f32 = 4.317;

/// Le terrain n'est pas droit : le chemin réel compte double de la ligne droite (« compter la moitié en terrain réel »,
/// `docs/conception-cartes/regles.md`). Seule règle du mod : la boussole, le demi-tour, le carnet et la page Route la lisent.
pub const DETOUR: f32 = 2.0;

/// Secondes de marche pour rejoindre un lieu à `blocs` à vol d'oiseau.
fn secondes_de_marche(blocs: f32) -> f32 {
    blocs.max(0.0) * DETOUR / MARCHE
}

/// Jours de marche pour `blocs` à vol d'oiseau, avec `minutes_de_jour` minutes réelles de jour clair par jour (7 en
/// hiver, 13 en été).
pub fn jours_de_marche(blocs: f32, minutes_de_jour: f32) -> f32 {
    if !blocs.is_finite() || blocs <= 0.0 {
        return 0.0;
    }
    let minutes = if minutes_de_jour.is_finite() { minutes_de_jour.max(1.0) } else { 10.0 };
    secondes_de_marche(blocs) / (minutes * 60.0)
}

/// En deçà, le joueur est arrivé : plus de durée de marche.
pub const TOUT_PRES: f32 = 48.0;

/// Des jours de marche tels qu'on les dit : un dixième (quelques minutes), un quart, puis des demi-journées.
pub fn jours_arrondis(jours: f32) -> f32 {
    if jours < 0.12 {
        0.1
    } else if jours < 0.37 {
        0.25
    } else {
        (jours * 2.0).round().max(1.0) / 2.0
    }
}

/// La durée d'une marche en mots : une clé de langue, et le nombre de jours quand la phrase en veut un.
pub fn duree_en_mots(jours: f32) -> (&'static str, Option<u32>) {
    let jours = jours_arrondis(jours);
    match (jours * 2.0) as u32 {
        _ if jours < 0.2 => ("marche_minutes", None),
        _ if jours < 0.4 => ("marche_quart", None),
        0 | 1 => ("marche_demi", None),
        2 => ("marche_un_jour", None),
        3 => ("marche_un_jour_et_demi", None),
        n if n % 2 == 0 => ("marche_jours", Some(n / 2)),
        n => ("marche_jours_et_demi", Some(n / 2)),
    }
}

/// Secondes de jour qui restent une fois rentré : positif, on a le temps ; zéro ou moins, il est trop
/// tard pour rentrer avant la nuit.
pub fn marge_du_retour(blocs: f32, secondes_de_jour: f32) -> f32 {
    secondes_de_jour - secondes_de_marche(blocs)
}

/// Faut-il prévenir du demi-tour ? Au moment où la marge s'épuise, une fois par jour : pas quand le
/// joueur campe déjà trop loin pour rentrer dans la journée, ni tout près de chez lui.
pub fn demi_tour(marge_avant: Option<f32>, marge: f32, blocs: f32, deja_dit: bool) -> bool {
    !deja_dit && blocs >= DEMI_TOUR_MIN && marge <= 0.0 && marge_avant.is_some_and(|m| m > 0.0)
}

/// Plus près que cela, inutile de prévenir.
pub const DEMI_TOUR_MIN: f32 = 150.0;

/// Une magnétite plus loin que cela du lit n'est pas « chez soi ».
pub const RAYON_MAISON: f32 = 64.0;

/// Cette magnétite est-elle vraiment la maison du joueur ? N'importe qui peut relier sa boussole à celle d'un autre :
/// ce qui prend des biens (pillards, rats) ne vise que la maison d'un joueur qui dort près d'elle.
pub fn y_habite(lit: Option<[i32; 3]>, magnetite: [i32; 3]) -> bool {
    lit.is_some_and(|l| distance(l, magnetite) <= RAYON_MAISON)
}

/// Ce qu'on sait du joueur au moment de vérifier son retour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Constat {
    /// Une boussole reliée à une magnétite qui existe, chez lui.
    pub reliee: bool,
    /// Une magnétite connue existe chez lui, reliée ou non en ce moment.
    pub magnetite_posee: bool,
    /// Une magnétite dans son sac ou son coffre de l'Ender.
    pub magnetite_en_sac: bool,
    /// Une boussole, reliée ou non, dans son sac ou son coffre de l'Ender.
    pub boussole: bool,
}

/// Ce qu'il faut faire pour que le joueur soit sûr de rentrer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Besoin {
    /// Rien : la boussole montre la maison.
    Rien,
    /// Une boussole déjà reliée à sa magnétite.
    BoussoleReliee,
    /// De quoi en poser une : magnétite, boussole, ou les deux.
    Donner { magnetite: bool, boussole: bool },
    /// Il a tout : il lui reste à poser la magnétite et à y relier la boussole.
    Relier,
}

pub fn besoin(c: Constat) -> Besoin {
    if c.reliee {
        Besoin::Rien
    } else if c.magnetite_posee {
        if c.boussole { Besoin::Relier } else { Besoin::BoussoleReliee }
    } else if c.magnetite_en_sac && c.boussole {
        Besoin::Relier
    } else {
        Besoin::Donner { magnetite: !c.magnetite_en_sac, boussole: !c.boussole }
    }
}

/// Ce que le mod fait d'une boussole perdue entre deux présages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perte {
    /// Rien n'est perdu.
    Rien,
    /// Il la remplace.
    Remplacer,
    /// Il l'a déjà fait cette saison, ou seule la magnétite manque : au joueur de la retrouver ou d'en fabriquer
    /// une autre. Le présage suivant redonne ce qui manque.
    Expliquer,
}

/// Un présage donne un seul jeu ; ensuite, un remplacement au plus par saison, et seulement si la boussole n'est
/// ni dans le sac ni dans le coffre de l'Ender (sans quoi un coffre vidé et rempli en ferait une source sans fin).
/// `remplace` : la saison du dernier remplacement.
pub fn perte(besoin: Besoin, remplace: Option<i64>, saison: i64) -> Perte {
    match besoin {
        Besoin::Rien | Besoin::Relier => Perte::Rien,
        Besoin::Donner { boussole: false, .. } => Perte::Expliquer,
        Besoin::BoussoleReliee | Besoin::Donner { .. } if remplace == Some(saison) => Perte::Expliquer,
        Besoin::BoussoleReliee | Besoin::Donner { .. } => Perte::Remplacer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_n_habite_qu_une_maison_ou_l_on_dort() {
        assert!(y_habite(Some([60, 64, 0]), [0, 70, 0]));
        assert!(!y_habite(Some([65, 64, 0]), [0, 70, 0]), "la magnétite d'un autre");
        assert!(!y_habite(None, [0, 70, 0]), "sans lit, rien ne dit que c'est chez lui");
    }

    #[test]
    fn une_boussole_perdue_ne_se_remplace_qu_une_fois_par_saison() {
        let tout = Besoin::Donner { magnetite: true, boussole: true };
        for besoin in [tout, Besoin::BoussoleReliee] {
            assert_eq!(perte(besoin, None, 4), Perte::Remplacer);
            assert_eq!(perte(besoin, Some(4), 4), Perte::Expliquer, "déjà remplacée cette saison");
            assert_eq!(perte(besoin, Some(3), 4), Perte::Remplacer, "une nouvelle saison");
        }
        // La boussole est là : la magnétite rangée ailleurs ne se redonne pas.
        assert_eq!(perte(Besoin::Donner { magnetite: true, boussole: false }, None, 4), Perte::Expliquer);
        assert_eq!([Besoin::Rien, Besoin::Relier].map(|b| perte(b, None, 4)), [Perte::Rien; 2]);
    }

    #[test]
    fn les_huit_caps() {
        let o = [100, 64, 100];
        for (vers, attendu) in [
            ([100, 0, 0], Cap::Nord),
            ([200, 0, 0], Cap::NordEst),
            ([200, 0, 100], Cap::Est),
            ([200, 0, 200], Cap::SudEst),
            ([100, 0, 200], Cap::Sud),
            ([0, 0, 200], Cap::SudOuest),
            ([0, 0, 100], Cap::Ouest),
            ([0, 0, 0], Cap::NordOuest),
        ] {
            assert_eq!(cap(o, vers), attendu, "{vers:?}");
        }
        assert_eq!(cap(o, o), Cap::Nord);
        // Un écart énorme ne déborde pas.
        assert_eq!(cap([i32::MIN, 0, 0], [i32::MAX, 0, 0]), Cap::Est);
    }

    /// Le tableau des distances de `regles.md` donne un jour clair à pied en ligne droite (1 800 blocs en hiver) : la
    /// moitié en terrain réel.
    #[test]
    fn un_jour_de_marche_suit_la_duree_du_jour() {
        assert!((jours_de_marche(900.0, 7.2) - 1.0).abs() < 0.05);
        assert!((jours_de_marche(1_300.0, 10.0) - 1.0).abs() < 0.05);
        assert!((jours_de_marche(1_650.0, 13.0) - 1.0).abs() < 0.05);
        assert_eq!(jours_de_marche(f32::NAN, 7.0), 0.0);
        assert!(jours_de_marche(100.0, 0.0).is_finite());
    }

    #[test]
    fn la_duree_se_dit_en_mots() {
        assert_eq!(duree_en_mots(0.05), ("marche_minutes", None));
        assert_eq!(duree_en_mots(0.25), ("marche_quart", None));
        assert_eq!(duree_en_mots(0.5), ("marche_demi", None));
        assert_eq!(duree_en_mots(1.0), ("marche_un_jour", None));
        assert_eq!(duree_en_mots(1.5), ("marche_un_jour_et_demi", None));
        assert_eq!(duree_en_mots(2.1), ("marche_jours", Some(2)));
        assert_eq!(duree_en_mots(3.4), ("marche_jours_et_demi", Some(3)));
        // Les mots et les nombres du carnet s'arrondissent ensemble.
        assert_eq!([0.05, 0.3, 0.5, 1.2, 3.4].map(jours_arrondis), [0.1, 0.25, 0.5, 1.0, 3.5]);
        // L'essai du 28/12 : 1 034 blocs un jour de printemps, une seule réponse partout.
        assert_eq!(duree_en_mots(jours_de_marche(1_034.0, 10.0)), ("marche_un_jour", None));
    }

    #[test]
    fn le_demi_tour_se_dit_quand_la_marge_s_epuise() {
        // 1 000 blocs : 463 s de marche avec les détours.
        assert!(marge_du_retour(1_000.0, 480.0) > 0.0);
        assert!(marge_du_retour(1_000.0, 450.0) < 0.0);
        // Le message et la boussole disent la même chose : un jour de marche demande un jour entier.
        let un_jour = 7.0 * 60.0;
        let blocs = un_jour * MARCHE / DETOUR;
        assert!((jours_de_marche(blocs, 7.0) - 1.0).abs() < 1e-3 && marge_du_retour(blocs, un_jour).abs() < 0.1);
        assert!(demi_tour(Some(5.0), -1.0, 1_000.0, false));
        assert!(!demi_tour(Some(5.0), -1.0, 1_000.0, true), "une fois par jour");
        assert!(!demi_tour(None, -1.0, 5_000.0, false), "il campe déjà trop loin");
        assert!(!demi_tour(Some(-3.0), -4.0, 5_000.0, false));
        assert!(!demi_tour(Some(5.0), -1.0, 80.0, false), "tout près de la maison");
    }

    #[test]
    fn on_ne_donne_que_ce_qui_manque() {
        let c = Constat::default();
        assert_eq!(besoin(c), Besoin::Donner { magnetite: true, boussole: true });
        assert_eq!(besoin(Constat { boussole: true, ..c }), Besoin::Donner { magnetite: true, boussole: false });
        assert_eq!(besoin(Constat { magnetite_en_sac: true, ..c }), Besoin::Donner { magnetite: false, boussole: true });
        assert_eq!(besoin(Constat { magnetite_en_sac: true, boussole: true, ..c }), Besoin::Relier);
        assert_eq!(besoin(Constat { magnetite_posee: true, ..c }), Besoin::BoussoleReliee);
        assert_eq!(besoin(Constat { magnetite_posee: true, boussole: true, ..c }), Besoin::Relier);
        assert_eq!(besoin(Constat { reliee: true, boussole: true, ..c }), Besoin::Rien);
    }
}
