//! Nutrition en quatre groupes (§10).

/// Glucides, protéines, végétaux, graisses.
pub const GROUPES: [&str; 4] = ["glucides", "protéines", "végétaux", "graisses"];

/// Sous ce pourcentage, un groupe est en manque (`malus`) ; à 0, le manque double.
pub const SEUIL_CARENCE: f32 = 20.0;
/// Au-dessus de ce pourcentage dans les quatre groupes, le joueur est bien nourri (cœur doré).
pub const SEUIL_BIEN_NOURRI: f32 = 60.0;
/// Part de l'apport retirée à chaque répétition d'un aliment parmi les derniers repas.
pub const PERTE_REPETITION: f32 = 0.2;
/// Derniers repas retenus pour compter les répétitions.
pub const REPAS_RETENUS: usize = 5;
/// Les groupes dont le manque a un effet en jeu : minage, coups, guérison (végétaux, lot
/// « animaux » du 27/12/2026), froid.
pub const EFFET_DU_MANQUE: [bool; 4] = [true, true, true, true];

#[derive(Clone, Debug, PartialEq)]
pub struct Nutrition {
    /// Quatre jauges de 0 à 100.
    pub jauges: [f32; 4],
    /// Derniers repas (identifiants), le plus récent à la fin ; 5 au plus.
    pub derniers: Vec<String>,
}

impl Default for Nutrition {
    fn default() -> Self {
        Nutrition {
            jauges: [70.0; 4],
            derniers: Vec::new(),
        }
    }
}

/// Un aliment à compter : son identifiant, la viande crue d'origine si l'objet la connaît (une viande
/// salée, séchée ou fumée), et les rôles des bêtes (`[elevage] roles` ; coupés, les apports d'avant).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aliment<'a> {
    pub id: &'a str,
    pub viande: Option<&'a str>,
    pub roles: bool,
}

impl<'a> From<&'a str> for Aliment<'a> {
    fn from(id: &'a str) -> Self {
        Aliment { id, viande: None, roles: true }
    }
}

/// Ce que nourrit la chair cuite d'une bête : protéines et graisses. La règle du lot « animaux »
/// (27/12/2026) : chaque viande a la sienne. `crue` : l'identifiant de la viande crue.
fn chair(crue: &str) -> Option<(f32, f32)> {
    Some(match crue {
        "minecraft:beef" => (30.0, 22.0),
        "minecraft:porkchop" => (20.0, 25.0),
        "minecraft:mutton" => (20.0, 8.0),
        "minecraft:chicken" => (22.0, 4.0),
        "minecraft:rabbit" => (22.0, 1.0),
        "realistic_survival:goat_meat" => (20.0, 6.0),
        "minecraft:salmon" => (20.0, 12.0),
        "minecraft:cod" => (18.0, 4.0),
        _ => return None,
    })
}

/// La viande crue d'un morceau cuit.
fn crue_de(cuite: &str) -> Option<&'static str> {
    Some(match cuite {
        "minecraft:cooked_beef" => "minecraft:beef",
        "minecraft:cooked_porkchop" => "minecraft:porkchop",
        "minecraft:cooked_mutton" => "minecraft:mutton",
        "minecraft:cooked_chicken" => "minecraft:chicken",
        "minecraft:cooked_rabbit" => "minecraft:rabbit",
        "realistic_survival:cooked_goat_meat" => "realistic_survival:goat_meat",
        "minecraft:cooked_salmon" => "minecraft:salmon",
        "minecraft:cooked_cod" => "minecraft:cod",
        _ => return None,
    })
}

/// Part de la chair cuite que nourrit la même chair crue : 60 % des protéines, deux tiers des graisses
/// (les proportions du bœuf d'avant le lot, 15 sur 25 et 10 sur 15), au point près.
pub const PART_CRUE: (f32, f32) = (0.6, 2.0 / 3.0);

/// Une réserve de viande ou de poisson dont l'objet ne dit pas l'origine (faite avant ce lot, ou
/// donnée par une commande) : la moyenne des six viandes (22 et 11), des deux poissons (19 et 8).
const RESERVE_DE_VIANDE: (f32, f32) = (22.0, 11.0);
const RESERVE_DE_POISSON: (f32, f32) = (19.0, 8.0);

/// L'apport d'une viande ou d'un poisson, cru, cuit ou en réserve ; `None` pour le reste. Une réserve
/// nourrit comme la pièce cuite dont elle vient ; une origine qui n'est pas une chair est ignorée.
fn apport_de_chair(a: &Aliment<'_>) -> Option<[f32; 4]> {
    let (proteines, graisses) = if let Some(crue) = crue_de(a.id) {
        chair(crue)?
    } else if let Some((p, g)) = chair(a.id) {
        ((p * PART_CRUE.0).round(), (g * PART_CRUE.1).round())
    } else {
        let defaut = match a.id {
            "realistic_survival:salted_meat" | "realistic_survival:smoked_meat" | "realistic_survival:jerky" => RESERVE_DE_VIANDE,
            "realistic_survival:salted_fish" | "realistic_survival:smoked_fish" => RESERVE_DE_POISSON,
            _ => return None,
        };
        a.viande.and_then(chair).unwrap_or(defaut)
    };
    Some([0.0, proteines, 0.0, graisses])
}

/// Apport d'un aliment dans chaque groupe.
pub fn apport<'a>(aliment: impl Into<Aliment<'a>>) -> Option<[f32; 4]> {
    let a = aliment.into();
    if a.roles
        && let Some(chair) = apport_de_chair(&a)
    {
        return Some(chair);
    }
    apport_du_tableau(a.id)
}

/// Le tableau des autres aliments, et des viandes avant les rôles des bêtes.
fn apport_du_tableau(id: &str) -> Option<[f32; 4]> {
    // Le jus de fruits du mod nourrit les végétaux, comme les fruits (§9.2, lot B).
    if let Some(nom) = id.strip_prefix("realistic_survival:") {
        return Some(match nom {
            "fruit_juice" => [6.0, 0.0, 12.0, 0.0],
            // Les réserves du lot E (§10 C) : le fromage est riche en graisses ; la viande salée,
            // séchée ou fumée nourrit comme la cuite ; les fruits secs comme les fruits.
            "cheese" => [2.0, 12.0, 0.0, 20.0],
            "salted_meat" | "smoked_meat" => [0.0, 22.0, 0.0, 12.0],
            "jerky" => [0.0, 20.0, 0.0, 6.0],
            "salted_fish" | "smoked_fish" => [0.0, 18.0, 0.0, 8.0],
            "goat_meat" => [0.0, 15.0, 0.0, 10.0],
            "cooked_goat_meat" => [0.0, 25.0, 0.0, 15.0],
            "dried_fruit" => [8.0, 0.0, 10.0, 0.0],
            "preserves" => [10.0, 0.0, 14.0, 0.0],
            _ => return None,
        });
    }
    let nom = id.strip_prefix("minecraft:")?;
    Some(match nom {
        "bread" => [25.0, 0.0, 0.0, 0.0],
        "cookie" => [8.0, 0.0, 0.0, 4.0],
        "cake" => [20.0, 4.0, 0.0, 10.0],
        "pumpkin_pie" => [15.0, 4.0, 10.0, 6.0],
        "baked_potato" => [20.0, 0.0, 6.0, 0.0],
        "potato" | "poisonous_potato" => [10.0, 0.0, 4.0, 0.0],
        "carrot" | "golden_carrot" => [4.0, 0.0, 15.0, 0.0],
        "beetroot" => [4.0, 0.0, 12.0, 0.0],
        "apple" | "golden_apple" | "enchanted_golden_apple" => [6.0, 0.0, 12.0, 0.0],
        "melon_slice" | "sweet_berries" | "glow_berries" | "chorus_fruit" => [3.0, 0.0, 8.0, 0.0],
        "dried_kelp" => [0.0, 2.0, 8.0, 0.0],
        "honey_bottle" => [15.0, 0.0, 0.0, 0.0],
        "cooked_beef" | "cooked_porkchop" | "cooked_mutton" => [0.0, 25.0, 0.0, 15.0],
        "beef" | "porkchop" | "mutton" => [0.0, 15.0, 0.0, 10.0],
        "cooked_chicken" | "cooked_rabbit" => [0.0, 22.0, 0.0, 5.0],
        "chicken" | "rabbit" => [0.0, 12.0, 0.0, 3.0],
        "cooked_cod" | "cooked_salmon" => [0.0, 20.0, 0.0, 8.0],
        "cod" | "salmon" | "tropical_fish" | "pufferfish" => [0.0, 10.0, 0.0, 4.0],
        "rotten_flesh" | "spider_eye" => [0.0, 5.0, 0.0, 2.0],
        "mushroom_stew" => [0.0, 4.0, 15.0, 0.0],
        "beetroot_soup" => [4.0, 0.0, 18.0, 0.0],
        "rabbit_stew" => [10.0, 15.0, 12.0, 6.0],
        "suspicious_stew" => [0.0, 4.0, 12.0, 0.0],
        "milk_bucket" => [4.0, 8.0, 0.0, 10.0],
        _ => return None,
    })
}

/// Ce que l'aliment rapporterait maintenant : chaque répétition parmi les derniers repas retire
/// `PERTE_REPETITION` de l'apport. Seul calcul de cette règle (repas et infobulle).
pub fn apport_effectif<'a>(n: &Nutrition, aliment: impl Into<Aliment<'a>>) -> Option<[f32; 4]> {
    let aliment = aliment.into();
    let a = apport(aliment)?;
    let repetitions = n.derniers.iter().filter(|d| d.as_str() == aliment.id).count() as f32;
    let facteur = (1.0 - PERTE_REPETITION * repetitions).max(0.0);
    Some(a.map(|v| v * facteur))
}

/// Mange un aliment : chaque répétition parmi les 5 derniers repas retire 20 % de l'apport.
pub fn manger(n: &mut Nutrition, id: &str) -> bool {
    manger_en_partie(n, id, 1.0)
}

/// Mange un aliment dont seule la part `part` (0 à 1) nourrit : un aliment avarié nourrit à moitié
/// (§10 C, `conservation::PART_AVARIE`).
pub fn manger_en_partie<'a>(n: &mut Nutrition, aliment: impl Into<Aliment<'a>>, part: f32) -> bool {
    let aliment = aliment.into();
    let Some(a) = apport_effectif(n, aliment) else { return false };
    let part = if part.is_finite() { part.clamp(0.0, 1.0) } else { 1.0 };
    for (jauge, apport) in n.jauges.iter_mut().zip(a) {
        *jauge = (*jauge + apport * part).min(100.0);
    }
    n.derniers.push(aliment.id.to_string());
    if n.derniers.len() > REPAS_RETENUS {
        n.derniers.remove(0);
    }
    true
}

/// Les jauges baissent d'un point toutes les `secondes_par_point` secondes.
pub fn digerer(n: &mut Nutrition, dt: f32, secondes_par_point: f32, multiplicateur: f32) {
    let perte = dt * multiplicateur / secondes_par_point.max(1.0);
    for j in &mut n.jauges {
        *j = (*j - perte).max(0.0);
    }
}

/// Malus d'une jauge basse : 0 (aucun), 1 (sous 20) ou 2 (à 0).
pub fn malus(valeur: f32) -> u8 {
    if valeur <= 0.0 {
        2
    } else if valeur < SEUIL_CARENCE {
        1
    } else {
        0
    }
}

/// Les quatre jauges au-dessus de 60.
pub fn bien_nourri(n: &Nutrition) -> bool {
    n.jauges.iter().all(|j| *j > SEUIL_BIEN_NOURRI)
}

/// Végétaux en manque, module nutrition actif : un soin naturel sur deux est refusé (`serveur`).
pub fn guerison_ralentie(nutrition_active: bool, jauges: &[f32; 4]) -> bool {
    nutrition_active && malus(jauges[2]) > 0
}

/// Graisses en manque, module nutrition actif : les frissons viennent plus tôt (§10, `corps`).
pub fn graisses_basses(nutrition_active: bool, jauges: &[f32; 4]) -> bool {
    nutrition_active && malus(jauges[3]) > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_steak_donne_proteines_et_graisses() {
        let mut n = Nutrition {
            jauges: [0.0; 4],
            derniers: vec![],
        };
        assert!(manger(&mut n, "minecraft:cooked_beef"));
        assert_eq!(n.jauges, [0.0, 30.0, 0.0, 22.0]);
    }

    #[test]
    fn chaque_viande_nourrit_a_sa_facon() {
        // La table du document « animaux » : viande cuite, protéines et graisses.
        for (id, p, g) in [
            ("minecraft:cooked_beef", 30.0, 22.0),
            ("minecraft:cooked_porkchop", 20.0, 25.0),
            ("minecraft:cooked_mutton", 20.0, 8.0),
            ("minecraft:cooked_chicken", 22.0, 4.0),
            ("minecraft:cooked_rabbit", 22.0, 1.0),
            ("realistic_survival:cooked_goat_meat", 20.0, 6.0),
            ("minecraft:cooked_salmon", 20.0, 12.0),
            ("minecraft:cooked_cod", 18.0, 4.0),
        ] {
            assert_eq!(apport(id), Some([0.0, p, 0.0, g]), "{id}");
            // Crue, elle nourrit moins, dans les mêmes proportions.
            let cru = apport(crue_de(id).unwrap()).unwrap();
            assert!((cru[1] - p * PART_CRUE.0).abs() <= 0.5 && (cru[3] - g * PART_CRUE.1).abs() <= 0.5, "{id} : {cru:?}");
        }
        assert_eq!(apport("minecraft:beef"), Some([0.0, 18.0, 0.0, 15.0]));
        // Les poissons sans version cuite gardent leur apport.
        assert_eq!(apport("minecraft:tropical_fish"), Some([0.0, 10.0, 0.0, 4.0]));
    }

    #[test]
    fn une_reserve_nourrit_comme_la_viande_dont_elle_vient() {
        fn de(id: &str, viande: Option<&str>) -> [f32; 4] {
            apport(Aliment { id, viande, roles: true }).unwrap()
        }
        for reserve in ["salted_meat", "smoked_meat", "jerky"] {
            let id = &format!("realistic_survival:{reserve}");
            assert_eq!(de(id, Some("minecraft:beef")), apport("minecraft:cooked_beef").unwrap());
            assert_eq!(de(id, Some("minecraft:rabbit")), apport("minecraft:cooked_rabbit").unwrap());
            // Sans origine, ou une origine qui n'est pas une chair : la moyenne.
            assert_eq!(de(id, None), [0.0, 22.0, 0.0, 11.0]);
            assert_eq!(de(id, Some("minecraft:diamond")), [0.0, 22.0, 0.0, 11.0]);
        }
        assert_eq!(de("realistic_survival:salted_fish", Some("minecraft:salmon")), [0.0, 20.0, 0.0, 12.0]);
        assert_eq!(de("realistic_survival:smoked_fish", None), [0.0, 19.0, 0.0, 8.0]);
        // Les moyennes suivent la table des chairs.
        let moyenne = |crues: &[&str]| {
            let n = crues.len() as f32;
            let s = crues.iter().filter_map(|c| chair(c)).fold((0.0, 0.0), |s, c| (s.0 + c.0, s.1 + c.1));
            ((s.0 / n).round(), (s.1 / n).round())
        };
        let viandes = ["minecraft:beef", "minecraft:porkchop", "minecraft:mutton", "minecraft:chicken", "minecraft:rabbit", "realistic_survival:goat_meat"];
        assert_eq!(moyenne(&viandes), RESERVE_DE_VIANDE);
        assert_eq!(moyenne(&["minecraft:cod", "minecraft:salmon"]), RESERVE_DE_POISSON);
    }

    #[test]
    fn sans_les_roles_les_apports_d_avant_reviennent() {
        let avant = |id| apport(Aliment { id, viande: Some("minecraft:beef"), roles: false }).unwrap();
        for id in ["minecraft:cooked_beef", "minecraft:cooked_porkchop", "minecraft:cooked_mutton"] {
            assert_eq!(avant(id), [0.0, 25.0, 0.0, 15.0], "{id}");
        }
        assert_eq!(avant("realistic_survival:salted_meat"), [0.0, 22.0, 0.0, 12.0]);
        assert_eq!(avant("minecraft:bread"), apport("minecraft:bread").unwrap());
    }

    #[test]
    fn manger_toujours_la_meme_chose_rapporte_moins() {
        let mut n = Nutrition {
            jauges: [0.0; 4],
            derniers: vec![],
        };
        manger(&mut n, "minecraft:bread");
        manger(&mut n, "minecraft:bread");
        assert_eq!(n.jauges[0], 45.0);
        for _ in 0..10 {
            manger(&mut n, "minecraft:bread");
        }
        assert_eq!(n.derniers.len(), 5);
    }

    #[test]
    fn le_jus_de_fruits_nourrit_les_vegetaux() {
        let a = apport("realistic_survival:fruit_juice").unwrap();
        assert!(a[2] > 0.0);
        assert_eq!(apport("realistic_survival:salt"), None);
    }

    #[test]
    fn le_fromage_est_riche_en_graisses_et_l_avarie_nourrit_a_moitie() {
        let f = apport("realistic_survival:cheese").unwrap();
        assert!(f[3] >= f[1] && f[3] >= f[0] && f[3] >= f[2]);
        for id in ["salted_meat", "salted_fish", "smoked_meat", "smoked_fish", "jerky", "dried_fruit", "preserves"] {
            assert!(apport(format!("realistic_survival:{id}").as_str()).is_some(), "{id}");
        }
        let mut n = Nutrition { jauges: [0.0; 4], derniers: vec![] };
        assert!(manger_en_partie(&mut n, "minecraft:cooked_beef", crate::domaine::conservation::PART_AVARIE));
        assert_eq!(n.jauges, [0.0, 15.0, 0.0, 11.0]);
        let mut n = Nutrition { jauges: [0.0; 4], derniers: vec![] };
        assert!(manger_en_partie(&mut n, "minecraft:cooked_beef", f32::NAN));
        assert_eq!(n.jauges, [0.0, 30.0, 0.0, 22.0]);
    }

    #[test]
    fn l_apport_effectif_compte_les_repetitions() {
        let mut n = Nutrition { jauges: [0.0; 4], derniers: vec![] };
        assert_eq!(apport_effectif(&n, "minecraft:bread"), Some([25.0, 0.0, 0.0, 0.0]));
        manger(&mut n, "minecraft:bread");
        assert_eq!(apport_effectif(&n, "minecraft:bread"), Some([20.0, 0.0, 0.0, 0.0]));
        assert_eq!(apport_effectif(&n, "minecraft:stone"), None);
    }

    #[test]
    fn les_jauges_baissent_lentement() {
        let mut n = Nutrition::default();
        digerer(&mut n, 300.0, 300.0, 1.0);
        assert_eq!(n.jauges, [69.0; 4]);
        assert!(bien_nourri(&n));
        assert_eq!(malus(10.0), 1);
        assert_eq!(malus(0.0), 2);
    }

    #[test]
    fn un_hiver_demande_six_steaks() {
        // Un point toutes les 120 s : un jour de 20 minutes en prend 10 ; avec la nuit qui compte aussi,
        // le document compte 185 points par groupe pour un hiver, soit 6 steaks pour les protéines.
        let r = crate::domaine::reglages::Reglages::default();
        assert_eq!(r.secondes_par_point_nutrition, 120.0);
        let mut n = Nutrition { jauges: [100.0; 4], derniers: vec![] };
        digerer(&mut n, 1_200.0, r.secondes_par_point_nutrition, 1.0);
        assert_eq!(n.jauges, [90.0; 4]);
        assert_eq!((185.0 / apport("minecraft:cooked_beef").unwrap()[1]).round(), 6.0);
    }

    #[test]
    fn le_manque_de_vegetaux_ralentit_la_guerison() {
        assert!(guerison_ralentie(true, &[70.0, 70.0, 19.0, 70.0]));
        assert!(!guerison_ralentie(true, &[0.0, 0.0, 20.0, 0.0]));
        assert!(!guerison_ralentie(false, &[0.0; 4]), "module coupé");
    }
}
