//! Realistic Survival : température, saisons, météo, abri, soif, nutrition, cultures, élevage et
//! ambiance pour Horizon. Carte du code : `ARCHITECTURE.md`.
//!
//! Ce fichier ne contient aucune règle de jeu : chaque hook appelle une fonction de `jeu`
//! (règle 4 de l'architecture).

pub mod domaine;
pub mod jeu;

use mod_api::{
    self, BabyEntitySpawnEvent, BiomeColorsEvent, ClientHost, ClientTickPostEvent,
    ComputeFogColorEvent, Config, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent,
    CropGrowPreEvent, DataLoadContext, DataPackFilesEvent, DispenserActsEvent, EntityInteractEvent, EntityPlaceEvent,
    EntityTickListenedEvent, EntityTickPostEvent, ItemPickedUpEvent, MobSpawnPlacementCheckEvent, PlayerContainerCloseEvent,
    PlayerLoggedInEvent, SpawnCheck, SpawnReason,
    FillBucketEvent, Flow,
    GuiLayerDrawEvent, Hooks, HostSide, LevelRandomHost, LevelTickPostEvent,
    LivingEntityUseItemFinishEvent, LivingHealEvent, LoopContext, MusicLayersEvent,
    PlayerCloneEvent, PlayerDeepSleepEvent, PlayerDestroyedBlockEvent, PlayerLeavingEvent, PlayerLoggedOutEvent,
    PlayerTickPostEvent, RecipePropertyAddition, RecipePropertySetsEvent, RegisterCommandsEvent,
    RegisterConfigsEvent, RegisterGuiLayersEvent, RegistrationContext, RightClickBlockEvent,
    RightClickItemEvent, RunModCommandEvent, ServerHost, ShaderParamsEvent, SkyEnvironmentEvent,
    TriState,
};

use domaine::reglages::{Reglages, TEXTE_PAR_DEFAUT};
use jeu::etat::{self, MOD_ID, PARTAGE};
use jeu::{
    air, bouilloire, client, commandes, contenu, cultures, eau, ecran_titre, foyer, fraicheur, glace, gourde, hud, lave, mer,
    produits, reserves, serveur, sol,
};

const FICHIER_REGLAGES: &str = "realistic_survival.toml";

#[derive(Default)]
struct RealisticSurvival;

fn charger_reglages(mod_id: &str, fichier: &str, texte: &str) {
    if mod_id != MOD_ID || fichier != FICHIER_REGLAGES {
        return;
    }
    let (r, refus) = Reglages::depuis_texte(texte);
    // Le climat de la partie au journal ; un changement, aussi aux opérateurs (lot « amplitudes »).
    serveur::noter_le_climat(&r);
    // Au plus vingt lignes par chargement : un fichier cassé n'inonde pas le journal (G-C8).
    const REFUS_MAX: usize = 20;
    for ligne in refus.iter().take(REFUS_MAX) {
        serveur::journal(&format!("réglages : {ligne}"));
    }
    if refus.len() > REFUS_MAX {
        serveur::journal(&format!("réglages : {} autres lignes refusées, non détaillées", refus.len() - REFUS_MAX));
    }
    *PARTAGE.reglages.write().unwrap_or_else(|e| {
        PARTAGE.reglages.clear_poison();
        e.into_inner()
    }) = std::sync::Arc::new(r);
    REGLAGES_LUS.store(true, std::sync::atomic::Ordering::Relaxed);
    etat::reglages_changes();
}

/// Le fichier de réglages a-t-il été lu au moins une fois ? L'enregistrement du bouleau en dépend
/// (revue S3).
static REGLAGES_LUS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Le mod prend-il la teinte du bouleau à son compte ? Seulement si les saisons, l'ambiance et les
/// feuillus sont allumés au chargement (revue S3) ; un fichier pas encore lu compte comme les valeurs
/// par défaut (tout allumé). Changer ces réglages en cours de partie ne retire pas l'enregistrement :
/// le bouleau reprend alors la couleur du jeu (`client::couleurs_actives`), mais un autre mod qui
/// teinte le bouleau reste remplacé jusqu'au prochain démarrage.
fn prendre_le_bouleau() -> bool {
    let r = etat::reglages();
    let lus = REGLAGES_LUS.load(std::sync::atomic::Ordering::Relaxed);
    let prend = r.modules.saisons && r.modules.ambiance && r.feuillus;
    client::rapport_bouleau(&format!(
        "{} (réglages {})",
        if prend { "teinte prise par le mod, au rythme des saisons" } else { "couleur du jeu laissée" },
        if lus { "lus" } else { "pas encore lus, valeurs par défaut" },
    ));
    prend
}

#[mod_api::horizon_mod]
impl Hooks for RealisticSurvival {
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        glace::retenir_goutte(registrar.particle_key("minecraft:dripping_water"));
        serveur::retenir_detresse(registrar.particle_key("minecraft:angry_villager"));
        client::retenir_flocon(registrar.particle_key("minecraft:snowflake"));
        jeu::vent::retenir_poussiere(registrar.particle_key("minecraft:trail"));
        mer::declarer(registrar);
        registrar.register_key_mapping(hud::touche_detail());
        // Une glace ramassée entamée garde son froid restant, et le rend au bloc posé.
        for nom in glace::GLACES {
            let objet = registrar.item_key(nom);
            registrar.item_part(objet, glace::GlaceEntameeObjet);
        }
        // Lot B, l'eau : gourdes, tisane et boisson fraîche qui refroidissent, filtre à charbon.
        gourde::retenir(registrar);
        bouilloire::retenir(registrar);
        for nom in [gourde::CUIR, gourde::ISOTHERME] {
            let objet = registrar.item_key(nom);
            registrar.item_part(objet, gourde::GourdeObjet);
        }
        for nom in [gourde::TISANE, gourde::FRAICHE] {
            let objet = registrar.item_key(nom);
            registrar.item_part(objet, gourde::BoissonObjet);
        }
        let filtre = registrar.item_key(gourde::FILTRE);
        registrar.item_part(filtre, gourde::FiltreObjet);
        // Lot C : le masque et la bouteille d'air ne se réparent pas dans la grille.
        for nom in [air::MASQUE, air::BOUTEILLE] {
            let objet = registrar.item_key(nom);
            registrar.item_part(objet, air::NonReparable);
        }
        produits::declarer(registrar);
        // Lot « animaux » : le fumier date sa pose et refroidit.
        jeu::fumier::retenir(registrar);
        // Lot D : la terre paillée porte les cultures, le voile se pose sur elles, l'ombrière tient
        // sur ses piquets, la culture morte sur sa terre.
        cultures::retenir(registrar);
        // Lot A2 : le patron d'artisanat qui coud et découd doublures et enduit.
        jeu::vetements::retenir(registrar);
        // Lot « sol » : l'herbe reste de l'herbe sous la neige du mod.
        sol::retenir(registrar);
        // Partir et revenir : le patron qui double un sac de couchage.
        jeu::couchage::retenir(registrar);
        // Lot « cartes » : les cartes gagnées et les reliques.
        jeu::lieux::retenir(registrar);
        jeu::cartes_hiver::retenir(registrar);
        jeu::cartes_printemps::retenir(registrar);
        jeu::cartes_ete::retenir(registrar);
        jeu::cartes_automne::retenir(registrar);
    }

    fn blocks(&self, _context: &RegistrationContext, event: &mut mod_api::BlocksEvent<'_>) {
        // La bouilloire et le sel gemme (lot B) : leurs états et leur forme se déclarent en code.
        event.blocks.extend(contenu::blocs());
        event.blocks.extend(jeu::cartes_ete::blocs());
    }

    // ------------------------------------------------------------ réglages

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(Config::new(MOD_ID, ConfigKind::Common, TEXTE_PAR_DEFAUT).file(FICHIER_REGLAGES));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        charger_reglages(&event.config.mod_id, &event.config.file, &event.config.text);
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        charger_reglages(&event.config.mod_id, &event.config.file, &event.config.text);
    }

    // ------------------------------------------------------------ serveur

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(h) = host {
            serveur::tick_niveau(h, event.level);
            // Jour des saisons : vitesse de l'horloge de l'Overworld (lot « jour »).
            jeu::jour::tic(h, event.level);
            // Lot « cartes » : tirage, présage, début et fin des cartes.
            jeu::cartes::tic(h, event.level);
            if etat::game_time() % 20 == 0 {
                jeu::cartes_printemps::seconde_du_monde(h, event.level);
                jeu::cartes_ete::seconde_du_monde(h, event.level);
                jeu::cartes_automne::seconde_du_monde(h, event.level);
                jeu::cartes_hiver::seconde_du_monde(h, event.level);
                jeu::voyage::seconde_du_monde(h, event.level);
            }
            cultures::sonder_les_mures(h, event.level, etat::game_time());
            cultures::appliquer(h, event.level);
            glace::appliquer(h, event.level);
            // Lot « sol » : neige et feuilles mortes autour des joueurs, budget fixe par tic.
            sol::tic(h, event.level, etat::game_time());
            mer::appliquer(h, event.level);
            bouilloire::appliquer(h, event.level);
            foyer::appliquer(h, event.level);
            reserves::appliquer(h, event.level);
            jeu::fumier::appliquer(h, event.level);
            // Partir et revenir : ce que rend un lit parti, et les magnétites du présage.
            jeu::couchage::appliquer(h, event.level);
            jeu::voyage::ramasser_les_tentes(h, event.level);
            jeu::boussole::appliquer(h, event.level);
            jeu::thermique::garder_les_airs(h, event.level);
        }
    }

    fn chunk_load(&self, _host: &mut dyn ServerHost, event: &mut mod_api::ChunkLoadEvent<'_>) {
        // Les océans deviennent eau de mer, une fois par chunk (§8.5).
        mer::chunk_charge(event.dimension, event.chunk);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(h) = host else { return };
        let joueur = event.player;
        serveur::maintenir(h, joueur);
        air::maintenir(h, joueur);
        // Ce que le mod vient de refuser repart au client.
        jeu::renvoi::tic(h, joueur);
        jeu::musique::maintenir_serveur(h, joueur);
        let game_time = etat::game_time();
        eau::apres_remplissage(h, joueur, game_time);
        jeu::vent::arrivee(h, joueur);
        // Une fois par seconde, décalé d'un joueur à l'autre.
        if (game_time + (joueur.uuid() % 20) as i64) % 20 == 0 {
            jeu::debut::accueillir(h, joueur);
            serveur::tick_joueur(h, joueur);
            // Le vent qui pousse (lot « vent ») : envoyé au client, qui pousse le joueur.
            jeu::vent::seconde(h, joueur);
            // Musique d'ambiance (lot « musique ») : monstres hostiles à portée, feu de camp.
            jeu::musique::seconde_serveur(h, joueur);
            // L'air après la chaleur : la zone de la pièce vient d'avancer (lot C).
            air::seconde(h, joueur);
            // Partir et revenir : le chemin de la maison, le cœur doré d'une nuit au chaud.
            jeu::boussole::seconde(h, joueur);
            jeu::nuit::seconde(h, joueur);
            // Lot « cartes » : présage à dire, défis simples, carnet.
            jeu::cartes::seconde(h, joueur);
            jeu::cartes_printemps::seconde(h, joueur);
            jeu::cartes_ete::seconde(h, joueur);
            jeu::cartes_automne::seconde(h, joueur);
            jeu::cartes_hiver::seconde(h, joueur);
            jeu::voyage::seconde(h, joueur);
            // Toutes les 10 s : les foyers allumés de sa zone sont suivis (lot C, revue F2).
            if (game_time / 20 + (joueur.uuid() % 10) as i64) % 10 == 0 {
                foyer::retrouver(h, joueur);
                // Les bêtes réchauffent la pièce où elles sont (lot « animaux »).
                produits::chaleur_des_betes(h, joueur);
            }
        }
        // Une fois par minute, décalé d'un joueur à l'autre : la fraîcheur de ses vivres (lot E).
        if (game_time + (joueur.uuid() % fraicheur::PERIODE as u128) as i64) % fraicheur::PERIODE == 0 {
            fraicheur::inventaire(h, joueur);
        }
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut mod_api::PlayerTickPreEvent) {
        // Le vent pousse le joueur local du côté client, comme un tapis roulant (lot « vent »).
        if let HostSide::Client(h) = host {
            jeu::vent::tic_client(h, event.player);
            // La température du conteneur ouvert, pour son titre (règles du froid, 17/12/2026).
            fraicheur::tic_client(h, event.player);
        }
    }

    /// Un aliment congelé ne se mange pas (règles du froid, 17/12/2026) : la bouchée ne commence
    /// pas, des deux côtés, et le serveur dit pourquoi.
    fn living_entity_use_item_start(&self, host: HostSide, event: &mut mod_api::LivingEntityUseItemStartEvent<'_>) -> Flow {
        if fraicheur::refuse_de_manger(host, event.entity, event.stack) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        // Une gorgée de gourde : la gourde reste en main, une gorgée de moins, des deux côtés.
        // En créatif, rien ne s'use : la gourde reste telle quelle (revue de la passe 5).
        if event.entity.is_none() {
            let (creatif, reste) = match &host {
                HostSide::Server(h) => (
                    h.players().acting_player().and_then(|j| j.is_creative(*h)).unwrap_or(false),
                    gourde::apres_gorgee(*h, event.stack),
                ),
                HostSide::Client(h) => (
                    h.local_player().and_then(|j| j.is_creative(*h)).unwrap_or(false),
                    gourde::apres_gorgee(*h, event.stack),
                ),
            };
            if let Some(r) = reste {
                *event.result = Some(if creatif { event.stack.clone() } else { r });
            }
        }
        if let HostSide::Server(h) = host {
            serveur::objet_consomme(h, event.entity, event.stack);
            // Cartes de l'hiver : la tisane de la grippe, les végétaux du scorbut.
            jeu::cartes_hiver::mange(h, event.entity, event.stack);
            jeu::cartes_ete::consomme(h, event.entity, event.stack);
        }
    }

    /// Le joueur s'en va mais est encore là (inventaire intact, sauvegardé ensuite) : ses aliments,
    /// mains et sac, vieillissent jusqu'au départ (P5-E-M1). `player_logged_out` vient trop tard : le joueur
    /// n'est déjà plus dans la liste.
    fn player_leaving(&self, host: &mut dyn ServerHost, event: &mut PlayerLeavingEvent<'_>) {
        if let Some(j) = host.player(event.player) {
            jeu::renvoi::depart(host, j);
        }
        fraicheur::deconnexion(host, event.player);
        serveur::air_neuf(host, event.player);
        // Parti avant la fin de son chargement : son état attendait, il se garde.
        serveur::liberer_les_envois(host, event.player);
    }

    /// Le client a fini de charger : l'attente d'arrivée se termine (`serveur::client_charge`).
    fn player_client_loaded_world(&self, _host: &mut dyn ServerHost, event: &mut mod_api::PlayerClientLoadedWorldEvent<'_>) {
        serveur::client_charge(event.player);
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        serveur::depart(event.player);
        etat::oublier(event.player);
        fraicheur::oublier(event.player);
        jeu::thermique::oublier(event.player);
        eau::oublier(event.player);
        gourde::oublier(event.player);
        contenu::oublier(event.player);
        air::oublier(event.player);
        sol::oublier(event.player);
        jeu::vent::oublier(event.player);
        jeu::musique::oublier_serveur(event.player);
        jeu::boussole::oublier(event.player);
        jeu::renvoi::oublier(event.player);
        jeu::nuit::oublier(event.player);
        jeu::debut::oublier(event.player);
        jeu::cartes::oublier(event.player);
        jeu::cartes_depots::oublier(event.player);
        jeu::cartes_printemps::oublier(event.player);
        jeu::cartes_ete::oublier(event.player);
        jeu::cartes_automne::oublier(event.player);
        jeu::cartes_hiver::oublier(event.player);
        jeu::voyage::oublier(event.player);
    }

    fn block_changed(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockChangedEvent) {
        let dimension = cultures::nom_dimension(event.dimension);
        // Une culture partie (eau, piston, villageois) : sa date « sans ciel » sera effacée (lot D).
        cultures::bloc_change(level, event.dimension, [event.pos.x, event.pos.y, event.pos.z], event.old, event.new);
        // Un feu allumé sous une eau, un chaudron rempli, une bouilloire posée (lot B).
        bouilloire::bloc_change(level, &dimension, [event.pos.x, event.pos.y, event.pos.z], event.new);
        // Un lit doublé, un sac ou une magnétite du présage partis (lot « partir et revenir »).
        jeu::couchage::bloc_change(level, event.dimension, [event.pos.x, event.pos.y, event.pos.z], event.old, event.new);
        jeu::boussole::bloc_change(level, &dimension, [event.pos.x, event.pos.y, event.pos.z], event.old, event.new);
        jeu::voyage::bloc_change(level, &dimension, [event.pos.x, event.pos.y, event.pos.z], event.old, event.new);
        // Tout bloc changé (piston, explosion, commande, eau) : la chaleur relit sa tranche au tick
        // suivant, au lieu d'attendre son tour de balayage (O1).
        if jeu::thermique::aucune_zone() {
            return;
        }
        // La neige et les feuilles mortes que le mod pose et retire laissent passer l'air : leur
        // tranche attend son tour (lot « sol »).
        if sol::change_sans_effet_thermique(level, event.old, event.new) {
            return;
        }
        jeu::thermique::bloc_change(Some(&dimension), [event.pos.x, event.pos.y, event.pos.z]);
    }

    fn block_form(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockFormEvent) -> Flow {
        // L'air du mod décide où la neige du jeu tombe et où son eau gèle (lot « sol », C1 et C13).
        if sol::forme_du_jeu_refusee(level, event.dimension, [event.pos.x, event.pos.y, event.pos.z], event.to) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn moisture_change(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::MoistureChangeEvent) -> Flow {
        // La terre paillée garde son humidité (lot D, revue F1).
        if cultures::garde_l_humidite(level, [event.pos.x, event.pos.y, event.pos.z], event.from, event.to) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn bonemeal(&self, host: HostSide, event: &mut mod_api::BonemealEvent<'_>) -> Flow {
        // La poudre d'os ne force pas une culture que le froid, la chaleur ou la cave arrêtent
        // (lot D, revue F2). Le serveur décide ; le client laisse faire.
        let HostSide::Server(h) = host else { return Flow::Continue };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if cultures::poudre_d_os(h, event.dimension, pos, event.state) == Some(false) {
            if let Some(j) = event.player.and_then(|p| h.player(p)) {
                eau::dire(h, j, "poudre_refusee", vec![]);
                jeu::renvoi::demander(h, j);
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    // Écouté en dernier : un mod qui protège une zone a pu refuser la casse avant que le mod ne
    // casse lui-même la glace (un refus saute cet écouteur).
    #[listener(priority = i32::MIN)]
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut mod_api::BreakBlockEvent<'_>) -> Flow {
        // La glace se récolte à la pioche : le mod casse le bloc lui-même, le jeu n'en fait rien.
        if glace::recolter(host, event.pos, event.state) {
            bloc_retire(host, event.pos);
            return Flow::Cancel;
        }
        jeu::couchage::avant_la_casse(host, event.pos);
        jeu::voyage::avant_la_casse(host, event.pos);
        jeu::cartes_ete::avant_la_casse(host, event.pos, event.state);
        Flow::Continue
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        bloc_retire(host, [event.pos[0], event.pos[1], event.pos[2]]);
        // Une litière cassée ne repousse pas avant l'automne suivant (lot « sol », C9).
        let nom = jeu::lecture::info(host, event.state).nom;
        let joueur = host.players().acting_player();
        // Cartes du printemps : un seigle ou une orge du nord.
        jeu::cartes_printemps::moisson(host, joueur, event.pos, event.state);
        sol::bloc_casse(host, joueur, event.pos, &nom);
        jeu::musique::sur_bloc_casse(joueur, event.pos, &nom);
        jeu::cartes_ete::bloc_casse(host, joueur, event.pos, &nom);
    }

    // Écouté en dernier : un mod qui protège un coffre a pu refuser l'ouverture avant ; le titre ne
    // garde alors pas la température d'un menu qui ne s'ouvre pas (revue du froid, 17/12/2026).
    #[listener(priority = i32::MIN)]
    fn container_opened(&self, host: &mut dyn ServerHost, event: &mut mod_api::ContainerOpenedEvent<'_>) -> Flow {
        let Some(joueur) = host.player(event.player) else { return Flow::Continue };
        jeu::renvoi::conteneur_ouvert(host, joueur, event.pos);
        // Le titre d'un conteneur dit sa température ; un menu sans bloc efface celle d'avant.
        fraicheur::montrer_temperature(host, joueur, event.pos);
        // Les vivres d'un coffre vieillissent du temps passé dedans, avant d'être vus (lot E).
        if let Some(pos) = event.pos {
            fraicheur::solder_le_sac(host, joueur);
            jeu::fours::revoir(host, joueur, pos, false, false);
            fraicheur::conteneur(host, joueur, pos);
            // Lot « cartes » : le sel rangé pour un défi se compte de l'ouverture à la fermeture.
            jeu::cartes_depots::ouvert(host, joueur, pos);
        }
        Flow::Continue
    }

    // Écouté en dernier : un mod qui protège une zone a pu refuser le clic avant (revue S4 du lot D).
    #[listener(priority = i32::MIN)]
    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent) -> Flow {
        // Un seau vide sur un chaudron de lave : refusé par le serveur (§8.5, lave).
        // Porte, trappe ou bloc posé contre celui-ci : la chaleur relit ces blocs sans attendre son tour.
        // Une bouteille d'eau sur un feu de camp : le jeu la pose sur le feu, qui la fait bouillir
        // (recettes du mod). L'eau de mer est refusée et le clic s'arrête là ; sans cela le joueur
        // boirait aussitôt sa bouteille.
        let c = event.click;
        let bout = match host {
            HostSide::Server(h) => {
                let joueur = h.player(c.player);
                eau::attendre_une_reponse(c.player);
                if let Some(j) = joueur
                    && lave::chaudron_refuse(h, j, c.pos, c.stack)
                {
                    jeu::renvoi::demander(h, j);
                    *event.cancellation_result = mod_api::InteractionResult::Fail;
                    return Flow::Cancel;
                }
                let dimension = joueur.and_then(|j| j.dimension(h)).map(|d| d.to_string());
                jeu::thermique::bloc_change(dimension.as_deref(), c.pos);
                // La bouilloire et le chaudron (lot B) : le mod verse, puise, note l'eau. Seulement
                // là où le joueur peut construire et se servir de son objet (revue S4 du lot D).
                joueur.filter(|j| peut_construire(h, *j, c.pos, c.hit.face, c.stack)).is_some_and(|joueur| {
                    let pris = jeu::cartes_ete::clic(h, joueur, c.hand, c.pos, c.hit.face, c.stack)
                    // Cartes du printemps d'abord : la jarre à semer, le miel d'un nid.
                        || jeu::cartes_printemps::clic_bloc(h, joueur, c.hand, c.pos, c.stack)
                        || eau::clic_bloc(h, joueur, c.pos, c.stack)
                        // Partie « voyage » : monter et plier une tente, l'eau sur le réchaud.
                        || jeu::voyage::clic(h, joueur, c.hand, c.pos, c.hit.face, c.stack)
                        || jeu::cartes_hiver::clic(h, joueur, c.hand, c.pos, c.stack)
                        || bouilloire::clic(h, joueur, c.hand, c.pos, c.stack)
                        || foyer::clic(h, joueur, c.hand, c.pos, c.stack)
                        || air::clic_pompe(h, joueur, c.hand, c.pos, c.stack, etat::game_time())
                        || cultures::clic(h, joueur, c.hand, c.pos, c.hit.face, c.stack)
                        || reserves::clic(h, joueur, c.hand, c.pos, c.stack)
                        || jeu::couchage::clic(h, joueur, c.hand, c.pos, c.stack)
                        || jeu::cartes_automne::clic_bloc(h, joueur, c.hand, c.pos, c.stack);
                    if pris {
                        // Un bloc ou un seau gardé en main : le client a pu le poser ou le remplir d'avance.
                        if c.stack.is_some_and(|s| jeu::renvoi::joue_d_avance(h, s)) {
                            jeu::renvoi::si_refus(h, joueur, c.hand, c.stack);
                        }
                        return true;
                    }
                    if sol::houe_sur_litiere(h, joueur, c.hand, c.pos, c.stack) {
                        jeu::musique::marquer_jardinage(joueur.uuid(), c.pos);
                        return true;
                    }
                    jeu::musique::sur_clic_jardinage(h, joueur, c.pos, c.stack);
                    false
                })
            }
            // Côté client, le même droit de construire que le serveur : sans lui, le clic suit son cours
            // et le serveur refuse (revue S4 et S10 du lot D).
            HostSide::Client(h) => h.local_player().filter(|j| j.may_build(h).unwrap_or(false)).is_some_and(|joueur| {
                joueur.level(h).is_some_and(|level| {
                    matches!(eau::sur_le_feu(h, level, c.pos, c.stack), eau::Feu::Refus(_))
                        || jeu::voyage::clic_client(h, joueur, level, c.hand, c.pos, c.hit.face, c.stack)
                        || jeu::cartes_hiver::clic_client(h, joueur, level, c.pos, c.stack)
                        || jeu::cartes_ete::clic_client(h, level, c.pos, c.stack)
                        || bouilloire::clic_client(h, joueur, level, c.hand, c.pos, c.stack)
                        || foyer::clic_client_des_mains(h, joueur, level, c.hand, c.pos, c.stack)
                        || air::clic_pompe_client(h, level, c.pos, c.stack)
                        || cultures::clic_client(h, level, c.pos, c.hit.face, c.stack)
                        || reserves::clic_client(h, level, c.hand, c.pos, c.stack)
                        || jeu::couchage::clic_client(h, joueur, level, c.hand, c.pos, c.stack)
                        || jeu::cartes_automne::clic_client(h, level, c.pos, c.stack)
                })
            }),
        };
        if bout {
            *event.cancellation_result = mod_api::InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn cauldron_level_changed(
        &self,
        _level: &dyn mod_api::LevelHost,
        event: &mut mod_api::CauldronLevelChangedEvent<'_>,
    ) -> Flow {
        // « La sécheresse » : un chaudron ne se remplit plus tout seul.
        if jeu::cartes_ete::chaudron_reste_vide(event.from_level, event.to_level, event.reason) {
            return Flow::Cancel;
        }
        // La pluie remplit un chaudron : une eau pure, qui croupira (lot B, cahier §9.3).
        let dimension = cultures::nom_dimension(event.dimension);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        bouilloire::niveau_change(&dimension, pos, event.from_level, event.to_level, event.reason);
        Flow::Continue
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut mod_api::ServerStoppingEvent) {
        // L'horloge repart à la vitesse du jeu avant la sauvegarde de fin (lot « jour »).
        jeu::jour::arret(host);
        // Les pillards en fuite rendent ce qu'ils emportaient (cartes de l'automne).
        jeu::cartes_automne::arret(host);
        for uuid in etat::joueurs_retenus() {
            serveur::liberer_les_envois(host, uuid);
        }
    }

    fn server_stopped(&self, _host: &mut dyn ServerHost, _event: &mut mod_api::ServerStoppedEvent) {
        // Un monde se ferme : en solo, le suivant s'ouvre dans le même processus (G-F3).
        etat::oublier_le_monde();
        serveur::oublier_le_monde();
        cultures::oublier_le_monde();
        glace::oublier_le_monde();
        sol::oublier_le_monde();
        jeu::jour::oublier_le_monde();
        mer::oublier_le_monde();
        eau::oublier_le_monde();
        bouilloire::oublier_le_monde();
        gourde::oublier_le_monde();
        contenu::oublier_le_monde();
        jeu::thermique::oublier_le_monde();
        foyer::oublier_le_monde();
        air::oublier_le_monde();
        produits::oublier_le_monde();
        jeu::fumier::oublier_le_monde();
        reserves::oublier_le_monde();
        fraicheur::oublier_le_monde();
        jeu::vent::oublier_le_monde();
        jeu::musique::oublier_le_monde();
        jeu::couchage::oublier_le_monde();
        jeu::boussole::oublier_le_monde();
        jeu::renvoi::oublier_le_monde();
        jeu::nuit::oublier_le_monde();
        jeu::debut::oublier_le_monde();
        jeu::cartes::oublier_le_monde();
        jeu::cartes_depots::oublier_le_monde();
        jeu::cartes_printemps::oublier_le_monde();
        jeu::cartes_ete::oublier_le_monde();
        jeu::cartes_automne::oublier_le_monde();
        jeu::cartes_hiver::oublier_le_monde();
        jeu::voyage::oublier_le_monde();
    }

    fn client_disconnecting(
        &self,
        host: &dyn mod_api::ClientHost,
        _event: &mut mod_api::ClientDisconnectingEvent,
    ) {
        etat::oublier_la_vue_client();
        client::oublier_les_couleurs();
        hud::oublier();
        jeu::ciel::quitter_le_monde();
        jeu::vent::oublier_client();
        fraicheur::oublier_client();
        jeu::musique::oublier_client(host);
        jeu::cartes::oublier_client();
        jeu::voyage::oublier_client();
        jeu::cartes_hiver::oublier_client();
        jeu::cartes_automne::oublier_client();
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut mod_api::LootDropsEvent<'_>) {
        // Graines de lin : seulement l'herbe des plaines (le filtre de biome des tables est ignoré).
        contenu::filtrer_chute(host, event.context, event.drops);
        produits::laine_tondue(host, event.context, event.drops);
        jeu::cartes_ete::moisson(host, event.context, event.drops);
        // Cartes de l'automne : bûche malade, forêt généreuse, bêtes grasses.
        jeu::cartes_automne::butin(host, event.context, event.drops);
    }

    // ------------------------------------------------------------ cartes de l'été

    /// Le feu d'une pierre tombée du ciel reste près de son cratère ; celui du bûcher (hiver), sur son tas.
    fn block_spread(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockSpreadEvent<'_>) -> Flow {
        let (de, vers) = ([event.from.x, event.from.y, event.from.z], [event.to.x, event.to.y, event.to.z]);
        if event.kind == "fire" && (jeu::cartes_ete::feu_retenu(level, event.dimension, de, vers) || jeu::cartes_hiver::feu_retenu(de, vers)) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn block_burn(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockBurnEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        // Le feu des pierres reste borné (été) ; le bûcher ne se consume pas avant l'aube (hiver).
        if jeu::cartes_ete::feu_retenu(level, event.dimension, pos, pos) || jeu::cartes_hiver::epargne_par_le_feu(pos) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Une bûche écorcée compte pour « L'écorce amère ».
    #[listener(priority = i32::MIN)]
    fn block_tool_modification(&self, _host: &dyn mod_api::Host, event: &mut mod_api::BlockToolModificationEvent<'_>) -> Flow {
        jeu::cartes_ete::coup_de_hache(event);
        Flow::Continue
    }

    /// Cartes de l'automne : le chat d'un village ou d'une cabane, un raid repoussé.
    fn entity_tame(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityTameEvent<'_>) {
        jeu::cartes_automne::apprivoise(host, event.entity, event.kind, event.owner);
    }

    fn raid_state_change(&self, host: &mut dyn ServerHost, event: &mut mod_api::RaidStateChangeEvent<'_>) {
        jeu::cartes_automne::raid(host, event.pos, event.state);
    }

    /// Lot « cartes » : la relique d'un défi dans le premier coffre rempli près de son lieu.
    fn container_loot_filled(&self, _level: &dyn mod_api::LevelHost, event: &mut mod_api::ContainerLootFilledEvent<'_>) {
        jeu::lieux::butin(event.context, event.drops);
    }

    /// Lot « cartes » : un monstre vaincu près du lieu d'un défi.
    #[listener(priority = i32::MIN)]
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDeathEvent<'_>) -> Flow {
        jeu::cartes::mort(host, event.entity, event.kind, event.source);
        jeu::cartes_hiver::mort(host, event.entity, event.kind, event.source);
        jeu::cartes_ete::mort(host, event.kind, event.source);
        Flow::Continue
    }

    fn loot_table_load(&self, _context: &dyn DataLoadContext, event: &mut mod_api::LootTableLoadEvent<'_>) {
        // Fourrure des animaux, graines de lin dans l'herbe des plaines (lot A1).
        // Un pool n'est ajouté que si ses objets sont au registre (revue S1 du lot D).
        let objets = _context.registry("minecraft:item");
        let existe = |n: &str| objets.as_ref().is_none_or(|o| o.iter().any(|i| i == n));
        contenu::completer_butin(event.id, event.table, etat::reglages().roles_des_betes, &existe);
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        // Faire bouillir l'eau sur un feu de camp, comme on y cuit un aliment.
        event.files.extend(eau::recettes_du_feu());
    }

    fn recipe_property_sets(
        &self,
        _context: &dyn DataLoadContext,
        event: &mut RecipePropertySetsEvent<'_>,
    ) {
        // Le feu de camp accepte les bouteilles et les gourdes d'eau (ses recettes disent lesquelles).
        let mut au_feu = vec!["minecraft:potion".to_string()];
        au_feu.extend(gourde::SUR_LE_FEU.iter().map(|s| s.to_string()));
        event.additions.push(RecipePropertyAddition::new("minecraft:campfire_input", au_feu));
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Server(h) = host
            && let Some(joueur) = h.player(event.click.player)
        {
            // L'objet d'un défi (lot « cartes ») ; la serviette sèche ; tout autre objet passe à l'eau
            // (bouteille vide tendue vers l'eau).
            if !jeu::cartes::clic_objet(h, joueur, event.click.hand, event.click.stack)
                && !jeu::cartes_printemps::clic_objet(h, joueur, event.click.stack)
                && !jeu::cartes_automne::clic_objet(h, joueur, event.click.stack)
                && !contenu::clic_objet(h, joueur, event.click.hand, event.click.stack, etat::game_time())
                && !air::clic_objet(h, joueur, event.click.hand, event.click.stack, etat::game_time())
            {
                eau::clic_objet(h, joueur, event.click.stack, etat::game_time());
            }
        }
        Flow::Continue
    }

    fn fill_bucket(&self, host: &mut dyn ServerHost, event: &mut FillBucketEvent<'_>) -> Flow {
        // La lave ne se transporte pas (§8.5).
        if lave::seau_refuse(host, event.stack, event.pos) {
            if let Some(j) = host.players().acting_player() {
                jeu::renvoi::demander(host, j);
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn dispenser_acts(
        &self,
        host: &mut dyn ServerHost,
        event: &mut DispenserActsEvent<'_>,
    ) -> Option<mod_api::Dispensed> {
        lave::distributeur(host, event.dimension, event.pos, event.facing, event.stack)
    }

    fn sleep_finished_time(&self, host: &mut dyn ServerHost, event: &mut mod_api::SleepFinishedTimeEvent<'_>) -> Flow {
        // La nuit saute vraiment : les pièces et les foyers la passent (lot C, revue S4), comptée
        // en temps réel (lot « jour ») sur le saut que `time_skip` entend, réglages des mods compris.
        if !event.cancelled {
            // Le froid réveille avant l'aube : l'horloge ne saute que jusque-là (lot « partir et revenir »).
            // Un mauvais rêve aussi (cartes de l'été) : le premier des deux.
            let froid = jeu::nuit::reveil_anticipe(host, event.dimension, event.current, event.new_time);
            let reve = jeu::cartes_ete::mauvais_reve(host, event.dimension, event.current, event.new_time, froid);
            if let Some(t) = froid.into_iter().chain(reve).min() {
                *event.adjustment = mod_api::ClockAdjustment::Absolute(t);
            }
            serveur::nuit_annoncee(host, event.dimension, event.current);
        }
        Flow::Continue
    }

    // ------------------------------------------------------------ partir et revenir

    /// On ne se couche pas si froid qu'on se réveillerait aussitôt.
    fn player_bed_enter(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerBedEnterEvent<'_>) -> Flow {
        if jeu::nuit::coucher_refuse(host, event.player, event.pos) { Flow::Cancel } else { Flow::Continue }
    }

    /// Un sac de couchage ne déplace pas le point de réapparition.
    fn player_set_spawn(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerSetSpawnEvent<'_>) -> Flow {
        if jeu::couchage::reapparition_refusee(host, event.dimension, event.pos, event.forced) { Flow::Cancel } else { Flow::Continue }
    }

    /// La boussole reliée ne tombe pas à la mort.
    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut mod_api::LivingDropsEvent<'_>) -> Flow {
        if let Some(uuid) = event.player {
            jeu::boussole::mort(host, uuid, event.drops);
        }
        // Cartes de l'hiver : la meute emporte sa proie.
        jeu::cartes_hiver::butin(host, event.entity, event.source, event.drops);
        Flow::Continue
    }

    fn player_changed_dimension(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerChangedDimensionEvent<'_>) {
        jeu::boussole::change_de_dimension(host, event.player, event.from, event.to);
    }

    fn block_drops(&self, level: &dyn mod_api::LevelHost, event: &mut mod_api::BlockDropsEvent<'_>) -> Flow {
        // Cartes du printemps : les pommes et les ruches.
        jeu::cartes_printemps::butin(level, event);
        if jeu::boussole::est_magnetite(level, event.state) {
            let dimension = cultures::nom_dimension(event.dimension);
            jeu::boussole::casse(&dimension, [event.pos.x, event.pos.y, event.pos.z], event.breaker, event.drops);
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        jeu::cartes_hiver::coeur_du_grinceur(level, event.state, pos, event.breaker.is_some(), event.drops);
        Flow::Continue
    }

    fn explosion_detonate(&self, _host: &mut dyn ServerHost, event: &mut mod_api::ExplosionDetonateEvent<'_>) {
        jeu::boussole::epargner(event.dimension, event.blocks);
    }

    fn time_skip(&self, host: &mut dyn ServerHost, event: &mut mod_api::TimeSkipEvent<'_>) -> Flow {
        if !event.cancelled {
            serveur::temps_saute(host, event.dimension, event.from, event.to, event.cause);
        }
        Flow::Continue
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut mod_api::BuildCreativeModeTabContentsEvent<'_>,
    ) {
        // Les objets du mod dans les onglets du jeu, lus dans la déclaration des objets.
        contenu::remplir_onglet(host, event.tab, event.items);
    }

    fn player_deep_sleep(&self, host: &mut dyn ServerHost, event: &mut PlayerDeepSleepEvent<'_>) {
        serveur::nuit_au_lit(host, event.player);
    }

    fn living_heal(&self, context: &dyn LoopContext, event: &mut LivingHealEvent<'_>) -> Flow {
        // Soif ou maladie : la régénération naturelle s'arrête (§9.1 et §9.4). Côté serveur
        // seulement : les numéros d'entité du client ne sont pas ceux de la table (G-C4).
        if context.side() == mod_api::LoopSide::Server
            && (serveur::soin_refuse(event.entity, event.amount) || jeu::cartes_hiver::soin_refuse(event.entity, event.amount))
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn player_clone(&self, host: &mut dyn ServerHost, event: &mut PlayerCloneEvent<'_>) {
        serveur::reapparition(host, event.player, event.was_death);
        fraicheur::oublier(event.player);
        air::oublier(event.player);
        // Le vent repart tout de suite pour le joueur réapparu (revue F6 de la troisième passe).
        jeu::vent::oublier(event.player);
        jeu::musique::oublier_serveur(event.player);
        jeu::cartes::renaissance(event.player);
        jeu::cartes_printemps::renaissance(event.player);
        if event.was_death {
            jeu::cartes_ete::renaissance(host, event.player);
        }
    }

    fn living_damage_post(&self, _level: &mut dyn LevelRandomHost, event: &mut mod_api::LivingDamagePostEvent<'_>) {
        jeu::musique::sur_degats(event.entity, event.source);
    }

    #[listener(priority = i32::MIN)]
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut mod_api::AttackEntityEvent<'_>) -> Flow {
        // Cartes du printemps : un éternuement fait rater le coup.
        if jeu::cartes_printemps::coup_rate(host) {
            return Flow::Cancel;
        }
        jeu::musique::sur_attaque(host, event.entity, event.kind);
        Flow::Continue
    }

    /// Cartes du printemps : le berger d'à côté.
    fn trade_with_villager(&self, host: &mut dyn ServerHost, event: &mut mod_api::TradeWithVillagerEvent<'_>) {
        jeu::cartes_printemps::echange(host, event.merchant);
    }

    #[listener(priority = i32::MIN)]
    fn living_change_target(&self, host: &dyn mod_api::Host, event: &mut mod_api::LivingChangeTargetEvent<'_>) -> Flow {
        jeu::musique::sur_cible_monstre(host, event.mob, *event.new_target);
        Flow::Continue
    }

    /// Sans ce oui, le jeu ne dit le tic d'aucune bête : `entity_tick_post` n'était jamais appelé
    /// (essai du lot E, 15/12/2026) et le stress des bêtes ne tournait pas.
    fn entity_tick_listened(&self, _host: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        if etat::reglages().modules.elevage {
            event.listened = true;
        }
    }

    fn entity_leave_level(&self, _host: &mut dyn ServerHost, event: &mut mod_api::EntityLeaveLevelEvent<'_>) {
        produits::oublier_la_bete(event.entity, event.kind);
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
        serveur::tick_bete(host, event.dimension, event.entity, event.kind);
    }

    fn baby_entity_spawn(
        &self,
        host: &mut dyn ServerHost,
        event: &mut BabyEntitySpawnEvent<'_>,
    ) -> Flow {
        if serveur::naissance_permise(host, event.parent, event.kind, event.player)
            && jeu::cartes_printemps::naissance_permise(host, event.parent, event.kind, event.player)
        {
            // Les parents d'un petit sont des bêtes d'élevage (lot E, A1).
            serveur::parents_d_elevage(host, event.parent, event.partner);
            jeu::cartes_printemps::jumeaux(host, event.parent, event.kind, event.player);
            Flow::Continue
        } else {
            Flow::Cancel
        }
    }

    /// Accroupi main vide : l'état d'une bête ; l'hiver, sa nourriture tendue la nourrit (lot E, E1
    /// et A1). Le serveur seul décide.
    fn entity_interact(&self, host: HostSide, event: &mut EntityInteractEvent<'_>) -> Option<mod_api::InteractionResult> {
        let HostSide::Server(h) = host else { return None };
        let joueur = h.players().acting_player()?;
        // Cartes de l'hiver : la disette vide les vivres du marchand avant qu'il montre ses offres.
        jeu::cartes_hiver::marchand(h, joueur, event.entity, event.kind);
        let arrete = jeu::cartes_ete::soufrer(h, joueur, event.entity, event.kind, event.hand, event.stack)
            || jeu::cartes_ete::soigner(h, joueur, event.entity, event.kind, event.hand, event.stack)
            || jeu::cartes_printemps::nourrir_la_mere(h, joueur, event.entity, event.kind, event.hand, event.stack)
            || produits::traite_refusee(h, joueur, event.entity, event.kind, event.stack)
            // Lot « animaux » : la soupe d'un bol par jour, la brosse, la couverture du cheval.
            || produits::soupe_refusee(h, joueur, event.entity, event.kind, event.stack)
            || produits::brosser(h, joueur, event.entity, event.kind, event.hand, event.stack)
            || produits::couvrir(h, joueur, event.entity, event.kind, event.hand, event.stack)
            || serveur::bete_cliquee(h, joueur, event.entity, event.kind, event.hand, event.stack);
        if arrete {
            // Le seau de lait ou le bol de soupe refusé, que le client a cru remplir.
            jeu::renvoi::si_refus(h, joueur, event.hand, event.stack);
        }
        arrete.then_some(mod_api::InteractionResult::Success)
    }

    /// Le lait, les œufs et la laine suivent la saison et le stress (§10 B).
    fn player_milk_entity(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerMilkEntityEvent<'_>) {
        produits::traite_faite(host, event.entity_id, event.entity);
    }

    fn player_shear_entity(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerShearEntityEvent<'_>) -> Flow {
        if produits::tonte_permise(host, event.player, event.entity_id) { Flow::Continue } else { Flow::Cancel }
    }

    fn block_shear_entity(&self, host: &mut dyn ServerHost, event: &mut mod_api::BlockShearEntityEvent<'_>) {
        produits::laine_du_distributeur(host, event.entity, event.kind);
    }

    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut mod_api::EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind != "minecraft:item" {
            return Flow::Continue;
        }
        if !event.loaded_from_disk && produits::oeuf_retenu(host, event.entity, event.pos) {
            return Flow::Cancel;
        }
        if let Some(e) = host.entity(event.entity) {
            jeu::renvoi::au_sol(host, e);
        }
        Flow::Continue
    }

    /// Une bête de la table n'apparaît pas d'elle-même là où il fait trop froid ou trop chaud pour
    /// qu'elle survive (lot E, demande de Kolann du 15/12/2026). Seule l'apparition naturelle.
    fn mob_spawn_placement_check(&self, host: &dyn mod_api::Host, event: &mut MobSpawnPlacementCheckEvent<'_>) {
        if event.reason != SpawnReason::Natural || event.spawner.is_some() {
            return;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if serveur::apparition_refusee(host, event.level, event.dimension, event.kind, pos) {
            *event.result = SpawnCheck::Fail;
        } else if !event.default_result && sol::naissance_sur_la_neige(host, event.level, event.kind, pos) {
            // L'herbe sous la neige du mod reste une herbe pour les bêtes (lot « sol », F13).
            *event.result = SpawnCheck::Succeed;
        } else {
            jeu::cartes_hiver::apparition(host, event);
        }
    }

    // ------------------------------------------------------------ cartes de l'hiver

    fn mob_spawn_position_check(&self, host: &dyn mod_api::Host, event: &mut mod_api::MobSpawnPositionCheckEvent<'_>) {
        jeu::cartes_hiver::place(host, event);
    }

    fn item_fished(&self, host: &mut dyn ServerHost, event: &mut mod_api::ItemFishedEvent<'_>) -> Flow {
        // La crue double la pêche, la disette et l'océan gelé la règlent.
        jeu::cartes_printemps::peche(event.drops);
        jeu::cartes_hiver::peche(host, event.player, event.fished.position, event.drops);
        Flow::Continue
    }

    fn player_trade(&self, host: &mut dyn ServerHost, event: &mut mod_api::PlayerTradeEvent<'_>) {
        jeu::cartes_hiver::echange(host, event.player);
    }

    #[listener(priority = i32::MIN)]
    fn animal_tame(&self, host: &mut dyn ServerHost, event: &mut mod_api::AnimalTameEvent<'_>) -> Flow {
        jeu::cartes_hiver::apprivoisee(host, event.tamer, event.entity, event.kind);
        Flow::Continue
    }

    /// Une litière posée marque l'étable (lot E, A1 et A3) ; refusée par le quota de son chunk, la
    /// pose est annulée et le joueur le sait.
    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(placeur) = event.placer else { return Flow::Continue };
        let joueur = placeur.uuid(host).and_then(|u| host.player(u));
        // Une pose refusée laisse le bloc au joueur, et son client l'a déjà retiré de sa main.
        let refuser = |host: &mut dyn ServerHost| {
            if let Some(j) = joueur {
                jeu::renvoi::demander(host, j);
            }
            Flow::Cancel
        };
        if !jeu::couchage::pose(host, event) || !jeu::cartes_printemps::pose(host, event) {
            return refuser(host);
        }
        jeu::boussole::pose(host, event);
        jeu::debut::pose(host, event);
        jeu::cartes_ete::pose(host, event);
        jeu::cartes_automne::pose(host, event);
        let est_litiere = host.block_state_string(event.state).is_some_and(|t| t.split('[').next() == Some(reserves::LITIERE));
        if !est_litiere {
            return Flow::Continue;
        }
        let Some(level) = placeur.level(host) else { return Flow::Continue };
        match reserves::litiere_posee(level, pos) {
            Ok(()) => Flow::Continue,
            Err(cle) => {
                if let Some(j) = joueur {
                    eau::dire(host, j, cle, vec![]);
                }
                refuser(host)
            }
        }
    }

    /// Un aliment ramassé sans marque de fraîcheur est marqué frais (lot E, F6).
    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        fraicheur::ramasse(host, event.player, event.item);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        // D'abord les pièces privées : celle d'un monde de l'alpha.4 part encore une fois, à son joueur seul.
        for (nom, e) in etat::rendre_privees(host.attachments(), event.player) {
            serveur::journal(&format!("{nom} : ne se réserve pas au joueur ({e:?})"));
        }
        // Rien ne part au client pendant ses premières secondes (coupure « Backpressure »).
        serveur::arrivee(event.player);
        jeu::cartes::arrivee(host, event.player);
        jeu::renvoi::arrivee(event.player);
        if let Some(j) = host.player(event.player) {
            // Le tout premier message d'un monde neuf, avant tout le reste.
            jeu::debut::arrivee(host, j);
            // L'inventaire ne vieillit pas hors ligne (lot E, E16).
            fraicheur::connexion(host, j);
        }
    }

    fn player_container_close(&self, host: &mut dyn ServerHost, event: &mut PlayerContainerCloseEvent<'_>) {
        // Les vivres laissés dans un coffre notent la température du lieu à la fermeture (lot E, E16).
        if let Some(pos) = event.pos
            && let Some(j) = host.player(event.player)
        {
            jeu::renvoi::nettoyer_le_conteneur(host, j, pos);
            fraicheur::conteneur_ferme(host, j, pos);
            jeu::cartes_depots::ferme(host, j, pos);
        }
    }

    fn crop_grow_pre(&self, level: &mut dyn LevelRandomHost, event: &mut CropGrowPreEvent<'_>) {
        let dimension = cultures::nom_dimension(event.dimension);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let avis = cultures::pousse(level, &dimension, pos, event.state, etat::game_time());
        if avis != TriState::Default {
            *event.result = avis;
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        commandes::enregistrer(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        commandes::executer(host, event.source, event.command)
    }

    // ------------------------------------------------------------ client

    /// La ligne de la boussole laisse lire les messages du jeu.
    fn client_chat_received(&self, _host: &mut dyn ClientHost, event: &mut mod_api::ClientChatReceivedEvent<'_>) -> Flow {
        if event.system && event.overlay && jeu::boussole::cede_la_place(event.message) { Flow::Cancel } else { Flow::Continue }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        ecran_titre::tick(host);
        client::tick(host);
        jeu::couchage::reconnaitre(host);
        jeu::ciel::tick(host);
        jeu::musique::tick_client(host);
        jeu::cartes_hiver::tic_client(host);
        jeu::cartes_automne::tic_client(host);
    }

    fn screen_opening(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::ScreenOpeningEvent<'_>,
    ) -> Option<mod_api::ScreenOpening> {
        jeu::musique::sur_ecran_ouvert(event.new.id);
        None
    }

    fn screen_closing(&self, _host: &dyn ClientHost, event: &mut mod_api::ScreenClosingEvent<'_>) {
        jeu::musique::sur_ecran_ferme(event.screen.id);
    }

    fn register_gui_layers(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        client::enregistrer_hud(event.layers);
    }

    fn gui_layer_draw(&self, host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        jeu::cartes_hiver::dessiner_le_voile(event.layer, event.draw);
        client::dessiner_hud(host, event.layer, event.draw);
    }

    // ------------------------------------------------------------ carnet de survie (inventaire)

    fn screen_room(&self, _host: &dyn ClientHost, event: &mut mod_api::ScreenRoomEvent<'_>) {
        hud::carnet::place(event.screen, &mut event.right);
    }

    fn screen_render_background(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderBackgroundEvent<'_>,
    ) {
        hud::carnet::fond(host, event.draw, event.screen);
    }

    fn screen_render_foreground(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderForegroundEvent<'_>,
    ) {
        hud::carnet::premier_plan(host, event.draw, event.screen);
        fraicheur::titre_du_conteneur(host, event.draw, event.screen);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPostEvent<'_>) {
        hud::carnet::fin_d_image(event.screen);
        ecran_titre::dessiner(host, event.draw, event.screen);
    }

    // ------------------------------------------------------------ écran titre

    fn screen_render_pre(&self, _host: &dyn ClientHost, event: &mut mod_api::ScreenRenderPreEvent<'_>) -> Flow {
        if ecran_titre::avant(event.screen) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_key_pressed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if ecran_titre::touche(event.screen, event.key) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn music(&self, host: &dyn ClientHost, event: &mut mod_api::MusicEvent<'_>) {
        ecran_titre::musique(event.music);
        jeu::musique::sur_musique_jeu(host, event.music, &mut event.volume);
    }

    /// Le résolveur du bouleau : sa teinte selon le biome de chaque feuille (revue F3).
    fn register_color_resolvers(&self, _context: &RegistrationContext, event: &mut mod_api::RegisterColorResolversEvent<'_>) {
        client::RESOLVEUR_BOULEAU.get_or_init(|| event.resolvers.register(std::sync::Arc::new(client::BouleauDuBiome)));
    }

    /// Le bouleau roussit et brunit avec les feuillus (décision de Kolann du 16/12/2026) : le jeu lui
    /// donne une couleur fixe, que le mod remplace par la teinte du jour et du biome. Limite (revue
    /// S3) : un autre mod qui teinte aussi le bouleau est remplacé par le dernier enregistré.
    fn register_block_tint_sources(
        &self,
        _context: &RegistrationContext,
        event: &mut mod_api::RegisterBlockTintSourcesEvent<'_>,
    ) {
        if !prendre_le_bouleau() {
            return;
        }
        event.sources.register(
            vec![mod_api::TintLayer::Source(std::sync::Arc::new(client::TeinteBouleau))],
            vec!["minecraft:birch_leaves".into()],
        );
    }

    fn register_texture_atlases(
        &self,
        _context: &RegistrationContext,
        event: &mut mod_api::RegisterTextureAtlasesEvent<'_>,
    ) {
        ecran_titre::declarer_atlas(event.atlases);
    }

    fn texture_atlas_stitched(&self, host: &mut dyn ClientHost, event: &mut mod_api::TextureAtlasStitchedEvent) {
        if event.atlas == mod_api::TextureAtlas::Gui {
            ecran_titre::atlas_assemble(host);
        }
    }

    fn recipe_book_render(&self, _host: &dyn ClientHost, _event: &mut mod_api::RecipeBookRenderEvent<'_>) {
        hud::carnet::livre_dessine();
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if ecran_titre::clic(event.screen, event.button) || hud::carnet::presse(event.screen, event.button) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if hud::carnet::molette(event.screen, event.scroll[1]) { Flow::Cancel } else { Flow::Continue }
    }

    fn screen_mouse_button_released_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if hud::carnet::relache(event.button) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_render_inventory_mob_effects(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderInventoryMobEffectsEvent<'_>,
    ) -> Flow {
        if hud::carnet::effets(
            event.screen,
            event.available_space,
            &mut event.compact,
            &mut event.horizontal_offset,
        ) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_exclusion_areas(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::ScreenExclusionAreasEvent<'_>,
    ) {
        hud::carnet::exclusions(event.screen, event.areas);
    }

    /// Lot A2 : une cisaille cassée en décousant se fait entendre.
    fn item_crafted(&self, host: &mut dyn ServerHost, event: &mut mod_api::ItemCraftedEvent<'_>) {
        jeu::vetements::apres_la_prise(host, event.player, event.recipe, event.inputs);
    }

    /// Lot A2 : à l'enclume, deux pièces pareilles gardent la plus riche des deux coutures.
    fn anvil_update(&self, _host: HostSide, event: &mut mod_api::AnvilUpdateEvent<'_>) -> Flow {
        jeu::vetements::enclume(event.update);
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut mod_api::ItemTooltipEvent<'_>) {
        let id = event.stack.item().id(host);
        // Une viande salée, séchée ou fumée nourrit comme la viande dont elle vient (lot « animaux »).
        let viande = reserves::viande_de(event.stack);
        hud::carnet::infobulle(&etat::reglages(), &etat::vue_client(), &id, viande.as_deref(), event.lines);
        hud::carnet::infobulle_objet(reserves::infobulle_viande(event.stack), event.lines);
        let ligne = contenu::infobulle_traduite(&id)
            .map(|cle| mod_api::Text::translate(format!("infobulle.realistic_survival.{cle}"), vec![]));
        hud::carnet::infobulle_objet(ligne, event.lines);
        // Les seuils de la culture qu'une graine sème, celles du jeu comprises (lot D, revue E6).
        if etat::reglages().modules.cultures {
            hud::carnet::infobulle_objet(cultures::seuils_de_la_graine(&id), event.lines);
        }
        // Froid, chaleur et pluie d'une pièce portée, ce qui y est cousu, et les valeurs d'une
        // doublure ou de l'enduit (lot A2) ; le nom d'une pièce cousue dit ses couches.
        for ligne in jeu::vetements::infobulle(host, event.stack).into_iter().rev() {
            hud::carnet::infobulle_objet(Some(ligne), event.lines);
        }
        jeu::vetements::nom_cousu(host, event.stack, event.lines);
        // Le froid que supporte un lit ou un sac, et la marque du présage (lot « partir et revenir »).
        for ligne in jeu::couchage::infobulle(host, event.stack).into_iter().rev() {
            hud::carnet::infobulle_objet(Some(ligne), event.lines);
        }
        hud::carnet::infobulle_objet(jeu::boussole::infobulle(event.stack), event.lines);
        // Un ragoût ou une soupe : le repas d'expédition (partie « voyage »).
        hud::carnet::infobulle_objet(jeu::voyage::infobulle(&id), event.lines);
        // Les jours de fraîcheur d'un aliment (lot E).
        hud::carnet::infobulle_objet(fraicheur::infobulle(host, event.stack), event.lines);
        hud::carnet::infobulle_objet(fraicheur::infobulle_a_part(event.stack), event.lines);
        hud::carnet::infobulle_objet(jeu::cartes_automne::infobulle_du_sel(event.stack), event.lines);
        // « Congelé » au-dessus, une fois les deux lignes posées (règles du froid, 17/12/2026).
        hud::carnet::infobulle_objet(fraicheur::infobulle_congele(host, event.stack), event.lines);
    }

    fn sky_environment(&self, host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
        // La pluie des tropiques suit l'horloge (averse de 18 h, mousson) ; la neige du mod (C1).
        let _ = host;
        client::pluie(event.day_time, &mut event.rain, &mut event.thunder);
        // Le soleil, la lune et les étoiles du mod se voilent sous la même pluie (lot « jour »).
        jeu::ciel::retenir_pluie(event.rain);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut mod_api::RenderLevelStageEvent<'_>) {
        // Soleil, lune et étoiles à leur hauteur de la saison (lot « jour »).
        jeu::ciel::dessiner(host, event.stage, event.view, event.draw);
    }

    fn add_pack_finders(&self, _host: HostSide, event: &mut mod_api::AddPackFindersEvent<'_>) {
        // Jour des saisons : le pack « astres », visible et actif par défaut, qui rend transparents
        // le soleil et la lune du jeu (le mod les dessine à leur hauteur de la saison, `jeu::ciel`).
        // Le joueur peut le placer sous un pack à lui ; coupé (`astres_du_mod = "non"`, ou jour des
        // saisons coupé au lancement), il n'est pas déclaré (D6 de la revue).
        if event.packs.pack_type() != mod_api::PackType::ClientResources || !jeu::ciel::pack_a_declarer() {
            return;
        }
        let Ok(lieu) = mod_api::Identifier::parse(&format!(
            "{MOD_ID}:assets/{MOD_ID}/resourcepacks/astres"
        )) else {
            return;
        };
        let mut pack = mod_api::PackRegistration::new(
            lieu,
            mod_api::PackType::ClientResources,
            mod_api::Text::translate(format!("pack.{MOD_ID}.astres"), vec![]),
        );
        pack.always_active = true;
        pack.hidden = false;
        pack.position = mod_api::PackPosition::Top;
        if let Err(e) = event.packs.add_pack_finders(pack) {
            serveur::journal(&format!("pack des astres refusé : {e}"));
        }
    }

    fn render_stars(&self, event: &mut mod_api::RenderStarsEvent) -> Flow {
        // Les étoiles du jeu tournent autour d'un axe est-ouest : le mod dessine les siennes, aussi
        // vives au moins que celles du jeu (E10).
        if jeu::ciel::etoiles_du_jeu(event.brightness) { Flow::Cancel } else { Flow::Continue }
    }

    fn compute_fog_color(&self, host: &dyn ClientHost, event: &mut ComputeFogColorEvent<'_>) {
        jeu::ciel::retenir_brouillard(event.fog_type);
        client::brouillard(host, event.fog_type, event.rgb);
    }

    fn render_fog(&self, host: &dyn ClientHost, event: &mut mod_api::RenderFogEvent<'_>) {
        client::brume(host, event.fog_type, event.fog);
        jeu::cartes_automne::brouillard(event.fog_type, event.fog);
    }

    fn compute_cloud_color(&self, host: &dyn ClientHost, event: &mut mod_api::ComputeCloudColorEvent<'_>) {
        client::nuages(host, event.color);
    }

    fn render_weather(&self, _host: &mut dyn ClientHost, event: &mut mod_api::RenderWeatherEvent<'_>) -> Flow {
        if client::masquer_meteo(event.dimension) { Flow::Cancel } else { Flow::Continue }
    }

    fn tick_weather_effects(&self, _host: &mut dyn ClientHost, event: &mut mod_api::TickWeatherEffectsEvent<'_>) -> Flow {
        if client::masquer_meteo(event.dimension) { Flow::Cancel } else { Flow::Continue }
    }

    fn play_sound(&self, _context: &dyn LoopContext, event: &mut mod_api::PlaySoundEvent<'_>) {
        client::filtrer_son(event);
    }

    fn biome_colors(&self, _host: &dyn ClientHost, event: &mut BiomeColorsEvent<'_>) {
        client::couleurs_biome(event.biome, event.colors);
    }

    fn shader_params(&self, host: &dyn ClientHost, event: &mut ShaderParamsEvent<'_>) {
        client::shaders(host, event.params);
    }

    fn music_layers(&self, host: &dyn ClientHost, event: &mut MusicLayersEvent<'_>) {
        client::musique(host, event.layers);
    }
}

/// Un joueur a retiré le bloc en `pos` : ce que les cultures et la glace en savaient s'oublie, la
/// zone thermique le relira, et le joueur a miné.
fn bloc_retire(host: &mut dyn ServerHost, pos: [i32; 3]) {
    cultures::oublier(host, pos);
    glace::oublier(host, pos);
    let joueur = host.players().acting_player();
    let dimension = joueur.and_then(|j| j.dimension(host)).map(|d| d.to_string());
    jeu::thermique::bloc_change(dimension.as_deref(), pos);
    if let Some(joueur) = joueur {
        serveur::a_mine(joueur.uuid());
        if let Some(level) = joueur.level(host) {
            reserves::retire(host, level, pos);
        }
    }
}

/// Le joueur peut-il construire en `pos` et s'y servir de ce qu'il tient ? Un mod de protection ou
/// le mode aventure le refusent. Un joueur dont le jeu ne dit pas s'il peut construire (périmé,
/// autre niveau) est refusé : dans le doute, le mod n'écrit pas (revue de la passe 5).
fn peut_construire(
    host: &dyn mod_api::Host,
    joueur: mod_api::PlayerRef,
    pos: [i32; 3],
    face: [i32; 3],
    stack: Option<&mod_api::ItemStack>,
) -> bool {
    if !joueur.may_build(host).unwrap_or(false) {
        return false;
    }
    let face = match face {
        [0, -1, 0] => mod_api::BlockFace::Down,
        [0, 1, 0] => mod_api::BlockFace::Up,
        [0, 0, -1] => mod_api::BlockFace::North,
        [0, 0, 1] => mod_api::BlockFace::South,
        [-1, 0, 0] => mod_api::BlockFace::West,
        _ => mod_api::BlockFace::East,
    };
    // `may_use_item_at` ne répond que côté serveur (None sur le client), et toujours oui à qui peut
    // construire : seul son refus explicite compte, pour que client et serveur décident pareil
    // (`gourde::vise_le_chaudron`).
    stack.is_none_or(|s| joueur.may_use_item_at(host, pos, face, s).unwrap_or(true))
}
