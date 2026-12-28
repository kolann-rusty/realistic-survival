//! Les règles des cartes de l'été (`docs/conception-cartes/`), sans dépendance au jeu : la chaleur de la
//! canicule, les vents du midi, la pluie d'étoiles, l'insolation, la fièvre des marais, les mauvais
//! rêves, la sécheresse, les mouches, le mal du troupeau et les quatre faveurs. `force` est celle de la
//! carte selon son rang : 1, 1,5 ou 2.

use super::conservation;
use super::maladie::{Provenance, Symptomes};
use super::meteo::{Ciel, Hasard, MeteoJour};
use super::saisons::Famille;
use super::vent::{SEUIL_KMH, TEMPETE_MAX_KMH, Tempete};

/// Un jour du calendrier, en tics.
pub const JOUR: i64 = 24_000;

/// Un tirage de l'été : le même pour la même graine, le même jour et le même usage.
fn hasard(graine: u64, jour: i64, usage: u64) -> Hasard {
    let mut h = Hasard::new(graine ^ (jour as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ usage.wrapping_mul(0xA076_1D64_78BD_642F));
    h.suivant();
    h
}

/// Une heure de l'horloge du mod entre `de` (comprise) et `a`.
fn entre_heures(horloge: f32, (de, a): (f32, f32)) -> bool {
    horloge.is_finite() && horloge >= de && horloge < a
}

// ---------------------------------------------------------------- la canicule

/// La canicule chauffe l'air de tant de degrés au rang I.
pub const CANICULE: f32 = 10.0;
/// Au plus : au-delà, plus aucune bête ne survivrait à l'après-midi d'une plaine.
pub const CANICULE_MAX: f32 = 15.0;
/// La chaleur met deux jours à venir, et deux à repartir.
pub const MONTEE: i64 = 2 * JOUR;

/// La chaleur de la canicule, en tics du calendrier.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Chaleur {
    pub debut: Option<i64>,
    /// La carte est levée, ou partie avec sa saison.
    pub fin: Option<i64>,
    /// L'écart au plus fort, en °C.
    pub ecart: f32,
}

impl Chaleur {
    /// La part de l'écart atteinte à `t`, de 0 à 1.
    pub fn part(&self, t: i64) -> f32 {
        let Some(debut) = self.debut else { return 0.0 };
        let montee = |t: i64| (t.saturating_sub(debut) as f32 / MONTEE as f32).clamp(0.0, 1.0);
        match self.fin {
            None => montee(t),
            Some(fin) => (montee(fin) - (t.saturating_sub(fin) as f32 / MONTEE as f32).max(0.0)).max(0.0),
        }
    }

    /// Ce que la canicule ajoute à l'air à `t`, en °C.
    pub fn ecart_a(&self, t: i64) -> f32 {
        let e = if self.ecart.is_finite() { self.ecart.clamp(0.0, CANICULE_MAX) } else { 0.0 };
        e * self.part(t)
    }

    /// La canicule court : elle monte, d'où qu'elle en soit. Sans effet si elle court déjà.
    pub fn commencer(&mut self, t: i64, force: f32) {
        if self.debut.is_some() && self.fin.is_none() {
            return;
        }
        let deja = (self.part(t) * MONTEE as f32) as i64;
        *self = Chaleur { debut: Some(t.saturating_sub(deja)), fin: None, ecart: (CANICULE * force).min(CANICULE_MAX) };
    }

    /// Elle est levée : la chaleur redescend. Oubliée une fois redescendue.
    pub fn lever(&mut self, t: i64) {
        if self.debut.is_some() && self.fin.is_none() {
            self.fin = Some(t);
        } else if self.fin.is_some() && self.part(t) <= 0.0 {
            *self = Chaleur::default();
        }
    }
}

/// Une mare : tant de blocs d'eau d'un seul tenant, au plus. Plus grande, c'est un étang ou un lac.
pub const MARE_MAX: usize = 48;
/// Les mares gardées pour leur retour : au-delà, plus aucune ne s'assèche.
pub const MARES_RETENUES: usize = 2048;
/// Une mare ne s'assèche qu'une fois la chaleur presque installée, l'après-midi.
pub const PART_POUR_ASSECHER: f32 = 0.9;
pub const HEURES_SECHES: (f32, f32) = (12.0, 19.0);

/// Autour du joueur, les mares se cherchent jusqu'à tant de blocs, une colonne sur deux dans chaque sens.
const PORTEE_DES_MARES: i32 = 48;
/// Colonnes regardées par seconde : le tour prend deux minutes et demie.
pub const COLONNES_PAR_SECONDE: usize = 16;
/// Et parmi elles, les eaux suivies de proche en proche : au bord d'un lac, elles en seraient toutes.
pub const EAUX_PAR_SECONDE: usize = 8;

/// Les colonnes à regarder à cette seconde. Une mare de deux blocs de côté en a toujours une dans le tour ; un
/// filet d'eau d'un bloc de large, au bout de quatre, chaque tour se décalant d'un bloc.
pub fn colonnes_des_mares(seconde: i64, centre: [i32; 2]) -> impl Iterator<Item = (i32, i32)> {
    let cote = i64::from(PORTEE_DES_MARES) + 1;
    let total = cote * cote;
    let premiere = seconde.max(0).saturating_mul(COLONNES_PAR_SECONDE as i64);
    (premiere..premiere.saturating_add(COLONNES_PAR_SECONDE as i64)).map(move |n| {
        // Dans le désordre : le joueur ne voit pas une ligne avancer. 1 009 et 49² n'ont aucun diviseur commun.
        let (rang, tour) = (n % total * 1_009 % total, (n / total % 4) as i32);
        let sur = |c: i32, k: i64, pas: i32| (c & !1) - PORTEE_DES_MARES + 2 * k as i32 + pas;
        (sur(centre[0], rang % cote, tour & 1), sur(centre[1], rang / cote, tour >> 1))
    })
}

/// L'heure et la chaleur assèchent-elles les mares ?
pub fn asseche_les_mares(part: f32, horloge: f32) -> bool {
    part >= PART_POUR_ASSECHER && entre_heures(horloge, HEURES_SECHES)
}

/// Le rêve de `minuit` réveille-t-il, quand le froid a déjà réveillé un dormeur à l'heure `froid` ? La première
/// heure l'emporte : plus tard, personne n'a rêvé.
pub fn reve_retenu(minuit: i64, froid: Option<i64>) -> bool {
    froid.is_none_or(|t| minuit <= t)
}

/// Les cases retenues, rendues mare par mare : celles qui se touchent.
pub fn mares_distinctes(cases: &[[i32; 3]]) -> Vec<Vec<[i32; 3]>> {
    let mut restantes: std::collections::BTreeSet<[i32; 3]> = cases.iter().copied().collect();
    let mut mares = Vec::new();
    while let Some(depart) = restantes.pop_first() {
        let mut mare = vec![depart];
        let mut k = 0;
        while k < mare.len() {
            let [x, y, z] = mare[k];
            for q in [[x + 1, y, z], [x - 1, y, z], [x, y + 1, z], [x, y - 1, z], [x, y, z + 1], [x, y, z - 1]] {
                if restantes.remove(&q) {
                    mare.push(q);
                }
            }
            k += 1;
        }
        mares.push(mare);
    }
    mares
}

/// Le creux d'une mare est-il resté tel quel ? Rien de bâti dedans, au bord ni au fond, et rien au-dessus que des
/// feuilles. `nom` : le bloc d'une case ; `libre` : la première hauteur libre d'une colonne, feuillage ignoré.
/// `None` : un bout du creux n'est pas chargé.
pub fn mare_intacte(
    mare: &[[i32; 3]],
    nom: &mut dyn FnMut([i32; 3]) -> Option<String>,
    libre: &mut dyn FnMut(i32, i32) -> Option<i32>,
) -> Option<bool> {
    for &[x, y, z] in mare {
        for q in [[x, y, z], [x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1], [x, y - 1, z]] {
            if trace_d_une_maison(&nom(q)?) {
                return Some(false);
            }
        }
        let haut = libre(x, z)?;
        if haut > y + 1 && !mare.contains(&[x, haut - 1, z]) && !vegetation(&nom([x, haut - 1, z])?) {
            return Some(false);
        }
    }
    Some(true)
}

/// Une glace bleue posée dans la rivière met tant de tics à fondre.
pub const FONTE_DE_LA_GLACE: i64 = 10 * 20;
/// La rivière compte jusqu'à cette distance de la maison.
pub const RIVIERE_PROCHE: f32 = 512.0;

/// Le biome d'une rivière.
pub fn est_une_riviere(biome: &str) -> bool {
    biome.rsplit(':').next().unwrap_or(biome).contains("river")
}

// ---------------------------------------------------------------- les vents du midi

/// Les vents soufflent entre ces heures de l'horloge.
pub const HEURES_DES_VENTS: (f32, f32) = (11.0, 18.0);
pub const CHANCE_PREMIERE: f32 = 0.95;
pub const CHANCE_SECONDE: f32 = 0.60;
/// De 90 à 150 km/h au rang I.
pub const MARGE_DES_VENTS: f32 = 60.0;

/// Les tempêtes du jour, entre `debut` et `fin` (fractions du jour, comme `Tempete`) : une presque sûre
/// dans la première moitié, une seconde probable dans l'autre.
pub fn tempetes_du_midi(graine: u64, jour: i64, debut: f32, fin: f32, force: f32) -> Vec<Tempete> {
    if !(debut.is_finite() && fin.is_finite() && fin > debut) {
        return Vec::new();
    }
    let mut h = hasard(graine, jour, 0x57E0);
    let moitie = (fin - debut) / 2.0;
    [CHANCE_PREMIERE, CHANCE_SECONDE]
        .into_iter()
        .enumerate()
        .filter_map(|(i, chance)| {
            // Les quatre tirages se font toujours : la seconde tempête ne dépend pas de la première.
            let (vient, u, part, place) = (h.fraction() < chance, h.fraction(), h.entre(0.7, 0.95), h.fraction());
            let duree = moitie * part;
            let d = debut + moitie * i as f32 + (moitie - duree) * place;
            let pic = (SEUIL_KMH + MARGE_DES_VENTS * force * u).min(TEMPETE_MAX_KMH);
            vient.then_some(Tempete { pic, debut: d, fin: d + duree })
        })
        .collect()
}

/// La tempête qui compte à ce moment du jour : celle qui souffle, sinon la prochaine, sinon la dernière.
pub fn tempete_du_moment(tempetes: &[Tempete], fraction: f32) -> Option<Tempete> {
    tempetes.iter().find(|t| fraction < t.fin).or(tempetes.last()).copied()
}

/// La fraction du jour (0 au lever, 1 au lever suivant) où l'horloge montre `heure`, d'après `horloge`,
/// l'heure lue à une fraction. L'horloge ne recule jamais au cours d'un jour.
pub fn fraction_a(heure: f32, horloge: &dyn Fn(f32) -> f32) -> f32 {
    let depart = horloge(0.0);
    let cible = (heure - depart).rem_euclid(24.0);
    let (mut bas, mut haut) = (0.0_f32, 1.0_f32);
    for _ in 0..20 {
        let m = (bas + haut) / 2.0;
        if (horloge(m) - depart).rem_euclid(24.0) < cible { bas = m } else { haut = m }
    }
    (bas + haut) / 2.0
}

/// Au-dessus de la mer d'au moins autant, et de ses alentours d'autant : une colline.
pub const HAUTEUR_D_UNE_COLLINE: i32 = 8;
/// Trois feux sur trois collines éloignées : une journée de marche, et non trois feux autour de la maison.
pub const ENTRE_COLLINES: f32 = 300.0;

/// Les colonnes à lire autour d'un point pour le savoir au sommet.
pub fn couronne(x: i32, z: i32) -> Vec<(i32, i32)> {
    const DIRS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    [6, 12, 20, 28].iter().flat_map(|r| DIRS.map(|(dx, dz)| (x + dx * r, z + dz * r))).collect()
}

/// Le point à la hauteur `y` est-il au sommet d'une colline ? `autour` : le premier bloc libre de chaque
/// colonne de la couronne. Rien ne le dépasse de plus de deux blocs, et le terrain descend d'un côté.
pub fn au_sommet_d_une_colline(y: i32, autour: &[Option<i32>], mer: i32) -> bool {
    let lues: Vec<i32> = autour.iter().flatten().copied().collect();
    lues.len() * 2 >= autour.len().max(1)
        && y >= mer + HAUTEUR_D_UNE_COLLINE
        && lues.iter().all(|h| *h <= y + 2)
        && lues.iter().filter(|h| **h <= y - HAUTEUR_D_UNE_COLLINE).count() * 4 >= lues.len()
}

/// Les feux allumés sur les collines d'un même jour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feux {
    pub jour: i64,
    pub collines: Vec<[i32; 3]>,
}

impl Feux {
    /// Un feu brûle au sommet en `pos` ; vrai s'il compte (une colline nouvelle aujourd'hui).
    pub fn allumer(&mut self, jour: i64, pos: [i32; 3]) -> bool {
        if self.jour != jour {
            *self = Feux { jour, collines: Vec::new() };
        }
        let nouveau = self.collines.len() < 8
            && self.collines.iter().all(|c| super::lieux::distance(*c, pos) >= ENTRE_COLLINES);
        if nouveau {
            self.collines.push(pos);
        }
        nouveau
    }
}

// ---------------------------------------------------------------- la pluie d'étoiles

/// Rien ne tombe à moins de tant de blocs d'un lit, ni de ce qu'un joueur a bâti.
pub const LOIN_DES_MAISONS: i32 = 32;
/// Une pierre tombe à cette distance d'un joueur.
pub const CHUTE_AU_LOIN: (f32, f32) = (44.0, 96.0);
/// Le feu d'une pierre ne passe pas ce rayon et ne dure pas plus.
pub const RAYON_DU_FEU: i32 = 10;
pub const DUREE_DU_FEU: i64 = 90 * 20;
/// Au plus tant de feux suivis à la fois : autant que la sauvegarde en relit. Au-delà, une pierre tombe sans flammes,
/// plutôt que d'allumer un feu que personne n'éteindrait.
pub const FEUX_SUIVIS: usize = 64;
/// Éclats à remettre au portail.
pub const ECLATS_DU_PORTAIL: u32 = 3;
/// Le soir, au coucher du soleil : l'annonce ; la nuit : les pierres.
pub const COUCHER: std::ops::Range<i64> = 11_500..13_000;
const PREMIERE_PIERRE: i64 = 13_500;
const DERNIERE_PIERRE: i64 = 22_000;

/// Une nuit sur trois, dès la première nuit de la carte.
pub fn nuit_des_pierres(jour: i64, debut: i64) -> bool {
    jour >= debut && (jour - debut) % 3 == 0
}

/// Les pierres d'une nuit pour chaque joueur.
pub fn pierres_par_joueur(force: f32) -> u32 {
    (3.0 * force).round().clamp(1.0, 8.0) as u32
}

/// Combien de pierres devraient être tombées à ce tic du jour (0 au lever), sur `n` dans la nuit.
pub fn pierres_dues(tic: i64, n: u32) -> u32 {
    if tic < PREMIERE_PIERRE {
        return 0;
    }
    let pas = (DERNIERE_PIERRE - PREMIERE_PIERRE) / i64::from(n.max(1));
    ((tic - PREMIERE_PIERRE) / pas.max(1) + 1).clamp(0, i64::from(n)) as u32
}

fn court(nom: &str) -> &str {
    nom.rsplit(':').next().unwrap_or(nom)
}

/// Un terrain que rien n'a bâti : ce qu'une pierre creuse, et ce qui borde une mare.
pub fn terrain_naturel(nom: &str) -> bool {
    if !nom.starts_with("minecraft:") {
        return false;
    }
    matches!(
        court(nom),
        "grass_block" | "dirt" | "coarse_dirt" | "podzol" | "mycelium" | "rooted_dirt" | "mud" | "clay" | "sand" | "red_sand"
            | "gravel" | "sandstone" | "red_sandstone" | "stone" | "granite" | "diorite" | "andesite" | "tuff" | "calcite"
            | "deepslate" | "terracotta" | "snow_block" | "moss_block" | "pale_moss_block"
    )
}

/// Ce qui pousse ou se dépose sur le terrain, et que la pierre traverse.
pub fn vegetation(nom: &str) -> bool {
    let c = court(nom);
    c.ends_with("_leaves")
        || (c.ends_with("_log") && !c.starts_with("stripped_"))
        || c.ends_with("_tulip")
        || matches!(
            c,
            "snow" | "short_grass" | "tall_grass" | "fern" | "large_fern" | "dead_bush" | "bush" | "firefly_bush" | "leaf_litter"
                | "short_dry_grass" | "tall_dry_grass" | "vine" | "dandelion" | "poppy" | "blue_orchid" | "allium" | "azure_bluet"
                | "oxeye_daisy" | "cornflower" | "lily_of_the_valley" | "sunflower" | "lilac" | "rose_bush" | "peony"
                | "wildflowers" | "pink_petals" | "cactus" | "cactus_flower" | "sweet_berry_bush" | "brown_mushroom"
                | "red_mushroom" | "sugar_cane" | "bee_nest" | "bamboo" | "melon" | "pumpkin" | "moss_carpet" | "azalea"
                | "flowering_azalea" | "mangrove_roots" | "muddy_mangrove_roots" | "mangrove_propagule"
        )
}

/// La trace d'un joueur, ou d'un village : ni terrain, ni plante, ni eau, ni minerai affleurant.
pub fn trace_d_une_maison(nom: &str) -> bool {
    let c = court(nom);
    !(terrain_naturel(nom)
        || vegetation(nom)
        || c.ends_with("_ore")
        || c.ends_with("terracotta")
        || c.contains("mushroom")
        || c.contains("coral")
        || c.contains("dripleaf")
        || matches!(
            c,
            "air" | "cave_air" | "void_air" | "water" | "sea_water" | "lava" | "ice" | "packed_ice" | "blue_ice" | "powder_snow"
                | "bedrock" | "magma_block" | "obsidian" | "seagrass" | "tall_seagrass" | "kelp" | "kelp_plant" | "lily_pad"
                | "mossy_cobblestone" | "infested_stone" | "fire" | "meteorite" | "smooth_basalt" | "pointed_dripstone"
                | "dripstone_block" | "bubble_column" | "pale_hanging_moss" | "resin_clump" | "glow_lichen" | "cobweb"
        ))
}

/// Les blocs que la pierre creuse, d'après le bloc du sol sous l'impact : une cuvette de trois blocs de
/// large et de deux de fond.
pub fn cratere() -> Vec<[i32; 3]> {
    let mut l = Vec::new();
    for dx in -2..=2_i32 {
        for dz in -2..=2_i32 {
            let d = dx * dx + dz * dz;
            let fond = match d {
                0..=2 => 2,
                3..=5 => 1,
                _ => 0,
            };
            l.extend((0..fond).map(|k| [dx, -k, dz]));
        }
    }
    l
}

/// Le bloc de l'éclat, au fond du cratère.
pub const FOND_DU_CRATERE: i32 = -2;
/// Sous le fond, tant de blocs pleins encore : sinon la pierre crèverait une cave ou une grotte.
pub const PLEIN_SOUS_LE_FOND: i32 = 4;

/// Où le feu prend au bord du cratère : quatre à six flammes, selon la graine de l'impact.
pub fn flammes(graine: u64) -> Vec<(i32, i32)> {
    const BORD: [(i32, i32); 12] =
        [(3, 0), (-3, 0), (0, 3), (0, -3), (3, 1), (-3, -1), (1, 3), (-1, -3), (3, -2), (-3, 2), (2, -3), (-2, 3)];
    let mut h = Hasard::new(graine);
    h.suivant();
    let n = 4 + (h.fraction() * 3.0) as usize;
    let depart = (h.fraction() * 12.0) as usize;
    (0..n).map(|k| BORD[(depart + k * 5) % 12]).collect()
}

/// Le feu parti de `centre` peut-il gagner `vers` à ce tic ?
pub fn feu_permis(centre: [i32; 3], vers: [i32; 3], fin: i64, maintenant: i64) -> bool {
    maintenant < fin && dans_le_feu(centre, vers)
}

/// Le point est-il dans le rayon d'un feu de pierre ?
pub fn dans_le_feu(centre: [i32; 3], p: [i32; 3]) -> bool {
    (0..3).all(|a| (p[a] - centre[a]).abs() <= if a == 1 { 2 * RAYON_DU_FEU } else { RAYON_DU_FEU })
}

// ---------------------------------------------------------------- l'insolation

pub const HEURES_DU_SOLEIL: (f32, f32) = (11.0, 16.0);
pub const T_INSOLATION: f32 = 24.0;
/// Trois minutes tête nue ; le mod prévient à deux.
pub const SECONDES_AU_SOLEIL: f32 = 180.0;
pub const SECONDES_AVIS: f32 = 120.0;
/// Cinq minutes d'ombre pour s'en remettre, et une boisson.
pub const SECONDES_D_OMBRE: f32 = 300.0;

/// Le soleil tape-t-il assez fort, à cette heure et sous cet air ?
pub fn soleil_dangereux(horloge: f32, t_amb: f32) -> bool {
    entre_heures(horloge, HEURES_DU_SOLEIL) && t_amb > T_INSOLATION
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Soleil {
    /// Secondes de soleil tête nue.
    pub expose: f32,
    pub malade: bool,
    /// Secondes d'ombre depuis l'insolation.
    pub ombre: f32,
    pub bu: bool,
}

/// Ce que le joueur doit apprendre de cette seconde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvisSoleil {
    Rien,
    /// Encore une minute, et c'est l'insolation.
    Attention,
    Frappe,
    /// Assez d'ombre, il manque à boire.
    Boire,
    Remis,
}

impl Soleil {
    /// Une seconde. `tape` : tête nue sous un soleil dangereux ; `ombre` : le soleil ne l'atteint pas.
    pub fn seconde(&mut self, tape: bool, ombre: bool, force: f32) -> AvisSoleil {
        if self.malade {
            let voulue = SECONDES_D_OMBRE * force;
            let avant = self.ombre;
            if ombre {
                self.ombre = (avant + 1.0).min(voulue);
            }
            if self.ombre < voulue {
                return AvisSoleil::Rien;
            }
            if !self.bu {
                return if avant < voulue { AvisSoleil::Boire } else { AvisSoleil::Rien };
            }
            *self = Soleil::default();
            return AvisSoleil::Remis;
        }
        if !tape {
            // L'ombre défait ce que le soleil a fait, au même rythme.
            self.expose = (self.expose - 1.0).max(0.0);
            return AvisSoleil::Rien;
        }
        let avant = self.expose;
        self.expose += 1.0;
        if self.expose >= SECONDES_AU_SOLEIL {
            *self = Soleil { malade: true, ..Soleil::default() };
            AvisSoleil::Frappe
        } else if avant < SECONDES_AVIS && self.expose >= SECONDES_AVIS {
            AvisSoleil::Attention
        } else {
            AvisSoleil::Rien
        }
    }
}

/// Une traversée du désert : ce qui a été marché dans la journée.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Traversee {
    pub jour: i64,
    pub blocs: f32,
}

/// Au-delà, en une seconde, ce n'est plus un trajet (téléportation).
const PAS_MAX: f32 = 20.0;

impl Traversee {
    /// Une seconde de trajet ; rend vrai si la traversée vient d'être perdue par un coup de chaleur.
    pub fn seconde(&mut self, jour: i64, pas: f32, au_desert_de_jour: bool, coup_de_chaleur: bool) -> bool {
        if self.jour != jour {
            *self = Traversee { jour, blocs: 0.0 };
        }
        if coup_de_chaleur {
            let perdue = self.blocs >= 50.0;
            self.blocs = 0.0;
            return perdue;
        }
        if au_desert_de_jour && pas.is_finite() && (0.0..=PAS_MAX).contains(&pas) {
            self.blocs += pas;
        }
        false
    }
}

// ---------------------------------------------------------------- la fièvre des marais

/// Le crépuscule des moustiques, en tics du jour.
pub const CREPUSCULE: std::ops::Range<i64> = 11_000..14_500;
/// L'eau dormante compte jusqu'à tant de blocs.
pub const PORTEE_DES_MOUSTIQUES: i32 = 16;
/// Sous cette température, ils ne volent pas.
pub const T_MOUSTIQUES: f32 = 12.0;
/// Une lumière aussi forte sur soi : une torche ou un feu à trois blocs.
pub const LUMIERE_QUI_CHASSE: i32 = 11;
/// Le temps de s'éloigner entre l'avis et la première piqûre.
pub const SECONDES_DE_GRACE: i64 = 20;
const PIQURE: f32 = 0.02;
/// Une fièvre dure quatre jours, un jour sur deux.
pub const JOURS_DE_FIEVRE: f32 = 4.0;

/// L'eau d'un tel biome dort-elle ? Ni rivière, ni mer.
pub fn eau_dormante(biome: &str) -> bool {
    let c = court(biome);
    !(c.contains("river") || c.ends_with("ocean") || c.contains("beach") || c.contains("shore"))
}

/// Les moustiques vivent-ils sous ce climat et cet air ?
pub fn climat_a_moustiques(famille: Famille, t: f32) -> bool {
    !matches!(famille, Famille::Froide | Famille::Nether | Famille::End) && t >= T_MOUSTIQUES
}

/// La chance d'être piqué pendant une seconde près de l'eau.
pub fn chance_de_piqure(force: f32) -> f32 {
    (PIQURE * force).clamp(0.0, 1.0)
}

/// Le jour de fièvre (0 pour le premier), `None` une fois la fièvre passée.
pub fn jour_de_fievre(debut: i64, maintenant: i64, force: f32) -> Option<i64> {
    let ecoule = maintenant.saturating_sub(debut).max(0);
    (ecoule < (JOURS_DE_FIEVRE * force * JOUR as f32) as i64).then_some(ecoule / JOUR)
}

/// Un jour de fièvre sur deux monte l'accès ; l'autre laisse en paix.
pub fn acces_de_fievre(jour: i64) -> bool {
    jour % 2 == 0
}

/// Les maux de l'été ajoutés à ceux de la maladie de l'eau : insolation (sa force) et accès de fièvre.
pub fn alourdir(mut s: Symptomes, seconde: i64, insolation: Option<f32>, fievre: bool) -> Symptomes {
    if let Some(force) = insolation {
        s.nausee |= seconde.rem_euclid(40) < (6.0 * force) as i64;
        s.soif = s.soif.max(1.0) * (1.0 + force);
        s.sprint_interdit = true;
    }
    if fievre {
        s.fievre = s.fievre.max(0.9);
        s.lenteur = s.lenteur.max(1);
        s.soif = s.soif.max(1.3);
    }
    s
}

/// L'endroit où se fait la décoction : la jungle (voie A) ou la mangrove (voie B).
pub fn foret_a_ecorce(biome: &str) -> Option<bool> {
    let c = court(biome);
    if c.contains("mangrove") {
        Some(true)
    } else if c.contains("jungle") {
        Some(false)
    } else {
        None
    }
}

// ---------------------------------------------------------------- les mauvais rêves

/// La même chambre : un lit à moins de tant de blocs de celui d'hier.
pub const MEME_CHAMBRE: f32 = 8.0;
/// Minuit, en tics du jour.
pub const MINUIT: i64 = 18_000;

pub fn meme_chambre(a: [i32; 3], b: [i32; 3]) -> bool {
    super::lieux::distance(a, b) <= MEME_CHAMBRE && (a[1] - b[1]).abs() <= 4
}

/// La deuxième nuit au même endroit, un mauvais rêve vient une fois sur trois.
pub fn mauvais_reve(graine: u64, jour: i64, uuid: u128, force: f32) -> bool {
    hasard(graine ^ uuid as u64 ^ (uuid >> 64) as u64, jour, 0x7E7E).fraction() < force / 3.0
}

// ---------------------------------------------------------------- la sécheresse

/// Le ciel sous la sécheresse : la pluie et l'orage passent au large ; le reste ne change pas.
pub fn ciel_sec(m: MeteoJour) -> MeteoJour {
    if m.ciel.pleut() { MeteoJour { ciel: Ciel::Anticyclone, ..m } } else { m }
}

/// La pluie revenue, le jour où l'eau d'en dessous l'a rappelée.
pub fn ciel_de_pluie(m: MeteoJour) -> MeteoJour {
    if m.ciel.pleut() { m } else { MeteoJour { ciel: Ciel::Depression, ..m } }
}

/// L'eau n'irrigue plus qu'à tant de blocs, au lieu de quatre.
pub fn portee_de_l_irrigation(force: f32) -> i32 {
    if force >= 2.0 { 1 } else { 2 }
}

/// Cette eau est-elle trop loin de cette terre ?
pub fn eau_trop_loin(terre: [i32; 3], eau: [i32; 3], portee: i32) -> bool {
    (terre[0] - eau[0]).abs().max((terre[2] - eau[2]).abs()) > portee
}

/// La glace d'un biome froid fond pour le champ jusqu'à tant de blocs de lui.
pub const GLACE_PRES_DU_CHAMP: i32 = 8;

// ---------------------------------------------------------------- les mouches

/// Ce qui attire les mouches : les vivres frais, ni les réserves, ni le grain.
pub fn attire_les_mouches(id: &str) -> bool {
    use conservation::Famille::*;
    conservation::duree(id).is_some_and(|(f, _)| matches!(f, ViandeCrue | ViandeCuite | Lait | Fruit | Racine | Pain | Oeuf))
}

/// L'âge d'un aliment après un passage, mouches comprises : hors d'une pièce fraîche, il a vieilli deux
/// fois plus. `avant` et `apres` : son âge sans elles, à leur venue (`conservation::age_au_debut`) et maintenant.
pub fn age_avec_les_mouches(id: &str, avant: f32, apres: f32, t: f32, force: f32) -> f32 {
    if !t.is_finite() || t <= conservation::CAVE_MAX || !attire_les_mouches(id) {
        return apres;
    }
    conservation::age_lu(apres + (apres - avant).max(0.0) * force)
}

/// Une glacière : la glace d'un sommet posée chez soi, et le temps passé sous 8 °C.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glaciere {
    pub glaces: Vec<[i32; 3]>,
    /// Tics du calendrier passés au froid sans interruption.
    pub froid: i64,
    /// Dernier relevé.
    pub vu: Option<i64>,
}

pub const GLACES_DE_LA_GLACIERE: usize = 4;
pub const T_GLACIERE: f32 = conservation::REFRIGERATEUR_MAX;

impl Glaciere {
    /// Une glace de plus ; les quatre dernières posées font la glacière.
    pub fn poser(&mut self, pos: [i32; 3]) {
        self.glaces.retain(|p| *p != pos);
        self.glaces.push(pos);
        let trop = self.glaces.len().saturating_sub(GLACES_DE_LA_GLACIERE);
        self.glaces.drain(..trop);
    }

    /// Un relevé de la pièce : `t` est sa température, `None` si personne n'est là pour la suivre (le
    /// temps ne compte pas). Rend les jours pleins, ou `None` si le froid vient d'être perdu.
    pub fn relever(&mut self, maintenant: i64, t: Option<f32>) -> Option<u32> {
        let ecoule = self.vu.map_or(0, |v| maintenant.saturating_sub(v).clamp(0, JOUR));
        let suivie = self.vu.is_some();
        self.vu = t.map(|_| maintenant);
        match t {
            Some(t) if t <= T_GLACIERE => {
                if suivie {
                    self.froid = self.froid.saturating_add(ecoule);
                }
            }
            Some(_) => {
                let perdu = self.froid > JOUR / 24;
                self.froid = 0;
                if perdu {
                    return None;
                }
            }
            None => {}
        }
        Some((self.froid / JOUR) as u32)
    }
}

// ---------------------------------------------------------------- le mal du troupeau

/// Plus de tant de bêtes serrées, et l'une d'elles tombe malade.
pub const BETES_SEREINES: usize = 8;
/// Le même enclos : des bêtes à moins de tant de blocs les unes des autres.
pub const RAYON_DE_L_ENCLOS: f64 = 12.0;
pub const ENTRE_MALADES: i64 = 3 * JOUR;
pub const PORTEE_CONTAGION: f64 = 6.0;
/// Chaque voisine a une chance sur deux de l'attraper en un jour.
const CONTAGION_PAR_JOUR: f32 = 0.5;
/// Deux jours de soins la remettent.
pub const SOINS_POUR_GUERIR: u32 = 2;
/// Le sang neuf vient de plus loin que cela.
pub const SANG_NEUF: f32 = 1000.0;

/// La maladie d'une bête, en tics du calendrier.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MalDeBete {
    pub depuis: Option<i64>,
    /// Jours où elle a été nourrie depuis qu'elle est malade.
    pub soins: u32,
    /// Nourrie jusque-là : pas deux soins le même jour.
    pub soignee_jusqua: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Saine,
    Malade,
    /// Les soins ont suffi.
    Guerie,
    Morte,
}

impl MalDeBete {
    pub fn malade(&self) -> bool {
        self.depuis.is_some()
    }

    pub fn tomber(&mut self, maintenant: i64) {
        *self = MalDeBete { depuis: Some(maintenant), ..MalDeBete::default() };
    }

    /// Un repas donné à la main ou pris au râtelier : un soin par jour. Vrai s'il compte.
    pub fn soigner(&mut self, maintenant: i64) -> bool {
        if !self.malade() || maintenant < self.soignee_jusqua {
            return false;
        }
        self.soins += 1;
        self.soignee_jusqua = maintenant.saturating_add(JOUR);
        true
    }

    /// Le jour de maladie, 1 pour le premier.
    pub fn jour(&self, maintenant: i64) -> i64 {
        self.depuis.map_or(0, |d| maintenant.saturating_sub(d).max(0) / JOUR + 1)
    }

    pub fn sort(&self, maintenant: i64, force: f32) -> Sort {
        let Some(depuis) = self.depuis else { return Sort::Saine };
        // Le second soin la remet un jour plus tard, le temps d'agir.
        if self.soins >= SOINS_POUR_GUERIR && maintenant >= self.soignee_jusqua {
            return Sort::Guerie;
        }
        let limite = jours_avant_la_mort(force) * JOUR;
        if maintenant.saturating_sub(depuis) >= limite && self.soins < SOINS_POUR_GUERIR { Sort::Morte } else { Sort::Malade }
    }
}

/// Une bête sans soin meurt au cinquième jour (quatrième, puis troisième, aux rangs suivants).
pub fn jours_avant_la_mort(force: f32) -> i64 {
    if force >= 2.0 {
        3
    } else if force >= 1.5 {
        4
    } else {
        5
    }
}

/// La chance qu'une malade contamine une voisine en `tics` du calendrier.
pub fn chance_de_contagion(tics: i64, force: f32) -> f32 {
    (CONTAGION_PAR_JOUR * force * tics.clamp(0, JOUR) as f32 / JOUR as f32).clamp(0.0, 1.0)
}

/// Entre deux lignes d'une même sorte (malades, guéries, mortes), en tics de jeu : cinq minutes. Un enclos entier tombe
/// malade en une journée, bête après bête ; ce qui arrive entre-temps attend la ligne suivante.
pub const ENTRE_AVIS: i64 = 6_000;

/// Les nouvelles d'une sorte qui attendent d'être dites ensemble.
#[derive(Clone, Debug)]
pub struct Avis<T> {
    dernier: Option<i64>,
    attente: Vec<(i64, T)>,
}

impl<T> Default for Avis<T> {
    fn default() -> Avis<T> {
        Avis { dernier: None, attente: Vec::new() }
    }
}

impl<T> Avis<T> {
    /// Range les nouvelles et rend celles à dire maintenant : la première sans attendre, les suivantes par lot. Une
    /// nouvelle restée deux fois plus longtemps (la carte est partie) ne se dit plus.
    pub fn passer(&mut self, neuves: Vec<T>, maintenant: i64) -> Vec<T> {
        self.attente.retain(|(t, _)| (0..=2 * ENTRE_AVIS).contains(&(maintenant - t)));
        self.attente.extend(neuves.into_iter().map(|n| (maintenant, n)));
        if self.attente.is_empty() || self.dernier.is_some_and(|d| (0..ENTRE_AVIS).contains(&(maintenant - d))) {
            return Vec::new();
        }
        self.dernier = Some(maintenant);
        self.attente.drain(..).map(|(_, n)| n).collect()
    }
}

/// Est-ce le moment d'une nouvelle malade ?
pub fn nouvelle_malade(derniere: Option<i64>, maintenant: i64) -> bool {
    // Une date à venir (calendrier reculé) ne bloque pas le mal pour toujours.
    derniere.is_none_or(|d| d > maintenant || maintenant - d >= ENTRE_MALADES)
}

/// La plus grande paire (ou plus) de bêtes d'une même espèce.
pub fn meme_espece(especes: &[String]) -> u32 {
    especes.iter().map(|e| especes.iter().filter(|x| *x == e).count()).max().unwrap_or(0) as u32
}

// ---------------------------------------------------------------- les faveurs

/// « Les longues soirées » : de 18 h à la nuit, ou toute la journée si elle est doublée.
pub fn longue_soiree(horloge: f32, tic: i64, doublee: bool) -> bool {
    let jour = (0..13_000).contains(&tic);
    jour && (doublee || (horloge.is_finite() && horloge >= 18.0))
}

/// L'épuisement rendu après une seconde de course ou de minage : la moitié de ce qu'elle a coûté. Une
/// baisse veut dire que le jeu a pris un point de faim (il ôte 4). Borné à ce que l'effort coûte : une
/// blessure soignée au même moment garde son prix.
pub fn effort_rendu(avant: f32, apres: f32) -> f32 {
    let cout = if apres >= avant { apres - avant } else { apres + 4.0 - avant };
    if cout.is_finite() { cout.clamp(0.0, 1.0) / 2.0 } else { 0.0 }
}

/// « La moisson dorée » : ce qu'une récolte mûre donne de plus.
pub fn moisson_en_plus(doublee: bool) -> u32 {
    if doublee { 2 } else { 1 }
}

/// Le grain ou le légume d'une culture.
pub fn recolte_de(culture: &str) -> Option<&'static str> {
    Some(match culture {
        "minecraft:wheat" => "minecraft:wheat",
        "minecraft:carrots" => "minecraft:carrot",
        "minecraft:potatoes" => "minecraft:potato",
        "minecraft:beetroots" => "minecraft:beetroot",
        "realistic_survival:flax" => "realistic_survival:flax",
        "realistic_survival:barley" => "realistic_survival:barley",
        "realistic_survival:rye" => "realistic_survival:rye",
        _ => return None,
    })
}

/// « Les sources claires » : rivières et lacs rendent malade deux fois moins souvent ; doublée, l'eau
/// courante est pure. `faveur` : doublée ou non, `None` si elle ne court pas.
pub fn risque_de_l_eau(p: Provenance, risque: f32, faveur: Option<bool>) -> f32 {
    match (p, faveur) {
        (Provenance::Riviere, Some(true)) => 0.0,
        (Provenance::Riviere | Provenance::Lac, Some(_)) => risque / 2.0,
        _ => risque,
    }
}

/// « La belle étoile » doublée guérit d'un cran : un stade de la maladie.
pub const UN_CRAN: f32 = 25.0;

/// Un coup de hache attend la seconde de son joueur, pas davantage.
const ATTENTE_DE_L_ECORCE: i64 = 40;
/// Et un joueur n'en a jamais tant d'un coup : les siens ne prennent pas la place de ceux des autres.
const COUPS_PAR_JOUEUR: usize = 16;

/// Les bûches écorcées à vérifier : numéro d'entité du joueur, position, tic du jeu. Un coup que personne ne
/// relève (défi déjà conjuré, joueur mort ou parti) sort au bout de deux secondes.
#[derive(Clone, Debug, Default)]
pub struct Ecorces(Vec<(u32, [i32; 3], i64)>);

impl Ecorces {
    pub fn noter(&mut self, qui: u32, pos: [i32; 3], tic: i64) {
        self.purger(tic);
        let miens = self.0.iter().filter(|(j, _, _)| *j == qui);
        if miens.clone().count() < COUPS_PAR_JOUEUR && !miens.clone().any(|(_, p, _)| *p == pos) {
            self.0.push((qui, pos, tic));
        }
    }

    pub fn purger(&mut self, tic: i64) {
        self.0.retain(|(_, _, t)| (0..=ATTENTE_DE_L_ECORCE).contains(&tic.saturating_sub(*t)));
    }

    /// Retire et rend les coups de ce joueur.
    pub fn prendre(&mut self, qui: u32) -> Vec<[i32; 3]> {
        self.0.extract_if(.., |(j, _, _)| *j == qui).map(|(_, p, _)| p).collect()
    }
}

// ---------------------------------------------------------------- ce qui se garde

/// Le feu d'une pierre tombée : son centre et le tic du jeu où il s'éteint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeuDePierre {
    pub centre: [i32; 3],
    pub fin: i64,
}

/// Une glace bleue qui fond dans la rivière, celui qui l'a posée, et le tic du jeu où elle a fondu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fonte {
    pub pos: [i32; 3],
    pub joueur: u128,
    pub quand: i64,
}

/// Ce que l'été garde d'un joueur.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EteJoueur {
    pub soleil: Soleil,
    pub traversee: Traversee,
    /// Le début de sa fièvre des marais, en tics du calendrier.
    pub fievre: Option<i64>,
    /// Une décoction bue loin de la forêt coupe la fièvre jusque-là.
    pub fievre_coupee: i64,
    /// Le lit de sa dernière nuit, et le jour où il s'y est couché.
    pub chambre: Option<([i32; 3], i64)>,
    /// La nuit des pierres en cours pour lui, et combien sont déjà tombées.
    pub pierres: (i64, u32),
}

/// Ce que l'été garde du monde.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EteMonde {
    pub chaleur: Chaleur,
    /// Les mares asséchées, qui reviendront avec la fraîcheur.
    pub mares: Vec<[i32; 3]>,
    pub feux_de_pierre: Vec<FeuDePierre>,
    /// Éclats remis au portail en ruine.
    pub eclats: u32,
    /// Le Breeze de la chambre d'épreuve est vaincu.
    pub breeze: bool,
    pub feux: Feux,
    pub fontes: Vec<Fonte>,
    pub glaciere: Glaciere,
    /// La date de la dernière bête tombée malade d'elle-même.
    pub derniere_malade: Option<i64>,
    /// Le jour où l'eau d'en dessous a rappelé la pluie.
    pub pluie: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_coups_de_hache_oublies_ne_bouchent_pas_ceux_des_autres() {
        let mut e = Ecorces::default();
        // Cent coups d'un joueur que personne ne relève : son plafond, pas celui des autres.
        for x in 0..100 {
            e.noter(1, [x, 70, 0], 1_000);
        }
        e.noter(2, [0, 70, 0], 1_000);
        e.noter(2, [0, 70, 0], 1_001);
        assert_eq!(e.prendre(2), vec![[0, 70, 0]], "le même coup, dit deux fois");
        assert_eq!(e.prendre(2), Vec::<[i32; 3]>::new());
        assert_eq!(e.0.len(), COUPS_PAR_JOUEUR);
        e.purger(1_040);
        assert_eq!(e.0.len(), COUPS_PAR_JOUEUR);
        e.purger(1_041);
        assert!(e.0.is_empty());
        // Le temps du jeu recule (un autre monde) : rien ne reste.
        e.noter(1, [0; 3], 9_000);
        e.purger(10);
        assert!(e.0.is_empty());
    }

    #[test]
    fn la_canicule_monte_et_redescend_en_deux_jours() {
        let mut c = Chaleur::default();
        assert_eq!(c.ecart_a(5 * JOUR), 0.0);
        c.commencer(10 * JOUR, 1.0);
        assert_eq!(c.ecart_a(10 * JOUR), 0.0);
        assert!((c.ecart_a(11 * JOUR) - 5.0).abs() < 1e-3);
        assert!((c.ecart_a(12 * JOUR) - 10.0).abs() < 1e-3 && (c.ecart_a(20 * JOUR) - 10.0).abs() < 1e-3);
        // Déjà commencée, elle ne repart pas de zéro.
        c.commencer(20 * JOUR, 1.0);
        assert!((c.ecart_a(20 * JOUR) - 10.0).abs() < 1e-3);
        c.lever(20 * JOUR);
        assert!((c.ecart_a(21 * JOUR) - 5.0).abs() < 1e-3);
        c.lever(21 * JOUR);
        assert!(c.fin == Some(20 * JOUR), "levée une seule fois");
        c.lever(22 * JOUR);
        assert_eq!(c, Chaleur::default(), "redescendue, elle s'oublie");
        // Levée en pleine montée, elle repart de là où elle en était ; et reprise de même.
        c.commencer(0, 1.0);
        c.lever(JOUR);
        assert!((c.ecart_a(JOUR) - 5.0).abs() < 1e-3 && (c.ecart_a(JOUR + JOUR / 2) - 2.5).abs() < 1e-3);
        c.commencer(JOUR + JOUR / 2, 1.0);
        assert!((c.ecart_a(JOUR + JOUR / 2) - 2.5).abs() < 1e-2);
        // Les rangs, bornés ; un écart lu d'une sauvegarde abîmée ne chauffe rien.
        let mut dur = Chaleur::default();
        dur.commencer(0, 2.0);
        assert_eq!(dur.ecart_a(3 * JOUR), CANICULE_MAX);
        assert_eq!(Chaleur { ecart: f32::NAN, ..dur }.ecart_a(3 * JOUR), 0.0);
        assert!(asseche_les_mares(1.0, 14.0) && !asseche_les_mares(0.5, 14.0) && !asseche_les_mares(1.0, 8.0));
    }

    #[test]
    fn une_mare_proche_se_trouve_en_moins_de_trois_minutes() {
        use std::collections::HashSet;
        // Un tour entier prend 151 secondes ; pris en route, deux tours suffisent toujours.
        for (debut, duree, centre) in [(0, 151, [0, 0]), (1_234_567, 302, [-301, 77])] {
            let vues: HashSet<(i32, i32)> = (debut..debut + duree).flat_map(|s| colonnes_des_mares(s, centre)).collect();
            for dx in (-45..45).step_by(3) {
                for dz in (-45..45).step_by(5) {
                    let mare = (0..4).map(|k| (centre[0] + dx + k % 2, centre[1] + dz + k / 2));
                    assert!(mare.into_iter().any(|c| vues.contains(&c)), "mare en {dx} {dz}");
                }
            }
            assert!(vues.iter().all(|c| (c.0 - centre[0]).abs() <= 50 && (c.1 - centre[1]).abs() <= 50));
        }
        // Un filet d'eau d'un bloc finit par se voir aussi.
        let vues: HashSet<(i32, i32)> = (0..604).flat_map(|s| colonnes_des_mares(s, [0, 0])).collect();
        assert!((-40..40).all(|x| vues.contains(&(x, 7))));
        assert_eq!(colonnes_des_mares(-5, [0, 0]).count(), COLONNES_PAR_SECONDE);
    }

    #[test]
    fn la_canicule_chauffe_tout_l_air_du_dehors_et_pas_la_cave() {
        use crate::domaine::climat::{Environnement, ambiante, aube};
        use crate::domaine::reglages::Reglages;
        let r = Reglages::default();
        let d = crate::domaine::saisons::date(42, 0.5, 28);
        let (sans, avec) = (MeteoJour::default(), MeteoJour { carte: CANICULE, ..MeteoJour::default() });
        for (biome, t) in [("minecraft:plains", 0.8), ("minecraft:jungle", 0.95), ("minecraft:snowy_plains", 0.0)] {
            let env = Environnement::du_biome_regle(biome, t, 0.4, &r);
            assert!((ambiante(&env, &d, &avec, &r) - ambiante(&env, &d, &sans, &r) - CANICULE).abs() < 1e-3, "{biome}");
            assert!((aube(&env, &d, &avec, &r) - aube(&env, &d, &sans, &r) - CANICULE).abs() < 1e-3, "{biome}, la nuit");
        }
        // Le cahier : 39 °C en plaine l'après-midi.
        let apres_midi = Environnement { heure: 14.0, ..Environnement::du_biome_regle("minecraft:plains", 0.8, 0.4, &r) };
        assert!((36.0..42.0).contains(&ambiante(&apres_midi, &d, &avec, &r)), "{}", ambiante(&apres_midi, &d, &avec, &r));
        let cave = Environnement { profondeur: 1.0, sous_terre: true, ciel_visible: false, ..apres_midi };
        assert_eq!(ambiante(&cave, &d, &avec, &r), ambiante(&cave, &d, &sans, &r));
        // Sans le module Météo, les cartes agissent encore.
        let mut coupe = r.clone();
        coupe.modules.meteo = false;
        let env = Environnement::du_biome_regle("minecraft:plains", 0.8, 0.4, &coupe);
        assert!((ambiante(&env, &d, &avec, &coupe) - ambiante(&env, &d, &sans, &coupe) - CANICULE).abs() < 1e-3);
    }

    #[test]
    fn le_feu_des_pierres_se_coupe() {
        use crate::domaine::reglages::Reglages;
        assert!(Reglages::default().cartes_feu_des_meteores);
        let (r, refus) = Reglages::depuis_texte("[cartes]\nfeu_des_meteores = false\n");
        assert!(refus.is_empty() && !r.cartes_feu_des_meteores, "{refus:?}");
    }

    #[test]
    fn les_vents_soufflent_presque_chaque_midi() {
        let (mut une, mut deux) = (0, 0);
        for j in 0..2000 {
            let t = tempetes_du_midi(42, j, 0.3, 0.6, 1.0);
            une += t.iter().any(|t| t.debut < 0.45) as u32;
            deux += t.iter().any(|t| t.debut >= 0.45) as u32;
            for t in &t {
                assert!((90.0..=150.0).contains(&t.pic) && t.debut >= 0.3 && t.fin <= 0.6 + 1e-4 && t.fin > t.debut, "{t:?}");
            }
            assert!(t.windows(2).all(|p| p[0].fin <= p[1].debut + 1e-4), "elles ne se chevauchent pas");
        }
        assert!((1860..1940).contains(&une) && (1130..1270).contains(&deux), "{une} {deux}");
        assert_eq!(tempetes_du_midi(1, 2, 0.3, 0.6, 1.0), tempetes_du_midi(1, 2, 0.3, 0.6, 1.0));
        assert!(tempetes_du_midi(1, 2, 0.6, 0.3, 1.0).is_empty() && tempetes_du_midi(1, 2, f32::NAN, 0.3, 1.0).is_empty());
        assert!((0..200).all(|j| tempetes_du_midi(5, j, 0.3, 0.6, 2.0).iter().all(|t| t.pic <= TEMPETE_MAX_KMH)));
        // Celle qui compte : en cours, puis la suivante, puis la dernière passée.
        let t = |d, f| Tempete { pic: 100.0, debut: d, fin: f };
        let l = [t(0.3, 0.4), t(0.5, 0.6)];
        assert_eq!(tempete_du_moment(&l, 0.1), Some(l[0]));
        assert_eq!(tempete_du_moment(&l, 0.45), Some(l[1]));
        assert_eq!(tempete_du_moment(&l, 0.9), Some(l[1]));
        assert_eq!(tempete_du_moment(&[], 0.5), None);
    }

    #[test]
    fn l_heure_se_retrouve_dans_le_jour() {
        // L'horloge du mod un jour d'été : lever vers 4 h, avance plus vite la nuit.
        let ciel = crate::domaine::jour::CielDuJour::du_jeu();
        let lue = |f: f32| ciel.heure_horloge((f * 24_000.0) as i64);
        for h in [11.0, 18.0, 7.0, 23.0] {
            assert!((lue(fraction_a(h, &lue)) - h).abs() < 0.02, "{h}");
        }
        assert!(fraction_a(11.0, &lue) < fraction_a(18.0, &lue));
    }

    #[test]
    fn une_colline_domine_ses_alentours() {
        let n = couronne(0, 0).len();
        let bas = vec![Some(70); n];
        assert!(au_sommet_d_une_colline(80, &bas, 63));
        assert!(!au_sommet_d_une_colline(70, &bas, 63), "une plaine");
        assert!(!au_sommet_d_une_colline(68, &vec![Some(55); n], 63), "trop bas sur la mer");
        let mut mur = bas.clone();
        mur[0] = Some(95);
        assert!(!au_sommet_d_une_colline(80, &mur, 63), "plus haut à côté");
        assert!(!au_sommet_d_une_colline(80, &vec![None; n], 63), "rien de lu");
        // Trois collines, le même jour.
        let mut f = Feux::default();
        assert!(f.allumer(3, [0, 80, 0]) && !f.allumer(3, [10, 80, 0]) && !f.allumer(3, [299, 80, 0]) && f.allumer(3, [300, 80, 0]));
        assert_eq!(f.collines.len(), 2);
        assert!(f.allumer(4, [0, 80, 0]) && f.collines.len() == 1, "un autre jour repart de zéro");
    }

    #[test]
    fn les_pierres_tombent_une_nuit_sur_trois() {
        let nuits: Vec<i64> = (10..22).filter(|j| nuit_des_pierres(*j, 12)).collect();
        assert_eq!(nuits, [12, 15, 18, 21]);
        assert_eq!([1.0, 1.5, 2.0].map(pierres_par_joueur), [3, 5, 6]);
        assert_eq!(pierres_dues(12_000, 3), 0);
        assert_eq!(pierres_dues(13_500, 3), 1);
        assert_eq!(pierres_dues(18_000, 3), 2);
        assert_eq!(pierres_dues(23_900, 3), 3);
        assert!((0..24_000).step_by(100).all(|t| pierres_dues(t, 5) <= 5));
    }

    #[test]
    fn une_pierre_ne_creuse_que_la_nature() {
        for b in ["minecraft:grass_block", "minecraft:sand", "minecraft:stone", "minecraft:snow_block"] {
            assert!(terrain_naturel(b) && !trace_d_une_maison(b), "{b}");
        }
        for b in ["minecraft:oak_leaves", "minecraft:oak_log", "minecraft:snow", "minecraft:short_grass"] {
            assert!(vegetation(b) && !terrain_naturel(b) && !trace_d_une_maison(b), "{b}");
        }
        for b in [
            "minecraft:oak_planks", "minecraft:cobblestone", "minecraft:stone_bricks", "minecraft:glass", "minecraft:torch",
            "minecraft:farmland", "minecraft:dirt_path", "minecraft:oak_fence", "minecraft:white_bed", "minecraft:stripped_oak_log",
            "minecraft:wheat", "minecraft:hay_block", "realistic_survival:cask", "minecraft:white_wool",
        ] {
            assert!(trace_d_une_maison(b) && !terrain_naturel(b), "{b}");
        }
        for b in ["minecraft:water", "minecraft:air", "minecraft:iron_ore", "minecraft:kelp", "realistic_survival:meteorite"] {
            assert!(!trace_d_une_maison(b), "{b}");
        }
        let c = cratere();
        assert!(c.len() < 40 && c.contains(&[0, 0, 0]) && c.contains(&[0, -1, 0]) && !c.contains(&[0, FOND_DU_CRATERE, 0]));
        for g in 0..50 {
            let f = flammes(g);
            assert!((4..=6).contains(&f.len()));
            assert!(f.iter().all(|(x, z)| !c.contains(&[*x, 0, *z])), "le feu prend au bord, pas dans le trou");
            let uniques: std::collections::HashSet<_> = f.iter().collect();
            assert_eq!(uniques.len(), f.len());
        }
        let centre = [100, 70, 100];
        assert!(feu_permis(centre, [108, 75, 95], 100, 50));
        assert!(!feu_permis(centre, [111, 70, 100], 100, 50), "trop loin");
        assert!(!feu_permis(centre, [101, 70, 100], 100, 100), "trop tard");
    }

    #[test]
    fn trois_minutes_de_soleil_tete_nue() {
        let mut s = Soleil::default();
        let avis: Vec<AvisSoleil> = (0..180).map(|_| s.seconde(true, false, 1.0)).collect();
        assert_eq!(avis.iter().filter(|a| **a == AvisSoleil::Attention).count(), 1);
        assert_eq!(avis[119], AvisSoleil::Attention);
        assert_eq!(avis[179], AvisSoleil::Frappe);
        assert!(s.malade);
        // Cinq minutes d'ombre ne suffisent pas sans boire ; le mod le dit une fois.
        let avis: Vec<AvisSoleil> = (0..400).map(|_| s.seconde(false, true, 1.0)).collect();
        assert_eq!(avis.iter().filter(|a| **a == AvisSoleil::Boire).count(), 1);
        s.bu = true;
        assert_eq!(s.seconde(false, true, 1.0), AvisSoleil::Remis);
        assert_eq!(s, Soleil::default());
        // L'ombre défait l'exposition ; au soleil, l'ombre comptée attend.
        let mut s = Soleil { expose: 100.0, ..Soleil::default() };
        for _ in 0..150 {
            s.seconde(false, true, 1.0);
        }
        assert_eq!(s.expose, 0.0);
        let mut s = Soleil { malade: true, bu: true, ombre: 299.0, expose: 0.0 };
        assert_eq!(s.seconde(false, false, 1.0), AvisSoleil::Rien);
        assert_eq!(s.seconde(false, true, 1.0), AvisSoleil::Remis);
        assert!(soleil_dangereux(12.0, 25.0) && !soleil_dangereux(16.0, 30.0) && !soleil_dangereux(12.0, 24.0));
    }

    #[test]
    fn la_traversee_se_fait_en_un_jour_sans_coup_de_chaleur() {
        let mut t = Traversee::default();
        for _ in 0..200 {
            assert!(!t.seconde(5, 4.3, true, false));
        }
        assert!((t.blocs - 860.0).abs() < 1.0);
        assert!(!t.seconde(5, 500.0, true, false) && t.blocs < 861.0, "une téléportation ne compte pas");
        assert!(t.seconde(5, 4.0, true, true), "le coup de chaleur la perd, et se dit");
        assert!(!t.seconde(5, 4.0, true, true), "une fois");
        t.seconde(5, 4.0, true, false);
        t.seconde(6, 4.0, true, false);
        assert_eq!(t.blocs, 4.0, "un autre jour repart de zéro");
        t.seconde(6, 4.0, false, false);
        assert_eq!(t.blocs, 4.0, "hors du désert");
    }

    #[test]
    fn la_fievre_vient_un_jour_sur_deux() {
        let jours: Vec<Option<i64>> = (0..5).map(|j| jour_de_fievre(1000, 1000 + j * JOUR, 1.0)).collect();
        assert_eq!(jours, [Some(0), Some(1), Some(2), Some(3), None]);
        assert_eq!((0..4).filter(|j| acces_de_fievre(*j)).count(), 2);
        assert_eq!(jour_de_fievre(0, 5 * JOUR, 1.5), Some(5));
        assert!(eau_dormante("minecraft:swamp") && eau_dormante("minecraft:plains"));
        assert!(!eau_dormante("minecraft:river") && !eau_dormante("minecraft:deep_ocean") && !eau_dormante("minecraft:beach"));
        assert!(!climat_a_moustiques(Famille::Froide, 20.0) && !climat_a_moustiques(Famille::Temperee, 8.0));
        assert_eq!(foret_a_ecorce("minecraft:mangrove_swamp"), Some(true));
        assert_eq!(foret_a_ecorce("minecraft:bamboo_jungle"), Some(false));
        assert_eq!(foret_a_ecorce("minecraft:forest"), None);
    }

    #[test]
    fn les_maux_de_l_ete_s_ajoutent_a_la_maladie() {
        let sain = Symptomes { soif: 1.0, ..Symptomes::default() };
        assert_eq!(alourdir(sain, 0, None, false), sain);
        let i = alourdir(sain, 0, Some(1.0), false);
        assert!(i.nausee && i.sprint_interdit && i.soif == 2.0);
        assert!(!alourdir(sain, 20, Some(1.0), false).nausee, "par vagues");
        let f = alourdir(sain, 0, None, true);
        assert!(f.lenteur == 1 && f.fievre > 0.0 && !f.sprint_interdit);
        let malade = Symptomes { soif: 3.0, lenteur: 2, fievre: 1.5, ..Symptomes::default() };
        let f = alourdir(malade, 0, None, true);
        assert_eq!((f.soif, f.lenteur, f.fievre), (3.0, 2, 1.5), "le plus grave reste");
    }

    #[test]
    fn un_mauvais_reve_sur_trois_nuits() {
        let n = (0..3000).filter(|j| mauvais_reve(9, *j, 77, 1.0)).count();
        assert!((900..1100).contains(&n), "{n}");
        let n = (0..3000).filter(|j| mauvais_reve(9, *j, 77, 2.0)).count();
        assert!((1900..2100).contains(&n), "{n}");
        assert!(meme_chambre([0, 64, 0], [5, 64, 5]) && !meme_chambre([0, 64, 0], [20, 64, 0]) && !meme_chambre([0, 64, 0], [0, 80, 0]));
    }

    #[test]
    fn la_secheresse_retient_la_pluie_et_l_eau() {
        let orage = MeteoJour { ciel: Ciel::Orage, vague: 6.0, ..MeteoJour::default() };
        assert_eq!(ciel_sec(orage), MeteoJour { ciel: Ciel::Anticyclone, ..orage });
        let brume = MeteoJour { ciel: Ciel::Brouillard, ..MeteoJour::default() };
        assert_eq!(ciel_sec(brume), brume);
        assert!(ciel_de_pluie(MeteoJour::default()).ciel.pleut() && ciel_de_pluie(orage) == orage);
        let terre = [0, 64, 0];
        assert!(!eau_trop_loin(terre, [2, 64, -2], portee_de_l_irrigation(1.0)));
        assert!(eau_trop_loin(terre, [3, 64, 0], portee_de_l_irrigation(1.0)));
        assert!(eau_trop_loin(terre, [2, 64, 0], portee_de_l_irrigation(2.0)));
    }

    #[test]
    fn le_froid_qui_reveille_avant_minuit_chasse_le_reve() {
        assert!(reve_retenu(MINUIT, None) && reve_retenu(MINUIT, Some(MINUIT + 1_000)));
        assert!(!reve_retenu(MINUIT, Some(MINUIT - 2_000)), "réveil par le froid à 22 h");
    }

    #[test]
    fn une_mare_batie_ne_revient_pas() {
        // Un creux de deux cases dans l'herbe, au soleil.
        let mare = [[0, 63, 0], [1, 63, 0]];
        let essai = |blocs: &[([i32; 3], &str)], toit: i32| {
            let nom = |p: [i32; 3]| {
                let pose = blocs.iter().find(|(q, _)| *q == p).map(|(_, n)| *n);
                Some(pose.unwrap_or(if mare.contains(&p) || p[1] > 63 { "minecraft:air" } else { "minecraft:grass_block" }).to_string())
            };
            mare_intacte(&mare, &mut { nom }, &mut |_, _| Some(toit))
        };
        assert_eq!(essai(&[], 63), Some(true));
        assert_eq!(essai(&[([1, 63, 0], "minecraft:torch")], 63), Some(false), "une torche dedans");
        assert_eq!(essai(&[([0, 62, 0], "minecraft:oak_planks")], 63), Some(false), "un plancher au fond");
        assert_eq!(essai(&[([2, 63, 0], "minecraft:chest")], 63), Some(false), "un coffre au bord");
        // Une pièce bâtie autour sans toucher au creux : le toit suffit, de verre ou de terre.
        for toit in ["minecraft:glass", "minecraft:dirt"] {
            assert_eq!(essai(&[([0, 67, 0], toit), ([1, 67, 0], toit)], 68), Some(false), "{toit}");
        }
        assert_eq!(essai(&[([0, 64, 0], "minecraft:snow"), ([1, 64, 0], "minecraft:snow")], 65), Some(true), "la neige");
        assert_eq!(mare_intacte(&mare, &mut |_| None, &mut |_, _| Some(63)), None, "un chunk parti");
    }

    #[test]
    fn les_mares_se_separent() {
        let m = mares_distinctes(&[[0, 60, 0], [9, 60, 9], [1, 60, 0], [1, 59, 0]]);
        assert_eq!(m.iter().map(Vec::len).collect::<Vec<_>>(), [3, 1]);
        assert!(mares_distinctes(&[]).is_empty());
    }

    #[test]
    fn les_mouches_doublent_la_perte_des_vivres_frais() {
        assert_eq!(age_avec_les_mouches("minecraft:beef", 1.0, 1.5, 20.0, 1.0), 2.0);
        assert_eq!(age_avec_les_mouches("minecraft:beef", 1.0, 1.5, 12.0, 1.0), 1.5, "à la cave");
        assert_eq!(age_avec_les_mouches("minecraft:beef", 1.0, 1.5, f32::NAN, 1.0), 1.5);
        assert_eq!(age_avec_les_mouches("realistic_survival:salted_meat", 1.0, 1.5, 20.0, 1.0), 1.5, "salée");
        assert_eq!(age_avec_les_mouches("minecraft:wheat", 1.0, 1.5, 20.0, 1.0), 1.5, "du grain");
    }

    #[test]
    fn les_mouches_ne_comptent_pas_le_temps_d_avant_elles() {
        use conservation::{Lieu, Vieilli, age_au_debut, vieillir};
        let (id, lieu) = ("minecraft:carrot", Lieu::conteneur(20.0));
        // Un coffre fermé douze jours, ouvert `depuis` jours après le début de la carte.
        let age = |depuis: i64| {
            let (vu, maintenant) = (JOUR, 13 * JOUR);
            let apres = vieillir(id, Vieilli::FRAIS, maintenant - vu, lieu).unwrap().age;
            let au_debut = age_au_debut(id, Vieilli::FRAIS, vu, maintenant, maintenant - depuis * JOUR, lieu);
            (apres, age_avec_les_mouches(id, au_debut, apres, 20.0, 1.0))
        };
        let (seul, premier_jour) = age(0);
        assert_eq!(premier_jour, seul, "la carte vient de commencer");
        let par_jour = seul / 12.0;
        assert!((age(3).1 - (seul + 3.0 * par_jour)).abs() < 1e-3);
        // Commencée avant la dernière ouverture : tout l'écart double.
        assert!((age(20).1 - 2.0 * seul).abs() < 1e-3);
    }

    #[test]
    fn une_glaciere_tient_deux_jours() {
        let mut g = Glaciere::default();
        for x in 0..6 {
            g.poser([x, 60, 0]);
        }
        g.poser([5, 60, 0]);
        assert_eq!(g.glaces, [[2, 60, 0], [3, 60, 0], [4, 60, 0], [5, 60, 0]]);
        assert_eq!(g.relever(0, Some(5.0)), Some(0));
        assert_eq!(g.relever(JOUR, Some(5.0)), Some(1));
        // Personne pour la suivre : le temps s'arrête, sans rien perdre.
        assert_eq!(g.relever(2 * JOUR, None), Some(1));
        assert_eq!(g.relever(4 * JOUR, Some(5.0)), Some(1));
        assert_eq!(g.relever(5 * JOUR, Some(8.0)), Some(2));
        // La pièce se réchauffe : tout est à refaire, et cela se dit une fois.
        assert_eq!(g.relever(5 * JOUR + 200, Some(12.0)), None);
        assert_eq!(g.relever(5 * JOUR + 400, Some(12.0)), Some(0));
    }

    #[test]
    fn une_bete_malade_meurt_sans_soin_et_guerit_soignee() {
        let mut m = MalDeBete::default();
        assert_eq!(m.sort(0, 1.0), Sort::Saine);
        assert!(!m.soigner(0), "une bête saine ne se soigne pas");
        m.tomber(0);
        assert_eq!((m.jour(0), m.jour(3 * JOUR)), (1, 4));
        assert_eq!(m.sort(5 * JOUR - 1, 1.0), Sort::Malade);
        assert_eq!(m.sort(5 * JOUR, 1.0), Sort::Morte);
        assert_eq!(m.sort(3 * JOUR, 2.0), Sort::Morte);
        assert!(m.soigner(JOUR) && !m.soigner(JOUR + 100) && m.soigner(2 * JOUR));
        assert_eq!(m.sort(2 * JOUR + 10, 1.0), Sort::Malade);
        assert_eq!(m.sort(3 * JOUR, 1.0), Sort::Guerie);
        // Un seul soin ne suffit pas.
        let mut m = MalDeBete::default();
        m.tomber(0);
        m.soigner(0);
        assert_eq!(m.sort(5 * JOUR, 1.0), Sort::Morte);
        assert!(nouvelle_malade(None, 0) && !nouvelle_malade(Some(0), JOUR) && nouvelle_malade(Some(0), 3 * JOUR) && nouvelle_malade(Some(9), 0));
        assert!((chance_de_contagion(JOUR, 1.0) - 0.5).abs() < 1e-6 && chance_de_contagion(-5, 1.0) == 0.0);
        let e = |l: &[&str]| meme_espece(&l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!((e(&["a", "b"]), e(&["a", "b", "a"]), e(&[])), (1, 2, 0));
    }

    #[test]
    fn les_nouvelles_du_troupeau_se_disent_par_lot() {
        let mut a = Avis::default();
        assert_eq!(a.passer(vec![1], 1_000), [1], "la première se dit aussitôt");
        assert!(a.passer(vec![2], 1_200).is_empty() && a.passer(vec![3, 4], 3_000).is_empty());
        assert!(a.passer(vec![], 6_999).is_empty());
        assert_eq!(a.passer(vec![], 7_000), [2, 3, 4], "les suivantes ensemble");
        assert!(a.passer(vec![], 14_000).is_empty(), "rien de neuf, rien à dire");
        // La carte s'en va puis revient : une vieille nouvelle ne se dit plus.
        a.passer(vec![5], 14_100);
        a.passer(vec![6], 14_200);
        assert!(a.passer(vec![], 14_200 + 3 * ENTRE_AVIS).is_empty());
    }

    #[test]
    fn les_faveurs_de_l_ete() {
        assert!(longue_soiree(19.0, 10_000, false) && !longue_soiree(12.0, 6_000, false) && longue_soiree(12.0, 6_000, true));
        assert!(!longue_soiree(23.0, 15_000, true), "la nuit ne compte pas");
        assert!((effort_rendu(1.0, 1.6) - 0.3).abs() < 1e-6);
        assert!((effort_rendu(3.8, 0.2) - 0.2).abs() < 1e-5, "un point de faim est parti");
        assert_eq!(effort_rendu(0.0, 6.0), 0.5, "borné");
        assert_eq!(effort_rendu(f32::NAN, 1.0), 0.0);
        assert_eq!((moisson_en_plus(false), moisson_en_plus(true)), (1, 2));
        assert_eq!(recolte_de("minecraft:potatoes"), Some("minecraft:potato"));
        assert_eq!(recolte_de("minecraft:pumpkin"), None);
        assert_eq!(risque_de_l_eau(Provenance::Lac, 0.3, None), 0.3);
        assert_eq!(risque_de_l_eau(Provenance::Lac, 0.3, Some(true)), 0.15);
        assert_eq!(risque_de_l_eau(Provenance::Riviere, 0.2, Some(false)), 0.1);
        assert_eq!(risque_de_l_eau(Provenance::Riviere, 0.2, Some(true)), 0.0);
        assert_eq!(risque_de_l_eau(Provenance::Marais, 0.6, Some(true)), 0.6);
    }
}
