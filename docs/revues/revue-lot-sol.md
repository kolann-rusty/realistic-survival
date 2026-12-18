# Revue du lot « sol » (neige et feuilles mortes) — 16/12/2026

Lot codé par un agent de Claude, puis corrigé après les trois revues adverses et l'arbitrage du coordinateur (16/12/2026). Le dossier n'est pas sous Git : aucun commit ; chaque correction est citée par son fichier et sa fonction. Les choix de l'arbitrage sont des choix de Claude, à valider par Kolann (`vault/13`, bloc « Sol des saisons » ; cahier §7.3).

Demande de Kolann (15/12/2026) : « Il y a deux éléments pour le sol. Neige et feuilles d'arbre. Pour l'hiver ou en dessous de 0 degrés. Le feuilles a l'automne ». Cahier : §6, §7.3 (neige, feuilles mortes), §7.4 c (exposition), §12 (risques), mis à jour.

## Fichiers touchés

| Fichier | Ce qui change |
|---|---|
| `src/domaine/sol.rs` (nouveau) | Règles pures et testées (18 tests) : couches voulues selon la durée de la chute comptée par chunk depuis le début du froid (`couches_voulues`, `debut_de_chute` ; 4 couches, 2 près d'une clôture, d'un mur, d'un portillon ou d'une porte : `fait_cloture`), fonte aux degrés-jours (`couches_fondues` : 4 couches durent un jour à +3 °C, deux fois plus vite au soleil, trois fois près d'un feu), neige après un passage selon le temps écoulé (`neige_apres`), ce qui porte la neige (`porte_la_neige` : règle `canSurvive`, ni culture, ni verre, ni bloc du mod sauf le sel gemme), ce qu'elle remplace (`la_neige_remplace` : air, herbe courte, fougère), support naturel, herbe gardée sous 2 à 4 couches à ciel ouvert, apparition des bêtes sur la neige, part couverte ; feuillages caducs (chêne, bouleau, chêne noir, chêne pâle, érable ; ni cerisier ni acacia), sols de litière, litière voulue au fil de l'automne, litière après un passage (seule celle du mod se décompose, en hiver et au printemps), prochain automne, orientation. |
| `src/domaine/climat.rs` | Une seule règle de la neige : `neige_ici` (`SEUIL_NEIGE`, +1 °C d'air du mod) ; `soleil` ; l'ancien `neige` devient `precipitation_de_biome_froid`, réservé à `ambiante_surface`. 2 tests. |
| `src/domaine/reglages.rs` | Modules `neige` et `feuilles`, coupables séparément. |
| `src/domaine/ambiance.rs` | `reverberation` : +0,10 d'exposition au prorata de la neige autour du joueur. |
| `src/jeu/sol.rs` (nouveau) | Balayage au tic du niveau de l'Overworld : 7 × 7 chunks autour de chaque joueur, plus proches d'abord, `max(1, 3 / joueurs)` rangées de 16 colonnes par joueur et par tic, départ tournant, rangées dédupliquées, seulement si le chunk et ses quatre voisins sont chargés ; pièce jointe par chunk (`etat::SOL`) : date du dernier passage par rangée, colonnes enneigées ou jonchées par le mod, litière nettoyée, début du froid. Hooks : `block_form` (neige et glace du jeu refusées là où l'air du mod l'interdit), part `random_tick` de l'herbe, apparition sur la neige, houe sur la litière, bloc cassé (litière nettoyée). Conseil donné une fois, part couverte, `/survie sol` (joueur, puis mesures pour les opérateurs). 5 tests. |
| `src/jeu/etat.rs` | `SOL` (`SolDuChunk`, codec borné) ; `EtatJoueur` : `neige_sol`, `neige_dessinee`, `conseil_neige`. Tests d'aller-retour. |
| `src/jeu/lecture.rs` | `InfoBloc::couches` et `persistant`, `COUCHES_MINCES`, `passable_dans`, `OVERWORLD`, `climat_complet`, `temperature_au_point` et `temperature_au` (déplacés de `cultures`). |
| `src/jeu/serveur.rs` | `Moment` (réglages, date, météo, heure lus une fois), `environnement_au` ; `tick_joueur` : soleil, neige et mouillure par `neige_ici`, part de neige, flocons à dessiner ; attente d'arrivée et `ecrire_si_change` (coupure « Backpressure »). |
| `src/jeu/cultures.rs` | Lit la température par `lecture::temperature_au_point`. |
| `src/jeu/client.rs` | Flocons (`minecraft:snowflake`) autour du joueur là où le mod fait neiger, pluie dessinée atténuée (×0,2) ; étalonnage par `ambiance::reverberation`. |
| `src/jeu/hud/mod.rs` | Le ciel du HUD dit « neige » par `neige_ici`. |
| `src/jeu/commandes.rs` | `survie sol` ; `survie meteo` dit ce qui tombe ici d'après l'air du mod. 1 test. |
| `src/lib.rs` | Appels de `sol::tic`, `block_form`, part de l'herbe, `player_destroyed_block`, houe, `mob_spawn_placement_check`, flocon, pluie du ciel, oubli à la déconnexion et à l'arrêt ; `serveur::arrivee` à la connexion (coupure « Backpressure »). |
| `outils/contenu.py` | `MESSAGES_SOL`, `insecables` ; `python outils/contenu.py` relancé (FR et EN). |
| `ARCHITECTURE.md` | Deux lignes à la carte des modules. |

Aucun dessin nouveau : la couche de neige, la litière et le flocon sont ceux du jeu.

## Décisions (choix de Claude, à valider par Kolann)

- **Une règle de la neige** : il neige là où l'air du mod est sous +1 °C pendant une précipitation ; le sol, le HUD, la mouillure et `/survie meteo` la lisent. Le biome du jeu ne sert plus qu'au rafraîchissement de l'air pendant une précipitation.
- **Le mod ne retire que ce qu'il a posé** (colonnes marquées par chunk) ; la neige du jeu ne fond que sur un support naturel ; la litière de génération reste ; seule la litière du mod se décompose, en hiver et au printemps ; une litière nettoyée par un joueur ne repousse qu'à l'automne suivant.
- **Hauteur** : 4 couches, 2 à côté d'une clôture, d'un mur, d'un portillon ou d'une porte (une bête ne saute pas l'enclos).
- **Fonte aux degrés-jours** au-dessus de 0 °C, plus vite au soleil et près d'un feu ; pas de neige sous une lumière de bloc de 10 ou plus, ni sur le verre, ni sous le toit d'une pièce chauffée suivie.
- **Herbe** : gardée sous 2 à 4 couches à ciel ouvert, même module coupé ; module coupé, la neige du mod ne fait que fondre.
- **Retrait du mod** : la neige et la litière posées restent des blocs du jeu (documenté au cahier §7.3).
- **Overworld seulement**, rien dans un chunk dont un voisin n'est pas chargé.

## Ce qui n'est pas fait, et pourquoi

- **La pluie du jeu ne devient pas de la neige** : Horizon n'a pas de hook pour changer la précipitation que le jeu dessine (le biome décide). Le mod dessine des flocons autour du joueur (`ClientHost::add_particle`) et atténue la pluie dessinée par `sky_environment` (champ `rain`) ; les gouttes du jeu restent visibles, plus rares.
- **Le coût du tic aléatoire pris sur l'herbe** est mesuré à part (`bilan`), pas compris dans le temps du balayage.
- Aucune file : rien à plafonner ; les caches sont bornés ou vidés à la déconnexion.

## Revue factorisation et fonctionnel

Constats repris de l'arbitrage du coordinateur (16/12/2026) ; les comptes rendus des relecteurs ne sont pas dans le dépôt. Le dossier n'est pas sous Git : chaque correction est citée par son fichier et sa fonction.

| Constat | Correction |
|---|---|
| **F1** Deux règles de la neige : le sol décidait sous 0 °C d'air du mod, le reste (`climat::neige`, HUD, mouillure) au biome du jeu. | `domaine/climat.rs` : `neige_ici` et `SEUIL_NEIGE` (+1 °C), seule règle ; l'ancien `neige` devient `precipitation_de_biome_froid`, champ `Environnement::precipitation_froide`, réservé au rafraîchissement d'une précipitation dans `ambiante_surface` (doc). Utilisée par `jeu/sol.rs` (`passer_la_neige`, `forme_du_jeu_refusee`), `jeu/serveur.rs` (`tick_joueur` : mouillure, `neige_dessinee`), `jeu/hud/mod.rs` (ciel du HUD), `jeu/commandes.rs` (`meteo_du_jour`, `ici_maintenant`). Tests : `il_neige_ici_sous_un_degre_d_air_pendant_une_precipitation`, `la_meteo_dit_ce_qui_tombe_ici_d_apres_l_air_du_mod`. |
| **F2** Le mod retirait toute neige de 4 couches au plus et toute litière, posées ou non par lui. | Pièce jointe `etat::SOL` (`SolDuChunk`, masques par rangée) ; `jeu/sol.rs` : `passer_la_neige` et `passer_les_feuilles` ne retirent que les colonnes marquées, la neige naturelle sur `domaine/sol.rs::support_naturel`, et laissent toute autre litière (`litiere_apres`). Tests : `la_neige_du_jeu_ne_fond_que_sur_un_support_naturel`, `seule_la_litiere_du_mod_se_decompose_en_hiver_et_au_printemps`, `le_sol_d_un_chunk_survit_a_la_fermeture_et_reste_borne`. |
| **F3** Un feuillage posé par un joueur faisait tomber des feuilles. | `jeu/lecture.rs` : `InfoBloc::persistant` ; `jeu/sol.rs::passer_les_feuilles` écarte `persistent=true`. |
| **F4** La vitesse de la neige et des feuilles dépendait du nombre de joueurs et du hasard des tirages. | `domaine/sol.rs` : `neige_apres`, `couches_fondues`, `litiere_apres` prennent le temps écoulé ; `jeu/sol.rs::choisir` : budget `rangees_par_joueur`, départ tournant, rangées dédupliquées. Tests : `la_fonte_suit_les_degres_et_le_temps_ecoule`, `le_budget_ne_depend_pas_du_nombre_de_joueurs`. |
| **F5** La part de l'herbe agissait dès une couche et seulement module allumé. | `domaine/sol.rs::herbe_gardee_sous` (2 à 4 couches, ciel) ; `jeu/sol.rs::herbe_gardee` sans test de module, ciel lu par la lumière du ciel au-dessus de la neige. Test : `l_herbe_reste_de_l_herbe_sous_la_neige_du_mod`. |
| **F6** Les couches se comptaient depuis le début de la pluie sur toute la dimension. | `domaine/sol.rs::debut_de_chute`, `SolDuChunk::neige_depuis` ; `jeu/sol.rs::tic` suit la pluie même sans joueur. Test : `la_chute_se_compte_par_chunk_depuis_le_debut_du_froid`. |
| **F7** `neige_mince` lié à `sol::COUCHES_MAX` ; le filtre de la zone thermique comparait des noms. | `jeu/lecture.rs` : `COUCHES_MINCES`, `passable_dans` ; `jeu/sol.rs::change_sans_effet_thermique` compare la règle de passage. |
| **F8** Règle du soleil écrite à part, `block_state_string` relu, température dans `cultures`, littéral de l'Overworld, code mort. | `domaine/climat.rs::soleil` (servi aussi à `serveur::tick_joueur`) ; `lecture::InfoBloc::couches` (propriétés lues une fois par état, en cache ; `state_property` n'existe que sur `LevelHost`, le balayage n'a qu'un `ServerHost`) ; `lecture::temperature_au_point` et `temperature_au` (déplacés de `cultures`), `serveur::Moment`, `environnement_au` ; `lecture::OVERWORLD` ; retirés : `tombe_en_neige`, `chance_de_decomposition`, `Environnement::de_jour`, `serveur::environnement_culture`, `sol::propriete`, `sol::soleil`. |
| **F9** La glace du jeu se formait où l'air du mod est au-dessus de 0 °C. | `jeu/sol.rs::forme_du_jeu_refusee` (module température), appelé par `lib.rs::block_form`. |
| **F10** Les feuilles passaient saisons coupées (date figée). | `jeu/sol.rs::tic` : `feuilles = modules.feuilles && modules.saisons`. |
| **F11** La part de neige restait hors de l'Overworld. | `jeu/sol.rs::couverture_de(uuid, dimension)`, appelée par `serveur::tick_joueur`. |
| **F12** Cahier §12 et §7.3 à mettre à jour, limites écrites. | `vault/08 - Mécaniques et interactions.md` §7.3 et §12. |
| **F13** Houe sur l'herbe sous une litière, bêtes sur l'herbe enneigée. | Voir l'essai en jeu ; `jeu/sol.rs::houe_sur_litiere` (le premier clic retire la litière, appelé par `lib.rs::right_click_block`) et `naissance_sur_la_neige` (appelé par `lib.rs::mob_spawn_placement_check`) ; `domaine/sol.rs::apparition_sur_la_neige`, testée. |
| **F14** Tests manquants. | Un test par règle nouvelle : `domaine/sol.rs` (18 tests), `domaine/climat.rs` (2), `jeu/sol.rs` (5), `jeu/etat.rs` (codec `SOL`, champs `neige_dessinee` et `conseil_neige`), `jeu/commandes.rs` (1). |

## Revue ergonomie logicielle

| Constat | Correction |
|---|---|
| **E1** Le HUD disait « neige » au biome froid, le sol suivait l'air du mod. | Comme F1 : `jeu/hud/mod.rs` (`climat::neige_ici` sur l'air du joueur). |
| **E2** Carrés et traînées : la neige et les feuilles n'apparaissaient que là où les tirages tombaient. | `jeu/sol.rs::choisir` (7 × 7 chunks, plus proches d'abord, toutes les rangées en une quinzaine de secondes) ; rattrapage en une passe (`domaine/sol.rs::neige_apres`, `litiere_apres`). |
| **E3** Une neige de 3 ou 4 couches laisse une bête sauter une clôture. | `domaine/sol.rs::fait_cloture`, `COUCHES_PRES_D_UNE_CLOTURE` ; `jeu/sol.rs::pres_d_une_cloture`. Test : `pres_d_une_cloture_la_neige_s_arrete_a_deux_couches`. |
| **E4** Pas de neige en plaine tempérée, fonte au passage. | `climat::SEUIL_NEIGE` (+1 °C) ; `domaine/sol.rs::couches_fondues` (`DEGRES_TICS_PAR_COUCHE` : 4 couches un jour à +3 °C). |
| **E5** Vitesse selon le nombre de joueurs. | Comme F4. |
| **E6** L'herbe haute empêchait la neige. | `domaine/sol.rs::la_neige_remplace` (herbe courte et fougère ; jamais une fleur, écrit au cahier). Test : `la_neige_remplace_l_herbe_courte_mais_pas_les_fleurs`. |
| **E7** Rien ne dit au joueur quand la neige tient. | `jeu/sol.rs::conseiller` (une fois, `EtatJoueur::conseil_neige`, noté si la ligne est partie) et la dernière ligne de `/survie sol` ; clé `sol_conseil_neige`. |
| **E8** Une litière nettoyée par un joueur repoussait. | `jeu/sol.rs::litiere_nettoyee`, `bloc_casse` (`lib.rs::player_destroyed_block`) ; `domaine/sol.rs::prochain_automne`. Test : `le_prochain_automne_vient_apres_le_jour_donne`. |
| **E9** La litière de génération disparaissait. | Comme F2. |
| **E10** Neige sur le verre et sur une serre chauffée. | `domaine/sol.rs::porte_la_neige` (verre, vitres) ; `jeu/sol.rs::passer_la_neige` (pièce suivie au-dessus de 0 °C sous le toit, `PIECE_CHAUFFEE`). |
| **E11** `/survie sol` ne parlait qu'en mesures. | `jeu/sol.rs::pour_le_joueur` : air ici et ce qui tombe, neige sous les pieds et part couverte, feuilles de la saison, conseil ; `jeu/commandes.rs`. |
| **E12** Espaces insécables. | `outils/contenu.py::insecables` (FR : avant `: ; ! ? »`, après `«`, entre un nombre et son unité ; EN : entre un nombre et son unité). Test : `les_textes_du_sol_sont_dans_les_deux_langues`. |
| **E13** Litière sous le cerisier et l'acacia. | `domaine/sol.rs::feuillage_caduc`. Test : `les_feuilles_tombent_des_arbres_a_feuilles_caduques_seulement`. |
| **E14** Noté pour Kolann par le coordinateur. | Écarté du code : reporté dans « À montrer à Kolann ». |
| **E15** Captures. | Voir l'essai en jeu. |

## Revue cybersécurité

| Constat | Correction |
|---|---|
| **S1** Le mod pouvait retirer un bloc posé par un joueur (neige, litière). | Comme F2 : seules les colonnes marquées par le mod, et la neige naturelle sur un support naturel. Une neige de joueur posée sur l'herbe à l'état naturel (1 à 4 couches) reste traitée comme naturelle : le mod ne sait pas qui l'a posée (limite écrite au cahier). |
| **S2** Part de l'herbe liée au module. | Comme F5. |
| **S3** Coût et vitesse selon le nombre de joueurs. | Comme F4 : 3 rangées au plus par tic, quel que soit leur nombre. |
| **S4** Calculs répétés par colonne. | `jeu/sol.rs::passer_la_neige` : colonne nue sans précipitation laissée avant toute lecture de l'air ; `serveur::Moment` lu une fois par tic (`Contexte`) ; lumière des blocs lue seulement si la colonne change ou si une neige fond. |
| **S5** Compteurs sous verrou, crochets non mesurés. | `jeu/sol.rs` : `MESURES` (`AtomicU64`), temps de `forme_du_jeu_refusee` et de la part de l'herbe, montrés aux opérateurs (`bilan`). |
| **S6** Colonnes au bord des chunks chargés. | `jeu/sol.rs::voisins_charges` (le chunk et ses quatre voisins, `LevelRef::is_loaded`). |
| **S7** Herbe : voir S2. | Comme F5. |
| **S8** Colonnes revues deux fois au même tic. | `jeu/sol.rs::choisir` (ensemble des rangées prises, rangée revue il y a moins de 200 tics laissée). |
| **S9** Neige mince couplée au plafond du sol. | Comme F7. |
| **S10** Mesures montrées à tous ; console. | `jeu/commandes.rs` : mesures aux opérateurs seulement (`est_operateur`), `EN_JEU` à la console. |
| **S11** Un climat incomplet (voisins non chargés) gardé en cache. | `jeu/lecture.rs::climat_complet` (et `retenir_climat_autour`) ; `jeu/sol.rs::air_au`. |

## Essai en jeu

Instance `essai-realistic-survival`, monde `essai-lot-a1`, mod seul, par le MCP du lanceur (`tick sprint` pour avancer le temps, `game_blocks` pour compter). Six essais avant les revues ; quatre après les corrections (16/12/2026, build final : `cargo test --lib` 420 réussis, 0 échec, 4 ignorés ; `cargo clippy --all-targets` sans avertissement). Aucune erreur du mod dans le journal du jeu à chaque chargement.

### Vérifié en jeu après les corrections

| Point | Comment | Résultat |
|---|---|---|
| Une seule règle de la neige (F1, E1) | Plateforme d'herbe à 200 m, jour 100, nuit, pluie | `/survie meteo` : « Ici : neige, air à -6 °C » ; `/survie sol` : « il neige » ; flocons dessinés autour du joueur (capture `flocons-de-nuit.png`) |
| La neige se pose et s'épaissit | Même plateforme, 4 000 puis 20 000 tics | 485 colonnes à 1 couche après 4 000 tics, 4 couches au plus après 20 000 |
| 2 couches près d'une clôture (C3, E3) | Enclos de chêne 9 × 9, trois vaches | 40 colonnes voisines de la clôture à 1 ou 2 couches, 445 autres à 1 à 4 ; les trois vaches toujours dans l'enclos après 20 000 tics |
| Rien près d'un feu | Feu de camp sur la plateforme | aucune neige dans les 9 colonnes autour |
| Herbe enneigée (`snowy=true`) et gardée (F5) | Sous 4 couches | `grass_block[snowy=true]` ; part de l'herbe appelée 2 098 202 fois en 20 000 tics, 0,26 µs par appel |
| Conseil donné une fois (E7) | Chat après 4 000 tics, avant `/survie sol` | « La neige tient sous 0 °C ; un toit ou une torche proche l'en empêche. » |
| Fonte aux degrés-jours (C4) | Jour 15, midi, soleil, +4,3 °C, 471 colonnes, 1 345 couches | 590, puis 209, 54, 15 couches toutes les 4 000 tics |
| Feuilles en automne sous les chênes | Forêt réelle, jour 78 | litière de 1 à 4 feuilles (capture `foret-chenes-automne.png`) ; 1 547 feuilles ajoutées pendant l'essai |
| Pas sous le cerisier (C11, E13) | Cerisaie réelle, 6 000 tics | 0 litière avant, 0 après |
| Pas sous les sapins | Taïga réelle, 6 000 tics | 27 litières avant (déjà là), 27 après : rien d'ajouté |
| Houe sur la litière (F13) | Litière sur l'herbe, houe en fer, mode survie | 1er clic : la litière part, l'herbe reste ; 2e clic : terre labourée |
| Litière cassée par le joueur (C9) | `game_break` | la litière part (2 litières ramassées) ; la colonne est notée nettoyée (repousse non observée : il faudrait attendre l'automne suivant) |
| Plaine tempérée en hiver (E4, E15) | Plaine réelle à 64 m, jours 92 à 112, midi et nuit, pluie | air de +1,4 à +11,8 °C pendant la pluie, -1,7 °C par temps sec : **aucune neige**, le seuil de +1 °C n'est pas atteint ces jours-là dans ce monde |
| Coût | Compteurs de `/survie sol` (temps du balayage par tic) | 52 à 85 µs par tic en moyenne, 582 µs à 3,7 ms au pire, 0 à 4 tics au-delà de 1 ms et aucun au-delà de 5 ms sur 68 719 tics ; la part de l'herbe à part : 1,8 s en 68 719 tics, soit 26 µs par tic sous une neige étendue. Un pic isolé de 50 ms au premier essai après les corrections (build d'avant la dernière retouche de `choisir`), cause non trouvée, non reproduit aux trois essais suivants |

### Non vérifié en jeu

- **Naissance des bêtes sur l'herbe enneigée** (F13) : aucune bête n'est née en 12 000 tics sur la plateforme ni en 8 000 tics dans la plaine ; le jeu fait rarement naître les bêtes d'herbage hors de la génération. Règle testée (`apparition_sur_la_neige`), hook branché, effet non observé.
- **Glace et neige du jeu refusées** (`block_form`) : 0 appel pendant ces essais (le jeu n'a ni gelé d'eau ni posé de neige près du joueur) ; aux essais d'avant les revues, 1 497 appels.
- **Pas de neige sur le verre ni sous le toit d'une pièce chauffée** (C10), **ombrière et voile** du lot D, **fonte près d'une cheminée allumée** : règles et tests seulement (le feu de camp est vérifié).
- **Repousse de la litière nettoyée à l'automne suivant**, **décomposition de la seule litière du mod**, **litière de génération gardée** : tests seulement ; la décomposition a été vue avant les revues.
- **Pluie dessinée atténuée** : visible sur la capture de nuit (gouttes rares parmi les flocons), pas mesurée.
- **Plusieurs joueurs**, **module coupé**, **exposition à l'image** (la part couverte est bien calculée : 84 % sur la plateforme).

Captures dans `docs/revues/captures/lot-sol/` : `foret-chenes-automne.png` (jour, sans le chat), `enclos-sous-la-neige.png` (jour, sans le chat ; plateforme à 200 m), `plaine-enneigee-hiver.png` (essai d'avant les revues, plaine enneigée à -18 °C), `flocons-de-nuit.png` (nuit, chat ouvert : montre les flocons).

## Retours de la session des visuels (16/12/2026)

La session des visuels a relevé ces points dans son instance `essai-textures`. Sa build du mod date de 02 h 18, après mes corrections des revues (code fini avant 01 h 50 ; `native-11cd443` est la build du jeu, pas celle du mod). J'ai vérifié dans `essai-realistic-survival`, monde `essai-lot-a1`, mod seul ; build finale `native-11cd443-43f9d1939564`.

| Retour | Cause | Correction ou réponse | Vérifié en jeu |
|---|---|---|---|
| **1. Saut de calendrier** : après `survie saison fixer`, la litière d'automne restait en hiver, au printemps et à l'été suivant. | Le temps écoulé d'une rangée ne comptait que les tics de jeu ; `fixer` change la date sans faire passer de tics. L'été, le passage des feuilles ne lisait rien. | `domaine/sol.rs::ecoule_rangee` et `SAUT_DE_CALENDRIER` : si la date du dernier passage diffère de plus d'un jour de la date actuelle, l'écart de dates compte comme temps écoulé (dans les deux sens). Pour la neige et pour la litière : `jeu/sol.rs::ecoule`, et `SolDuChunk::jour_vu` dans `jeu/etat.rs`, un champ nouveau du codec. Une sauvegarde sans ce champ se relit en « jamais ». L'été, `passer_les_feuilles` lit les rangées qui portent encore de la litière du mod, et `litiere_apres` décompose ce reste. Tests : `un_saut_du_calendrier_compte_comme_du_temps_ecoule`, `seule_la_litiere_du_mod_se_decompose_en_hiver_et_au_printemps` (cas de l'été), `le_sol_d_un_chunk_survit_a_la_fermeture_et_reste_borne` (champ absent). | Oui, sur une plateforme avec un chêne, joueur présent. Deux essais : 34 litières au jour 80 ; puis 25 et 26 après le saut au jour 100 ; puis 0 après le saut au jour 125 (premier essai) et au jour 150 (second essai). |
| **2. Flocons sous « il pleut »** (bosquet de montagne, jour 99, air +2,3 °C). | Les flocons du mod (`client::flocons`) ne tombent que si `EtatJoueur::neige_dessinee` est vrai, c'est-à-dire `climat::neige_ici(précipitation, air)`. C'est le même air et la même règle que `/survie sol` (`noter_ici`, `air_du_joueur`) et `/survie meteo`, donc à +2,3 °C le mod ne dessine pas de flocons. Les flocons vus sont ceux du jeu : dans un biome froid comme le bosquet, le jeu dessine de la neige d'après le biome et l'altitude, et de la pluie plus bas, d'où les deux ensemble. | **Écarté** : Horizon n'a pas de hook pour choisir la précipitation dessinée par le jeu. `sky_environment` ne règle que son intensité (`rain`, qui vaut pour la pluie comme pour la neige). La mettre à zéro cacherait toute précipitation là où le mod dit « il pleut ». Question pour Kolann. | En partie. Le bosquet de mon monde était à -10 °C au jour 99 : il y neigeait pour le mod aussi, et 538 neiges du jeu ont été refusées sur 1 214 aux colonnes plus chaudes. Le cas +2,3 °C n'a pas été reproduit. L'accord du message et des flocons découle du code (même `t_amb`, même règle), il n'a pas été vu à l'image. |
| **2 bis. Neige au sol 80 à 100 %** sous « il pleut ». | La part couverte compte la couche de neige, le bloc de neige et la neige poudreuse. Le bosquet est fait de blocs de neige de génération, que le mod ne retire jamais : il ne fait fondre que des couches, et seulement celles qu'il a posées ou qui reposent sur un support naturel (C7). | Voulu : la réverbération de ces blocs de neige est réelle. Au bosquet, 168 blocs de neige sont restés pendant tout l'essai. | Oui (compte des blocs). |
| **2 ter. La neige de génération fond-elle au-dessus du seuil ?** | Une couche sur un support naturel (herbe, terre, pierre, bloc de neige, feuillage…) est traitée comme naturelle. | Rien à corriger. | Oui. 2 couches posées à la commande sur 507 colonnes d'herbe, printemps (jour 20), midi, air d'environ +13 °C (relevé au même lieu à l'essai précédent) : 1 014 couches, puis 96 au bout de 3 000 tics. Les 96 qui restent sont sous la frondaison du chêne de la plateforme : le balayage lit le premier bloc qui arrête la chute (le feuillage), il ne voit pas la neige dessous. Le jeu ne pose pas de neige sous un arbre ; seule une neige mise là à la main y reste. |
| **3. Litière du jeu au printemps** dans des forêts jamais visitées. | C'est la litière que le jeu pose à la génération des forêts. | **Voulu (C7)** : la litière de génération est gardée ; seule celle du mod se décompose. | Oui (forêt réelle, essais d'avant). |

Coût pendant ces essais : 47 à 112 µs par tic en moyenne. Un premier essai a eu un pire de 78 ms et 3 tics au-delà de 5 ms ; il avait commencé par reconstruire la plateforme (plusieurs `fill`) puis enchaîné des sauts de date. Au second essai, avec les mêmes sauts de date, une mesure de chaque étape du balayage et un aller-retour lointain, le pire a été de 0,9 ms, sans aucun tic au-delà de 1 ms. La cause de ces pics isolés (50 ms et 78 ms, chacun au premier essai d'une session) n'est pas trouvée ; la mesure de chaque étape a été retirée du code.

Après ces retouches : `cargo test --lib` 451 réussis, 0 échec, 4 ignorés ; `cargo clippy --all-targets` sans avertissement.

### Deuxième série de retours (16/12/2026), et demande de Kolann

Kolann, d'après la planche v4 : « La neige doit fondre en été et les feuilles arriver a l'automne », puis « puis les feuille disparaissent en hivers ». Build finale : `native-11cd443-5f00c29a955e`.

| Retour | Cause | Correction ou réponse | Vérifié en jeu |
|---|---|---|---|
| **Neige restée en été après `survie saison fixer 43`** (rive de taïga vers 300 3020, monde de la session des visuels). | Le saut compte bien comme temps écoulé (`ecoule_rangee`), et la fonte lit l'air de la date actuelle (`air_au`, `Moment` relu à chaque tic). Une rangée qui n'a pas été revue n'est pas en cause : le saut se rattrape aussi au retour du joueur. Cause la plus probable : une neige posée par le jeu sur un support que le mod ne comptait pas comme naturel (argile, boue, pierre moussue, tronc couché…), qu'il ne touchait donc jamais (C7). | `domaine/sol.rs::support_naturel` élargi : sable rouge, argile, boue, terre racinée, mycélium, mousse, pierre moussue, granite, diorite, andésite, tuf, calcite, ardoise des profondeurs, troncs non écorcés. Les planches, la pierre taillée, les troncs écorcés et la pierre (pavés) restent des décors. Test `la_neige_du_jeu_ne_fond_que_sur_un_support_naturel` complété. | En partie. Je n'ai pas pu reproduire le cas de la rive : dans mon monde, la rive de taïga au jour 100 était à +1,6 °C, avec 2 colonnes de neige, fondues après le saut. Sur la plateforme (2 couches posées à la commande, été, coucher, 3 000 tics), la neige a fondu sur l'argile, la pierre moussue et le tronc d'épicéa ; elle est restée sur les planches, comme voulu, et sur l'andésite. Pour l'andésite, la cause probable est le tirage : la fonte est d'environ 0,2 couche par passage à cet air, avec un tirage pour la fraction. C'est à revoir sur un essai plus long. |
| **La neige fond en été, les feuilles arrivent à l'automne** | — | — | Oui, au même endroit (plateforme d'herbe et chêne à 200 m) avec le joueur présent. Automne, jour 75 : 34 litières. Hiver, jour 100, -6 °C, neige : 0 litière, 577 colonnes et jusqu'à 1 633 couches. Été, jour 43 : 0 neige dès le premier compte (800 tics). Automne : 34 litières. Le joueur parti à 3 000 blocs pendant le saut vers l'été : à son retour, 0 neige dès le premier compte. Forêt de chênes réelle : 451 litières en automne, 395 en hiver (litière de génération), 395 l'été, 451 à l'automne suivant. |
| **Les feuilles disparaissent en hiver** | La décomposition (une feuille par 7 jours) laissait la litière du mod jusqu'à la fin de l'hiver, ou plus tard après un saut. | `domaine/sol.rs::litiere_permise` : 4 feuilles au premier jour de l'hiver, aucune à la mi-hiver, aucune au printemps ni l'été. Elle borne `litiere_apres` (champ `Litiere::permise`). Test `la_litiere_du_mod_a_disparu_avant_le_coeur_de_l_hiver`. La litière de génération reste (C7, validé). Faut-il qu'elle disparaisse aussi ? C'est à demander à Kolann. | Oui (ligne précédente) : 0 litière du mod au jour 100, juste après le saut. |
| **Air figé en spectateur** | `serveur::tick_joueur` s'arrêtait net pour un spectateur et n'envoyait que le calendrier. | `serveur::air_du_spectateur`. Pour un spectateur, le mod écrit l'air et le ressenti du lieu (à découvert, sans vêtement ni feu), le calendrier, la neige autour et les flocons, et l'air que lisent `/survie sol` et `/survie meteo`. Le climat se relit à chaque seconde. Le corps n'est pas touché, et rien n'est écrit pour un joueur sans état. Le calcul du lieu est mis en commun avec le joueur : `air_du_lieu`, `montrer_le_lieu`. | Oui. En spectateur, l'air suit les téléportations : 14,8 °C, puis 25,2 °C au désert, puis 0,7 °C dans la plaine enneigée ; `/survie meteo` dit « air à 1 °C ». La température du corps est restée à 37,0 °C. C'était déjà sa valeur : le gel du corps vient du code, il n'a pas été vu changer. Le HUD n'a pas été regardé à l'image. |
| **Arrêt net du client** après des redimensionnements | Rien trouvé dans le mod. J'ai relu `ciel.rs`, `client.rs`, `hud/*` et les flocons : aucun `unwrap` ni `expect` hors des tests, des divisions en flottants (un résultat infini ou NaN ne fait pas paniquer), des conversions de flottant en entier saturées, aucun index tiré de la taille de l'écran, et un découpage des lignes qui se termine même à largeur nulle. | **Écarté** : rien ne vient du mod, à ma connaissance. | 8 redimensionnements de la fenêtre du jeu (de 120 × 80 à 1 600 × 900), de nuit sous la neige avec les flocons : le jeu est resté en vie, sans erreur au journal. |

Coût de cette série : 95 µs par tic en moyenne. Au pire 10,5 ms, avec 7 tics au-delà de 5 ms, pendant la pose et la fonte de 577 colonnes enneigées d'un coup à chaque saut de date.

Après ces retouches : `cargo test --lib` 452 réussis, 0 échec, 4 ignorés. `cargo clippy --all-targets` donne un seul avertissement, dans `src/jeu/ecran_titre.rs` (un `if` à replier) : ce fichier appartient à la session de l'écran titre et je n'y ai pas touché. Aucun avertissement dans les fichiers du lot.

### Litière de génération en hiver (décision de Kolann du 16/12/2026)

Kolann : « disparaitre en hivers ». La règle C7 change pour la litière seulement. En hiver, toute litière disparaît, celle du mod comme celle de la génération du monde : aucune à la mi-hiver, même juste après un saut de date. À l'automne suivant, c'est le mod qui la repose. La litière posée à la main par un joueur reste.

- **Ce qui manque à Horizon** : le jeu ne dit pas qui a posé un bloc. Le mod ne distingue donc pas une litière de joueur d'une litière de génération.
- **Choix de Claude, validé par le coordinateur, à valider par Kolann** :
  - le mod adopte la litière en place au premier passage sur chaque rangée ;
  - il l'adopte aussi une fois dans les chunks vus avant ce changement.
- **Code** :
  - `domaine/sol.rs::litiere_adoptee` ;
  - `etat::SolDuChunk::adoptee`, un bit par rangée, au codec ; il vaut 0 pour une sauvegarde d'avant, qui adopte donc une fois ;
  - `jeu/sol.rs::passer_les_feuilles` : la litière adoptée est marquée comme celle du mod, et la rangée est notée adoptée après le passage. L'été, une rangée pas encore adoptée est lue quand même.
- **Tests écrits, pas lancés** : `la_litiere_de_generation_est_adoptee_au_premier_passage` et le cas du champ absent dans `le_sol_d_un_chunk_survit_a_la_fermeture_et_reste_borne`.
- **Limites** (cahier §7.3) :
  - une litière posée à la main avant la mise à jour, ou avant le premier passage du mod, est prise pour de la génération ;
  - une litière de génération cassée par un joueur ne repousse pas avant l'automne suivant ;
  - seule la litière posée sur l'herbe, la terre ou le podzol est lue.

**Pas essayé** (règle du poste du 16/12/2026 : aucun essai de jour sur ce poste Windows) : ni `cargo test`, ni `cargo clippy`, ni jeu. Seul `cargo check --lib` a tourné : sans erreur ni avertissement. Il reste à faire ce soir : `cargo test --lib`, `cargo clippy --all-targets`, puis en jeu, dans une forêt réelle, la litière de génération à l'automne, son absence au jour 100 et son retour à l'automne suivant.

### Coupure « Backpressure » à l'arrivée (16/12/2026)

**Constat** (journaux de l'instance d'essai) : la coupure s'est produite trois fois, le 14/12 à 23 h 40 et le 16/12 à 13 h 55 et à 14 h 06. À chaque fois :
- le jeu écrit un seul avertissement « attachment sync for Player(…) not sent: Backpressure », 1 à 3 s après l'entrée du joueur ;
- la connexion se termine dans la même seconde (« Fin du flux ») ;
- le lancement est passé par la commande `play` du lanceur.

**Cause probable** : à l'arrivée, l'envoi des chunks épuise le crédit d'octets sortants de la connexion. La première synchronisation de `JOUEUR` est alors refusée. La doc de l'hôte précise qu'une synchronisation refusée laisse non envoyés tous les autres changements du joueur. Le mod n'est pas la source du trop-plein (`JOUEUR` pèse environ 1 Ko, et ses écritures d'un même tic partent en un seul envoi), mais sa pièce jointe est la première refusée. Je n'ai pas pu vérifier si l'hôte coupe lui-même la connexion après ce refus : son code n'est pas dans le SDK.

**Corrections retenues par le coordinateur** :
1. **Attente d'arrivée** (`serveur::ATTENTE_D_ARRIVEE`, 100 tics) :
   - `player_logged_in` lance l'attente (`serveur::arrivee`), chaque tic du joueur la fait avancer (`maintenir`), et le départ l'efface ;
   - pendant l'attente, `tick_joueur` ne calcule ni n'écrit rien : cela couvre aussi l'air du spectateur et l'envoi du calendrier ;
   - `sol::tic` ne balaie pas autour du joueur.
   - Les gestes du joueur (manger, boire, se coucher, réapparaître) s'écrivent quand même, pour ne pas perdre un repas.
2. **`serveur::ecrire_si_change`** :
   - n'écrit `JOUEUR` que si sa forme encodée change. La comparaison est bit à bit, donc l'air intérieur absent (`NaN`) ne force pas de réécriture ;
   - remplace toutes les écritures de `JOUEUR` dans `serveur.rs`, et celle du conseil de la neige.
3. **Conseil de la neige** : un message refusé se retente au plus une fois par seconde (`ESSAI_DE_CONSEIL`), et non plus à chaque tic.

**Remis à plus tard** : une « vue du client » plus petite que `EtatJoueur`. Signaler le problème aux auteurs d'Horizon attend l'accord de Kolann.

**Tests écrits, pas lancés** :
- `l_attente_d_arrivee_dure_cent_tics` ;
- `un_etat_identique_ne_se_reecrit_pas_meme_avec_un_air_interieur_absent` ;
- `le_conseil_refuse_se_retente_au_plus_une_fois_par_seconde`.

Seul `cargo check --lib` (et `--tests`) a tourné, sans erreur ni avertissement.

### Essais de l'après-midi du 16/12/2026 (Kolann : « Oui, maintenant »)

`cargo test --lib` (lancé par le coordinateur) : 473 réussis, 0 échec. `cargo clippy` : un seul avertissement, dans `ecran_titre.rs`, hors de ce lot.

**Coupure « Backpressure »** :
- Trois lancements par `play`, chacun juste après `outils/essai-seul.ps1`, à 14 h 49, 14 h 54 et 14 h 55. Aucun « Backpressure », aucune « Fin du flux » ; chaque partie s'est fermée normalement (« Serveur fermé »).
- Deux autres parties (la litière, puis son diagnostic) n'en ont pas montré non plus.
- **Limite** : seul le premier de ces lancements suivait une vraie reconstruction. Pour les deux autres, le lanceur a trouvé le mod à jour (« no build needed »), donc sans nouveau cache de contenu, contrairement au cas de 13 h 55.
- **HUD** : à la première capture, prise quelques secondes après que le lanceur a déclaré le jeu prêt, le HUD montrait déjà les valeurs enregistrées, et le cadran des saisons « Été · jour 15 ». L'hôte envoie toutes les pièces synchronisées quand le client commence à voir le joueur, sans passer par le mod. Ces captures ne permettent pas de mesurer le délai de 5 s des mises à jour : il aurait fallu une capture avant la fin des 100 tics.
- La partie de Kolann tournait en même temps sur son instance principale : les deux jeux ont cohabité sans coupure.

**Musique** : le rapport de l'écran titre écrit « musique : muette, le jeu tourne hors écran » à chaque lancement hors écran.

**Litière, les cinq points** (une forêt déjà vue avant la mise à jour, en 3185 -569 ; une forêt jamais vue, en 8776 -8760) :

| Point | Forêt déjà vue | Forêt jamais vue | Verdict |
|---|---|---|---|
| Automne, à l'arrivée puis après le premier passage | 57 → 249 | 450 → 450 | litière de génération adoptée et gardée |
| Hiver (jour 100) | 5, dont les 3 posées à la main | 18, dont 3 posées à la main | presque toute partie, avec un reste (voir plus bas) |
| Été (jour 43) | 5 | 18 | pas de retour l'été |
| Automne suivant | 252 | 279 | retour par le mod |
| Litière posée à la main après le premier passage | 3 / 3 restées à chaque saison | 3 / 3 | gardée |

**Le reste en hiver**, relevé au jour 100 :
- Dans la forêt jamais vue, 9 des 15 restes ont la forme exacte d'un `setblock` d'essai (`facing=north`, 2 couches) et sont collés aux 3 posés à la main. Ce sont très probablement des litières d'essai posées avant ce passage : le mod les prend pour celles d'un joueur, comme le veut la règle.
- 6 litières de génération restent (3 couches, orientées est ou ouest), sur de l'herbe, juste sous un tronc ou un feuillage épais. Hypothèse, non vérifiée : la lecture de la colonne s'arrête au tronc (carte des hauteurs sans feuillage) et ne descend pas jusqu'à la litière. À regarder dans `passer_les_feuilles`.
- Coût, mesuré par `/survie sol` sur cette partie : 111 µs par tic en moyenne et 32 ms au pire ; 43 tics au-delà de 1 ms et 3 au-delà de 5 ms (8 026 tics).

### Correction : la litière sous les branches (16/12/2026)

**Hypothèse vérifiée dans le code** : `passer_les_feuilles` lisait chaque colonne à partir de la carte des hauteurs `MotionBlockingNoLeaves`, et seulement un bloc dessous. Cette carte ignore le feuillage mais pas le bois. Sous une branche, la hauteur du jeu est donc juste au-dessus du bois : le « sol » lu était le tronc, qui n'est pas un sol de litière, et la colonne était passée. La litière posée en dessous n'était jamais lue, ni retirée en hiver. Les 6 restes relevés étaient sous un tronc (`oak_log`) ou sous un feuillage épais avec du bois plus haut.

**Correction** :
- `domaine/sol.rs` :
  - `sol_sous_les_branches` (fonction pure) donne, dans une colonne lue de bas en haut, le plus haut bloc qui n'est ni de l'air, ni de la litière, ni du bois ou du feuillage d'arbre ;
  - `traverse_vers_le_sol` dit ce qu'on traverse : bûche, bois, feuillage, liane et neige posée sur une branche. Le bois écorcé, qui vient d'un joueur, n'est jamais traversé ;
  - la constante `LITIERE` est désormais partagée avec `jeu/sol.rs`.
- `jeu/sol.rs::passer_les_feuilles` lit `SOUS_LES_BRANCHES` blocs (13) sous la hauteur du jeu au lieu d'un seul, et y cherche le sol. Sous une branche :
  - en automne, le mod ne pose ni n'ôte rien, car le feuillage n'y est pas « à découvert au-dessus » ;
  - la litière y est adoptée comme ailleurs, puis se décompose en hiver et au printemps.
- **Coût** : chaque colonne lit maintenant 14 blocs hors automne et 26 en automne, au lieu de 2 et 14, soit au plus environ 1 250 blocs par tic pour 48 colonnes. Ce coût n'est pas encore mesuré en jeu.

**Tests** :
- `la_litiere_sous_un_tronc_se_trouve` ;
- `la_litiere_sous_un_feuillage_epais_se_trouve` (avec une liane, et une neige sur la branche) ;
- `sans_branche_le_sol_est_juste_sous_la_hauteur_du_jeu` ;
- `un_ouvrage_de_joueur_arrete_la_recherche` (bois écorcé, planches, colonne sans sol).

Ils passent tous. `cargo test --lib` : 476 réussis et 1 échec, `domaine::meteo::tests::hors_des_tropiques_ou_sans_meteo_la_pluie_est_celle_du_jeu`, dans le fichier du lot des amplitudes, en cours de modification. `cargo clippy --all-targets` : seul l'avertissement de `ecran_titre.rs`, hors de ce lot.

**Deux retouches après le premier essai en jeu** (16/12/2026, 15 h 50) :
- **Les 6 litières restaient.** Le premier passage, fait avec l'ancienne lecture, avait sauté ces colonnes mais marqué leur rangée comme adoptée : leur litière était donc prise pour celle d'un joueur. Correction : `SolDuChunk::adoptee_sous_branches`, un bit d'adoption par rangée propre aux colonnes sous une branche, au codec. Il vaut 0 dans une sauvegarde d'avant, si bien qu'un chunk déjà vu adopte une fois la litière de sous les branches. Limite : une litière posée à la main sous une branche avant cette mise à jour est adoptée elle aussi.
- **L'automne n'aurait pas reposé de litière sous les branches.** `sous_un_arbre_caduc` (fonction pure) traverse le bois de l'arbre jusqu'à son feuillage. Le bois écorcé, les planches et le feuillage posé par un joueur arrêtent toujours la recherche (C8). Le test est `sous_une_branche_de_chene_la_litiere_est_voulue`.

`cargo test --lib` : 483 réussis, 0 échec. `cargo clippy --all-targets` : seul l'avertissement de `ecran_titre.rs`.

**Essai en jeu** (instance libre, monde essai-lot-a1, hors écran, une partie, fermée à 16 h 07 ; build `native-11cd443-9e9ad10a0d8f`). Chaque phase compte 800 tics par forêt.

| Phase | Les 6 litières sous les branches (3185 71 -555, 3189 71 -555, 8764 76 -8769, 8762 76 -8768, 8763 76 -8768, 8763 78 -8749) |
|---|---|
| Hiver (jour 100) | toutes parties (air) |
| Été (jour 43) | toujours de l'air |
| Automne suivant (jour 75) | toutes revenues, 2 ou 3 feuilles |

- **Litières posées à la main** : le compte, fait dans la seconde forêt, en trouve 3 sur 6 à chaque phase. Ce sont les 3 de cette forêt. Les 3 de la première, à 5 600 blocs de là, sont dans des chunks non chargés à ce moment ; l'essai précédent les avait trouvées 3 sur 3 à chaque saison, sur place.
- **Coût** (`/survie sol`, sur 6 474 tics) : 128 µs par tic en moyenne, 5,6 ms au pire ; 9 tics au-delà de 1 ms et 1 au-delà de 5 ms. Avant la lecture sous les branches, on mesurait 89 µs en moyenne sur le même parcours.
- Aucun « Backpressure » dans le journal.

## À montrer à Kolann

- Les captures, en particulier l'enclos (2 couches au bord) et les flocons.
- **Plaine tempérée** : avec un seuil à +1 °C, la plaine tempérée de ce monde n'a pas eu de neige en hiver aux jours essayés (pluie entre +1,4 et +11,8 °C). Faut-il un hiver plus froid dans le climat, ou garder cette rareté ? La capture de « plaine tempérée en hiver » demandée (E15) n'a donc pas pu être prise : l'enclos est sur une plateforme à 200 m.
- **Teinte rousse de l'automne** (E15) : le feuillage reste vert, seule la litière est rousse ; la teinte du feuillage n'est pas dans ce lot.
- La pluie du jeu reste dessinée (atténuée) sous les flocons : pas d'API pour la changer.
- **E14** : noté pour Kolann par le coordinateur, sans correction dans le code.
- Les choix de l'arbitrage (bloc « Sol des saisons » de `vault/13`).
- **Bosquet de montagne** : là où le climat du mod dit « il pleut », le jeu peut dessiner de la neige (biome froid), sans API pour l'en empêcher.
- **Litière de génération** : Kolann a tranché (« disparaitre en hivers ») ; reste à valider l'adoption au premier passage et dans les chunks déjà vus.
- **Pics isolés de 50 et 78 ms** au premier essai de deux sessions, non expliqués.
