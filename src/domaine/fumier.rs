//! Le fumier et la couche chaude (lot « animaux », 27/12/2026) : une vache ou un cheval sur une
//! litière donne un fumier tous les deux jours ; posé sous un champ, il chauffe dix jours et protège
//! les cultures du gel (`cultures::PROTECTION_COUCHE_CHAUDE`).
//!
//! Le bloc retient sa date lui-même, dans son état : la pousse d'une culture ne lit que des blocs. Un
//! fumier qu'on vient de poser est « neuf » ; à son premier tic aléatoire (une minute en moyenne), il
//! prend la marque du jour, le numéro du jour modulo `CYCLE`. Son âge se lit au reste.

/// Jours de chaleur d'un fumier.
pub const JOURS_DE_CHALEUR: i64 = 10;
/// Les marques tournent sur soixante jours : bien plus que la chaleur, pour qu'un fumier froid ait le
/// temps d'un tic aléatoire et redevienne de la terre avant que sa marque ne paraisse fraîche.
pub const CYCLE: i64 = 60;
/// Un fumier tous les deux jours par bête sur sa litière, en tics du calendrier.
pub const REPOS_FUMIER: i64 = 2 * 24_000;
/// L'état d'un fumier qui n'a pas encore sa marque.
pub const NEUF: &str = "neuf";

/// Les bêtes qui donnent du fumier.
pub fn donne_du_fumier(kind: &str) -> bool {
    matches!(kind, "minecraft:cow" | "minecraft:mooshroom" | "minecraft:horse")
}

/// La marque du jour `jour` du calendrier.
pub fn marque(jour: i64) -> i64 {
    jour.rem_euclid(CYCLE)
}

/// L'âge en jours d'un fumier d'après son état ; un état neuf ou illisible vient d'être posé.
pub fn age(etat: &str, jour: i64) -> i64 {
    match etat.parse::<i64>() {
        Ok(m) if (0..CYCLE).contains(&m) => (marque(jour) - m).rem_euclid(CYCLE),
        _ => 0,
    }
}

/// Le fumier chauffe-t-il encore ?
pub fn chaud(etat: &str, jour: i64) -> bool {
    age(etat, jour) < JOURS_DE_CHALEUR
}

/// Les valeurs de l'état, pour déclarer le bloc : la première est celle de la pose.
pub fn etats() -> Vec<String> {
    std::iter::once(NEUF.to_string()).chain((0..CYCLE).map(|m| m.to_string())).collect()
}

/// Ce que devient un fumier à son tic aléatoire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Devenir {
    /// Il prend cette marque.
    Marque(i64),
    /// Il a fini de chauffer : de la terre.
    Terre,
    Rien,
}

pub fn devenir(etat: &str, jour: i64) -> Devenir {
    if etat == NEUF {
        Devenir::Marque(marque(jour))
    } else if chaud(etat, jour) {
        Devenir::Rien
    } else {
        Devenir::Terre
    }
}

/// Les fumiers qui chauffent la culture en `pos` : sous sa terre, et les huit voisins à la même
/// hauteur. Un fumier sert donc à neuf cases de champ.
pub fn sous_la_culture(pos: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (-1..=1).flat_map(move |dx| {
        (-1..=1).map(move |dz| [pos[0].saturating_add(dx), pos[1].saturating_sub(2), pos[2].saturating_add(dz)])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_fumier_chauffe_dix_jours_puis_redevient_de_la_terre() {
        assert_eq!(devenir(NEUF, 130), Devenir::Marque(10));
        for j in 0..10 {
            assert!(chaud("10", 130 + j), "jour {j}");
            assert_eq!(devenir("10", 130 + j), Devenir::Rien);
        }
        for j in 10..CYCLE {
            assert!(!chaud("10", 130 + j), "jour {j}");
            assert_eq!(devenir("10", 130 + j), Devenir::Terre);
        }
        // La marque passe la fin du cycle.
        assert_eq!(age("58", 63), 5);
        // Neuf ou illisible : il vient d'être posé.
        assert!(chaud(NEUF, 5) && chaud("fumier", 5) && chaud("99", 5));
    }

    #[test]
    fn les_etats_du_bloc_sont_uniques_et_commencent_par_la_pose() {
        let e = etats();
        assert_eq!((e.len(), e[0].as_str()), (CYCLE as usize + 1, NEUF));
        assert!((0..200).all(|j| e.contains(&marque(j).to_string())));
        assert!(e.contains(&marque(-3).to_string()), "un calendrier négatif garde une marque valable");
    }

    #[test]
    fn un_fumier_sert_a_neuf_cases() {
        let sous: Vec<_> = sous_la_culture([10, 65, -4]).collect();
        assert_eq!(sous.len(), 9);
        assert!(sous.iter().all(|p| p[1] == 63) && sous.contains(&[10, 63, -4]) && sous.contains(&[11, 63, -5]));
        assert!(donne_du_fumier("minecraft:cow") && donne_du_fumier("minecraft:horse") && !donne_du_fumier("minecraft:sheep"));
    }
}
