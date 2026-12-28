//! Les lieux des défis (lot « cartes ») : la recherche étalée d'un biome ou d'une construction, la
//! distance d'un joueur à son but, et les reliques, que le mod glisse dans le premier coffre de la
//! construction que l'on ouvre, ou dans un coffre marqué quand il n'en reste plus à ouvrir. Les
//! distances, le balayage et les mots sont dans `domaine::lieux`.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use mod_api::{
    BiomeSearch, BlockFace, BlockUpdateFlags, Compound, ContainerLootFilled, Host, ItemKey, ItemStack, LevelRef, PlayerRef,
    ServerHost, StructureSearch, SupportType, Tag, Text,
};

use crate::domaine::cartes::{CarteEnJeu, Defi, Genre, Voie, objets};
use crate::domaine::lieux::{self, But, Lieu};
use crate::jeu::{cartes, eau, etat, serveur};

pub const SURFACE: &str = "minecraft:overworld";
pub const NETHER: &str = "minecraft:the_nether";

// ---------------------------------------------------------------- recherche étalée

/// Une recherche en cours : un appel au jeu par pas, du plus proche au plus lointain.
#[derive(Clone, Debug)]
pub struct Recherche {
    but: But,
    origine: [i32; 3],
    min: i32,
    max: i32,
    centres: Vec<[i32; 2]>,
    centre: usize,
    /// L'identifiant cherché autour de ce centre, parmi ceux du but.
    choix: usize,
    meilleur: Option<Lieu>,
}

/// Hauteur d'où partent les recherches : la surface, et le milieu des grottes.
const Y_SURFACE: i32 = 80;
const Y_GROTTES: i32 = 0;
/// Un seul échantillon par colonne : un biome de surface se lit à toute hauteur près du sol.
const UNE_HAUTEUR: i32 = 4096;

impl Recherche {
    pub fn nouvelle(but: But, origine: [i32; 3], min: i32, max: i32) -> Recherche {
        let ecart = if matches!(but, But::Construction(_)) { lieux::ECART_CONSTRUCTIONS } else { lieux::CARREAU };
        Recherche { but, origine, min, max, centres: lieux::centres(ecart, min, max), centre: 0, choix: 0, meilleur: None }
    }

    /// Le poids d'un pas, pour tenir le budget d'un tic : une grotte se lit sur plusieurs hauteurs, une
    /// construction se calcule.
    pub fn poids(&self) -> u32 {
        match self.but {
            But::Grotte(_) => 3,
            But::Construction(_) => 6,
            _ => 1,
        }
    }

    /// Cherche-t-elle une construction, ce qui se calcule ?
    pub fn construction(&self) -> bool {
        matches!(self.but, But::Construction(_))
    }

    /// Ce que cherche le pas qui vient, pour le journal.
    pub fn quoi(&self) -> &'static str {
        match self.but {
            But::Biome(l) | But::Grotte(l) | But::Construction(l) => l.get(self.choix).copied().unwrap_or_default(),
            _ => "",
        }
    }

    /// Un appel au jeu ; `Some` quand la recherche est finie, avec le lieu trouvé.
    pub fn pas(&mut self, h: &dyn Host, level: LevelRef) -> Option<Option<Lieu>> {
        let ids: &[&str] = match self.but {
            But::Biome(l) | But::Grotte(l) | But::Construction(l) => l,
            _ => return Some(None),
        };
        let Some(&[dx, dz]) = self.centres.get(self.centre) else {
            return Some(self.meilleur.take());
        };
        let centre = [self.origine[0].saturating_add(dx), self.origine[1], self.origine[2].saturating_add(dz)];
        // Au-delà du lieu déjà trouvé, plus rien ne peut être plus près.
        if self.meilleur.as_ref().is_some_and(|l| lieux::distance(self.origine, l.pos) < lieux::distance(self.origine, centre)) {
            return Some(self.meilleur.take());
        }
        let trouve = match self.but {
            But::Construction(_) => {
                let id = ids[self.choix];
                let s = StructureSearch::new(centre, lieux::anneaux(id, lieux::ECART_CONSTRUCTIONS));
                level.find_nearest_structure(h, id, s).map(|r| Lieu { pos: r.position, id: r.structure, construction: true })
            }
            But::Grotte(_) => chercher_biome(h, level, ids[self.choix], [centre[0], Y_GROTTES, centre[2]], 48, 48),
            _ => chercher_biome(h, level, ids[self.choix], [centre[0], Y_SURFACE, centre[2]], 32, UNE_HAUTEUR),
        };
        self.meilleur = lieux::meilleur(self.origine, self.min, self.max, self.meilleur.take(), trouve);
        self.choix += 1;
        if self.choix >= ids.len() {
            self.choix = 0;
            self.centre += 1;
        }
        None
    }
}

fn chercher_biome(h: &dyn Host, level: LevelRef, id: &str, centre: [i32; 3], pas: i32, hauteur: i32) -> Option<Lieu> {
    let r = level.find_closest_biome(h, id, BiomeSearch::new(centre, lieux::CARREAU / 2, pas, hauteur))?;
    Some(Lieu { pos: r.position, id: r.biome, construction: false })
}

// ---------------------------------------------------------------- où est le joueur

fn dimension(h: &dyn Host, joueur: PlayerRef) -> Option<String> {
    joueur.dimension(h).map(|d| d.to_string())
}

/// La construction où se tient le joueur fait-elle l'affaire du but ?
fn dans_la_construction(h: &dyn Host, level: LevelRef, pos: [i32; 3], but: But) -> bool {
    matches!(but, But::Construction(_))
        && level
            .structures_at(h, pos)
            .is_some_and(|l| l.iter().any(|s| (s.in_box || s.in_piece) && but.accepte_construction(&s.structure)))
}

/// Distance à plat, en blocs, du joueur au but de cette voie : 0 quand il y est. Tout biome ou toute
/// construction du bon genre fait l'affaire, assez loin de chez lui. `None` : pas de lieu connu, ou
/// mauvaise dimension.
pub fn pres_du_lieu(h: &dyn Host, joueur: PlayerRef, carte: &str, voie: Voie) -> Option<f32> {
    distance_au_but(h, joueur, carte, voie, false)
}

/// La même, pour le second lieu d'un défi qui en a deux (`Defi::suite`).
pub fn pres_de_la_suite(h: &dyn Host, joueur: PlayerRef, carte: &str, voie: Voie) -> Option<f32> {
    distance_au_but(h, joueur, carte, voie, true)
}

fn distance_au_but(h: &dyn Host, joueur: PlayerRef, id: &str, voie: Voie, suite: bool) -> Option<f32> {
    let monde = cartes::monde()?;
    let c = monde.trouver(id)?;
    let defi = c.carte()?.defi(voie)?;
    let but = if suite { defi.suite } else { defi.but };
    let pos = joueur.entity().block_position(h)?;
    let ici = dimension(h, joueur)?;
    if but == But::Nether {
        return (ici == NETHER).then_some(0.0);
    }
    if but == But::Aucun {
        return Some(0.0);
    }
    if ici != SURFACE {
        return None;
    }
    // Un défi « à plus de tant de blocs » se mesure de la maison.
    let de_chez_soi = || cartes::maison(h, joueur).map(|m| lieux::distance(m, pos));
    if let But::Loin(n) = but {
        return de_chez_soi().map(|d| (n as f32 - d).max(0.0));
    }
    let level = joueur.level(h)?;
    let au_but = match but {
        But::Construction(_) => dans_la_construction(h, level, pos, but),
        _ => level.biome_at(h, pos).is_some_and(|b| but.accepte_biome(&b)),
    };
    if au_but && (defi.min == 0 || de_chez_soi().is_none_or(|d| d >= defi.min as f32)) {
        return Some(0.0);
    }
    c.lieu(voie, suite).map(|l| lieux::distance(l.pos, pos))
}

// ---------------------------------------------------------------- objets des défis

static CLES: OnceLock<HashMap<&'static str, ItemKey>> = OnceLock::new();

/// Les autres objets que les cartes donnent.
const DU_JEU: [&str; 2] = [objets::COEUR_DE_LA_MER, "minecraft:breeze_rod"];

/// Au démarrage : les objets des cartes, pour les mettre dans un coffre sans registre sous la main.
pub fn retenir(registrar: &mut dyn mod_api::Registrar) {
    let ids = objets::RELIQUES.into_iter().chain(DU_JEU).chain([objets::CARTE]);
    let _ = CLES.set(ids.map(|id| (id, registrar.item_key(id))).collect());
}

/// Une pile neuve d'un objet des cartes.
pub(crate) fn pile(id: &str) -> Option<ItemStack> {
    CLES.get()?.get(id).copied().map(ItemStack::of)
}

/// La marque d'une relique dans `minecraft:custom_data` : la saison absolue où elle sert.
const MARQUE: &str = "realistic_survival:relique";
/// La marque d'un souvenir de fléau vaincu : il ne sert plus à aucun défi.
const SOUVENIR: i64 = -1;

fn marquer(pile: &ItemStack, saison: i64) -> Option<ItemStack> {
    eau::donnees_changees(pile, |d| {
        d.insert(MARQUE.into(), Tag::Long(saison));
    })
}

/// La relique d'un défi, valable pour la carte tirée à la saison absolue `saison`.
pub fn pile_relique(id: &str, saison: i64) -> Option<ItemStack> {
    marquer(&pile(id)?, saison)
}

/// La relique qu'un fléau vaincu laisse, à poser chez soi : elle ne sert plus à aucun défi.
pub fn pile_souvenir(id: &str) -> Option<ItemStack> {
    marquer(&pile(id)?, SOUVENIR)
}

/// L'objet `id` compte-t-il pour un défi de cette saison ? Une relique d'une autre année ne sert plus ;
/// une relique sans marque (donnée par un opérateur) et un objet ordinaire comptent.
pub fn objet_vaut(h: &dyn Host, pile: &ItemStack, id: &str, saison: i64) -> bool {
    if pile.item().id(h) != id {
        return false;
    }
    match eau::composant(pile, "minecraft:custom_data") {
        Some(Tag::Compound(d)) => match d.get(&MARQUE.into()) {
            Some(Tag::Long(s)) => *s == saison,
            _ => true,
        },
        _ => true,
    }
}

// ---------------------------------------------------------------- reliques dans les coffres

/// Un coffre rempli à moins de tant de blocs du lieu fait partie de la construction.
const RAYON_DU_BUTIN: f32 = 160.0;
/// Le coffre marqué ne se pose qu'à portée de vue du joueur.
const RAYON_DU_COFFRE: i32 = 6;

/// Une relique sortie d'un coffre, à noter dans l'état du monde au prochain tic (le hook de butin ne
/// sait que lire).
static SORTIES: Mutex<Vec<Sortie>> = Mutex::new(Vec::new());

/// La relique d'une voie est sortie : pour ce joueur (épreuve du corps), ou pour tout le monde (`None`).
#[derive(Clone, Debug, PartialEq)]
pub struct Sortie {
    pub carte: String,
    pub saison: i64,
    pub voie: Voie,
    pub joueur: Option<u128>,
}

impl Sortie {
    fn de(c: &CarteEnJeu, voie: Voie, joueur: u128) -> Sortie {
        Sortie { carte: c.id.clone(), saison: c.saison, voie, joueur: (c.genre() == Some(Genre::Corps)).then_some(joueur) }
    }
}

/// Les reliques demandées par un autre module à la place de celles de la table (`relique`).
static VOULUES: Mutex<Vec<(String, Voie, String)>> = Mutex::new(Vec::new());

/// Demande que l'objet `id_objet` se trouve au lieu de cette voie, à la place de celui de la table. À
/// appeler à l'exposition de la carte (`Evenement::Exposee`) et au démarrage du monde. L'objet doit
/// être une relique du mod ou l'un de `DU_JEU`.
pub fn relique(id_objet: &str, carte: &str, voie: Voie) {
    let mut v = etat::verrou(&VOULUES);
    v.retain(|(c, w, _)| !(c == carte && *w == voie));
    v.push((carte.into(), voie, id_objet.into()));
}

fn relique_de(defi: &Defi, carte: &str, voie: Voie) -> Option<String> {
    let voulue = etat::verrou(&VOULUES).iter().find(|(c, w, _)| c == carte && *w == voie).map(|(_, _, o)| o.clone());
    voulue.or_else(|| defi.relique.map(str::to_string))
}

/// La relique qui manque encore à ce joueur au lieu de cette voie, et ce lieu. Une épreuve du corps qu'il a déjà
/// conjurée ne lui donne plus rien.
fn a_trouver(c: &CarteEnJeu, voie: Voie, joueur: u128) -> Option<(String, Lieu)> {
    let defi = c.carte()?.defi(voie)?;
    let connu = cartes::joueur_connu(joueur);
    let suivi = connu.as_ref().and_then(|j| j.suivi(&c.id));
    if !c.ouverte() || c.relique_sortie(voie, suivi) || (c.genre() == Some(Genre::Corps) && suivi.is_none_or(|s| s.conjuree)) {
        return None;
    }
    let lieu = c.lieu(voie, false).filter(|l| l.construction)?.clone();
    if etat::verrou(&SORTIES).contains(&Sortie::de(c, voie, joueur)) {
        return None;
    }
    Some((relique_de(defi, &c.id, voie)?, lieu))
}

/// Hook `container_loot_filled` : le premier coffre rempli près du lieu garde la relique ; celle d'une épreuve du corps,
/// le premier que chaque joueur ouvre.
pub fn butin(contexte: &ContainerLootFilled<'_>, chute: &mut Vec<ItemStack>) {
    if contexte.dimension != SURFACE || !cartes::actif() {
        return;
    }
    let Some(monde) = cartes::monde() else { return };
    let ici = contexte.origin.map(|v| v.floor() as i32);
    for c in &monde.en_jeu {
        for voie in Voie::TOUTES {
            // Rempli sans joueur (entonnoir, coffre cassé) : zéro, que nul ne porte ; rien n'en sort pour une épreuve du corps.
            let joueur = contexte.opener.unwrap_or(0);
            let Some((objet, lieu)) = a_trouver(c, voie, joueur) else { continue };
            if lieux::distance(lieu.pos, ici) > RAYON_DU_BUTIN {
                continue;
            }
            if let Some(p) = pile_relique(&objet, c.saison) {
                // En tête : un coffre trop plein perd ses dernières piles.
                chute.insert(0, p);
                etat::verrou(&SORTIES).push(Sortie::de(c, voie, joueur));
            }
        }
    }
}

/// Les reliques sorties depuis le dernier tic.
pub fn sorties() -> Vec<Sortie> {
    std::mem::take(&mut *etat::verrou(&SORTIES))
}

/// Les joueurs autour de qui il n'y a plus de coffre, et dont il reste à regarder la cave : joueur, carte, voie.
static CAVES_A_VOIR: Mutex<Vec<(u128, String, Voie)>> = Mutex::new(Vec::new());

/// Ce coffre ou ce wagonnet n'a-t-il jamais été ouvert ?
fn garni(c: &Compound) -> bool {
    c.contains_key(&"LootTable".into())
}

/// Y a-t-il dans cette zone un coffre jamais ouvert, à une place qui convient ?
fn un_coffre_garni(h: &mut dyn ServerHost, level: LevelRef, (bas, haut): lieux::Zone, bon: &dyn Fn(&dyn Host, [i32; 3]) -> bool) -> bool {
    let blocs = level.block_entities(h, bas, haut).unwrap_or_default();
    blocs
        .iter()
        .filter(|b| b.id.ends_with("chest") || b.id.ends_with("barrel"))
        .any(|b| h.block_entity(level, b.pos).and_then(|e| e.data(h)).is_some_and(|c| garni(&c)) && bon(h, b.pos))
}

/// Reste-t-il un coffre jamais ouvert dans une cave de la construction, plus bas que `coffre_a_ouvrir` ? Un coffre qui
/// n'est pas d'elle (un donjon, une mine) ne compte pas.
fn coffre_dans_la_cave(h: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], but: But) -> bool {
    un_coffre_garni(h, level, lieux::zones_des_coffres(pos)[1], &|h, p| dans_la_construction(h, level, p, but))
}

/// Reste-t-il un coffre jamais ouvert autour du joueur (bloc ou wagonnet) ?
fn coffre_a_ouvrir(h: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let zone = lieux::zones_des_coffres(pos)[0];
    if un_coffre_garni(h, level, zone, &|_, _| true) {
        return true;
    }
    let (bas, haut) = zone;
    let betes = level.entities_in(h, bas.map(f64::from), haut.map(f64::from)).unwrap_or_default();
    betes.into_iter().any(|e| {
        e.kind(h).is_some_and(|k| k.id(h) == "minecraft:chest_minecart") && e.nbt(h).is_some_and(|c| garni(&c))
    })
}

/// Ce qu'un coffre remplace en se posant : la neige des plaines d'un igloo, l'herbe, la litière.
const REMPLACABLES: [&str; 9] = [
    "minecraft:snow", "minecraft:short_grass", "minecraft:tall_grass", "minecraft:fern", "minecraft:large_fern",
    "minecraft:dead_bush", "minecraft:leaf_litter", "minecraft:short_dry_grass", "minecraft:tall_dry_grass",
];

/// Un sol libre près du joueur, pour un coffre : de l'air, une herbe ou de l'eau sur un appui plein, à
/// deux blocs au moins. Rend la position et si elle est sous l'eau.
fn place_du_coffre(h: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<([i32; 3], bool)> {
    let libre = |p: [i32; 3]| -> Option<bool> {
        let nom = level.block(h, p).map(|b| b.id(h));
        match nom.as_deref() {
            None => level.is_loaded(h, p).then_some(false),
            Some("minecraft:air" | "minecraft:cave_air") => Some(false),
            Some("minecraft:water") => Some(true),
            Some(n) if REMPLACABLES.contains(&n) => Some(false),
            _ => None,
        }
    };
    let mut places: Vec<[i32; 3]> = Vec::new();
    for dx in -RAYON_DU_COFFRE..=RAYON_DU_COFFRE {
        for dz in -RAYON_DU_COFFRE..=RAYON_DU_COFFRE {
            for dy in -3..=2 {
                if dx.abs().max(dz.abs()) >= 2 {
                    places.push([dx, dy, dz]);
                }
            }
        }
    }
    places.sort_by_key(|p| (p[0] * p[0] + p[1] * p[1] * 4 + p[2] * p[2], p[0], p[1], p[2]));
    places.into_iter().find_map(|d| {
        let p = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
        let dessous = [p[0], p[1] - 1, p[2]];
        let eau = libre(p)?;
        libre([p[0], p[1] + 1, p[2]])?;
        (level.block_face_sturdy(h, dessous, BlockFace::Up, SupportType::Full) == Some(true)).then_some((p, eau))
    })
}

/// Le joueur approche d'un lieu dont la relique n'est pas sortie : s'il ne reste aucun coffre à ouvrir,
/// un coffre marqué se pose près de lui, une fois qu'il est dans la construction.
pub fn approche(h: &mut dyn ServerHost, joueur: PlayerRef, c: &CarteEnJeu, voie: Voie) {
    let Some((objet, lieu)) = a_trouver(c, voie, joueur.uuid()) else { return };
    let (Some(level), Some(pos)) = (joueur.level(h), joueur.entity().block_position(h)) else { return };
    let Some(defi) = c.carte().and_then(|x| x.defi(voie)) else { return };
    let dedans = dans_la_construction(h, level, pos, defi.but)
        || (!souterraine(&lieu.id) && lieux::distance(lieu.pos, pos) <= 24.0);
    if !dedans {
        return;
    }
    // Près de lui, puis, au passage suivant (cinq secondes), la cave : jamais les deux au même tic.
    let cle = (joueur.uuid(), c.id.clone(), voie);
    let la_cave = {
        let mut l = etat::verrou(&CAVES_A_VOIR);
        l.iter().position(|x| *x == cle).map(|i| l.swap_remove(i)).is_some()
    };
    if !la_cave {
        if !coffre_a_ouvrir(h, level, pos) {
            etat::verrou(&CAVES_A_VOIR).push(cle);
        }
        return;
    }
    if coffre_dans_la_cave(h, level, pos, defi.but) {
        return;
    }
    let Some((place, eau_ici)) = place_du_coffre(h, level, pos) else { return };
    let Some(pile) = pile_relique(&objet, c.saison) else { return };
    if poser_le_coffre(h, level, place, eau_ici, pile) {
        etat::verrou(&SORTIES).push(Sortie::de(c, voie, joueur.uuid()));
        eau::ecrire(h, joueur, "cartes_coffre_marque", vec![cartes::nom(&c.id)]);
        let centre = place.map(|v| f64::from(v) + 0.5);
        let _ = level.play_sound(h, "minecraft:block.bell.resonate", centre, mod_api::SoundSource::Blocks, 1.0, 1.4);
        serveur::journal(&format!("cartes : coffre marqué posé en {place:?} pour {} ({})", c.id, voie.cle()));
    }
}

/// Une construction enfouie : passer au-dessus d'elle n'est pas y entrer.
fn souterraine(id: &str) -> bool {
    ["mineshaft", "ancient_city", "trial_chambers", "buried_treasure", "stronghold"].iter().any(|s| id.contains(s))
}

fn poser_le_coffre(h: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], sous_l_eau: bool, pile: ItemStack) -> bool {
    let Some(etat_du_bloc) = h.block_state_id(&format!("minecraft:chest[waterlogged={sous_l_eau}]")) else {
        return false;
    };
    if level.set_block(h, pos, etat_du_bloc, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS) != Ok(true) {
        return false;
    }
    let Some(coffre) = h.block_entity(level, pos) else { return false };
    let donnees = donnees_du_coffre(&pile.item().id(h), &pile);
    if coffre.merge_data(h, donnees) != Ok(true) {
        // Sans son contenu, le coffre ne sert à rien : la relique tombe à côté.
        let _ = level.pop_resource(h, pos, pile);
    }
    true
}

/// Ce que garde le coffre marqué, comme le jeu l'écrit : son nom et la relique au milieu.
fn donnees_du_coffre(id: &str, pile: &ItemStack) -> Compound {
    let mut objet = Compound::new();
    objet.insert("Slot".into(), Tag::Byte(13));
    objet.insert("id".into(), Tag::String(id.into()));
    objet.insert("count".into(), Tag::Int(1));
    if let Some(c) = pile.components() {
        objet.insert("components".into(), Tag::Compound(c.as_nbt().clone()));
    }
    let mut nom = Compound::new();
    nom.insert("translate".into(), Tag::String("container.realistic_survival.coffre_marque".into()));
    let mut donnees = Compound::new();
    donnees.insert("CustomName".into(), Tag::Compound(nom));
    donnees.insert("Items".into(), Tag::List(vec![Tag::Compound(objet)]));
    donnees
}

/// « au nord », « à l'est » : la direction de `vers` vue de `de`, avec son article.
pub fn au_nord(de: [i32; 3], vers: [i32; 3]) -> Text {
    eau::message(&format!("cartes_dir_{}", lieux::DIRECTIONS[usize::from(lieux::direction(de, vers).min(7))]), vec![])
}

/// Le nom d'un lieu, traduit : celui du biome vient du jeu, celui d'une construction du mod.
pub fn nom_du_lieu(id: &str, construction: bool) -> Text {
    Text::translate(cle_du_lieu(id, construction), vec![])
}

/// Les constructions qui ont leur nom dans les fichiers de langue ; les variantes d'une même (épave
/// échouée, portail du désert, mine des badlands) partagent le leur.
const CONSTRUCTIONS: [&str; 16] = [
    "village_plains", "village_desert", "village_savanna", "village_snowy", "village_taiga", "desert_pyramid",
    "jungle_pyramid", "igloo", "swamp_hut", "shipwreck", "monument", "mineshaft", "pillager_outpost", "ruined_portal",
    "trial_chambers", "ancient_city",
];

pub fn cle_du_lieu(id: &str, construction: bool) -> String {
    let (espace, nom) = id.trim_start_matches('#').split_once(':').unwrap_or(("minecraft", id));
    if !construction {
        return format!("biome.{espace}.{}", nom.replace('/', "."));
    }
    let connu = CONSTRUCTIONS.iter().find(|c| nom.starts_with(**c));
    format!("cartes_lieu.realistic_survival.{}", connu.copied().unwrap_or("autre"))
}

/// Un monde se ferme.
pub fn oublier_le_monde() {
    etat::verrou(&SORTIES).clear();
    etat::verrou(&VOULUES).clear();
    etat::verrou(&CAVES_A_VOIR).clear();
}

/// Un joueur s'en va.
pub fn oublier(uuid: u128) {
    etat::verrou(&CAVES_A_VOIR).retain(|(u, ..)| *u != uuid);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domaine::cartes::CARTES;

    #[test]
    fn chaque_construction_a_son_nom_dans_les_deux_langues() {
        for langue in ["fr_fr", "en_us"] {
            let t = crate::jeu::langue::essais::table(langue);
            for c in CONSTRUCTIONS.iter().chain(&["autre"]) {
                assert!(t.contains_key(&format!("cartes_lieu.realistic_survival.{c}")), "{langue} : {c}");
            }
            assert!(t.contains_key("container.realistic_survival.coffre_marque"));
        }
        assert_eq!(cle_du_lieu("minecraft:shipwreck_beached", true), "cartes_lieu.realistic_survival.shipwreck");
        assert_eq!(cle_du_lieu("minecraft:ruined_portal_desert", true), "cartes_lieu.realistic_survival.ruined_portal");
        assert_eq!(cle_du_lieu("mod:tour", true), "cartes_lieu.realistic_survival.autre");
        assert_eq!(cle_du_lieu("minecraft:ice_caves", false), "biome.minecraft.ice_caves");
    }

    #[test]
    fn les_objets_donnes_sont_tous_retenus_au_demarrage() {
        let connu = |id: &str| objets::RELIQUES.contains(&id) || DU_JEU.contains(&id);
        for c in &CARTES {
            assert!(c.souvenir.is_none_or(connu), "{}", c.id);
            for d in c.defis.iter().flatten() {
                assert!(d.relique.is_none_or(connu), "{}", c.id);
            }
        }
    }

    #[test]
    fn une_recherche_pese_selon_son_but() {
        let r = Recherche::nouvelle(But::Biome(&["minecraft:plains"]), [0, 64, 0], 400, 1600);
        assert!(!r.centres.is_empty() && r.poids() == 1);
        assert!(Recherche::nouvelle(But::Construction(&["minecraft:igloo"]), [0, 64, 0], 400, 1600).poids() > r.poids());
        assert!(souterraine("minecraft:mineshaft_mesa") && !souterraine("minecraft:igloo"));
    }
}
