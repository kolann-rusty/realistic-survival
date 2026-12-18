# Revue générale d'Antigravity : suites données

- **Revue** : `orchestration\comptes-rendus\revue-generale-realistic-survival-antigravity-2026-12-13.md`
  (Antigravity, 13/12/2026), trente-six constats : trois bloquants, vingt majeurs et treize mineurs.
- **Corrections** : Claude, 13/12/2026. Un agent a pris `src/domaine/`, et Claude `src/jeu/` et `lib.rs`.
- **Contrôle** : à faire par Antigravity (règle Q143) : relire ce compte rendu contre le code.

Le mod n'est pas un dépôt Git (G-C11, décision de Kolann) : il n'y a donc pas de commit à citer. Chaque ligne nomme
le fichier et la fonction qui portent la correction, et le test qui la garde quand il y en a un.

## Vérifications

- `cargo test --lib` : 139 tests réussis, 2 ignorés. Il y en avait 111 avant la revue.
- `cargo clippy --all-targets` : aucun avertissement.
- `cargo horizon-mod build` et installation dans l'instance `essai-realistic-survival` : réussis.
- Essai en jeu : voir la dernière section.

## Bloquants

| Constat | Suite | Où |
|---|---|---|
| G-F1 : le client lit les biomes, ce qu'il ne peut pas faire | Corrigé. Le serveur calcule la famille de climat et « sous terre », et les envoie dans `EtatJoueur` (`famille`, `sous_terre`). Le client ne lit plus de biome. | `jeu/etat.rs` (`famille_depuis`, codec), `jeu/serveur.rs` (`tick_joueur`), `jeu/client.rs` (`tick`). Test : `l_etat_du_joueur_fait_l_aller_retour`, `la_famille_se_relit_de_son_code` |
| G-F2 : les couleurs des saisons ne se rafraîchissent jamais | Corrigé. `refresh_biome_colors` est appelé quand la teinte change (jour, intensité, modules), hors du verrou de la vue client. Le Nether, l'End, l'aride et l'océan gardent leurs couleurs ; les tropiques changent deux fois moins ; `.max(0.5)` est retiré. | `jeu/client.rs` (`rafraichir_couleurs`, `couleurs_biome`), `lib.rs` (`biome_colors`) |
| G-F3 : l'état global passe d'un monde à l'autre | Corrigé. `server_stopped` vide le monde, les climats, la mémoire, l'heure, la régénération coupée, le fourrage, les erreurs dites, la file des cultures, les attentes d'eau et les zones de chaleur. `client_disconnecting` vide la vue client et la teinte. Recharger les réglages vide les climats retenus et recalcule la météo. | `lib.rs` (`server_stopped`, `client_disconnecting`, `charger_reglages`), fonctions `oublier_le_monde` de `etat`, `serveur`, `cultures`, `eau`, `thermique` |

## Majeurs

| Constat | Suite | Où |
|---|---|---|
| G-F4 : `/survie saison fixer` écrit dans la mauvaise dimension | Corrigé. Le décalage attend dans `ContexteMonde::decalage_en_attente`, et `tick_niveau` l'écrit sur l'Overworld. | `jeu/serveur.rs` (`fixer_jour`, `tick_niveau`) |
| G-F5 : l'eau agit même avec `hydratation = false` | Corrigé pour le clic, le remplissage, l'étiquette, le feu de camp et le lit. **Écarté pour les recettes du feu**, qui restent chargées : elles ne s'appliquent qu'aux bouteilles déjà marquées par le mod, et les retirer demanderait de recharger les données du monde. | `jeu/eau.rs` (`module_actif`, `clic_objet`, `sur_le_feu`, `etiqueter_en_main`), `jeu/serveur.rs` (`nuit_au_lit`) |
| G-F6 : cultures | Sécheresse limitée à la terre labourée : corrigé dans le noyau (`Plage::terre_labouree`, test `la_secheresse_ne_touche_que_la_terre_labouree`). Une culture morte quitte le suivi : corrigé (`jeu/cultures.rs`, `appliquer`). **Reporté : les serres.** Chauffer une culture sous verre suppose de brancher le modèle de chaleur des pièces sur les cultures (risque R15 de l'architecture). **Reporté aussi : une culture détruite par l'eau ou un piston** reste suivie jusqu'à ce qu'on casse le bloc. | |
| G-F7 : eau souterraine, blocs immergés, feu des âmes | Le noyau classe d'abord « sans ciel et sous y 50 » (test `l_eau_sous_terre_est_souterraine_meme_sous_un_marais_ou_une_plage`). `eau_visee` reconnaît l'eau par son fluide : herbes marines, varech et blocs gorgés d'eau comptent. Le feu des âmes refuse : « Le feu des âmes est froid : il ne fait pas bouillir l'eau. » | `domaine/maladie.rs` (`provenance_du_lieu`), `jeu/eau.rs` (`eau_visee`, `sur_le_feu`) |
| G-F8 : caches à plat | Corrigé. Le cache des climats prend une tranche de 32 blocs de haut, et celui du fourrage une tranche de 4 blocs. | `jeu/etat.rs` (`section`), `jeu/lecture.rs` (`cle_climat`), `jeu/serveur.rs` (`fourrage_proche`) |
| G-F9 : élevage | Les bêtes de cave et du Nether ignorent les saisons : corrigé dans le noyau (test `les_betes_des_caves_et_du_nether_ignorent_les_saisons`). Les dégâts s'accumulent et frappent par cœur entier, avec le facteur de difficulté. | `domaine/elevage.rs`, `jeu/serveur.rs` (`tick_bete`), `jeu/etat.rs` (`EtatBete::degats`) |
| G-F10 : nutrition | Le manque de protéines baisse les dégâts de 10 %, puis de 20 % (modificateur `attack_damage`, comme le veut le §10), au lieu de la faiblesse vanilla. Le joueur bien nourri gagne un cœur d'absorption au réveil. **Reporté** : le bonus de 25 % de régénération, l'effet du manque de végétaux, le jus de fruits et les aliments d'autres mods (il faut d'abord ces objets), le gâteau (mangé en bloc, sans hook relevé) et le lait en boucle (choix de conception pour Kolann). | `jeu/serveur.rs` (`force_reduite`, `nuit_au_lit`) |
| G-F11 : sauts d'ambiance | Corrigé dans le noyau (tests `la_depression_assombrit_sans_saut`, `la_vegetation_passe_du_roux_au_gris_sans_bascule`). | `domaine/ambiance.rs` |
| G-E1 : HUD sous F1 et F3 | Corrigé. Le HUD se cache avec F1. Il mesure la vraie largeur du texte (`DrawContext::text_width`). Il quitte un coin pris par l'écran F3. | `jeu/client.rs` (`dessiner_hud`) |
| G-E2 : `/survie` et les modules | Corrigé. `/survie` dit le mode créatif ou spectateur et les modules coupés. `/survie meteo` dit que le module météo est coupé. `/survie saison fixer` donne le jour vraiment fixé et prévient quand les saisons sont coupées. | `jeu/commandes.rs` (`etat_joueur`, `meteo_du_jour`, `executer`) |
| G-E3 : le ressenti dans l'eau n'est pas expliqué | Corrigé. `DetailRessenti::dans_eau` est ajouté, et la ligne « Ressenti : eau … » s'affiche toujours dans l'eau. | `domaine/climat.rs`, `jeu/commandes.rs`. Test : `dans_l_eau_le_ressenti_s_explique_meme_sans_autre_poste` |
| G-E4 : fièvre muette | Corrigé. Le HUD et `/survie` disent « frissons de fièvre » puis « fièvre ». L'hyperthermie due à la fièvre a son propre conseil (« La fièvre vous brûle… »). | `domaine/maladie.rs` (`mot_de_fievre`, test `la_fievre_se_dit_frissons_puis_fievre`), `jeu/client.rs`, `jeu/serveur.rs` (`avertissement`) |
| G-E5 : naissance refusée sans un mot | Corrigé. L'éleveur lit en barre d'action le stress ou la saison. | `jeu/serveur.rs` (`naissance_permise`) |
| G-C1 : configuration différente entre client et serveur | **Reporté.** Il faut envoyer au client un paquet de réglages par le serveur, ce qui fait un chantier avec G-C9. En attendant, le client reçoit du serveur la famille de climat et « sous terre » (G-F1). | |
| G-C2 : rafale de clics | Corrigé. `DERNIERS_CLICS` est vérifié avant toute lecture du monde, gardé après le remplissage et vidé dans `oublier`. | `jeu/eau.rs` (`clic_objet`) |
| G-C3 : coûts serveur | Corrigé. Recentrer la zone passe par le budget des lectures. Les sources hors de portée ne lancent plus de rayon, et au plus 24 rayons partent, vers les sources les plus proches. **Écarté pour l'instant : l'optimisation O3** (sources lues depuis la zone), qui revoit le modèle. | `jeu/thermique.rs` (`seconde`), `jeu/lecture.rs` (`sources_autour`) |
| G-C4 : régénération coupée | Corrigé. Seul le serveur agit, et les anciennes entrées d'un joueur sont purgées. | `lib.rs` (`living_heal`), `jeu/serveur.rs` (`couper_regeneration`) |
| G-C5 : droits d'opérateur | Corrigé. Le test passe par le niveau (`level() >= Gamemasters`). | `jeu/commandes.rs` (`est_operateur`) |
| G-C6 : verrous empoisonnés | Corrigé. Une fonction commune `etat::verrou` reprend le verrou et lève le poison. Elle sert partout, et les réglages font de même. | `jeu/etat.rs` (`verrou`). Test : `un_verrou_empoisonne_se_reprend` |
| G-C7 : valeurs non finies dans le noyau | Corrigé dans le noyau (six tests, dont `avancer_refuse_un_pas_non_fini_ou_negatif`). | `domaine/` |

## Mineurs

| Constat | Suite | Où |
|---|---|---|
| G-F12 : saisons coupées et `jours_par_saison = 1` | Corrigé dans le noyau (test `saisons_coupees_c_est_toujours_la_fin_du_printemps`). | `domaine/saisons.rs` |
| G-F13 : cave chaude rabotée, sources confondues | Corrigé dans le noyau : une sorte de source se reconnaît au couple (effet, portée). Il n'y a pas de champ de sorte, sans quoi `jeu` ne compilait plus. Deux sources futures de même effet et de même portée se confondraient encore. | `domaine/climat.rs` |
| G-F14 : classement des blocs, abri, homéostasie | Le noyau corrige l'abri, l'homéostasie et l'égalité des seuils. Le stade le plus froid garde la fatigue de minage (`jeu/serveur.rs`, `appliquer_effets`). **Reporté** : l'unification du classement des blocs entre le modèle simple et le modèle thermique se fera avec la dette R19. | |
| G-F15 : réapparition, versions, armure de cheval, clippy | La réapparition garde le calendrier, la météo et le lieu (test `la_reapparition_garde_le_calendrier_et_la_meteo`). Les trois codecs testent la version (test `un_codec_plus_recent_repart_du_defaut`). L'armure de cheval est corrigée dans le noyau. Clippy n'a plus d'avertissement. **Reporté : le hook `weather_change`.** La météo du mod reprend la main à minuit. | `jeu/etat.rs` |
| G-F16 : tests | 28 tests ajoutés, un par constat corrigé quand la correction se teste sans le jeu. Ce qui passe par le jeu (HUD, clics, feu) se vérifie en jeu. | |
| G-E6 : « Soif » | Corrigé. On lit « Eau fixée à … (l'eau va de 0 à 20) », et la réserve ne dépasse plus la jauge. | `jeu/commandes.rs` |
| G-E7 : erreurs du fichier de réglages | Corrigé dans le noyau (trois tests). | `domaine/reglages.rs` |
| G-E8 : carences muettes | Corrigé. Le manque de graisses est averti, et `/survie` affiche « épuisé » à 0 et « bien nourri ». | `jeu/serveur.rs` (`avertissement`), `jeu/commandes.rs` |
| G-E9 : lignes trop longues | Corrigé. `/survie chaleur` est coupé en phrases courtes, le rappel des délais n'apparaît que dans une pièce, et la ligne de l'opérateur est en deux. Les messages de stade font au plus 62 caractères. | `jeu/thermique.rs` (`resume`), `domaine/maladie.rs` |
| G-C8 : journal | Une commande d'opérateur qui ne change rien n'écrit plus au journal. Un fichier de réglages cassé écrit au plus vingt lignes. Lecture et écriture ont chacune leur clé. **Écarté : `eprintln!` reste.** Le SDK n'offre pas de canal pour écrire dans `latest.log` ; il ne fait qu'écouter les lignes du serveur. | `jeu/commandes.rs` (`modifier`, `noter`), `lib.rs`, `jeu/serveur.rs` (`journal_une_fois_par`) |
| G-C9 : état privé envoyé aux clients | **Reporté avec G-C1** (paquet du serveur au seul propriétaire). | |
| G-C10 : bêtes, dimension, arithmétique | Corrigé. Au plus vingt bêtes par tick, et aucune si le serveur est en retard. `bloc_change` filtre par dimension. `Zone` passe en arithmétique contrôlée. | `jeu/serveur.rs` (`place_pour_une_bete`, test `pas_plus_de_vingt_betes_par_tick`), `jeu/thermique.rs`, `domaine/thermique.rs` |
| G-C11 : cache, Git, manifeste | Le cache des climats ne garde que les chunks à moins de 64 chunks du joueur, et ne se vide en entier qu'en dernier recours. La description du manifeste est remplie. **Laissé à Kolann : le dépôt Git et la liste des auteurs.** | `jeu/lecture.rs` (`retenir_climat`), `horizon-mod.toml` |

## Essai en jeu

Le 13/12/2026, dans l'instance `essai-realistic-survival` avec le mod seul (monde `essai-seul`, piloté par le MCP du lanceur) :

- une bouteille d'eau de lac sur un feu des âmes : refusée (« Le feu des âmes est froid : il ne fait pas bouillir l'eau. »), et le feu reste vide ;
- `/survie soif 50`, lancé deux fois : « Eau fixée à 20 sur 20 (demandé : 50 ; l'eau va de 0 à 20). » ;
- `/survie saison fixer 2000000000` : le jour borné est annoncé (« au plus 1000000001 ») ;
- `/survie` en dysenterie : « Corps 37,4 °C (frissons de fièvre) », « Ressenti : air 14 · feu et sources +6 », « … bien nourri » ;
- `/survie chaleur` dehors : une phrase courte ;
- aucune erreur pendant la partie.

Pas encore vus en jeu : le HUD sous F1 et F3, le rafraîchissement des couleurs des saisons, le passage d'un monde à
l'autre, le refus de naissance et les dégâts des bêtes par cœur entier.

## Section 6 : la température (ajout d'Antigravity du 13/12, 23 h 05)

Kolann : « Applique les correctifs température d'antigravity ». Un agent a pris `domaine/thermique.rs`, et Claude
le corps, le climat et le côté jeu. Le dossier n'est pas un dépôt Git, donc chaque ligne cite le fichier et le test.

Après ces correctifs : 155 tests réussis, 2 ignorés (des mesures), clippy propre, build et installation réussis.

### Critiques (6.1)

| Point | Suite | Où |
|---|---|---|
| 1. Les vêtements ne font que retarder | Corrigé par O6 : chaque point d'isolation utile descend la zone de confort de 2,5 °C, et chaque point de ventilation la monte de 1,5 °C. Une fourrure sèche (8 points) garde le corps à 37 °C par -5 °C ressentis ; trempée, elle perd l'essentiel de son effet. | `domaine/corps.rs` (`confort_habille`, `cible`). Test : `une_tenue_de_fourrure_seche_rend_l_hiver_vivable` |
| 2. Pénalité du métal plafonnée | Corrigé. Le décalage de confort n'a pas de plafond (quatre pièces de fer pèsent plus qu'une). Le plafond `-0,5` ne reste que sur la vitesse `k`. | Test : `quatre_pieces_de_fer_pesent_plus_qu_une` |
| 3. Saut à l'entrée d'une grotte | Corrigé par O7 : `Environnement::profondeur` va de 0 (2 blocs pleins au-dessus) à 1 (12 blocs), et l'air passe de celui du dehors à celui de la cave. `sous_terre` garde son seuil de 6 blocs pour l'ambiance. | `domaine/climat.rs` (`ambiante`), `jeu/lecture.rs` (`terrain_au_dessus`, `profondeur`). Test : `l_air_passe_peu_a_peu_a_celui_de_la_cave` |
| 4. Mouillure et eau glacée | Corrigé par O8 c : la pluie trempe en 40 s au lieu de 20, le vent sèche (+1 %/s à 25 km/h, +2 %/s au plus, pas dans une pièce), et l'eau liquide ne descend pas sous 0 °C. | `domaine/corps.rs` (`mouillure`, `Sechage::vent_kmh`), `domaine/climat.rs` (`temperature_eau`). Tests : `la_pluie_trempe_en_quarante_secondes_et_le_vent_seche`, `l_eau_liquide_ne_descend_pas_sous_zero` |
| 5. Sol fantôme sous une tour | Corrigé par O8 a : la couche du fond n'échange avec le sol profond que si le bloc dessous est plein. | `domaine/thermique.rs`. Test : `une_tour_ne_touche_pas_un_sol_fantome` |
| 6. Soleil constant, toit vitré en haut de zone | Corrigé par O8 b : le soleil de midi va de 200 W/m² en hiver à 400 en été, en continu, et reste à 400 sous les tropiques. Une vitre sur la dernière couche laisse passer sa part de soleil. | `domaine/thermique.rs` (`soleil_midi`). Tests : `le_soleil_d_hiver_chauffe_moitie_moins`, `un_toit_de_verre_sur_la_derniere_couche_laisse_passer_le_soleil` |
| 7. Deux tables de sources | Corrigé par O3 : en modèle thermique, le rayonnement se lit dans la zone. Bougies comprises, verre clair transparent, aucun bloc relu. **Gardé** : le rayonnement en plus de l'air chauffé de la pièce (`rayonnement_interieur`). Près d'un feu, on sent la chaleur rayonnée au-delà de celle de l'air ; ce n'est pas un double compte. La table de `lecture::source` reste pour le modèle simple. | `domaine/thermique.rs` (`Bloc::rayonnement`, `Zone::sources_vues`), `jeu/thermique.rs` (`sources_vues`), `jeu/serveur.rs`. Tests : `les_blocs_qui_rayonnent_ont_la_table_du_jeu`, `les_sources_se_voient_dans_la_zone`, `au_plus_vingt_quatre_rayons_vers_les_plus_proches` |
| 8. Températures internes extrêmes, nuit non simulée | Corrigé : les blocs et les pièces sont bornés de -60 à 120 °C à chaque itération (`T_INTERNE_MIN`, `T_INTERNE_MAX`). Au sommeil profond, la zone avance du temps de la nuit sautée. | `domaine/thermique.rs` (`avancer_longtemps`), `jeu/thermique.rs` (`nuit`), `jeu/serveur.rs` (`nuit_au_lit`). Tests : `une_cabane_chauffee_reste_dans_la_plage_physique`, `une_nuit_en_quelques_pas_suit_la_nuit_seconde_par_seconde` |
| 9 et 10. Divisions et allocations | Corrigé par O2 : voisins par décalage d'indice et tampons gardés dans la zone. Le résultat est identique au bit près (empreinte avant et après). En release, la lecture d'une zone avec équilibre passe de 37,5 ms à environ 12 ms, et un pas de 174 µs à environ 90 µs. | `domaine/thermique.rs`. Test : `equilibre_150_sur_la_zone_de_jeu_reste_juste` |
| 11. Lectures du monde | Corrigé par O1, O3 et O4 (voir plus bas). | |
| 12. Zones en double, cultures et bêtes | Corrigé en partie par O9 (voir plus bas). | |

### Plan d'optimisation (6.2)

| Optimisation | Suite | Où |
|---|---|---|
| O1 : `block_changed` au lieu du balayage | Fait. Tout bloc changé (piston, explosion, commande) met sa tranche en tête des relectures. Le balayage ne lit plus qu'une tranche toutes les 5 s, comme filet de sécurité. Le hook s'arrête tout de suite quand aucune zone n'est suivie. | `lib.rs` (`block_changed`), `jeu/thermique.rs` (`BALAYAGE_SECONDES`, `aucune_zone`) |
| O2 | Fait (points 9 et 10). | |
| O3 | Fait (point 7). | |
| O4 : cache des blocs | Fait. Le cache passe sous un verrou de lecture (`RwLock`), et les lectures ne s'attendent plus. | `jeu/lecture.rs` (`infos_lecture`, `infos_ecriture`) |
| O5 : équilibre par paquets | Fait. 25 itérations à l'arrivée, puis 10 par seconde jusqu'à convergence ; le résultat est le même qu'en une fois. Recentrer passe par le budget des lectures depuis G-C3. | `domaine/thermique.rs` (`lire_partiel`, `equilibre_partiel`, `a_converge`), `jeu/thermique.rs`. Test : `l_equilibre_par_paquets_rejoint_l_equilibre_d_un_coup` |
| O6, O7, O8 | Faits (points 1 à 6 et 8). | |
| O9 : zones partagées, serres et étables | **Fait pour les serres et les étables** : une culture ou une bête dans une pièce close qu'une zone simule déjà prend la température de cette pièce, et la bête compte comme abritée. **Reporté : le partage d'une zone entre joueurs proches**, qui ne sert qu'en multijoueur et oblige à revoir qui possède la zone. La litière de l'étable n'est pas encore codée (risque R12). | `jeu/thermique.rs` (`piece_suivie`), `jeu/cultures.rs` (`pousse`), `jeu/serveur.rs` (`tick_bete`) |

**Limite connue** : la nuit de la pièce est simulée dès le sommeil profond d'un joueur. En multijoueur, si la nuit n'est
pas sautée (pas assez de joueurs au lit), la pièce de ce joueur avance quand même jusqu'au matin.

### Trouvé pendant l'essai, et corrigé

- **Tranches oubliées au recentrage.** Recentrer la zone (le joueur fait quelques pas) vidait la liste des tranches à
  relire. Une maison bâtie juste avant le pas restait invisible jusqu'au balayage, soit deux minutes au plus. Les tranches
  en attente sont maintenant gardées et décalées dans la nouvelle zone (`jeu/thermique.rs`, `seconde`). Une construction
  fait relire jusqu'à trois tranches par seconde. Test : `une_maison_batie_apres_l_arrivee_se_voit_close_apres_relecture`.
- **Diagnostic opérateur.** `/survie chaleur` donne en plus à un opérateur l'origine de la zone, les tranches à relire,
  l'état de l'équilibre, le nombre de lectures complètes, les blocs changés signalés par le jeu, et les secondes
  simulées. C'est ce diagnostic qui a montré, pendant l'essai, que le joueur de la partie d'essai était mort.

### Essai en jeu (instance d'essai, mod seul, 14/12)

Cabane de briques de pierre de 5 × 3 × 5 blocs d'air, feu de camp allumé dedans, 3 °C dehors :

- `/survie chaleur` : « Vous êtes dans une pièce close de 74 blocs d'air, à 14 °C (dehors 3 °C) », « Chaleur reçue :
  feux et lumières 1500 W, votre corps 100 W » ;
- `/survie` : « Corps 37,0 °C · ressenti 16 °C · dehors 4 °C · à l'abri (14 °C dedans) », « Ressenti : pièce 14 · feu et
  sources +2 ». Le rayonnement est lu dans la zone (O3) ;
- deux blocs de mur cassés par commande : 2 blocs signalés par `block_changed`, et trois secondes plus tard « Pas de
  pièce close ici » (O1).

Pas encore vus en jeu : la nuit simulée au réveil, la grotte (transition de l'air), la pluie et le séchage au vent, les
vêtements, la serre et l'étable.


## Contre-revue d'Antigravity, passe 2 (14/12)

Rapport : `orchestration\comptes-rendus\contre-revue-realistic-survival-passe2-antigravity-2026-12-14.md`.
Verdict : GO sous réserve (0 bloquant, 1 majeur, 6 mineurs). Tous corrigés ; 155 tests réussis, clippy propre,
installation réussie. Pas d'essai en jeu de ces corrections.

| Constat | Correction | Où |
|---|---|---|
| P2-M1 : une culture morte oubliée dans la mauvaise dimension | `appliquer` ne traite que les changements de la dimension en cours de tick ; les autres restent dans la file pour le tick de leur dimension. Les pièces jointes de chunk sont donc lues dans la bonne dimension. | `jeu/cultures.rs` (`appliquer`), `lib.rs` (`level_tick_post`) |
| P2-m1 : bouteille vierge posée sur le feu avant son étiquette | Le clic qui pose l'eau sur le feu étiquette d'abord les bouteilles en main. | `jeu/eau.rs` (`clic_bloc`) |
| P2-m2 : message de `/survie chaleur` périmé | « Un mur posé, cassé ou poussé compte en 1 à 3 s. » | `jeu/thermique.rs` (`resume`) |
| P2-m3 : deux verrous de `eau.rs` sans `clear_poison` | Passent par `etat::verrou`. | `jeu/eau.rs` |
| P2-m4 : durée des saisons absente de la clé des couleurs | `jours_par_saison` ajouté à la clé : un réglage à chaud repeint tout de suite. | `jeu/client.rs` (`rafraichir_couleurs`) |
| P2-m5 : ancienne entité gardée une seconde après la mort | `reapparition` appelle `depart`. | `jeu/serveur.rs` |
| P2-m6 : commentaires orphelins | Retirés. | `jeu/commandes.rs`, `jeu/serveur.rs` |

G-C1 et G-C9 (synchronisation de l'état du joueur à tous les clients) restent reportés : à faire avant tout serveur
multijoueur public.

## Contre-revue passe 5 (16/12/2026)

Commit : `d7aea12` (« Lot des saisons des feuillus et contre-revue passe 5 », 16/12/2026). Un seul commit, avec l'accord de l'auteur : les constats touchent les mêmes fichiers et ne se séparent pas en commits qui compilent ; son message nomme chaque constat.

Comptes rendus d'Antigravity : `contre-revue-realistic-survival-passe5-lots-a2-sol-jour-antigravity-2026-12-16.md`
et `contre-revue-realistic-survival-passe5-lots-bcde-antigravity-2026-12-16.md` (dossier des comptes rendus de
l'orchestration). Kolann : « Oui, corrige tout ». Ne sont traités ici que les constats confiés à la session des
saisons ; ceux des fichiers de l'eau, du feu, de l'air, des cultures et des réserves sont à une autre session. Aucun
commit : chaque constat cite le fichier et la fonction qui le corrigent.

| Constat | Suite | Fichier, fonction |
|---|---|---|
| AMP-B1 (bloquant) : `famille` tronquée à 6, la savane relue en End | Corrigé. Liste `FAMILLES` dans l'ordre des codes ; `famille_connue` rend `None` pour un code inconnu, que `decoder_joueur` ramène à tempéré (0) au lieu de le changer en une autre famille ; `famille_depuis` passe par la même liste. Tests `la_famille_se_relit_de_son_code` (la liste suit l'énumération, par un `match` sans joker) et `chaque_famille_fait_l_aller_retour_et_un_code_inconnu_est_refuse` (aller-retour `encoder_joueur` → `decoder_joueur` des 8 familles ; codes 8, 9, 127, 200, 255). Vu en jeu : en savane, « rien ne tombe » sous la pluie du monde avant et après réouverture du monde. | `jeu/etat.rs`, `FAMILLES`, `famille_connue`, `famille_depuis`, `decoder_joueur` |
| AMP-M1 : pluie des tropiques gardée d'un monde à l'autre | Corrigé. `PLUIE_TROPIQUES`, `ORAGE_TROPIQUES`, `POIDS_TROPIQUES`, `PLUIE_MONDE`, `ORAGE_MONDE` à 0, `JOUR_DU_CIEL` à « pas reçu ». Test `la_pluie_et_la_brume_s_oublient_en_quittant_le_monde`. | `jeu/client.rs`, `oublier_la_pluie_et_la_brume`, appelée par `oublier_les_couleurs` |
| AMP-m1 : la savane oubliée par `force_soleil_a` | Corrigé : `env.famille.chaleur_tropicale()`. | `domaine/climat.rs`, `force_soleil_a` |
| P4-M2 : brume affichée gardée | Corrigé avec AMP-M1 : `BRUME_AFFICHEE` repart à NaN (pas de brume). | `jeu/client.rs`, `oublier_la_pluie_et_la_brume` |
| P4-m4 : `approcher` sans garde sur la brume voulue | Corrigé : une voulue non finie compte pour 0 ; commentaire « un vingtième de l'écart » (`* 0.05`). Test complété (`approcher(NaN, NaN)`, voulue infinie). | `domaine/ambiance.rs`, `approcher` |
| P3-M1 : l'eau gèle sous de l'eau | Corrigé : le froid du gel ne s'accumule que si le bloc au-dessus est de l'air (ou hors de la zone, compté libre). Test `seule_la_surface_d_une_mare_gele`. | `domaine/thermique.rs`, `Zone::pas` |
| P4-M1 : joueur sans état jamais prêt (spectateur, modules du corps coupés) | Corrigé : un joueur sans état reçoit un état neuf, écrit avec le calendrier et le ciel ; une lecture en erreur ne fait toujours rien. Non essayé en jeu. | `jeu/serveur.rs`, `etat_ou_neuf`, `envoyer_calendrier`, `air_du_spectateur` |
| P5-E-M3 et SOL-M3 (serveur) : purge incomplète | Corrigé : `ARRIVEES`, `AUBES`, `NUIT`, changement de climat en attente (`CLIMAT.1`), `APPARITIONS`, `TICK_BETES`, `BETES_CE_TICK`. | `jeu/serveur.rs`, `oublier_le_monde` |
| P5-E-m1 (a) : inspection d'une bête en spectateur, ou main gauche pleine | Corrigé : spectateur refusé ; l'inspection accroupie demande les deux mains vides (`bouilloire::main_nue`). | `jeu/serveur.rs`, `bete_cliquee` |
| P5-E-m1 (b) : naissance d'hiver jamais permise en étable chauffée | Corrigé : une étable que la chaleur suit au-dessus de 0 °C (`jeu_thermique::piece_suivie`, à la place du parent) donne la moitié des naissances d'hiver. Limite : la pièce se cherche dans l'Overworld, seule dimension des saisons (l'API ne donne pas la dimension d'une bête dans ce crochet). Non essayé en jeu. | `jeu/serveur.rs`, `naissance_permise`, `ETABLE_CHAUFFEE` |
| SOL-M1 : chute de neige arrêtée sans colonne lue | Corrigé : la chute d'un chunk ne s'arrête que par temps sec, ou si une de ses colonnes a lu son air (`evalues`) sans y voir tomber la neige. Test `la_chute_ne_s_arrete_que_sur_une_colonne_lue_et_l_horloge_peut_reculer`. | `jeu/sol.rs`, `passer_la_neige`, `neiger_la_colonne`, `fin_de_chute`, `chute_finie` |
| SOL-M2 : neige du jeu refusée sans la règle de la précipitation | Corrigé : `lecture::temperature_au` et `env.precipitation` (rivière du désert, savane). | `jeu/sol.rs`, `forme_du_jeu_refusee` |
| SOL-M3 (sol) : compteurs de `/survie sol` gardés | Corrigé : `MESURES` à 0. | `jeu/sol.rs`, `oublier_le_monde` |
| SOL-m1 : horloge remise en arrière | Corrigé : `(0..REVUE_MIN).contains(&game_time.saturating_sub(vu))`. Test commun avec SOL-M1. | `jeu/sol.rs`, `revue_recente`, `choisir` |
| SOL-m2 : neige épaissie sur un toit chauffé | Corrigé : sur une pièce suivie au-dessus de 0 °C, plus de nouvelle couche même si le toit en a déjà ; la fonte suit sa règle. | `jeu/sol.rs`, `neiger_la_colonne` |
| SOL-m3 (a) : rangée adoptée malgré une colonne sautée | Corrigé : une rangée dont une colonne n'a pas pu être lue n'adopte pas sa litière à ce passage. | `jeu/sol.rs`, `passer_les_feuilles` (ensemble `illisibles`) |
| SOL-m3 (b) : lianes sous la cime | Corrigé : `minecraft:vine` est traversée par `sous_un_arbre_caduc`. Test complété. La place de la neige sous la cime passe par la seule règle `sol::sol_sous_les_branches` (la neige y était traitée à part). | `domaine/sol.rs`, `sous_un_arbre_caduc` ; `jeu/sol.rs`, `place_sous_la_cime` |
| SOL-o1 : houe sur litière sans son ni usure | Corrigé en partie : bruit de la houe et un coup d'usure sur la main qui tient la houe. Écarté : rien ne tombe, la houe ratisse (une litière se ramasse à la main ou aux cisailles, comme dans le jeu). Non essayé en jeu. | `jeu/sol.rs`, `houe_sur_litiere` ; `lib.rs` (passe la main) |
| JOUR-M1 : brume et pluie ne voilent pas les étoiles du jeu | Corrigé : le voile s'applique au plus fort des deux éclats. Test `la_brume_voile_et_les_etoiles_du_jeu_comptent` complété (brume et étoiles du jeu ensemble). | `jeu/ciel.rs`, `astres` |
| JOUR-M2 : purges et verrous empoisonnés du ciel et de l'horloge | Corrigé. `TICS`, `SOLEIL_MASQUE`, `DIMENSION` sortis de `tick` et remis à neuf avec `ETOILES_DU_JEU` en quittant le monde ; verrous repris et dés-empoisonnés (`prendre`) ; `ciel::oublier` (changement de dimension) ne touche pas `DIMENSION`, que `tick` tient pendant l'appel. Horloge du mod remise à neuf à `server_stopped`. `NUIT` : voir P5-E-M3. | `jeu/ciel.rs`, `prendre`, `quitter_le_monde` (appelée par `lib.rs`, `client_disconnecting`) ; `jeu/jour.rs`, `horloge`, `oublier_le_monde` (appelée par `server_stopped`) |
| JOUR-m1 : date du client d'après ses propres réglages | Corrigé : bit `SAISONS_DU_SERVEUR` de l'état reçu. | `jeu/client.rs`, `date_client` |
| JOUR-m2 : soustraction non saturée | Corrigé : `saturating_sub`. | `jeu/serveur.rs`, `secondes_reelles` |
| JOUR-m3 : réveil qui dit toujours la nuit entière | Corrigé : la ligne dit le temps dormi à l'horloge réelle (« 3 h 00 de sommeil, réveil au lever (7 h 41) »). Texte changé dans le générateur, fichiers de langue régénérés. Test `le_reveil_dit_la_nuit_et_l_heure_du_lever` complété. Non essayé en jeu. | `jeu/jour.rs`, `ligne_du_reveil`, `cle_du_reveil` ; `jeu/serveur.rs`, `temps_saute` ; `outils/contenu.py`, `jour_reveil` |
| JOUR-m4 : étoiles du jeu coupées avant que la vue soit prête | Corrigé : `CIEL_DU_MOD` ne passe à vrai qu'avec `v.pret`. | `jeu/ciel.rs`, `dessiner` |
| JOUR-o1 : ADR 0006 | Note ajoutée : les créneaux de la pluie des tropiques lisent l'heure d'horloge. | `docs/decisions/0006-jour-des-saisons-par-la-vitesse-de-l-horloge.md` |

Essais : `cargo test --lib` 516 réussis, 0 échec, 4 ignorés ; `cargo clippy --all-targets`, seul l'avertissement de
`src/jeu/ecran_titre.rs`, hors du lot. En jeu (mod seul, empreinte du `.hmod` vérifiée) : la savane en hiver garde
son ciel et sa brume, et sa règle sèche après réouverture du monde (AMP-B1). Observation : sous la pluie du monde, le
ciel de la savane devient gris, comme celui du désert dans le jeu ; le mod ne masque la pluie que là où le jeu la
dessine. Non corrigé, à trancher.
