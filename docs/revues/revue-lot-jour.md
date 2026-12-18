# Revue du lot « jour » (jour des saisons) — 16/12/2026

Demande de Kolann du 15/12/2026, mot pour mot : « La prochaine mecanique majeur est la modification de la
durée du jour en fonction de la saison. De manière fluide. » puis « Le jour des saisons après les lots.
Inclinaison et vrai changement dans la durée du jour. Une nuit en lit doit durée le temps de la nuit ».

## Fichiers touchés

- `src/domaine/jour.rs` (nouveau) : la seule règle du jour. Latitude, déclinaison, lever, coucher,
  durée, hauteur à midi, vitesse de l'horloge, temps réel depuis le lever, heure d'horloge, directions
  du soleil, de la lune et des étoiles, éclat des étoiles. Fonctions pures, 9 tests.
- `src/domaine/reglages.rs` : module `jour_saisons` (coupé aussi quand les saisons le sont). L'ancien
  réglage `[ambiance] duree_jour_apparente` est encore lu, mais il n'agit plus. Un test.
- `src/domaine/ambiance.rs` : `duree_jour` et `heure_apparente` sont retirés. `ticks_vers_heure` donne
  l'heure solaire.
- `src/domaine/climat.rs` : commentaires seulement (l'heure de `Environnement` est l'heure solaire).
- `src/jeu/jour.rs` (nouveau) : adaptateur serveur. Toutes les secondes, il pose la vitesse de
  l'horloge de l'Overworld par `time rate`, sans annonce aux opérateurs (`send_command_feedback` est
  coupée le temps de la commande). À l'arrêt du serveur, il remet la vitesse à 1. Un test.
- `src/jeu/ciel.rs` (nouveau) : dessin du ciel par le client (`render_level_stage`, stade
  `AfterSky`). Soleil, lune avec sa phase, 700 étoiles. Trois tests.
- `src/jeu/etat.rs` : `ciel_du_jour`, `ciel_a`, `tics_reels`. `calendrier()` compte le temps réel.
- `src/jeu/serveur.rs` : la durée de la météo se compte en tics réels. Nouvelle fonction
  `secondes_reelles`, qui compte la nuit dormie.
- `src/jeu/client.rs`, `hud/mod.rs`, `hud/carnet.rs`, `hud/places.rs` : l'image du ciel ne triche plus
  sur l'heure (`ciel()` et `jour_avec_heure` sont retirés).
- `src/jeu/commandes.rs` : nouvelle commande `/survie jour`, et ligne du jour dans `/survie saison`.
  Un test.
- `src/lib.rs` : nouveaux crochets `server_stopping`, `render_level_stage`, `render_stars`,
  `add_pack_finders`. `level_tick_post` appelle `jour::tic`, `sleep_finished_time` compte en
  secondes réelles, et `sky_environment` retient la pluie.
- `outils/contenu.py` : écrit le pack caché `assets/realistic_survival/resourcepacks/astres`
  (`pack.mcmeta` et neuf images transparentes du soleil et des phases de la lune).
- `docs/decisions/0006-jour-des-saisons-par-la-vitesse-de-l-horloge.md` (nouveau, « proposée »),
  `ARCHITECTURE.md` (carte des modules, §6.5, risques R22 et R23, R6 levé).
- Vault : cahier `08` §7.4 a et e, tableau des voies de l'API, `Journal.md`.

## Décisions (choix de Claude, à valider par Kolann)

1. **La voie** : changer la vitesse de l'horloge du jeu (`/time rate`) plutôt que réécrire les
   timelines. La vitesse est lisse, 1/(1 + k cos φ). La journée garde ses 24 000 tics et `day_time` 0
   reste le lever réel. Tout ce que le jeu règle sur l'heure suit donc le vrai jour sans rien
   réécrire : lumière, monstres, lits, abeilles, fermiers, fleurs-œil, grinceur.
   Le détail est dans l'ADR 0006.
2. **Les durées astronomiques** : été 15 h 45, équinoxes 12 h 10, hiver 8 h 38, au lieu des 16 h, 12 h
   et 9 h de l'ancien cahier. Elles viennent de la latitude de 46°, du bord du disque et de la
   réfraction.
3. **Le calendrier** : solstices au cœur de l'été et de l'hiver, équinoxes au cœur du printemps et de
   l'automne.
4. **Deux heures** :
   - l'heure solaire (6 h au lever réel, 18 h au coucher réel) sert aux règles du climat, des
     cultures, du chauffage et de la neige ;
   - l'heure d'horloge est celle qu'affiche `/survie` et celle qui place le soleil dessiné.

   La force du soleil dans le climat suit encore l'heure solaire, pas la hauteur réelle du soleil :
   l'hiver n'a pas un soleil plus faible à midi.
5. **Le ciel est dessiné en carrés unis** : soleil en trois carrés, lune en 9 × 9 cases éclairées du
   côté du soleil, étoiles d'un seul carré. Le soleil et la lune gardent un bord parallèle à
   l'horizon. Le dessin n'utilise aucune image nouvelle.
6. **Le soleil et la lune du jeu sont masqués par un pack de ressources caché**, toujours actif, apporté
   par le mod. Deux autres voies ont échoué :
   - écrire dans `assets/minecraft` : refusé à l'empaquetage ;
   - changer l'atlas `celestials` : sans effet, car Horizon regroupe les atlas du jeu.
7. **Le mod tient `/time rate`** : une vitesse posée par un opérateur est remplacée dans la seconde.

## Ce qui n'est pas fait, et pourquoi

- La hauteur réelle du soleil ne règle pas encore la force du soleil dans le climat. La consigne
  disait : « La lumière du ciel ne change pas de règle avec l'inclinaison ». Le changement est à
  décider (décision 4).
- Le crochet `celestial_sky` n'est pas dans le SDK de la build 11cd4438. Le ciel passe donc par
  `render_level_stage`.
- Les packs de shaders qui dessinent eux-mêmes le ciel gardent leur soleil au zénith à midi. Cette
  limite est écrite au cahier §7.4 a et au risque R22.

## Revue factorisation et fonctionnel

Constats repris de l'arbitrage du coordinateur (16/12/2026), qui regroupe les constats des trois relecteurs sous ses décisions D1 à D7 ; les comptes rendus des relecteurs ne sont pas dans le dépôt. Le dossier n'est pas sous Git : chaque correction est citée par son fichier et sa fonction.

| Constat | Correction |
|---|---|
| **F1** (avec S1 à S7, D7) L'horloge était posée par une bascule de `send_command_feedback`, sans garde ; un refus comptait la vitesse comme posée. | `jeu/jour.rs` : `lancer` passe par `Commands::run_command`, sans sortie : vérifié en jeu, aucune annonce en une minute ; la bascule (`sans_annonce`) est retirée. `refuser` : la vitesse n'est pas notée, attente `attente_apres_refus` (2 à 256 s). Tests : `apres_un_refus_l_attente_double`. |
| **F2, F7** (D4) Le ciel du jour changeait à tout moment (réglage, date au début du jour), la vitesse pouvait sauter. | `jeu/etat.rs` : `ContexteMonde::ciel`, `reglage_ciel`, `jour_du_ciel`, `caler_ciel` (appelé par `serveur::tick_niveau`), `ciel_a`, `jour_a` ; `domaine/jour.rs::CielDuJour::du_jour(jour, &ReglageJour)`, date au milieu du jour ; `CielDuJour::dessine` (la nuit, le dessin glisse vers le lendemain). Tests : `la_date_du_ciel_est_le_milieu_du_jour_et_le_calendrier_ne_saute_pas` (avec `jours_par_saison = 1`), `la_nuit_le_ciel_dessine_glisse_vers_le_lendemain`. |
| **F3, F4** (D3) Double compte : les nuits d'hiver plus longues refroidissaient en plus des normales du §7.2 ; moyenne thermique à poids égaux. | `domaine/climat.rs::ambiante_surface` retire `ecarts_reels` (courbe du jour et rayonnement, pesés par `jour::ecart_moyen_reel`, gardés par fil) ; `domaine/thermique.rs::conditions_du_lieu` pèse la moyenne par `jour::poids_reel`. Test : `la_moyenne_reelle_du_jour_reste_la_normale_de_la_saison`, `les_heures_de_la_nuit_d_hiver_pesent_plus_en_temps_reel`. |
| **F5** (D2) Deux forces du soleil : `climat::hauteur_soleil` (heure) et le soleil saisonnier de la thermique ; l'hiver chauffait autant à midi. | `domaine/jour.rs::force_soleil` (sinus de la hauteur réelle), seule règle ; `climat::force_soleil` et `force_soleil_a` (tropiques : course du jeu) remplacent `hauteur_soleil` (retirée) ; `thermique::SOLEIL_ZENITH` remplace `soleil_midi` (retirée) ; `domaine/sol.rs::couches_fondues` prend une force (`Colonne::soleil: f32`), `jeu/sol.rs` la calcule. Tests : `la_force_du_soleil_suit_sa_hauteur_reelle`, `le_soleil_d_hiver_chauffe_moins_selon_sa_hauteur`, `la_fonte_suit_les_degres_et_le_temps_ecoule`. |
| **F6** Phase de la lune décalée : pleine au lever au lieu de minuit. | `domaine/jour.rs::jours_de_lune` (`− 0,75`). Test : `la_lune_du_jour_zero_est_pleine_a_minuit_au_sud`, qui part de `day_time`. |
| **F8** Le découpage du jour (`day_time / 24000`) écrit à plusieurs endroits. | `domaine/jour.rs::jour_de`, utilisé par `tics_reels`, `etat::ContexteMonde::jour_a`, `jeu/ciel.rs::dessiner`. |
| **F9** (avec S8, D5) Le client dessinait avec ses propres réglages (module, longueur des saisons). | `jeu/etat.rs` : `EtatJoueur::jour_actif`, `amplitude_jour`, `jours_par_saison`, `decalage`, `reglage_jour` (encodés, décodés bornés, gardés à la réapparition) ; `serveur::caler_calendrier` les remplit ; `client::date_client`, `rafraichir_couleurs` et `ciel::dessiner` les lisent. Test : `le_calendrier_ne_change_l_etat_que_s_il_change`. |
| **F10** Le temps du lit se convertissait dans toutes les dimensions ; le ciel se dessinait dans toute dimension au ciel de l'Overworld. | `serveur::secondes_reelles(dimension, …)` (tics bruts hors Overworld) ; `jeu/ciel.rs::tick` : rien hors de `minecraft:overworld`. |
| **F11** Code mort ; textes du vault périmés. | Retirés : `jeu/jour.rs::sans_annonce`, `poser`, `vitesse_posee`, `client::heure_dessinee`, `climat::hauteur_soleil`, `thermique::soleil_midi`, `commandes::ligne_du_jour`, `texte_du_jour`. Vault : cahier `08` §14 point 6 (et 6 bis), §16 question 2, `06 - Questions ouvertes.md`. |
| **F12** L'erreur de `draw.quads` était ignorée. | `jeu/ciel.rs::dessiner` : écrite une fois (`ERREUR_ECRITE`). |
| **F13** Tests manquants. | `jeu/jour.rs` : `a_poser`, `vitesse_mesuree`, `changee_par_un_tiers`, `attente_apres_refus` en fonctions pures, et leurs tests ; `domaine/jour.rs` : amplitude, milieu du jour, glissement de nuit, lune depuis `day_time`, force du soleil, poids réels, repère des étoiles ; `domaine/reglages.rs` : `amplitude_jour`, `astres_du_mod` ; `jeu/ciel.rs` : halo, lune, mers, brume, étoiles du jeu, pack de shaders. 433 → 450 tests. |
| **D1** (E1) Pas de réglage pour un jour moins marqué. | `domaine/reglages.rs` : `[saisons] amplitude_jour` (0 à 100, défaut 100), texte par défaut ; `domaine/jour.rs::declinaison_pour_duree` (la déclinaison qui donne la durée voulue, pour que le soleil dessiné suive). Test : `l_amplitude_multiplie_l_ecart_a_douze_heures`. |
| **S12** Le temps du lit se comptait sur `new_time`, avant les réglages des autres mods. | `lib.rs::sleep_finished_time` → `serveur::nuit_annoncee` (dormeurs retenus) ; `lib.rs::time_skip` → `serveur::temps_saute`, sur le saut final (`from`, `to`), même tic et même dimension ; `nuit_sautee` prend les dormeurs. Vérifié en jeu (réveil et ligne du réveil). |

## Revue ergonomie logicielle

| Constat | Correction |
|---|---|
| **E1** Une durée de jour très marquée sans réglage. | Comme D1 : `amplitude_jour`. |
| **E2** Rien ne prévient des longues nuits ; le réveil ne dit rien. | `jeu/jour.rs` : `conseiller_la_nuit` (une fois, `EtatJoueur::conseil_nuit`, à la tombée d'une nuit de 14 h et plus, noté si la ligne est partie ; appelé par `serveur::tick_joueur` dans l'Overworld), `ligne_du_reveil` (barre d'action des dormeurs, `serveur::temps_saute`) ; `lignes_du_jour` : durée de la nuit et « un lit réveille au lever ». Clés `jour_conseil_nuit`, `jour_reveil`, `jour_nuit`. Tests : `le_conseil_des_longues_nuits_part_une_fois_au_coucher_d_hiver`, `le_reveil_dit_la_nuit_et_l_heure_du_lever`. Vérifié en jeu. |
| **E3** Halo en marches, lune plus petite que le soleil. | `jeu/ciel.rs` : `HALO` (7 carrés en dégradé), `DISQUE` commun au soleil et à la lune. Test : `le_soleil_a_un_halo_en_degrade_et_la_lune_sa_taille`. Vu en jeu (captures). |
| **E4** Mers de la lune tirées par une formule. | `jeu/ciel.rs::MERS` (carte fixe 11 × 11), `lune_en_cases`. Test : `la_nouvelle_lune_est_sombre_et_la_pleine_lune_claire_avec_ses_mers`. Vu en jeu. |
| **E5** La brume d'hiver ne voilait pas les astres. | `jeu/ciel.rs::astres` (`Voiles::brume`, jusqu'aux trois quarts), `client::brume_courante`. Test : `la_brume_voile_et_les_etoiles_du_jeu_comptent`. |
| **E6** Astres dessinés dans la lave, la neige poudreuse, sous Cécité ou Obscurité. | `jeu/ciel.rs` : `retenir_brouillard` (`lib.rs::compute_fog_color`, lave et neige poudreuse), `tick` (effets `minecraft:blindness`, `minecraft:darkness`). Vérifié en jeu pour Cécité et Obscurité (capture `cecite-nuit.png`) ; lave et neige poudreuse non vérifiées : leur brouillard couvre déjà le ciel, la différence ne se voit pas à l'image. |
| **E7, E14** (D6) Pack caché, toujours actif : le joueur ne peut pas le placer sous le sien. | `lib.rs::add_pack_finders` : visible (`hidden = false`), actif par défaut, titre traduit `pack.realistic_survival.astres` ; `outils/contenu.py` : description traduite (`translate` et `fallback`) dans `pack.mcmeta`, textes français et anglais. Vérifié en jeu (capture `pack-astres-visible.png`). |
| **E8** Pas de réglage des astres ; limite des shaders non écrite. | `domaine/reglages.rs` : `[ambiance] astres_du_mod = auto | oui | non` (`Astres`) ; `jeu/ciel.rs::pack_a_declarer`, `tick` (« auto » : soleil gagnant comparé au sien par `ResourcesHost::resource`, pack de shaders choisi) et message unique `jour_shaders`. **Écart à l'arbitrage** : l'API ne dit pas qu'un pack de shaders est actif. Le crochet `shader_params`, que sa doc dit « asked once a frame while a pack is on », est appelé sans pack (vu en jeu : message envoyé à tort au premier essai) ; le mod lit donc `pickedShaderPack` dans `horizon-graphics.txt` de l'instance (`pack_de_shaders_choisi`, testé). Limite écrite au cahier §7.4 a, ARCHITECTURE R22. Le cas d'un vrai pack de shaders n'est pas vérifié en jeu (aucun dans l'instance). |
| **E9** Lueur du couchant décalée du soleil du mod. | Écartée dans le code : aucun crochet ne déplace la lueur du couchant du jeu (`sky_environment` ne porte que la pluie, `compute_fog_color` teinte tout l'horizon). Limite écrite au cahier §7.4 a et à R22. |
| **E10** Étoiles plus pâles que celles du jeu au crépuscule. | `jeu/ciel.rs` : `etoiles_du_jeu` (`lib.rs::render_stars`, éclat du jeu par image), maximum avec la règle du mod, `ETOILES_MAX` 0,8, `NOMBRE_ETOILES` 1 000. Tests : `la_nuit_les_etoiles_et_la_lune_le_jour_aucune_etoile`, `la_brume_voile_et_les_etoiles_du_jeu_comptent`. |
| **E11** (D4) Changer un réglage faisait sauter le jour en cours. | Comme F2. |
| **E12, E13** `/survie jour` en texte littéral, en une phrase ; l'opérateur ne sait pas que le mod règle `/time rate`. | `jeu/jour.rs::lignes_du_jour` et `textes_du_jour` (clés `jour_heure`, `jour_soleil`, `jour_midi`, `jour_nuit`, `jour_amplitude`, `jour_coupe`, `jour_horloge`, `jour_horloge_attente`, `jour_repere`, `jour_tiers`), une ligne par phrase ; `outils/contenu.py::MESSAGES_JOUR` ; `commandes.rs` (`/survie jour` et `/survie saison`). Test : `survie_jour_dit_le_soleil_la_nuit_et_pour_l_operateur_l_horloge`. Journal de la console relu pendant une minute : aucune ligne de `/time rate`. |

## Revue cybersécurité

| Constat | Correction |
|---|---|
| **S1 à S7** (D7) Règle de jeu basculée sans garde ; vitesse non reposée après un changement par un tiers ; remise à 1 dans un monde où le mod n'avait rien posé ; refus noté comme pose ; période ignorée quand la vitesse était inconnue (NaN) ; `REFUS_ECRIT` jamais remis ; rien au journal. | `jeu/jour.rs` : plus de règle touchée (`run_command`) ; `tic` n'agit qu'une fois par seconde en tout cas ; `a_poser` (10 s sans condition, 0,3 % entre deux) ; `mesurer`, `vitesse_mesuree`, `changee_par_un_tiers` (deux mesures de suite, journal une fois, `EtatHorloge::tiers` pour `/survie jour`) ; marque `etat::HORLOGE` (`Horloge::posee_par_le_mod`), lue au premier examen, posée à la première pose, effacée par `remettre` ; `arret` ne remet 1 que si elle existe, puis remet tout l'état à neuf (`EtatHorloge::NEUF`, refus compris) ; journal : première pose, remise à 1, refus, tiers. Procédure de désinstallation au cahier §7.4 a ; « remplacée dans la seconde » corrigé dans l'ADR 0006, R23 et le cahier. Vérifié en jeu : module coupé → × 1 au lever suivant, rallumé → × 1,78. Non vérifié en jeu : un tiers qui change la vitesse sans cesse (un seul `/time rate 1` est reposé dans les 10 s, sans alerte, ce qui est voulu). |
| **S8** (D5) Le client pouvait dessiner un autre jour que celui du serveur. | Comme F9. |
| **S9, S11** (D6) `CIEL_DU_MOD` et `PLUIE` survivaient à la déconnexion et au changement de dimension ; commentaires des réglages faux. | `jeu/ciel.rs::oublier` (appelé par `lib.rs::client_disconnecting` et par `tick` au changement de dimension : vide aussi la mémoire des ciels et le tampon) ; `domaine/reglages.rs::TEXTE_PAR_DEFAUT` (`ambiance`, `jour_saisons`, `amplitude_jour`, `astres_du_mod`). |
| **S10** Étoiles recalculées par la trigonométrie à chaque image, axes de la lune recalculés par case, tampon neuf par image. | `domaine/jour.rs` : `equatoriale` (une fois par étoile, `ciel::etoiles`), `CielDuJour::repere_etoiles` et `RepereEtoiles::direction` (une rotation par image) ; `jeu/ciel.rs::lune_en_cases` (axes une fois), `Memoire::quads` (tampon réutilisé), ciels du jour et du lendemain gardés tant que le jour et le réglage ne changent pas. Test : `le_repere_des_etoiles_tourne_comme_chaque_etoile`. |
| **S12** Temps du lit. | Comme S12 ci-dessus (`time_skip`). |
| **S13** (D4) Un réglage changé en cours de journée changeait la vitesse au milieu du jour. | Comme F2 : effet au lever suivant (vérifié en jeu). |
| Coût de la compensation thermique (relevé à la correction) | 48 échantillons par appel auraient pesé sur le contrôle d'apparition : `climat::ecarts_reels` garde la dernière réponse par fil (le ciel change une fois par jour). |
| Lecture d'un fichier de l'instance (relevé à la correction) | `jeu/ciel.rs::tick` lit `horizon-graphics.txt` toutes les 10 s, côté client seulement, en lecture ; un fichier absent ou illisible vaut « pas de pack ». |


## Essai en jeu

Instance `essai-realistic-survival`, monde `essai-lot-a1`, mod seul, pack 64.

### Vérifié en jeu

| Point | Comment | Résultat |
|---|---|---|
| La commande `time rate` | Lancée par le mod (`run_command_with_output`) | « L'horloge minecraft:overworld avancera maintenant à 1.167 fois la vitesse normale » : `success` vrai |
| L'horloge avance plus vite le jour, l'hiver | `/time query day` et `gametime`, 20 s, jour 99 | Le jour avance de 699 tics pendant que le temps de jeu en avance de 402 (×1,74, vitesse annoncée 1,70 à 1,78) |
| Le solstice d'hiver | `/survie saison fixer 99`, puis `/survie jour` | « lever à 7 h 41, coucher à 16 h 19 (8 h 38 de jour), 21° au-dessus de l'horizon à midi » |
| Le solstice d'été | `/survie saison fixer 43`, puis `/survie jour` | « lever à 4 h 07, coucher à 19 h 53 (15 h 45 de jour), 67° […] », vitesse 0,671 à midi |
| Les monstres qui brûlent selon le vrai jour | Zombie invoqué en hiver par ciel clair | À 7 h 03 (avant le lever de 7 h 41), 20 points de vie ; à 8 h 43, il brûle (15 points) |
| Le lit en hiver | Lit posé en survie, couché à 18 h 33 (`day_time` 14 077) | Réveil à `day_time` 0 ; `/survie saison` dit 7 h 47 quelques secondes après (lever 7 h 41), jour 99 → 100 |
| Pas de soleil du jeu en double | Regard vers le zénith à midi, avant et après le pack caché | Avant, le carré du jeu était au zénith ; après, le zénith est vide et seul le soleil du mod se voit, à 21° l'hiver |
| Pas d'annonce dans le fil | `game_messages` après plusieurs secondes de jour | Avant la correction, une ligne « [Player : L'horloge … avancera …] » par seconde ; après, plus aucune |
| La lune et les étoiles | Nuit d'été, `day_time` 18 594 | Lune presque pleine avec ses mers, étoiles du mod, pas de lune du jeu |

Captures (jour sans le chat, F1), dans `docs/revues/captures/lot-jour/` :
- `soleil-midi-hiver.png` : soleil à 21°, plein sud ;
- `soleil-midi-ete.png` : soleil haut, regard à 40° ;
- `coucher-hiver.png` : coucher au sud-ouest ;
- `coucher-ete.png` : coucher au nord-ouest ;
- `lune-et-etoiles.png` : nuit d'été.

### Non vérifié en jeu

- Le module `jour_saisons` coupé, qui doit ramener la vitesse 1 et le ciel du jeu. La règle est
  testée, mais le réglage n'a pas été changé dans l'instance.
- Les abeilles, les fermiers, les fleurs-œil et le grinceur. Ils suivent `day_time` comme les
  monstres et le lit, mais ils n'ont pas été observés.
- La fraîcheur des aliments et les réserves après une nuit dormie. Elles lisent `calendrier()`, qui
  compte le temps réel ; la formule est testée dans le domaine.
- Un serveur dédié avec plusieurs joueurs.

### Essai après les corrections (16/12/2026)

| Point | Comment | Résultat |
|---|---|---|
| Aucune annonce aux opérateurs | `run_command`, une minute de jeu, `game_messages` et `latest.log` | Aucune ligne de `/time rate` dans le fil ni dans le journal |
| Vitesse en hiver | `/time query day` et `gametime`, midi du jour 99 | × 1,78 ; `/survie jour` (opérateur) : « l'horloge avance en ce moment à × 1,786 » |
| `/survie jour` traduit | jour 99, puis jour 43 | Phrases séparées : heure, soleil (7 h 41 – 16 h 19, 8 h 38 ; été 4 h 07 – 19 h 53, 15 h 45), 21° et 67° à midi, nuit de 15 h 22, horloge et repère pour l'opérateur |
| Message des longues nuits | `time set 12500` en hiver | « Les nuits d'hiver sont longues : 15 h 22 cette nuit. Un lit vous réveille au lever du soleil, vers 7 h 40. », une fois |
| Lit en hiver | couché à `day_time` 14 000 | Réveil à `day_time` 44 à 63, jour 99 → 100 ; barre d'action « Nuit de 15 h 22, réveil au lever (7 h 40) » |
| Module coupé à chaud | `jour_saisons = false` dans le fichier de l'instance | Au lever suivant : × 1,00 à midi, « Jour des saisons coupé » ; remis : × 1,78 à midi |
| Pack « astres » visible | Options, Packs de ressources | « Realistic Survival : astres », décrit en français, en tête des sélectionnés |
| Cécité et Obscurité | nuit, `effect give` | Ni lune ni étoiles du mod |
| Ciel | midi d'hiver, midi d'été, coucher d'été, nuit | Halo en dégradé, un seul soleil, lune avec ses mers, étoiles |
| Pas de faux message de shaders | après la correction de la détection | Aucun message (le premier essai en envoyait un à tort) |

Captures refaites : `soleil-midi-hiver.png`, `soleil-midi-ete.png`, `coucher-ete.png`, `lune-et-etoiles.png` ; nouvelles : `cecite-nuit.png`, `pack-astres-visible.png`. `coucher-hiver.png` est de la première passe (soleil sans halo).

Non vérifié en jeu après les corrections : lave et neige poudreuse (le brouillard cache déjà le ciel), un vrai pack de shaders, un tiers qui change la vitesse sans cesse, `amplitude_jour` sous 100, plusieurs joueurs, la chaleur du soleil dans une pièce (testée dans le domaine).

### Incident pendant l'essai

Deux fois, au premier lancement après une installation, l'essai a déconnecté le joueur : « Connexion
perdue, Fin du flux », avec « attachment sync … not sent: Backpressure » au journal. Les deux fois, le
lancement suivant a marché. Le même message figure déjà au journal du 14/12 (`2026-12-14-2.log.gz`),
avant ce lot. La cause n'est pas trouvée.

### État du monde laissé

- `advance_time` est à false, comme avant l'essai.
- `day_time` est à 6 000 et le temps est clair.
- Le calendrier est fixé au jour 77 (fin de l'automne). Avant l'essai, il était au jour 77 ou 78
  (lever à 6 h 33).
- Le lit est retiré, et le joueur est remis en mode créatif.
- Après les corrections : même état (calendrier au jour 77, `day_time` 6 000, temps clair, `advance_time` à false, lit retiré, créatif) ; le fichier de réglages de l'instance est remis tel qu'il était.

## À montrer à Kolann

- Les cinq captures.
- Les durées de 15 h 45 et 8 h 38.
- Le ciel en carrés unis.
- Le choix de `/time rate`, et la reprise de la vitesse par le mod.
