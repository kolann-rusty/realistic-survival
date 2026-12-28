//! Les règles du voyage : tente, réchaud, haltes, repas d'expédition, autonomie de la maison, climat d'un
//! lieu lointain et fin de l'almanach. Aucun appel au jeu : `jeu::voyage` branche.

use super::abri::{Abri, temperature_interieure};
use super::cartes::{CARTES, Rang};
use super::climat::{self, Environnement};
use super::jour::CielDuJour;
use super::meteo::MeteoJour;
use super::reglages::Reglages;
use super::retour::distance;
use super::saisons::Date;

// ---------------------------------------------------------------- tente

/// La tente montée : deux moitiés posées un bloc au-dessus du sol, qui laissent dessous la place d'un sac.
pub const TENTE: &str = "realistic_survival:pitched_tent";
/// La tente pliée, en objet.
pub const TENTE_PLIEE: &str = "realistic_survival:tent";
pub const RECHAUD: &str = "realistic_survival:camp_stove";

/// Ce que vaut la toile, dans la règle des abris : quatre cases d'air, une paroi mince.
pub const ABRI_DE_TOILE: Abri = Abri { volume: 4, isolation: 1.0, part_verre: 0.0 };

/// La chaleur que garde la toile autour de celui qu'elle abrite, en °C : tout par temps froid, rien au-delà
/// de 20 °C (on ouvre les pans).
pub const CHALEUR_GARDEE: f32 = 3.0;

/// L'air sous la tente : celui du dehors, un peu gardé, et les feux proches (`sources`, en °C). Un petit abri,
/// par la même règle que les pièces closes ; le vent et la pluie n'y entrent pas.
pub fn air_sous_la_tente(t_amb: f32, sources: f32) -> f32 {
    let garde = CHALEUR_GARDEE * ((20.0 - t_amb) / 10.0).clamp(0.0, 1.0);
    let sources = if sources.is_finite() { sources } else { 0.0 };
    temperature_interieure(t_amb, &ABRI_DE_TOILE, sources + garde, false)
}

/// Le point cardinal que regarde un joueur (lacet du jeu : 0 au sud, 90 à l'ouest).
pub fn regard(lacet: f32) -> &'static str {
    let quart = if lacet.is_finite() { (lacet / 90.0).round().rem_euclid(4.0) as usize } else { 0 };
    ["south", "west", "north", "east"][quart.min(3)]
}

// ---------------------------------------------------------------- réchaud

/// Une bouteille ou une gourde bout en tant de secondes de feu.
pub const EBULLITION_RECHAUD: u32 = 30;
/// À cette distance d'un feu, on n'est pas « sans feu » (défi de « La nuit bleue », de « La grippe »).
pub const RAYON_SANS_FEU: i32 = 8;

/// Ce bloc est-il un feu au sens des défis ? `allume` : sa propriété `lit`. Une torche ou une lanterne n'en est
/// pas un.
pub fn est_un_feu(nom: &str, allume: bool) -> bool {
    match nom {
        "minecraft:fire" | "minecraft:lava" => true,
        "minecraft:campfire" | "minecraft:furnace" | "minecraft:smoker" | "minecraft:blast_furnace" => allume,
        RECHAUD => allume,
        _ => allume && super::chauffage::Foyer::de(nom).is_some(),
    }
}

// ---------------------------------------------------------------- haltes

/// Un campement laissé en route.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Halte {
    pub pos: [i32; 3],
    /// Le biome, dont le nom sert de nom de lieu.
    pub biome: String,
    /// Dernier jour du calendrier où le joueur y était.
    pub vue: i64,
}

pub const HALTES_MAX: usize = 8;
/// Deux campements plus proches que cela n'en font qu'un.
pub const MEME_HALTE: f32 = 48.0;
/// Un camp plus près de la maison n'est pas une halte.
pub const LOIN_DE_LA_MAISON: f32 = 150.0;
/// Le feu ou le coffre est « proche » à tant de blocs du couchage.
pub const AUTOUR_DU_COUCHAGE: i32 = 5;

/// Note un campement : une halte neuve (vrai), ou celle d'à côté, remise à jour. La dernière vue est à la fin ;
/// au-delà de huit, la plus ancienne s'oublie.
pub fn noter_halte(haltes: &mut Vec<Halte>, h: Halte) -> bool {
    let avant = haltes.len();
    haltes.retain(|x| distance(x.pos, h.pos) > MEME_HALTE);
    let neuve = haltes.len() == avant;
    haltes.push(h);
    let trop = haltes.len().saturating_sub(HALTES_MAX);
    haltes.drain(..trop);
    neuve
}

/// Où se réfugier avant la nuit : la maison, ou une halte plus proche. Rend la position, et si c'est une halte.
pub fn refuge(ici: [i32; 3], maison: Option<[i32; 3]>, haltes: &[Halte]) -> Option<([i32; 3], bool)> {
    maison
        .map(|m| (m, false))
        .into_iter()
        .chain(haltes.iter().map(|h| (h.pos, true)))
        .min_by(|a, b| distance(ici, a.0).total_cmp(&distance(ici, b.0)))
}

// ---------------------------------------------------------------- repas d'expédition

/// Ce que dure l'effet d'un repas, en tics de jeu : huit minutes.
pub const DUREE_REPAS: i64 = 8 * 60 * 20;
/// Part de vitesse de minage gagnée quand les quatre groupes sont touchés dans la journée.
pub const MINAGE_DES_QUATRE: f64 = 0.10;
/// Un groupe est touché à partir de tant de points : une miette ne compte pas.
const GROUPE_TOUCHE: f32 = 4.0;

/// Un ragoût ou une soupe : le plat chaud du voyageur.
pub fn plat_chaud(id: &str) -> bool {
    matches!(
        id,
        "minecraft:mushroom_stew" | "minecraft:rabbit_stew" | "minecraft:beetroot_soup" | "minecraft:suspicious_stew"
    )
}

/// Ce qu'un bon repas laisse à un joueur. Les fins sont en tics de jeu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repas {
    pub chaud_jusqua: i64,
    pub minage_jusqua: i64,
    /// Le jour des groupes déjà touchés, un bit par groupe.
    pub jour: i64,
    pub groupes: u8,
}

/// Ce qu'une bouchée vient d'apporter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bienfait {
    pub chaud: bool,
    pub quatre: bool,
}

impl Repas {
    /// Un aliment avalé le jour `jour` au tic `tic`. Les quatre groupes ne comptent qu'une fois par jour.
    pub fn manger(&mut self, id: &str, apport: [f32; 4], jour: i64, tic: i64) -> Bienfait {
        if self.jour != jour {
            (self.jour, self.groupes) = (jour, 0);
        }
        let avant = self.groupes;
        for (g, v) in apport.iter().enumerate() {
            if *v >= GROUPE_TOUCHE {
                self.groupes |= 1 << g;
            }
        }
        let b = Bienfait { chaud: plat_chaud(id), quatre: self.groupes == 0b1111 && avant != 0b1111 };
        if b.chaud {
            self.chaud_jusqua = tic + DUREE_REPAS;
        }
        if b.quatre {
            self.minage_jusqua = tic + DUREE_REPAS;
        }
        b
    }
}

/// Les minutes qui restent à un effet, arrondies au-dessus ; 0 : fini. Une fin trop lointaine (l'horloge du monde
/// a changé) ne vaut rien.
pub fn minutes_restantes(fin: i64, tic: i64) -> u32 {
    let reste = fin.saturating_sub(tic);
    if (1..=DUREE_REPAS).contains(&reste) { (reste as u32).div_ceil(1_200) } else { 0 }
}

// ---------------------------------------------------------------- autonomie de la maison

/// Les coffres, râteliers et foyers se comptent à tant de blocs de la maison.
pub const RAYON_AUTONOMIE: i32 = 32;
/// Un jour de jeu, en secondes.
const JOUR: f32 = 1_200.0;

/// Ce qu'on trouve autour de la maison.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inventaire {
    /// Points de nutrition, tous groupes confondus.
    pub points: f32,
    pub balles: f32,
    /// Secondes de feu : bois et charbon des coffres, charges des foyers.
    pub feu: f32,
    /// Rations de foin que mangent les bêtes en un jour (`elevage::ration`).
    pub rations: f32,
    /// Foyers allumés en ce moment.
    pub foyers: u32,
}

/// Pour combien de jours la maison tient, relevé le jour `jour`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Releve {
    pub jour: i64,
    pub vivres: f32,
    /// `None` : aucune bête ne mange de foin.
    pub foin: Option<f32>,
    pub bois: f32,
}

/// Un relevé montré ne dépasse jamais tant de jours.
pub const JOURS_MAX: f32 = 999.0;

impl Inventaire {
    /// En jours, pour un joueur au rythme des réglages : ses quatre jauges perdent un point toutes les
    /// `secondes_par_point_nutrition` secondes ; un foyer brûle jour et nuit.
    pub fn releve(&self, jour: i64, r: &Reglages) -> Releve {
        let par_jour = 4.0 * JOUR / r.secondes_par_point_nutrition.max(1.0) * r.difficulte.facteur();
        let borne = |v: f32| if v.is_finite() { v.clamp(0.0, JOURS_MAX) } else { 0.0 };
        let foin = self.rations * super::reserves::BALLE_PAR_BETE_JOUR;
        Releve {
            jour,
            vivres: borne(self.points / par_jour.max(0.01)),
            foin: (foin > 0.0).then(|| borne(self.balles / foin)),
            bois: borne(self.feu / (JOUR * self.foyers.max(1) as f32)),
        }
    }
}

impl Releve {
    /// Ce qu'il doit rester au jour `jour` : le foin et le bois partent pendant l'absence, les vivres attendent.
    pub fn au_jour(&self, jour: i64) -> Releve {
        let passes = jour.saturating_sub(self.jour).max(0) as f32;
        Releve { foin: self.foin.map(|f| (f - passes).max(0.0)), bois: (self.bois - passes).max(0.0), ..*self }
    }

    /// Le même à l'œil du joueur : jours entiers. Un relevé qui ne change pas ne repart pas au client.
    pub fn pareil(&self, b: &Releve) -> bool {
        let entier = |v: f32| v.floor() as i32;
        self.jour == b.jour
            && entier(self.vivres) == entier(b.vivres)
            && self.foin.map(entier) == b.foin.map(entier)
            && entier(self.bois) == entier(b.bois)
    }
}

// ---------------------------------------------------------------- climat d'un lieu lointain

/// L'altitude probable d'un biome de surface : les sommets sont hauts, le reste près de la mer.
fn altitude(nom: &str) -> f64 {
    if nom.ends_with("_peaks") {
        160.0
    } else if nom == "snowy_slopes" || nom == "grove" {
        120.0
    } else if nom.starts_with("windswept") || nom == "meadow" || nom == "cherry_grove" {
        100.0
    } else {
        66.0
    }
}

/// La nuit qui attend le voyageur dans ce biome, en °C : l'aube claire d'un jour sans vague de froid, au lieu
/// de l'altitude probable ; dans une grotte, son air de toujours. `t` et `humidite` : ceux du jeu ; `carte` : ce que
/// « Le grand hiver » ou « La canicule » ajoute à l'air du dehors (`MeteoJour::carte`).
pub fn nuit_du_biome(biome: &str, t: f32, humidite: f32, date: &Date, ciel: CielDuJour, carte: f32, r: &Reglages) -> f32 {
    let nom = biome.rsplit(':').next().unwrap_or(biome);
    if nom.ends_with("_caves") || nom == "deep_dark" {
        return climat::temperature_grotte(climat::part_de_glace([biome]), 0.0, r);
    }
    let env = Environnement { y: altitude(nom), ciel, ..Environnement::du_biome_regle(biome, t, humidite, r) };
    climat::aube(&env, date, &MeteoJour { carte, ..MeteoJour::default() }, r)
}

// ---------------------------------------------------------------- bilan et almanach

/// Le bilan d'une année, tel que le carnet le garde.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BilanVu {
    /// Année à partir de 1.
    pub annee: u32,
    pub jours: u32,
    pub conjurees: u32,
    pub traversees: u32,
    pub betes: u32,
    /// Jours de vivres à la maison, si elle a été relevée.
    pub vivres: Option<u32>,
}

/// L'almanach est-il complet : les 34 épreuves et fléaux conjurés trois fois ? `conjurations` : le compte du
/// monde, celui qui fixe les rangs.
pub fn almanach_complet(conjurations: &dyn Fn(&str) -> u32) -> bool {
    CARTES.iter().filter(|c| c.genre.mal()).all(|c| Rang::de(conjurations(c.id)) == Rang::Maitresse)
}

// ---------------------------------------------------------------- ce que le carnet montre

/// La page « Route » d'un joueur, gardée avec lui et copiée à son client.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Route {
    /// La maison que le joueur s'est donnée (magnétite ou lit), d'où se comptent les directions ; `None` : pas encore.
    pub maison: Option<[i32; 3]>,
    pub haltes: Vec<Halte>,
    pub releve: Option<Releve>,
    pub repas: Repas,
    pub bilan: Option<BilanVu>,
    /// La fin de l'almanach lui a été dite, et sa relique remise.
    pub almanach: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domaine::cartes::{CarteEnJeu, CartesMonde, Progres, Voie, carte};
    use crate::domaine::saisons::date;

    #[test]
    fn la_tente_garde_un_peu_de_chaleur_et_le_rechaud_la_tiedit() {
        assert!((air_sous_la_tente(-20.0, 0.0) + 17.0).abs() < 0.01, "{}", air_sous_la_tente(-20.0, 0.0));
        let tiede = air_sous_la_tente(-20.0, 5.0);
        assert!((-13.0..=-11.0).contains(&tiede), "{tiede}");
        assert_eq!(air_sous_la_tente(30.0, 0.0), 30.0, "l'été, elle n'étouffe pas");
        assert!(air_sous_la_tente(0.0, f32::NAN).is_finite());
    }

    #[test]
    fn le_regard_donne_le_sens_de_la_tente() {
        for (lacet, vers) in [(0.0, "south"), (90.0, "west"), (180.0, "north"), (-180.0, "north"), (-90.0, "east"), (359.0, "south")] {
            assert_eq!(regard(lacet), vers, "{lacet}");
        }
        assert_eq!(regard(f32::NAN), "south");
    }

    #[test]
    fn un_rechaud_allume_est_un_feu_pas_une_torche() {
        assert!(est_un_feu(RECHAUD, true) && !est_un_feu(RECHAUD, false));
        assert!(est_un_feu("minecraft:campfire", true) && est_un_feu("realistic_survival:stove", true));
        assert!(!est_un_feu("minecraft:torch", false) && !est_un_feu("minecraft:redstone_lamp", true));
    }

    fn halte(x: i32, vue: i64) -> Halte {
        Halte { pos: [x, 64, 0], biome: "minecraft:taiga".into(), vue }
    }

    #[test]
    fn le_carnet_garde_huit_haltes_et_fond_les_voisines() {
        let mut l = Vec::new();
        for k in 0..10 {
            assert!(noter_halte(&mut l, halte(k * 100, i64::from(k))));
        }
        assert_eq!((l.len(), l[0].pos[0], l[7].pos[0]), (8, 200, 900), "les deux plus anciennes sont parties");
        assert!(!noter_halte(&mut l, halte(310, 20)), "la même, revue");
        assert_eq!((l.len(), l[7].pos[0], l[7].vue), (8, 310, 20), "la dernière vue passe à la fin");
    }

    #[test]
    fn le_refuge_est_le_plus_proche() {
        let l = [halte(1_000, 1)];
        assert_eq!(refuge([900, 70, 0], Some([0, 64, 0]), &l), Some(([1_000, 64, 0], true)));
        assert_eq!(refuge([200, 70, 0], Some([0, 64, 0]), &l), Some(([0, 64, 0], false)));
        assert_eq!(refuge([200, 70, 0], None, &[]), None);
    }

    #[test]
    fn un_ragout_rechauffe_et_quatre_groupes_font_miner_plus_vite_une_fois_par_jour() {
        let mut r = Repas::default();
        assert_eq!(r.manger("minecraft:bread", [25.0, 0.0, 0.0, 0.0], 3, 100), Bienfait::default());
        assert_eq!(r.manger("minecraft:cookie", [8.0, 0.0, 0.0, 3.9], 3, 100), Bienfait::default(), "une miette");
        assert!(!r.manger("minecraft:cooked_beef", [0.0, 30.0, 0.0, 22.0], 3, 200).quatre);
        let b = r.manger("minecraft:beetroot_soup", [4.0, 0.0, 18.0, 0.0], 3, 300);
        assert_eq!(b, Bienfait { chaud: true, quatre: true });
        assert_eq!((minutes_restantes(r.chaud_jusqua, 300), minutes_restantes(r.minage_jusqua, 300)), (8, 8));
        assert!(!r.manger("minecraft:rabbit_stew", [10.0, 15.0, 12.0, 6.0], 3, 400).quatre, "une fois par jour");
        // Le lendemain, un ragoût de lapin suffit à lui seul.
        assert!(r.manger("minecraft:rabbit_stew", [10.0, 15.0, 12.0, 6.0], 4, 24_400).quatre);
        assert_eq!(minutes_restantes(100, 100), 0);
        assert_eq!(minutes_restantes(9_999_999, 100), 0, "une horloge qui a reculé ne donne rien");
    }

    #[test]
    fn la_maison_se_compte_en_jours() {
        let r = Reglages::default();
        // 40 points par jour ; deux vaches : 3 rations, 3/16 de balle par jour ; un foyer jour et nuit.
        let i = Inventaire { points: 560.0, balles: 1.7, feu: 7_300.0, rations: 3.0, foyers: 1 };
        let releve = i.releve(60, &r);
        assert_eq!((releve.vivres, releve.foin.map(f32::floor), releve.bois.floor()), (14.0, Some(9.0), 6.0));
        let plus_tard = releve.au_jour(64);
        assert_eq!((plus_tard.vivres, plus_tard.foin.map(f32::floor), plus_tard.bois.floor()), (14.0, Some(5.0), 2.0));
        assert_eq!(releve.au_jour(90).bois, 0.0);
        assert_eq!(releve.au_jour(10), releve, "un calendrier qui recule ne rend rien");
        assert_eq!(Inventaire::default().releve(1, &r), Releve { jour: 1, ..Releve::default() });
        assert!(releve.pareil(&Releve { bois: releve.bois + 0.1, ..releve }) && !releve.pareil(&plus_tard));
    }

    #[test]
    fn la_nuit_du_lieu_suit_la_saison_et_l_altitude() {
        let r = Reglages::default();
        let (hiver, ete) = (date(98, 0.5, 28), date(42, 0.5, 28));
        let nuit = |b: &str, t: f32, d: &Date| nuit_du_biome(b, t, 0.5, d, CielDuJour::du_jeu(), 0.0, &r);
        let plaine = nuit("minecraft:plains", 0.8, &hiver);
        assert!((-15.0..0.0).contains(&plaine), "{plaine}");
        assert!(nuit("minecraft:plains", 0.8, &ete) > plaine + 10.0);
        assert!(nuit("minecraft:frozen_peaks", -0.7, &hiver) < -25.0);
        assert_eq!(nuit("minecraft:ice_caves", 0.0, &ete), r.temperature_grotte_glace);
        assert_eq!(nuit("minecraft:lush_caves", 0.5, &hiver), r.temperature_cave);
        // « Le grand hiver » de rang II, dehors seulement : la grotte de glace garde son air.
        let gel = |b: &str, t: f32| nuit_du_biome(b, t, 0.5, &hiver, CielDuJour::du_jeu(), -22.5, &r);
        assert!((gel("minecraft:plains", 0.8) - plaine + 22.5).abs() < 0.01);
        assert_eq!(gel("minecraft:ice_caves", 0.0), r.temperature_grotte_glace);
    }

    #[test]
    fn l_almanach_se_complete_a_trente_quatre_maitresses() {
        assert_eq!(CARTES.iter().filter(|c| c.genre.mal()).count(), 34);
        assert!(almanach_complet(&|_| 3));
        assert!(!almanach_complet(&|id| if id == "grippe" { 2 } else { 3 }));
        // Les faveurs n'y comptent pas.
        assert!(almanach_complet(&|id| if carte(id).unwrap().genre.mal() { 4 } else { 0 }));
    }

    /// Les rangs du socle, de bout en bout : II demande plus, III les deux voies, puis la carte quitte le jeu.
    #[test]
    fn une_carte_monte_en_rang_jusqu_a_quitter_le_jeu() {
        let toux = carte("toux").unwrap();
        let mut m = CartesMonde::default();
        for (n, rang) in [Rang::I, Rang::II, Rang::III].into_iter().enumerate() {
            let saison = 3 + 4 * n as i64;
            assert_eq!(m.rang("toux"), rang);
            let mut c = CarteEnJeu::nouvelle(toux, saison, 28, n as u32, [const { None }; 4]);
            c.exposee = true;
            // Celle de l'an passé est partie avec sa saison.
            m.en_jeu.clear();
            m.ranger(saison, vec![c.clone()]);
            assert_eq!((c.rang(), c.rang().force()), (rang, [1.0, 1.5, 2.0][n]));
            let mut p = Progres::default();
            let (a, b) = (toux.defi(Voie::A).unwrap().objectif(rang), toux.defi(Voie::B).unwrap().objectif(rang));
            assert_eq!(a > toux.defi(Voie::A).unwrap().objectif(Rang::I), rang > Rang::I);
            assert!(p.avancer(Voie::A, a, a));
            assert_eq!(p.gagne(rang), rang < Rang::III, "au rang III, une voie ne suffit pas");
            assert!(p.avancer(Voie::B, b, b) && p.gagne(rang));
            assert!(m.conjurer("toux", saison * 28));
            assert!(!m.conjurer("toux", saison * 28), "une seule fois par saison");
        }
        assert_eq!(m.rang("toux"), Rang::Maitresse);
    }
}
