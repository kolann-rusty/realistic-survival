//! L'onglet « Cartes » du carnet (lot « cartes ») : les cartes de la saison en vignettes, puis, pour
//! celle qu'on choisit, son effet et sa parade, son défi et ses deux voies, ou l'album des 50 cartes.
//! Tout vient de l'état envoyé par le serveur (`jeu::cartes::vue_client`) ; rien ne se décide ici.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use mod_api::{ClientHost, DrawContext, GuiDraw, Identifier};

use super::carnet::{LIGNE_L, PAGE_L};
use super::dessin::{self, creux, rect, texte};
use super::glyphes as g;
use super::places::{self, dans};
use crate::domaine::cartes::{self as regles, CARTES, CarteVue, Collection, Genre, Rang, VueCartes, Voie};
use crate::domaine::lieux::{But, DIRECTIONS};
use crate::domaine::retour::duree_en_mots;
use crate::jeu::langue::{self, Langue};
use crate::jeu::{cartes, etat, lieux};

/// L'or d'une carte conjurée.
const OR: u32 = 0xE8C35A;
const GRIS: u32 = 0x9AA3AB;
/// Les images des cartes (`outils/contenu.py`), en pixels.
const IMAGE: [i32; 2] = [240, 160];

/// Ce que montre le bas de la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vue {
    Effet,
    Defi,
    Album,
    /// L'image de la carte en grand : un second clic sur sa vignette.
    Image,
}

impl Vue {
    /// Les boutons de la page.
    const BOUTONS: [Vue; 3] = [Vue::Effet, Vue::Defi, Vue::Album];

    fn depuis(i: u8) -> Vue {
        [Vue::Effet, Vue::Defi, Vue::Album, Vue::Image][usize::from(i.min(3))]
    }

    fn cle(self) -> &'static str {
        match self {
            Vue::Effet | Vue::Image => "cartes_vue_effet",
            Vue::Defi => "cartes_vue_defi",
            Vue::Album => "cartes_vue_album",
        }
    }
}

static CHOISIE: AtomicU8 = AtomicU8::new(0);
static VUE: AtomicU8 = AtomicU8::new(0);
/// Première ligne montrée d'un texte plus haut que la page.
static DEFILE: AtomicU32 = AtomicU32::new(0);

// ---------------------------------------------------------------- places (pures)

/// Les vignettes des `n` cartes exposées, sous le titre : trois grandes, ou deux rangées de quatre.
pub fn vignettes(n: usize, page: [f32; 4]) -> Vec<[f32; 4]> {
    let (x, y) = (page[0] + 7.0, page[1] + 18.0);
    if n <= 3 {
        return (0..n).map(|k| [x + k as f32 * 45.5, y, 42.0, 28.0]).collect();
    }
    (0..n.min(8)).map(|k| [x + (k % 4) as f32 * 34.0, y + (k / 4) as f32 * 23.0, 31.0, 21.0]).collect()
}

/// L'ordonnée sous les vignettes ; l'album prend toute la page.
fn sous_les_vignettes(n: usize, vue: Vue, page: [f32; 4]) -> f32 {
    if vue == Vue::Album || n == 0 {
        return page[1] + 18.0;
    }
    vignettes(n, page).iter().map(|v| v[1] + v[3]).fold(0.0, f32::max) + 3.0
}

/// Les trois boutons de vue, sous les vignettes.
pub fn boutons(n: usize, vue: Vue, page: [f32; 4]) -> [[f32; 4]; 3] {
    let y = sous_les_vignettes(n, vue, page);
    [0.0, 1.0, 2.0].map(|k| [page[0] + 7.0 + k * 45.0, y, 43.0, 12.0])
}

/// Les 50 cases de l'album : sept par rangée, dans l'ordre de la table.
pub fn cases_de_l_album(n: usize, page: [f32; 4]) -> Vec<[f32; 4]> {
    let y = boutons(n, Vue::Album, page)[0][1] + 15.0;
    (0..CARTES.len()).map(|k| [page[0] + 7.0 + (k % 7) as f32 * 19.2, y + (k / 7) as f32 * 13.0, 18.0, 12.0]).collect()
}

/// La zone du texte, sous les boutons.
fn zone(n: usize, vue: Vue, page: [f32; 4]) -> [f32; 4] {
    let y = boutons(n, vue, page)[0][1] + 15.0;
    [page[0] + 8.0, y, LIGNE_L, page[1] + page[3] - 5.0 - y]
}

const LIGNE_H: f32 = 10.0;

// ---------------------------------------------------------------- gestes

fn page_a(ix: f32, iy: f32) -> [f32; 4] {
    super::carnet::page(ix, iy)
}

fn vue() -> Vue {
    Vue::depuis(VUE.load(Ordering::Relaxed))
}

fn montrer_vue(v: Vue) {
    VUE.store(v as u8, Ordering::Relaxed);
    DEFILE.store(0, Ordering::Relaxed);
}

fn choisie(n: usize) -> usize {
    usize::from(CHOISIE.load(Ordering::Relaxed)).min(n.saturating_sub(1))
}

/// Un clic gauche sur la page, l'onglet ouvert.
pub fn clic(ix: f32, iy: f32, souris: [f32; 2]) {
    let page = page_a(ix, iy);
    let c = cartes::vue_client();
    let (n, v) = (c.0.cartes.len(), vue());
    if let Some(k) = boutons(n, v, page).iter().position(|b| dans(*b, souris)) {
        montrer_vue(Vue::BOUTONS[k]);
        return;
    }
    if v == Vue::Album {
        return;
    }
    if let Some(k) = vignettes(n, page).iter().position(|b| dans(*b, souris)) {
        let deja = k == choisie(n);
        CHOISIE.store(k as u8, Ordering::Relaxed);
        montrer_vue(match (deja, v) {
            (true, Vue::Image) => Vue::Effet,
            (true, _) => Vue::Image,
            (false, v) => v,
        });
    }
}

/// La molette fait défiler le texte de la page ; vrai si elle s'arrête là.
pub fn molette(ix: f32, iy: f32, souris: [f32; 2], crans: f64) -> bool {
    if !dans(page_a(ix, iy), souris) {
        return false;
    }
    let l = DEFILE.load(Ordering::Relaxed);
    // La borne basse se cale au dessin, qui connaît la hauteur du texte.
    DEFILE.store(if crans > 0.0 { l.saturating_sub(1) } else { l.saturating_add(1) }, Ordering::Relaxed);
    true
}

/// Le joueur quitte le monde.
pub fn oublier() {
    CHOISIE.store(0, Ordering::Relaxed);
    VUE.store(0, Ordering::Relaxed);
    DEFILE.store(0, Ordering::Relaxed);
    *etat::verrou(&TEXTE) = None;
}

// ---------------------------------------------------------------- textes

/// Une ligne de la page : son texte, sa couleur, grasse ou non.
#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    pub texte: String,
    pub couleur: u32,
    pub gras: bool,
    /// Une barre de progrès sous la ligne, de 0 à 1.
    pub barre: Option<f32>,
}

fn couleur_du_genre(genre: Genre) -> u32 {
    match genre {
        Genre::Fleau => g::BRAISE,
        Genre::Corps => g::GIVRE,
        Genre::Domaine => g::MOUSSE_CLAIR,
        Genre::Faveur => g::PARCHEMIN,
    }
}

/// Un texte d'une carte dans la langue du joueur ; rien si la carte n'en a pas.
type Lire<'a> = &'a dyn Fn(&str) -> Option<String>;

fn champ(lire: Lire, id: &str, nom: &str) -> Option<String> {
    // Le jeu rend le modèle tel quel : ses « %% » se lisent « % ».
    lire(&format!("carte.realistic_survival.{id}.{nom}")).filter(|t| !t.is_empty()).map(|t| langue::remplir(&t, &[]))
}

/// « un jour et demi de marche » : les mots de la boussole, pour des centièmes de jour.
fn marche(l: &Langue, centiemes: u32) -> String {
    let (cle, nombre) = duree_en_mots(centiemes as f32 / 100.0);
    match nombre {
        Some(n) => l.remplir(cle, &[&n.to_string()]),
        None => l.texte(cle),
    }
}

/// Assemble les lignes d'une vue ; chaque paragraphe est coupé à la largeur de la page.
struct Texte<'a> {
    lignes: Vec<Ligne>,
    mesure: &'a dyn Fn(&str, bool) -> f32,
}

impl Texte<'_> {
    fn bloc(&mut self, t: &str, couleur: u32, gras: bool) {
        for l in places::couper(t, LIGNE_L, |s| (self.mesure)(s, gras)) {
            self.lignes.push(Ligne { texte: l, couleur, gras, barre: None });
        }
    }

    /// Un intitulé en couleur, puis son texte.
    fn partie(&mut self, titre: &str, corps: Option<String>) {
        if let Some(c) = corps {
            self.bloc(titre, GRIS, false);
            self.bloc(&c, g::PARCHEMIN, false);
        }
    }
}

/// Cette faveur est-elle venue sans épreuve (première saison, ou `epreuves = 0`) ? Rien ne peut alors la doubler.
/// Une épreuve de la même main commence pendant la saison de la faveur ; une plus ancienne qui dure encore n'en est
/// pas.
fn faveur_seule(c: &CarteVue, main: &[CarteVue]) -> bool {
    let mal = |id: &str| regles::carte(id).is_some_and(|x| x.genre.mal());
    !mal(&c.id) && !main.iter().any(|x| mal(&x.id) && (c.debut..c.fin).contains(&x.debut))
}

/// L'effet, ce qui le déclenche, la parade : « aucun effet caché ». `jour` : le jour du calendrier ; `seule` :
/// `faveur_seule`.
pub fn lignes_effet(c: &CarteVue, seule: bool, jour: i64, l: &Langue, lire: Lire, mesure: &dyn Fn(&str, bool) -> f32) -> Vec<Ligne> {
    let mut t = Texte { lignes: Vec::new(), mesure };
    let Some(carte) = regles::carte(&c.id) else { return t.lignes };
    t.bloc(&champ(lire, &c.id, "nom").unwrap_or_default(), couleur_du_genre(carte.genre), true);
    let genre = l.texte(&format!("cartes_genre_{}", carte.genre.cle()));
    let rang = Rang::de(c.conjurations);
    let entete = if carte.genre.mal() { l.remplir("cartes_rang", &[&genre, rang.chiffre()]) } else { genre };
    t.bloc(&entete, GRIS, false);
    let etat = if c.conjuree {
        l.texte("cartes_etat_conjuree")
    } else if !c.commencee {
        let reste = (c.debut - jour).max(1);
        if reste == 1 { l.texte("cartes_etat_demain") } else { l.remplir("cartes_etat_dans", &[&reste.to_string()]) }
    } else {
        // Le même compte que la page Saison : les jours après celui-ci.
        let reste = u32::try_from(c.fin - jour - 1).unwrap_or(0);
        l.remplir("cartes_etat_reste", &[&super::textes::encore_des_jours(reste, l)])
    };
    t.bloc(&etat, if c.conjuree { OR } else { g::PARCHEMIN }, false);
    match c.atteint {
        Some(true) => t.bloc(&l.texte("cartes_atteint"), g::BRAISE, false),
        Some(false) => t.bloc(&l.texte("cartes_pas_atteint"), g::MOUSSE_CLAIR, false),
        None => {}
    }
    t.partie(&l.texte("cartes_titre_effet"), champ(lire, &c.id, "effet"));
    if let Some((cle, nombres)) = regles::effet_du_rang(&c.id, rang) {
        let nombres = nombres.into_iter().flatten().map(|v| l.nombre(v, cartes::decimales(v)));
        let args: Vec<String> = std::iter::once(rang.chiffre().to_string()).chain(nombres).collect();
        t.bloc(&l.remplir(cle, &args.iter().map(String::as_str).collect::<Vec<_>>()), g::BRAISE_CLAIRE, false);
    }
    t.partie(&l.texte("cartes_titre_quand"), champ(lire, &c.id, "declencheur"));
    t.partie(&l.texte("cartes_titre_parade"), champ(lire, &c.id, "parade"));
    t.partie(&l.texte("cartes_titre_reste"), champ(lire, &c.id, "reste"));
    if seule {
        t.bloc(&l.texte("cartes_faveur_seule"), GRIS, false);
        return t.lignes;
    }
    let doublee = l.texte(if c.doublee { "cartes_titre_doublee_oui" } else { "cartes_titre_doublee" });
    t.partie(&doublee, champ(lire, &c.id, "doublee"));
    t.lignes
}

/// « Igloo, au nord de la maison, un jour de marche ».
fn ligne_du_lieu(v: &regles::LieuVu, l: &Langue, lire: Lire) -> String {
    let nom = lire(&lieux::cle_du_lieu(&v.id, v.construction)).unwrap_or_else(|| v.id.clone());
    let dir = l.texte(&format!("cartes_dir_{}", DIRECTIONS[usize::from(v.direction.min(7))]));
    let loin = if v.blocs > 0 { l.remplir("cartes_blocs", &[&v.blocs.to_string()]) } else { marche(l, v.marche) };
    l.remplir("cartes_lieu", &[&nom, &dir, &loin])
}

/// Le défi, ses deux voies, leur progrès et leur direction.
pub fn lignes_defi(c: &CarteVue, seule: bool, boussole: bool, l: &Langue, lire: Lire, mesure: &dyn Fn(&str, bool) -> f32) -> Vec<Ligne> {
    let mut t = Texte { lignes: Vec::new(), mesure };
    let Some(carte) = regles::carte(&c.id) else { return t.lignes };
    if !carte.genre.mal() {
        t.bloc(&l.texte(if seule { "cartes_faveur_seule" } else { "cartes_faveur_sans_defi" }), g::PARCHEMIN, false);
        // « Le bon cap » doublé : la construction révélée.
        if let Some(v) = &c.lieux[0] {
            t.bloc(&l.texte("cartes_revele"), GRIS, false);
            t.bloc(&ligne_du_lieu(v, l, lire), g::GIVRE, false);
        }
        return t.lignes;
    }
    t.bloc(&champ(lire, &c.id, "defi").unwrap_or_default(), couleur_du_genre(carte.genre), true);
    let rang = Rang::de(c.conjurations);
    if c.conjuree {
        t.bloc(&l.texte("cartes_etat_conjuree"), OR, false);
    } else {
        t.bloc(&l.texte(if rang.deux_voies() { "cartes_deux_voies" } else { "cartes_une_des_voies" }), GRIS, false);
        // Les textes des voies disent les nombres du rang I ; les barres, ceux du rang de la carte.
        if carte.defis.iter().flatten().any(|d| d.objectif(rang) > d.objectif(Rang::I)) {
            t.bloc(&l.texte("cartes_defi_rang"), g::BRAISE_CLAIRE, false);
        }
    }
    for (voie, nom) in Voie::TOUTES.into_iter().zip(["voie_a", "voie_b"]) {
        let Some(defi) = carte.defi(voie) else { continue };
        let Some(texte) = champ(lire, &c.id, nom) else { continue };
        t.bloc(&texte, g::PARCHEMIN, false);
        if c.conjuree {
            continue;
        }
        let objectif = defi.objectif(rang);
        let fait = c.progres.fait[voie.index()].min(objectif);
        if c.progres.voies[voie.index()] {
            t.bloc(&l.texte("cartes_voie_reussie"), OR, false);
            continue;
        }
        if objectif > 1 || fait > 0 {
            let unite = l.texte(&format!("cartes_unite_{}", defi.unite));
            t.bloc(&l.remplir("cartes_progres", &[&unite, &fait.to_string(), &objectif.to_string()]), g::BRAISE_CLAIRE, false);
            if let Some(d) = t.lignes.last_mut() {
                d.barre = Some(fait as f32 / objectif as f32);
            }
        }
        if !defi.but.a_chercher() {
            if let But::Loin(n) = defi.but {
                t.bloc(&l.remplir("cartes_lieu_loin", &[&n.to_string()]), g::GIVRE, false);
            }
        } else if !boussole {
            t.bloc(&l.texte("cartes_boussole"), g::BRAISE_CLAIRE, false);
        } else if let Some(v) = &c.lieux[voie.index()] {
            t.bloc(&ligne_du_lieu(v, l, lire), g::GIVRE, false);
            if let Some(n) = v.nuit {
                t.bloc(&l.remplir("cartes_lieu_nuit", &[&l.nombre(n as f32, 0)]), g::GIVRE, false);
            }
            if v.proche {
                t.bloc(&l.texte("cartes_proche"), OR, false);
            }
        } else {
            t.bloc(&l.texte("cartes_sans_lieu"), GRIS, false);
        }
    }
    t.partie(&l.texte("cartes_titre_lien"), champ(lire, &c.id, "lien"));
    t.lignes
}

/// Les deux lignes sous l'album : la carte survolée, ou le compte des cartes maîtresses.
pub fn legende_de_l_album(survol: Option<usize>, collection: &Collection, l: &Langue, lire: Lire) -> [String; 2] {
    let Some(c) = survol.and_then(|k| CARTES.get(k)) else {
        let maux = CARTES.iter().filter(|c| c.genre.mal()).count();
        let vues = CARTES.iter().filter(|c| collection.contains_key(c.id)).count();
        return [
            l.remplir("cartes_album_vues", &[&vues.to_string(), &CARTES.len().to_string()]),
            l.remplir("cartes_album_maitres", &[&regles::maitrises(collection).to_string(), &maux.to_string()]),
        ];
    };
    let Some(s) = collection.get(c.id) else {
        return [l.texte("cartes_album_inconnue"), l.texte(&langue::cle_saison("saison_", c.saison))];
    };
    let sort = if s.conjurees > 0 {
        l.remplir("cartes_album_conjuree", &[&s.conjurees.to_string(), &s.annee.to_string()])
    } else if s.traversees > 0 {
        l.remplir("cartes_album_traversee", &[&s.traversees.to_string()])
    } else {
        l.texte("cartes_album_vue")
    };
    [champ(lire, c.id, "nom").unwrap_or_default(), sort]
}

/// Ce qui distingue un texte déjà mis en page : la vue, la boussole, la faveur seule, le jour, la langue, la carte.
type Cle = (Vue, bool, bool, i64, String, CarteVue);

/// La dernière mise en page : couper le texte à chaque image coûterait pour rien.
static TEXTE: Mutex<Option<(Cle, Arc<Vec<Ligne>>)>> = Mutex::new(None);

fn mise_en_page(cle: Cle, faire: impl FnOnce() -> Vec<Ligne>) -> Arc<Vec<Ligne>> {
    if let Some((c, t)) = etat::verrou(&TEXTE).as_ref()
        && *c == cle
    {
        return t.clone();
    }
    let t = Arc::new(faire());
    *etat::verrou(&TEXTE) = Some((cle, t.clone()));
    t
}

// ---------------------------------------------------------------- dessin

/// L'image d'une carte, étirée dans `b` et multipliée par `teinte`.
fn image(draw: &mut dyn DrawContext, id: &str, b: [f32; 4], teinte: u32) {
    let Ok(id) = Identifier::parse(&format!("realistic_survival:textures/gui/cartes/{id}.png")) else { return };
    let _ = draw.gui_paint(&[GuiDraw::Texture {
        id,
        x: b[0].round() as i32,
        y: b[1].round() as i32,
        w: b[2].round() as i32,
        h: b[3].round() as i32,
        uv: [0.0, 0.0],
        src: IMAGE,
        tex: IMAGE,
        color: teinte,
    }]);
}

const PLEINE: u32 = 0xFFFF_FFFF;

/// Une vignette et son cadre : doré si la carte est conjurée, à la couleur de son genre sinon.
fn vignette(draw: &mut dyn DrawContext, c: &CarteVue, b: [f32; 4], choisie: bool) {
    image(draw, &c.id, b, if c.commencee || c.conjuree { PLEINE } else { 0xFFB0_B0B0 });
    let genre = regles::carte(&c.id).map_or(Genre::Faveur, |x| x.genre);
    let couleur = if c.conjuree { OR } else { couleur_du_genre(genre) };
    dessin::cadre(draw, b, couleur, 1.0, 1.0);
    if choisie {
        dessin::cadre(draw, [b[0] - 1.0, b[1] - 1.0, b[2] + 2.0, b[3] + 2.0], g::BLANC, 1.0, 1.0);
    }
}

/// Dessine l'onglet, sous son titre. `souris` : pour la légende de l'album.
pub fn dessiner(host: &dyn ClientHost, draw: &mut dyn DrawContext, ix: f32, iy: f32, souris: [f32; 2], jour: i64, l: &Langue) {
    let page = page_a(ix, iy);
    let recu = cartes::vue_client();
    let (vue_recue, collection): (&VueCartes, &Collection) = (&recu.0, &recu.1);
    let n = vue_recue.cartes.len();
    let mut v = vue();
    if n == 0 && v != Vue::Album {
        v = Vue::Effet;
    }
    let k = choisie(n);
    if v != Vue::Album {
        for (i, (c, b)) in vue_recue.cartes.iter().zip(vignettes(n, page)).enumerate() {
            vignette(draw, c, b, i == k);
        }
    }
    for (b, x) in boutons(n, v, page).into_iter().zip(Vue::BOUTONS) {
        let actif = x == v || (v == Vue::Image && x == Vue::Effet);
        creux(draw, b[0], b[1], b[2], b[3]);
        let t = l.texte(x.cle());
        let w = dessin::largeur(draw, &t, false);
        texte(draw, &t, b[0] + ((b[2] - w) / 2.0).floor(), b[1] + 2.0, if actif { OR } else { GRIS }, false, true);
    }
    let lire = |cle: &str| host.translate(cle);
    let z = zone(n, v, page);
    if v == Vue::Album {
        album(draw, page, n, collection, souris, l, &lire);
        return;
    }
    let Some(c) = vue_recue.cartes.get(k) else {
        for (i, t) in places::couper(&l.texte("cartes_aucune"), LIGNE_L, |s| dessin::largeur(draw, s, false)).iter().enumerate() {
            texte(draw, t, z[0], z[1] + i as f32 * LIGNE_H, g::PARCHEMIN, false, true);
        }
        return;
    };
    if v == Vue::Image {
        // 3 pour 2, au plus large de ce qui reste.
        let h = (z[3] - 12.0).min(LIGNE_L * 2.0 / 3.0).max(10.0);
        let b = [z[0] + (LIGNE_L - h * 1.5) / 2.0, z[1], h * 1.5, h];
        image(draw, &c.id, b, PLEINE);
        dessin::cadre(draw, b, if c.conjuree { OR } else { g::PARCHEMIN }, 1.0, 1.0);
        une_ligne(draw, &champ(&lire, &c.id, "nom").unwrap_or_default(), [z[0], z[1] + h + 3.0], g::PARCHEMIN, true);
        return;
    }
    let seule = faveur_seule(c, &vue_recue.cartes);
    let cle: Cle = (v, vue_recue.boussole, seule, jour, l.texte("cartes_titre_effet"), c.clone());
    let lignes = {
        let mesure = super::mesureur(draw);
        mise_en_page(cle, || match v {
            Vue::Defi => lignes_defi(c, seule, vue_recue.boussole, l, &lire, &mesure),
            _ => lignes_effet(c, seule, jour, l, &lire, &mesure),
        })
    };
    let visibles = (z[3] / LIGNE_H).floor() as usize;
    let max = lignes.len().saturating_sub(visibles);
    let debut = (DEFILE.load(Ordering::Relaxed) as usize).min(max);
    DEFILE.store(debut as u32, Ordering::Relaxed);
    for (i, t) in lignes.iter().skip(debut).take(visibles).enumerate() {
        let y = z[1] + i as f32 * LIGNE_H;
        texte(draw, &t.texte, z[0], y, t.couleur, t.gras, true);
        if let Some(p) = t.barre {
            rect(draw, z[0], y + 8.0, LIGNE_L - 6.0, 1.0, g::NOIR, 0.6);
            rect(draw, z[0], y + 8.0, (LIGNE_L - 6.0) * p.clamp(0.0, 1.0), 1.0, OR, 1.0);
        }
    }
    // L'ascenseur, à droite, quand tout ne tient pas.
    if max > 0 {
        let (h, total) = (visibles as f32 * LIGNE_H, lignes.len() as f32);
        let x = page[0] + PAGE_L - 6.0;
        rect(draw, x, z[1], 1.0, h, g::NOIR, 0.6);
        rect(draw, x, z[1] + h * debut as f32 / total, 1.0, (h * visibles as f32 / total).max(4.0), g::PARCHEMIN, 1.0);
    }
}

fn album(draw: &mut dyn DrawContext, page: [f32; 4], n: usize, collection: &Collection, souris: [f32; 2], l: &Langue, lire: Lire) {
    let cases = cases_de_l_album(n, page);
    for (c, b) in CARTES.iter().zip(&cases) {
        let Some(s) = collection.get(c.id) else {
            // Jamais vue : son dos.
            creux(draw, b[0], b[1], b[2], b[3]);
            let w = dessin::largeur(draw, "?", false);
            texte(draw, "?", b[0] + ((b[2] - w) / 2.0).round(), b[1] + 2.0, g::LUMIERE_SOMBRE, false, false);
            continue;
        };
        image(draw, c.id, *b, if s.traversees + s.conjurees > 0 { PLEINE } else { 0xFF80_8080 });
        if s.conjurees > 0 {
            dessin::cadre(draw, *b, OR, 1.0, 1.0);
        }
    }
    let survol = cases.iter().position(|b| dans(*b, souris));
    let y = cases.last().map_or(page[1], |b| b[1] + b[3]) + 3.0;
    let [a, b] = legende_de_l_album(survol, collection, l, lire);
    une_ligne(draw, &a, [page[0] + 8.0, y], g::PARCHEMIN, survol.is_some());
    une_ligne(draw, &b, [page[0] + 8.0, y + LIGNE_H], GRIS, false);
}

/// Un texte qui n'a qu'une ligne : il ne sort jamais de la page, quels que soient ses nombres et la police.
fn une_ligne(draw: &mut dyn DrawContext, t: &str, p: [f32; 2], couleur: u32, gras: bool) {
    let (t, gras) = {
        let mesure = super::mesureur(draw);
        places::sur_une_ligne(t, gras, LIGNE_L, mesure)
    };
    texte(draw, &t, p[0], p[1], couleur, gras, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::carnet::PAGE_H;
    use crate::domaine::cartes::{LieuVu, Progres, Souvenir};
    use crate::jeu::langue::essais;

    const PAGE: [f32; 4] = [333.0, 97.0, PAGE_L, PAGE_H];

    fn mesure(t: &str, gras: bool) -> f32 {
        t.chars().count() as f32 * if gras { 6.5 } else { 5.5 }
    }

    fn vue_de(id: &str) -> CarteVue {
        CarteVue {
            id: id.into(),
            debut: 91,
            fin: 112,
            conjurations: 0,
            commencee: false,
            conjuree: false,
            atteint: None,
            doublee: false,
            progres: Progres::default(),
            lieux: [None, None],
        }
    }

    fn joint(l: &[Ligne]) -> String {
        l.iter().map(|l| l.texte.as_str()).collect::<Vec<_>>().join(" ").replace('\u{a0}', " ")
    }

    #[test]
    fn tout_tient_dans_la_page() {
        for n in 0..=8 {
            for b in vignettes(n, PAGE) {
                assert!(b[0] >= PAGE[0] + 2.0 && b[0] + b[2] <= PAGE[0] + PAGE_L - 3.0, "{n} {b:?}");
            }
            for v in [Vue::Effet, Vue::Defi, Vue::Album] {
                for b in boutons(n, v, PAGE) {
                    assert!(b[0] + b[2] <= PAGE[0] + PAGE_L - 3.0);
                }
                assert!(zone(n, v, PAGE)[3] >= 5.0 * LIGNE_H, "{n} {v:?} : au moins cinq lignes");
            }
            let cases = cases_de_l_album(n, PAGE);
            assert_eq!(cases.len(), 50);
            let dernier = cases[49];
            assert!(cases.iter().all(|c| c[0] + c[2] <= PAGE[0] + PAGE_L - 3.0));
            assert!(dernier[1] + dernier[3] + 3.0 + 2.0 * LIGNE_H <= PAGE[1] + PAGE_H, "la légende tient sous l'album");
        }
    }

    #[test]
    fn l_effet_dit_tout_dans_les_deux_langues() {
        for (nom, l) in [("fr_fr", essais::francais()), ("en_us", essais::anglais())] {
            let t = essais::table(nom);
            let lire = |cle: &str| t.get(cle).cloned();
            for c in &CARTES {
                let lignes = lignes_effet(&vue_de(c.id), false, 84, &l, &lire, &mesure);
                assert!(lignes.len() >= 5, "{nom} {}", c.id);
                assert!(lignes.iter().all(|x| mesure(&x.texte, x.gras) <= LIGNE_L + 0.1 || !x.texte.contains(' ')), "{nom} {}", c.id);
                let defi = lignes_defi(&vue_de(c.id), false, true, &l, &lire, &mesure);
                assert!(!defi.is_empty() && defi.iter().all(|x| !x.texte.contains("cartes ")), "{nom} {} {}", c.id, joint(&defi));
            }
        }
        let l = essais::francais();
        let t = essais::table("fr_fr");
        let lire = |cle: &str| t.get(cle).cloned();
        let mut c = vue_de("gel");
        c.conjurations = 1;
        let texte = joint(&lignes_effet(&c, false, 84, &l, &lire, &mesure));
        assert!(texte.starts_with("Le grand hiver"), "{texte}");
        assert!(texte.contains("rang II") && texte.contains("dans 7 jours"), "{texte}");
        assert!(texte.contains("Rang II : 22,5 °C de moins, au lieu de 15"), "{texte}");
        let rats = CarteVue { conjurations: 2, ..vue_de("rats") };
        assert!(joint(&lignes_effet(&rats, false, 84, &l, &lire, &mesure)).contains("Rang III : effets doublés"));
    }

    #[test]
    fn la_carte_en_cours_compte_les_jours_comme_la_saison() {
        let l = essais::francais();
        let t = essais::table("fr_fr");
        let lire = |cle: &str| t.get(cle).cloned();
        let c = CarteVue { commencee: true, debut: 84, ..vue_de("grippe") };
        let texte = |c: &CarteVue, jour| joint(&lignes_effet(c, false, jour, &l, &lire, &mesure));
        // Le jour 22 sur 28 : la page Saison dit « Encore 6 jours ».
        let page = super::super::textes::entete_saison(&crate::domaine::saisons::date(105, 0.5, 28), &l).1.replace('\u{a0}', " ");
        assert_eq!(page, "Encore 6 jours");
        assert!(texte(&c, 105).contains(&format!("En cours. {page}")), "{}", texte(&c, 105));
        assert!(texte(&c, 111).contains("Dernier jour"));
    }

    #[test]
    fn la_carte_en_cours_dit_si_le_joueur_en_est_atteint() {
        let l = essais::francais();
        let t = essais::table("fr_fr");
        let lire = |cle: &str| t.get(cle).cloned();
        let texte = |atteint| {
            let c = CarteVue { commencee: true, debut: 84, atteint, ..vue_de("grippe") };
            joint(&lignes_effet(&c, false, 105, &l, &lire, &mesure))
        };
        assert!(!texte(None).contains("atteint"));
        assert!(texte(Some(false)).contains("Pas atteint"));
        assert!(texte(Some(true)).contains("Vous en êtes atteint"));
    }

    #[test]
    fn le_defi_dit_le_progres_et_la_direction() {
        let l = essais::francais();
        let t = essais::table("fr_fr");
        // Les noms des biomes viennent du jeu, pas des fichiers du mod.
        let lire = |cle: &str| if cle == "biome.minecraft.sulfur_caves" { Some("Grottes de soufre".to_string()) } else { t.get(cle).cloned() };
        let mut c = vue_de("toux");
        c.progres.fait = [5, 0];
        let lieu = LieuVu {
            id: "minecraft:sulfur_caves".into(),
            construction: false,
            direction: 1,
            marche: 150,
            blocs: 0,
            proche: false,
            nuit: Some(-20),
        };
        c.lieux[0] = Some(lieu);
        let lignes = lignes_defi(&c, false, true, &l, &lire, &mesure);
        let texte = joint(&lignes);
        assert!(texte.contains("soufre : 5 sur 8"), "{texte}");
        assert!(texte.contains("Grottes de soufre, au nord-est de la maison, un jour et demi de marche"), "{texte}");
        assert!(texte.contains("nuits autour de -20"), "{texte}");
        assert_eq!(lignes.iter().filter_map(|l| l.barre).next(), Some(0.625));
        // Au rang II, le défi demande plus que son texte ne le dit.
        assert!(!texte.contains("davantage"), "{texte}");
        let plus_dure = CarteVue { conjurations: 1, ..c.clone() };
        let texte = joint(&lignes_defi(&plus_dure, false, true, &l, &lire, &mesure));
        assert!(texte.contains("demande davantage") && texte.contains("soufre : 5 sur 16"), "{texte}");
        let jarre = CarteVue { conjurations: 1, ..vue_de("rouille") };
        assert!(!joint(&lignes_defi(&jarre, false, true, &l, &lire, &mesure)).contains("davantage"), "une jarre reste une jarre");
        // Sans boussole reliée, le lieu reste caché.
        let texte = joint(&lignes_defi(&c, false, false, &l, &lire, &mesure));
        assert!(!texte.contains("nord-est") && texte.contains("boussole"), "{texte}");
        // La distance exacte remplace les jours de marche.
        c.lieux[0].as_mut().unwrap().blocs = 1234;
        assert!(joint(&lignes_defi(&c, false, true, &l, &lire, &mesure)).contains("1234 blocs"));
        c.conjuree = true;
        assert!(!joint(&lignes_defi(&c, false, true, &l, &lire, &mesure)).contains("5 sur 8"));
    }

    #[test]
    fn une_faveur_venue_seule_ne_promet_pas_de_doubler() {
        let l = essais::francais();
        let t = essais::table("fr_fr");
        let lire = |cle: &str| t.get(cle).cloned();
        let faveur = CarteVue { debut: 84, ..vue_de("boissec") };
        // Le mal du bois de l'automne dure encore : il n'est pas de cette main.
        let bois = CarteVue { debut: 63, fin: 175, ..vue_de("bois") };
        assert!(faveur_seule(&faveur, &[faveur.clone(), bois.clone()]));
        assert!(!faveur_seule(&faveur, &[faveur.clone(), bois.clone(), vue_de("gel")]));
        assert!(!faveur_seule(&bois, std::slice::from_ref(&bois)), "une épreuve n'est pas une faveur");
        for lignes in [lignes_effet(&faveur, true, 84, &l, &lire, &mesure), lignes_defi(&faveur, true, true, &l, &lire, &mesure)] {
            let texte = joint(&lignes);
            assert!(texte.contains("Aucune épreuve cette saison") && !texte.to_lowercase().contains("conjur"), "{texte}");
        }
        let texte = joint(&lignes_effet(&faveur, false, 84, &l, &lire, &mesure));
        assert!(texte.contains("Si les épreuves sont conjurées"), "{texte}");
    }

    #[test]
    fn la_legende_de_l_album_suit_la_souris() {
        let l = essais::francais();
        let t = essais::table("fr_fr");
        let lire = |cle: &str| t.get(cle).cloned();
        let mut collection = Collection::new();
        assert_eq!(legende_de_l_album(None, &collection, &l, &lire)[0].replace('\u{a0}', " "), "Cartes vues : 0 sur 50");
        let k = regles::rang_de_table("grippe").unwrap();
        assert!(!legende_de_l_album(Some(k), &collection, &l, &lire)[0].contains("grippe"), "jamais vue, elle garde son secret");
        collection.insert("grippe".into(), Souvenir { traversees: 1, conjurees: 2, annee: 3 });
        let [nom, sort] = legende_de_l_album(Some(k), &collection, &l, &lire);
        assert_eq!(nom, "La grippe");
        assert!(sort.contains('2') && sort.contains('3'), "{sort}");
    }

    #[test]
    fn aucune_ligne_ne_sort_de_la_page_dans_les_deux_langues() {
        for (nom, l) in [("fr_fr", essais::francais()), ("en_us", essais::anglais())] {
            let t = essais::table(nom);
            let lire = |cle: &str| t.get(cle).cloned();
            // L'album : toutes les cartes levées bien des fois, une année lointaine ; puis vues ou traversées.
            let toutes = |s: Souvenir| CARTES.iter().map(|c| (c.id.to_string(), s)).collect::<Collection>();
            for s in [(0, 3, 999), (0, 88, 88), (88, 0, 0), (0, 0, 0)] {
                let collection = toutes(Souvenir { traversees: s.0, conjurees: s.1, annee: s.2 });
                for survol in std::iter::once(None).chain((0..CARTES.len()).map(Some)) {
                    for (k, t) in legende_de_l_album(survol, &collection, &l, &lire).into_iter().enumerate() {
                        let (tenu, _) = places::sur_une_ligne(&t, survol.is_some() && k == 0, LIGNE_L, dessin::police);
                        assert_eq!(tenu, t, "{nom} : coupé");
                    }
                }
            }
            for v in Vue::BOUTONS {
                assert!(dessin::police(&l.texte(v.cle()), false) <= 41.0, "{nom} {v:?}");
            }
            // Les textes de chaque carte, à chaque rang, avec les plus longs lieux et nombres.
            for c in &CARTES {
                for conjurations in 0..3 {
                    let lieu = |id: &str, construction| LieuVu {
                        id: id.into(),
                        construction,
                        direction: 1,
                        marche: 88_850,
                        blocs: 88_888,
                        proche: true,
                        nuit: Some(-88),
                    };
                    let vue = CarteVue {
                        conjurations,
                        commencee: conjurations > 0,
                        fin: 8_888,
                        progres: Progres { fait: [888, 888], ..Progres::default() },
                        lieux: [Some(lieu("minecraft:old_growth_spruce_taiga", false)), Some(lieu("minecraft:trial_chambers", true))],
                        ..vue_de(c.id)
                    };
                    let mut lignes = lignes_effet(&vue, false, 84, &l, &lire, &dessin::police);
                    lignes.extend(lignes_defi(&vue, false, true, &l, &lire, &dessin::police));
                    for x in lignes {
                        let large = dessin::police(&x.texte, x.gras);
                        assert!(large <= LIGNE_L || x.texte.contains("minecraft"), "{nom} {} : {large} px, {}", c.id, x.texte);
                        assert!(!x.texte.contains("cartes ") && !x.texte.starts_with('%'), "{nom} {} : {}", c.id, x.texte);
                    }
                }
            }
        }
    }

    #[test]
    fn la_marche_se_dit_comme_a_la_boussole() {
        let l = essais::francais();
        let voulu = ["un quart de journée", "une demi-journée", "un jour", "un jour et demi", "2 jours", "2 jours et demi"];
        assert_eq!([25, 50, 100, 150, 200, 250].map(|n| marche(&l, n)), voulu.map(|t| format!("{t} de marche")));
    }
}
