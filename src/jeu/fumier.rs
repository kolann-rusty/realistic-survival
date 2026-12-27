//! Le fumier en jeu (lot « animaux », 27/12/2026) : ce que laisse une bête sur sa litière, le bloc qui
//! prend la marque de son jour puis redevient de la terre, et sa chaleur lue sous les cultures. Les
//! règles sont dans `domaine::fumier`.

use mod_api::{EntityRef, Flow, Host, LevelHost, LevelRef, LevelWriteHost, LivingRef, ServerHost, Tag};

use crate::domaine::elevage;
use crate::domaine::fumier::{self as regles, Devenir};
use crate::jeu::bouilloire::{etat_texte, poser, proprietes};
use crate::jeu::etat::{self, EtatBete};
use crate::jeu::file::FileParDimension;
use crate::jeu::reserves;

pub const FUMIER: &str = "realistic_survival:manure";
/// La propriété du bloc qui garde son âge.
pub const PROPRIETE: &str = "pose";

/// Le jour du calendrier ; 0 avant le premier tic du monde.
pub fn jour() -> i64 {
    etat::calendrier().map_or(0, |c| c.div_euclid(24_000))
}

/// Le bloc en `pos` est-il un fumier encore chaud au jour `jour` (pousse d'une culture) ?
pub fn chaud(level: &dyn LevelHost, pos: [i32; 3], jour: i64) -> bool {
    level.block_state(pos).is_some_and(|s| {
        level.state_block(s) == Some(FUMIER) && level.state_property(s, PROPRIETE).is_none_or(|p| regles::chaud(&p, jour))
    })
}

/// La même lecture côté serveur, hors d'un tic de bloc.
pub fn chaud_ici(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    etat_texte(host, level, pos).is_some_and(|t| {
        t.split('[').next() == Some(FUMIER) && proprietes(&t).get(PROPRIETE).is_none_or(|p| regles::chaud(p, jour()))
    })
}

/// Les fumiers froids à changer en terre : le tic d'un bloc ne sait pas nommer un autre bloc.
static REFROIDIS: FileParDimension<[i32; 3]> = FileParDimension::new(1024);

/// Un fumier prend la marque de son jour, puis redevient de la terre.
struct Fumier;

#[mod_api::horizon_part]
impl mod_api::BlockPart for Fumier {
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut mod_api::RandomTickEvent) -> Flow {
        // Sans calendrier (premier tic du monde), rien ne se date.
        let Some(jour) = etat::calendrier().map(|c| c.div_euclid(24_000)) else { return Flow::Cancel };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let pose = level.state_property(event.state, PROPRIETE).map(|p| p.to_string()).unwrap_or_default();
        match regles::devenir(&pose, jour) {
            Devenir::Marque(m) => {
                let _ = level.set_block_property(pos, PROPRIETE, &m.to_string(), 3);
            }
            Devenir::Terre => {
                REFROIDIS.pousser_une_fois(&crate::jeu::cultures::nom_dimension(event.dimension), pos);
            }
            Devenir::Rien => {}
        }
        Flow::Cancel
    }
}

pub fn retenir(registrar: &mut dyn mod_api::Registrar) {
    let k = registrar.block_key(FUMIER);
    registrar.block_part(k, Fumier);
}

/// Au tic du niveau : les fumiers refroidis deviennent de la terre, s'ils sont encore là.
pub fn appliquer(host: &mut dyn ServerHost, ici: LevelRef) {
    for pos in REFROIDIS.prendre_pour(host, ici) {
        let est_froid = etat_texte(host, ici, pos).is_some_and(|t| t.split('[').next() == Some(FUMIER)) && !chaud_ici(host, ici, pos);
        if est_froid {
            poser(host, ici, pos, "minecraft:dirt");
        }
    }
}

pub fn oublier_le_monde() {
    REFROIDIS.vider();
}

// ---------------------------------------------------------------- la bête

/// Âge donné à ce que laisse une bête : l'objet reste au sol un jour et demi de jeu au lieu de cinq
/// minutes, le temps que l'éleveur passe, et s'empile encore avec le suivant.
const AGE_AU_SOL: i16 = -30_000;

/// Laisse un objet aux pieds d'une bête.
pub fn laisser(host: &mut dyn ServerHost, level: LevelRef, bete: EntityRef, objet: &str) -> bool {
    let (Some(p), Some(pile)) = (bete.position(host), reserves::objet(host, objet, 1)) else { return false };
    let Ok(Some(e)) = level.spawn_item(host, p[0], p[1] + 0.2, p[2], pile, 10) else { return false };
    let mut age = mod_api::Compound::new();
    age.insert("Age".into(), Tag::Short(AGE_AU_SOL));
    let _ = e.merge_nbt(host, age);
    true
}

/// Une vache ou un cheval adulte sur sa litière : un fumier tous les deux jours. Le compte part de la
/// première fois qu'on l'y voit.
pub fn produire(host: &mut dyn ServerHost, level: LevelRef, bete: EntityRef, kind: &str, sur_litiere: bool, maintenant: i64, b: &mut EtatBete) {
    if !sur_litiere || !regles::donne_du_fumier(kind) || LivingRef::new(bete).baby(host).unwrap_or(false) {
        return;
    }
    if b.fumier.is_none() {
        b.fumier = Some(maintenant);
    } else if elevage::attente(b.fumier, regles::REPOS_FUMIER, maintenant) == 0 && laisser(host, level, bete, FUMIER) {
        b.fumier = Some(maintenant);
    }
}
