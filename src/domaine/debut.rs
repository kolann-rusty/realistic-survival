//! Ce que le mod retient d'un joueur pour ne lui parler que de ce qui le concerne : les champs qu'il a semés, loin de
//! chez lui aussi, et s'il a déjà eu ses premières bêtes.

/// Champs retenus par joueur, par chunk : les plus anciens sortent.
pub const CHAMPS_MAX: usize = 64;
/// Une culture à moins de tant de blocs de la maison est la sienne, qui qu'ait semé.
pub const RAYON_DU_JARDIN: f32 = 64.0;

/// Les repères d'un joueur, gardés avec lui.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reperes {
    /// Les chunks de la Surface où il a semé, du plus ancien au plus récent.
    pub champs: Vec<[i32; 2]>,
    /// L'avis de sa première bête d'élevage (froid, chaleur, faim d'hiver) lui a été dit.
    pub elevage_dit: bool,
}

/// Le premier message n'est que pour qui arrive le premier jour du monde, et que le mod n'a jamais vu : ni un ancien
/// monde, ni un retour.
pub fn a_accueillir(inconnu: bool, tic_du_monde: i64) -> bool {
    inconnu && (0..24_000).contains(&tic_du_monde)
}

impl Reperes {
    /// Il sème dans ce chunk ; vrai si le chunk n'était pas retenu.
    pub fn semer(&mut self, chunk: [i32; 2]) -> bool {
        if self.champs.contains(&chunk) {
            return false;
        }
        self.champs.push(chunk);
        let trop = self.champs.len().saturating_sub(CHAMPS_MAX);
        self.champs.drain(..trop);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seul_un_monde_neuf_accueille() {
        assert!(a_accueillir(true, 0) && a_accueillir(true, 23_999));
        assert!(!a_accueillir(false, 0) && !a_accueillir(true, 24_000), "un retour, un vieux monde");
    }

    #[test]
    fn les_champs_semes_se_retiennent_sans_grossir_sans_fin() {
        let mut r = Reperes::default();
        assert!(r.semer([0, 0]) && !r.semer([0, 0]));
        for x in 1..=CHAMPS_MAX as i32 {
            assert!(r.semer([x, 0]));
        }
        assert_eq!(r.champs.len(), CHAMPS_MAX);
        assert!(!r.champs.contains(&[0, 0]) && r.champs.contains(&[CHAMPS_MAX as i32, 0]), "le plus ancien sort");
    }
}
