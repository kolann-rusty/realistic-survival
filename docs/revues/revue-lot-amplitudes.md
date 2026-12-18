# Revue du lot « amplitudes » (amplitudes du climat et pluie des tropiques) — 16/12/2026

Demandes de Kolann, mot pour mot :
- « retravaille la météo pour amplifier les amplitude de saison et journalière. ajoute un corfficient entre le mode facile normale et difficile » ;
- « pour les tropiques gère la pluie de manière déterministe, tous les jour à 18h + une période de mousson ».

**Mise à jour** : après le retour en jeu de la rivière du désert, `cargo test --lib` (481 réussis) et `cargo clippy --all-targets` ont tourné (voir la dernière section) ; un essai en jeu a eu lieu le soir (section « Essai en jeu »). **Au départ, rien n'avait été essayé** : règle du poste du 16/12/2026, la journée seul `cargo check --lib` est permis (il passe, sans avertissement, après la correction de la revue). Les tests sont écrits, ni compilés ni lancés (`cargo check --lib` ne compile pas les tests) ; clippy n'a pas tourné ; aucun essai en jeu.

**Coefficients en vigueur** : facile ×1, normale ×1,2, difficile ×1,4 (décision de Kolann du 16/12/2026, « Plus doux 1,2 / 1,4 »). **Plages des bêtes** : élargies (décision de Kolann du 16/12/2026, « plages élargies »). Les tableaux ci-dessous sont recalculés à ×1 / ×1,2 / ×1,4.

## Fichiers touchés

- `src/domaine/reglages.rs` : `Difficulte::amplitude_climat` (×1 / ×1,2 / ×1,4) ; `amplitude_saisons`, `amplitude_jour_nuit` (`"auto"` ou 0,5 à 2, `AMPLITUDE_CLIMAT_MAX`) ; `Reglages::amplitudes_climat` (la seule règle du coefficient), `origine_climat`, `aux_normales` ; commentaires `[general]` et `[climat]` du fichier par défaut ; « désert 25 ».
- `src/domaine/climat.rs` : `Profil` (avec `rayonnement`) et `Profil::du_biome` (seule application du coefficient) ; `AIR_SURFACE_MIN` / `AIR_SURFACE_MAX` et la borne dans `ambiante` ; `PART_VAGUE_TROPIQUES` ; `horloge`, `temps_du_lieu` ; `ambiante_surface` et `ecart_horaire` pesés par la force de la pluie (continus).
- `src/domaine/meteo.rs` : créneaux à l'horloge (`AVERSE_TROPICALE`, `MOUSSON_PLUIE`, `MOUSSON_ORAGE`, `RAMPE_AVERSE`), `debut_mousson` (seule borne), `en_mousson`, `jours_de_mousson`, `mousson_demain`, `intensites_tropicales`, `tropiques`, `TempsIci` et `temps_ici` (« couvert et pluie ici »), `pleut_ici`, `ciel_ici`, `annonce_tropicale`, `annonce_mousson_demain`.
- `src/domaine/saisons.rs` : `delta_saison` retirée du code (gardée dans les tests, sur les mêmes formules que le profil).
- `src/domaine/thermique.rs` : `conditions_du_lieu` (soleil, ciel froid, chaque heure de la moyenne D3 par `climat::temps_du_lieu`) ; un test.
- `src/domaine/elevage.rs` : table `ESPECES` élargie ; tests des biomes d'origine aux saisons extrêmes, sur trois difficultés, vagues comprises ; quatre tests ajustés aux nouvelles bornes.
- `src/jeu/etat.rs` : `EtatJoueur::tropiques` (un octet), `TROPIQUES_*`, `code_tropiques` ; un test.
- `src/jeu/serveur.rs` : `meteo_vue` à l'heure d'horloge ; `environnement_au` ; `montrer_le_lieu` pose l'octet des tropiques ; `prevenir_des_tropiques` ; `annoncer_la_mousson` ; `noter_le_climat`, `annoncer_le_climat`.
- `src/jeu/lecture.rs` : `environnement` à l'heure d'horloge ; `temperature_au` rend l'environnement du point.
- `src/jeu/sol.rs` : `air_au` lit la précipitation de la règle (revue C ; permis par la coordination).
- `src/jeu/reserves.rs` : `mouille_en` à l'heure d'horloge.
- `src/jeu/client.rs` : `calculer_la_pluie`, `pluie`, `gouttes`, `retenir_goutte` ; `src/lib.rs` : `charger_reglages` (journal du climat), `sky_environment`, la goutte `minecraft:falling_water`.
- `src/jeu/commandes.rs` : `/survie saison` (`ligne_du_climat`), `/survie meteo` des tropiques (`meteo_des_tropiques`), `fois`, `origine_du_climat`.
- `outils/contenu.py` : `MESSAGES_AMPLITUDES` (18 clés, français et anglais) ; générateur lancé : seuls `assets/realistic_survival/lang/fr_fr.json` et `en_us.json` ont changé (empreintes de tous les fichiers de `assets`, `data`, `src` comparées avant et après).
- Vault : cahier §7.2 (tableau ×1 / ×1,2 / ×1,4, bornes, annonce, plages élargies), §7.6 (pluie des tropiques, revue) ; `13` (arbitrages de la revue A à K, plages élargies) ; `Journal.md`.

Non touchés : `src/domaine/sol.rs`, l'écran titre.

## Décisions

### De Kolann (16/12/2026)

- « Plus doux 1,2 / 1,4 » : normale ×1,2, difficile ×1,4.
- « Plages élargies » : les bornes de survie des bêtes montent pour qu'elles vivent dans leurs biomes d'origine.

### Choix de Claude, à valider par Kolann

- **A1.** Deux écarts multipliés autour de la moyenne annuelle, qui ne bouge pas : celui des saisons et celui du jour et de la nuit (rayonnement nocturne compris, son surplus rendu à toute la journée, `(R - 2) / π`).
- **A2.** Réglages `[climat] amplitude_saisons` et `amplitude_jour_nuit` : `"auto"` (la difficulté) ou 0,5 à 2. La difficulté par défaut est « normale » : un monde sans réglage passe à ×1,2.
- **A3.** Une seule application du coefficient, `Profil::du_biome`.
- **P1 à P7** (pluie des tropiques) : famille tropicale ; averse de 18 h à 19 h à l'horloge du mod ; mousson en seconde moitié d'été ; ni tirage ni graine ; une règle « couvert et pluie ici » ; image par `sky_environment`, gouttes dans la savane ; effets du jeu (feu, terre labourée, chaudron, éclairs) sur la météo du monde.
- **Revue** : les arbitrages A à K de la coordination, ci-dessous constat par constat.

## Ce qui n'est pas fait, et pourquoi

- **Aucun essai** (tests, clippy, jeu) : règle du poste du jour.
- **Chaudron rempli par la pluie, feu éteint, terre labourée mouillée, éclairs** : météo du monde (une seule météo par niveau dans l'API).
- **Gouttes de la savane** : elles ne savent pas s'arrêter à un toit (le client ne lit pas la hauteur de pluie du jeu), elles tombent dans un carré de ±`ETENDUE_FLOCONS` blocs, comme les flocons du lot « sol ». La particule `minecraft:falling_water` n'a pas été vue en jeu.
- **Opérateurs** : le coefficient s'écrit au journal du serveur à chaque chargement ; seul un changement est dit en jeu aux opérateurs (niveau de permission 2 ou plus) connectés.
- **Cultures** : plages non retouchées (consigne) ; celles qui gèlent dans leur biome sont listées plus bas.

## Effets en chaîne

Calcul par un script qui reprend les formules du code (`effets2.py` et `plages.py`, gardés hors du dépôt dans le `<dossier de travail>` de la session), biome seul sans lisière, ciel clair, sans la correction du jour réel (D3, ±0,5 °C). Air de surface borné à -70 / +60 °C.

### Matin d'hiver (cœur de l'hiver, 5 h) et après-midi d'été clair (cœur de l'été, 14 h)

Sans vague :

| Biome | Facile ×1 | Normale ×1,2 | Difficile ×1,4 |
|---|---|---|---|
| Plaine | -2,6 / 26,4 | -5,5 / 29,3 | -8,5 / 32,1 |
| Taïga | -14,7 / 18,6 | -18,2 / 21,8 | -21,6 / 25,0 |
| Désert | 0,9 / 44,9 | -3,7 / **49,1** | -8,3 / **53,3** |
| Jungle (jour sec) | 17,9 / 31,9 | 16,4 / 33,2 | 14,9 / 34,5 |
| Jungle, 1er jour de mousson, 14 h | 28,4 | 29,2 | 30,0 |
| Savane (jour sec) | 11,9 / 37,9 | 9,2 / 40,4 | 6,5 / 42,9 |
| Plateau de savane, Y 110 | 8,9 / 34,9 | 6,2 / 37,4 | 3,5 / 39,9 |
| Pentes enneigées, Y 140 | -31,4 / 3,6 | -35,0 / 7,0 | -38,7 / 10,3 |
| Océan | 4,0 / 19,5 | 2,3 / 20,9 | 0,7 / 22,4 |

Une vague moyenne ajoute -8,5 °C à l'aube d'hiver et +7 °C à l'après-midi d'été (la moitié sous les tropiques) : le désert atteint 52 / 56 / 60 °C (borne) sous une canicule.

Moyenne d'un jour de plaine : hiver 4,8 / 3,3 / 1,9 °C, été 19,8 / 21,3 / 22,8 °C.

### Neige des plaines tempérées

| | Facile | Normale | Difficile |
|---|---|---|---|
| Heures de précipitation d'hiver en neige (air sous +1 °C) | 1 % | 18 % | 33 % |
| Jours d'hiver où l'aube neige | 3 sur 28 | 18 sur 28 | 25 sur 28 |
| Sur l'année | 0 % | 5 % | 8 % |

En normale, la neige tombe à l'aube 18 jours d'hiver sur 28 et fond l'après-midi ; en difficile, presque chaque aube d'hiver. La neige du sol lit maintenant la même pluie que l'air (`air_au`).

### Bêtes : ancienne et nouvelle table de survie (décision « plages élargies »)

Bornes de survie en °C (bas / haut). Le confort ne change pas : il reste à l'intérieur de la nouvelle plage pour toutes les espèces.

| Espèce | Avant | Après | Ce qui fixe la borne (×1,4, vague moyenne) |
|---|---|---|---|
| Vache, champimeuh | -25 / 38 | **-40 / 49** | collines venteuses -37,1 ; savane 46,5 |
| Mouton | -30 / 38 | **-40 / 49** | idem |
| Cochon | -10 / 35 | **-33 / 49** | taïga -30,0 ; savane 46,5 |
| Poule | -10 / 38 | **-33 / 49** | idem |
| Chèvre | -35 / 35 | **-50** / 35 | pentes enneigées à Y 140, -47,2 |
| Lapin | -35 / 38 | **-50 / 48** | taïga enneigée -47,7 ; le chaud plafonné à 48 (« pas de lapin sous 50° ») |
| Lama | -30 / 38 | **-40 / 49** | collines venteuses -37,1 ; savane 46,5 |
| Dromadaire | -5 / 50 | **-19 / 62** | désert -16,7 et 60 (borne de l'air) |
| Cheval, mule | -30 / 40 | -30 / **49** | savane 46,5 |
| Âne | -20 / 42 | **-22 / 49** | prairie -19,2 ; savane 46,5 |
| Renard | -45 / 38 | **-50** / 38 | taïga enneigée -47,7 |
| Loup | -45 / 42 | **-50 / 49** | taïga enneigée -47,7 ; plateau de savane 46,5 |
| Ours polaire | -50 / 25 | -50 / **31** | plaine enneigée l'été, 29,0 |
| Panda | -10 / 35 | -10 / **41** | bambouseraie 38,1 |
| Chat | -15 / 40 | **-42 / 42** | plaine enneigée -40,0 ; plaine 39,2 |
| Ocelot, perroquet | 0 / 42 | 0 / 42 | inchangés (jungle 10,8 / 38,1) |
| Grenouille | -5 / 38 | **-17 / 39** | marais -14,1 / 36,4 |
| Tortue | 5 / 40 | **-19** / 40 | plage de plaine -16,9 (la plage a l'air de ses terres) |
| Abeille | -5 / 42 | **-22** / 42 | prairie -19,2 |
| Tatou | 5 / 45 | **-27 / 55** | badlands -24,7 / 52,4 |
| Renifleur | -20 / 38 | -20 / **42** | plaine 39,2 |

Sorties de la plage de survie dans un biome d'origine (aube d'hiver sous vague de froid moyenne, après-midi d'été sous canicule moyenne), essai `les_betes_d_origine_aux_saisons_extremes_selon_la_difficulte` :

| | Facile ×1 | Normale ×1,2 | Difficile ×1,4 |
|---|---|---|---|
| Avant (sans vague) | lapin désert C37 j/an, chat plaine enneigée F35, tortue F24, tatou F53 | + lama savane C53 ; lapin C54, chat F39, tortue F35, tatou F70 | + dromadaire désert F16 C19, âne, loup savane C13, grenouille F9, abeille F18, tatou C5 ; lama C80, lapin C69, chat F45, tortue F48, tatou F76 |
| Après (vague comprise) | lapin désert (52 °C) | lapin désert (56 °C), lapin badlands (48,2 °C) | lapin désert (60 °C), lapin badlands (52,4 °C) |

Le lapin reste la seule exception : la consigne demandait à la fois qu'il vive au désert et qu'il ne supporte pas 50 °C ; j'ai gardé 48 °C, il meurt les après-midi de canicule du désert (et dès le jour ordinaire à ×1,2 et ×1,4 : 49,1 et 53,3 °C). Le dromadaire n'est pas testé dans les badlands (il n'y naît pas dans le jeu de base ; il y mourrait les aubes de froid à ×1,2 et ×1,4, -20 à -25 °C).

Ce qui reste discutable : une vache ou une poule qui survit à 49 °C ; un chat à -42 °C ; une tortue à -19 °C. Le stress de confort (2 points par degré et par jour hors du confort) continue de les affaiblir à ces températures : elles ne meurent plus en deux heures, mais elles souffrent.

### Cultures (plages de `cultures.rs`, non retouchées)

Jours par an de pousse / aubes de gel / après-midi de chaleur mortelle :

| Biome, culture | Facile ×1 | Normale ×1,2 | Difficile ×1,4 |
|---|---|---|---|
| Plaine, blé | 112 / 0 / 0 | 102 / 0 / 0 | 95 / 18 / 0 |
| Plaine, carotte | 112 / 0 | 112 / 9 | 100 / 22 |
| Plaine, pomme de terre | 97 / 18 | 91 / 29 | 87 / 38 |
| Plaine, citrouille | 75 / 28 | 73 / 38 | 72 / 52 |
| Plaine, lin | 112 / 0 | 102 / 16 | 95 / 26 |
| Taïga, seigle | 74 / 0 | 72 / 17 | 71 / 25 |
| Taïga, orge | 74 / 18 | 72 / 26 | 71 / 31 |
| Taïga, baies | 80 / 0 | 78 / 0 | 76 / 11 |
| Désert, cactus | 112 / 0 | 112 / 12 | 106 / 23 |
| Désert, melon | 98 / 11 / 11 | 92 / 24 / 26 | 89 / 32 / 35 |
| Désert, canne à sucre | 112 / 0 / 11 | 98 / 19 / 26 | 93 / 27 / 35 |
| Savane, blé (sèche depuis le 16/12/2026 ; avant : 0 / 53 / 80 jours de chaleur) | 112 / 0 / 0 | 112 / 0 / 67 | 112 / 0 / 94 |
| Jungle (cacao, melon, canne), savane (melon, canne) | rien | rien | rien |

**Cultures qui gèlent ou cuisent dans leur propre biome** (signalées, non retouchées) : le **cactus au désert** (12 aubes de gel en normale, 23 en difficile) ; la **canne à sucre au désert** (19 et 27 aubes de gel, 26 et 35 après-midi de chaleur) ; la **citrouille en plaine** (28, 38 puis 52 aubes de gel : déjà vrai en facile) ; les **baies en taïga** en difficile (11 aubes).

### Danger pour le joueur (confort 15 à 26 °C ressentis)

- **Plaine** : normale -5,5 / 29,3 °C, une veste l'hiver ; difficile -8,5 / 32 °C, fourrure l'hiver et de l'eau l'été.
- **Taïga** : -18 °C en normale, -22 °C en difficile : fourrure doublée.
- **Désert** : 49 °C en normale, 53 °C en difficile, 60 °C sous une canicule (borne) : coup de chaleur rapide sans ombre ni eau. Aubes d'hiver -4 à -8 °C.
- **Pentes enneigées** (Y 140) : -35 °C en normale, -39 °C en difficile, -47 °C sous une vague de froid : abri chauffé.
- **Jungle et savane** : peu changées ; la savane à 40-43 °C l'après-midi ; en jungle, l'averse de 18 h et la mousson rafraîchissent ; la savane, sèche depuis le 16/12/2026, ne l'est plus.
- **Océan** : l'aube d'hiver reste au-dessus de 0.

### Valeurs qui paraissent déraisonnables

1. Désert à 49 °C (normale) et 53 °C (difficile) sans vague, 60 °C sous une canicule : au niveau du record mondial (56,7 °C) ou au-delà.
2. Le lapin meurt au désert en normale et en difficile, même sans vague (consignes contradictoires, voir plus haut).
3. Bêtes de ferme qui survivent à 49 °C, chat à -42 °C, tortue à -19 °C (prix des plages élargies).
4. Cactus et canne à sucre qui gèlent au désert ; la citrouille gèle en plaine dès la difficulté facile.
5. La difficulté par défaut est « normale » : un monde existant passe à ×1,2 sans transition.

## Tests écrits (non lancés)

- `reglages` : `les_amplitudes_du_climat_suivent_la_difficulte_sauf_reglage` (×1,2 / ×1,4, borne 2, origine).
- `climat` : `le_coefficient_du_climat_ne_bouge_pas_la_moyenne_de_l_annee`, `le_coefficient_du_climat_creuse_l_hiver_et_chauffe_l_ete`, `la_compensation_du_temps_reel_tient_a_tout_coefficient`, `le_nether_l_end_et_la_cave_ignorent_le_coefficient`, `l_air_de_surface_reste_entre_moins_70_et_60_degres`, `sous_les_tropiques_l_averse_rafraichit_l_air_sans_saut`, `les_vagues_comptent_pour_moitie_sous_les_tropiques`.
- `meteo` : `sous_les_tropiques_il_pleut_chaque_jour_de_18_a_19_heures`, `aucun_creneau_ne_traverse_le_lever_ni_minuit`, `la_mousson_est_la_seconde_moitie_de_l_ete` (jps 1 à 40, dont 2 et 3), `hors_des_tropiques_ou_sans_meteo_la_pluie_est_celle_du_jeu`, `l_averse_monte_et_descend_en_dix_minutes`, `la_commande_annonce_l_averse_et_la_mousson`.
- `thermique` : `la_mousson_assombrit_la_moyenne_du_soleil_sans_toucher_le_matin`.
- `elevage` : `les_betes_d_origine_aux_saisons_extremes_selon_la_difficulte` (trois difficultés, vagues, 63 couples bête et biome) ; `hors_de_sa_plage_de_survie_une_bete_n_apparait_pas`, `une_vache_sauvage_meurt_dans_un_biome_trop_froid`, `le_dromadaire_et_le_lama_n_ont_pas_le_meme_climat` ajustés.
- `etat` : `l_octet_des_tropiques_garde_le_conseil_et_fait_l_aller_retour`.

Risques des tests non lancés : la liste attendue des sorties des bêtes vient du script Python, pas du code Rust (un écart de profil sur un biome que le script modélise mal, l'océan gelé ou les collines venteuses, la ferait échouer) ; tolérances de la compensation D3 et de la moyenne de l'année estimées à la main ; le test thermique suppose que la moyenne du soleil d'un jour de mousson perd plus de 10 %.

## Revue factorisation et fonctionnel

| Constat | Correction ou raison |
|---|---|
| F1 (et E9) : test faux sur le creusement de l'hiver | `climat.rs`, `le_coefficient_du_climat_creuse_l_hiver_et_chauffe_l_ete` : ×1 / ×1,2 / ×1,4, valeurs par défaut de la difficulté vérifiées. |
| F2 : tableaux du cahier et du compte rendu à ×1,4 / ×1,8 | Recalculés à ×1 / ×1,2 / ×1,4 (`effets2.py`) : cahier §7.2 et sections « Effets en chaîne » ci-dessus. |
| F3 : couvert et pluie calculés à plusieurs endroits | `meteo.rs`, `temps_ici` (seule règle) ; `climat.rs`, `temps_du_lieu` ; `pleut_ici` et `ciel_ici` deviennent ses enveloppes. |
| F4 : la chaleur des pièces lisait la pluie de l'instant pour toute la journée | `thermique.rs`, `conditions_du_lieu` : soleil, `ecart_ciel` et chaque heure de la moyenne D3 par `climat::temps_du_lieu`. |
| F5 : le client décidait seul de la pluie des tropiques | `etat.rs`, `EtatJoueur::tropiques` et `code_tropiques` ; `serveur.rs`, `montrer_le_lieu`. |
| F6 : pas de pluie visible dans la savane | `client.rs`, `gouttes` (particules `minecraft:falling_water`, `lib.rs`). |
| F7 : saut de l'air à 18 h et 19 h | `climat.rs`, `ambiante_surface` et `ecart_horaire` pesés par `TempsIci` (force de 0 à 1), `meteo.rs`, `RAMPE_AVERSE`. |
| F8, F10 : `/survie meteo` des tropiques | `commandes.rs`, `meteo_des_tropiques` (voir E3, E4). |
| F9 : deux bornes de la mousson ; `delta_saison` contournait le profil | `meteo.rs`, `debut_mousson` (seule borne, lue par `en_mousson` et `jours_de_mousson`) ; `saisons.rs`, `delta_saison` retirée du code, gardée dans le module de tests. |
| F11 : réglage jusqu'à 3 | `reglages.rs`, `AMPLITUDE_CLIMAT_MAX = 2`. |
| F12 : neige du sol sur la pluie du jeu | `sol.rs` (jeu), `air_au` : précipitation de `lecture::temperature_au`, donc de `meteo::pleut_ici`. |
| F13 : tests manquants | `elevage.rs` (trois difficultés, saisons extrêmes, vagues), `meteo.rs` (jps 2 et 3, créneaux), `climat.rs` (bornes, averse sans saut, vagues), `thermique.rs`, `etat.rs`. |

## Revue ergonomie logicielle

| Constat | Correction ou raison |
|---|---|
| E1 : créneaux à l'heure solaire, pas à l'horloge que lit le joueur | `climat.rs`, `horloge` ; `serveur.rs`, `meteo_vue`, `environnement_au` ; `lecture.rs`, `environnement` ; `reserves.rs`, `mouille_en` ; `client.rs`, `calculer_la_pluie` (`CielDuJour::heure_horloge`). Test `aucun_creneau_ne_traverse_le_lever_ni_minuit`. |
| E2 : l'averse ne se voit pas dans la savane | Voir F6. |
| E3, E4 : `/survie meteo` montrait le ciel tiré et le baromètre, faux sous les tropiques | `commandes.rs`, `meteo_des_tropiques` : averse ou mousson, vent, vague pour moitié, éclairs quand le monde est sous l'orage. |
| E5 : rien ne présente la pluie des tropiques | `serveur.rs`, `prevenir_des_tropiques` (une fois, bit `TROPIQUES_CONSEIL`) et `annoncer_la_mousson` (la veille). |
| E6 : le coefficient n'apparaît nulle part en jeu | `commandes.rs`, `ligne_du_climat` dans `/survie saison`. |
| E7 : un changement de coefficient passe inaperçu | `serveur.rs`, `noter_le_climat` et `annoncer_le_climat` (opérateurs). Sans transition, mondes existants compris (arbitrage F). |
| E8 : commentaires du fichier de réglages | `reglages.rs`, texte par défaut : `[general]` renvoie au climat, `[climat]` dit « auto », 0,5 à 2, les bornes de l'air, ce qui suit et ce qui ne suit pas, le changement immédiat, `/survie saison`, deux exemples ; « désert 25 ». E8 b (vagues des tropiques) : `climat.rs`, `PART_VAGUE_TROPIQUES`. |
| E10 : bêtes qui meurent dans leur biome | Décision de Kolann « plages élargies » : `elevage.rs`, `ESPECES` (tableau ci-dessus). |
| E11 : valeurs extrêmes de l'air | `climat.rs`, `ambiante` borne l'air de surface à -70 / +60 °C. |
| E12 : phrases en dur, non traduites ; « du 1er au 1er » | `outils/contenu.py`, `MESSAGES_AMPLITUDES` ; `meteo.rs`, `annonce_tropicale` (clé `tropiques_mousson_jour`). Pas de mousson annoncée saisons coupées. |
| E13 : la pluie de l'image saute à la lisière ; l'orage du monde disparaît | `client.rs`, `lisser` (une seconde) ; `pluie` garde `thunder >= orage du monde`. |
| E14 : vagues trop fortes sous les tropiques | `climat.rs`, `PART_VAGUE_TROPIQUES = 0,5`. |

## Revue cybersécurité

| Constat | Correction ou raison |
|---|---|
| S1 : le client calculait la pluie d'après des données qu'il interprétait seul | `etat.rs`, octet `tropiques` calculé par le serveur ; le client n'en tire que l'heure. Taille d'`EtatJoueur` en mémoire : 152 octets avant, 152 après (l'octet loge dans le rembourrage) ; dans le compound envoyé, une clé `tropiques` de plus. |
| S2 : rien ne trace le coefficient en vigueur | `serveur.rs`, `noter_le_climat` (journal du serveur à chaque chargement, avec l'origine). |
| S3 : calcul refait à chaque image dans `sky_environment` | `client.rs`, `calculer_la_pluie` une fois par tic, rangé dans des atomiques ; `pluie` ne fait que lire. |
| S4 : heure lue ailleurs que dans l'évènement | `client.rs`, `JOUR_DU_CIEL` reçoit `event.day_time` ; repli sur le jour client avant le premier évènement. |
| S5 : réglage non borné | Voir F11 ; `NaN` et 9,0 ramenés, 2,5 refusé (test du module `reglages`). |
| S6 : sous terre, la pluie des tropiques était dessinée | `client.rs`, `calculer_la_pluie` (0 sous terre) ; `meteo.rs`, `temps_ici` (`a_decouvert`). |
| S7 : la pluie d'un autre mod était écrasée | `client.rs`, `pluie` : si la pluie reçue s'écarte de plus de 0,02 de celle du monde, on la laisse. |

## Essai en jeu

Essai du 16/12/2026 au soir, sur feu vert : construction par `outils/essai-seul.ps1`, instance d'essai, monde `essai-lot-a1`, hors écran, une partie à la fois (six lancements), aucune autre partie ouverte pendant les essais. Le temps du monde est figé (`advance_time false`), le calendrier fixé par `/survie saison fixer`. `config/realistic_survival.toml` a été copié avant et remis à l'identique à la fin (`difficulte = "moderee"`).

**Rivière du désert (1729 -2169) sous la pluie du monde** (`weather rain`) :

| Moment (difficulté normale) | Rivière | Désert voisin (1761 -2169) |
|---|---|---|
| Cœur de l'hiver, 6 h 37 | temps sec, air 6 °C | temps sec, air 3 °C |
| Cœur de l'été, 14 h 56, vague de chaleur +5 °C | temps sec, air 48 °C | temps sec, air 49 °C |

- Debout sur la rivière en plein air, sous la pluie du monde : aucune pluie dessinée (ciel clair à l'image), `/survie meteo` « Ici : temps sec », mouillé 0 %. Le premier relevé était sous l'eau (mouillé 100 % par la baignade, pas par la pluie).
- L'air de la rivière suit le désert ; il reste un peu plus doux que lui parce que deux des six échantillons lus sont de l'océan chaud, et que seuls les échantillons de terre comptent (4 sur 6 ici sont du désert, l'eau ne pèse pas, mais un échantillon de terre plus lointain peut).
- Témoin : en plaine (2337 -1561) sous la même pluie du monde, « Ici : pluie, air 18 °C ».

**Tropiques** (jungle 1800 -2175, savane 1889 -2009), heure de l'horloge du mod :

| Relevé | Pluie du monde | `/survie meteo` « Ici » |
|---|---|---|
| Jungle, jour 30, 17 h 46 | non | temps sec, 35 °C |
| Jungle, jour 30, 18 h 28 | non | pluie, 30 °C ; pluie dessinée, mouillé 23 % |
| Jungle, jour 30, 19 h 30 | non | temps sec, 33 °C |
| Jungle, jour 45 (mousson), 10 h 05 | oui | temps sec, 36 °C |
| Jungle, jour 45, 12 h 56 et 16 h 58 | oui | pluie, 35 et 34 °C ; « mousson : pluie de 12 h à 22 h, orage de 16 h à 19 h » |
| Jungle, jour 41 (veille de mousson), 10 h 06 | oui | temps sec ; averse de 18 h à 19 h annoncée |
| Savane, jour 30, 18 h 28 | non | pluie, 25 °C ; gouttes dessinées |
| Savane, jour 30, 12 h | non | temps sec, 29 °C |

- Le message de la première arrivée sous les tropiques s'affiche une fois, à l'entrée en jungle.
- `/survie meteo` annonce la mousson « du 15e au 28e jour de l'été ».
- Quand le monde pleut hors des heures du mod (jour 45 à 10 h), le mod dit « temps sec » : l'horloge tropicale l'emporte.
- À voir par Kolann : en savane, les gouttes sont des carrés bleus épars dans le ciel, pas des traits de pluie (capture `savane-18h30`).
- Non vu : l'annonce de la mousson la veille au soir (diffusée à une heure précise, pas relevée), l'orage dessiné.

**Coefficient du climat, désert (1761 -2169), mêmes jours** (le jour 42 porte une vague de chaleur de +5 °C) :

| Difficulté | `/survie saison` | Hiver, 6 h 37 | Été, 14 h 56 |
|---|---|---|---|
| accessible | « écarts ×1,0 (difficulté accessible) » | 6 °C | 46 °C |
| moderee | « écarts ×1,2 (difficulté modérée) » | 3 °C | 49 °C |
| exigeante | « écarts ×1,4 (difficulté exigeante) » | -1 °C | 52 °C |

- Les écarts grandissent dans les deux sens autour de la même moyenne, comme prévu.
- Non vu : le journal du serveur (« climat de la partie… ») s'écrit sur la sortie d'erreur, que ni `latest.log` ni le pilote d'essai ne gardent ; l'annonce aux opérateurs après un changement en cours de partie (la difficulté a été changée entre deux lancements, pas à chaud).

**Coupure « Backpressure » à l'entrée** : aucune dans `logs/latest.log`, à chacun des six lancements.

Pas de mort, pas d'erreur du mod dans le journal du jeu.

## Retour en jeu du 16/12/2026 : « il pleut dans un village du désert »

**Relevé** : position 716 63 -248, grès lisse d'un village du désert ; biome sous les pieds `minecraft:river` (une bande de rivière traverse le village) ; `/survie meteo` : « Ici : pluie, air 13 °C » ; le jeu : `raining = true`. Pour Kolann, c'est du désert.

**Cause** : la rivière reçoit la pluie dans le jeu de base, et le mod suivait la famille de la rivière (« océan »), donc la pluie du jeu. Sa température suivait déjà les terres voisines (`Profil::du_biome` et le lissage), pas sa pluie.

**Correction** (une seule règle) :
- `climat::famille_du_lieu` (avec `famille_des_terres` et `eau_des_terres`) : une rivière ou une plage prend la famille des terres voisines, la plus lourde dans le lissage (le point compte double, les quatre voisins à 32 blocs une fois ; les eaux ne comptent pas ; sans terre autour, la sienne). Calculée une fois par colonne (`lecture::climat_lu`) dans `ClimatChunk::famille` et `Environnement::famille` : une seule famille pour la pluie, la neige, les vagues, l'ambiance et l'image (le champ `famille_pluie` d'abord ajouté est retiré, voir « Air du désert » plus bas).
- `meteo::temps_ici` : famille aride (désert, badlands), module Météo allumé, ni pluie ni orage ni neige, quelle que soit la pluie du jeu ; les nuages du jour passent. `climat::temps_du_lieu`, `lecture::environnement`, `serveur::environnement_au` (cultures, neige du sol), `reserves::mouille_en` et `meteo_vue` (HUD) lisent cette famille. La mouillure, le ressenti, le HUD et « Ici : … » de `/survie meteo` la suivent.
- Client : bit `etat::PLUIE_MASQUEE` de l'octet `tropiques`, posé par `serveur::montrer_le_lieu` quand la famille de la pluie est aride et que le jeu dessinerait la pluie ; `client::calculer_la_pluie` applique alors la règle avec une pluie nulle, même lisse d'une seconde que les tropiques ; l'orage ne descend pas sous celui du monde, une pluie changée par un autre mod est laissée.
- Effet de bord voulu : une rivière ou une plage de jungle ou de savane suit maintenant l'averse de 18 h et la mousson (elle suivait la pluie du monde).
- Limite : module Météo coupé, le temps du jeu partout, rivière du désert comprise.

**Température** (calculée par le code, rivière au milieu d'un désert : la rivière et un voisin rivière, trois voisins désert ; aube 5 h / 12 h / 14 h) :

| | Rivière, sous la pluie (avant) | Rivière, sans pluie (après) | Désert seul |
|---|---|---|---|
| Hiver, ×1 | 8,5 / 14,0 / 14,7 | 4,8 / 17,8 / 19,3 | 1,0 / 20,6 / 22,9 |
| Hiver, ×1,2 | 6,2 / 12,8 / 13,7 | 1,7 / 17,3 / 19,1 | -3,6 / 19,9 / 22,7 |
| Été, ×1,2 | 24,5 / 31,1 / 32,0 | 19,9 / 35,6 / 37,4 | 22,7 / 46,3 / 49,1 |

L'air relevé de 13 °C sous la pluie correspond au cœur de l'hiver vers midi en difficulté normale (12,8 à 13,7 °C) : le calendrier de l'instance venait d'être fixé au jour 100 (cœur de l'hiver) à midi. Il est cohérent avec la règle d'alors. La colonne « sans pluie (après) » est l'état intermédiaire, pluie retirée mais profil d'eau gardé (effet d'oasis) ; la décision « air du désert » ci-dessous l'a remplacé : la dernière colonne vaut maintenant aussi pour la rivière.

### Air du désert (décision de Kolann du 16/12/2026)

« Air du désert » : la température d'une rivière ou d'une plage suit les terres voisines, comme la pluie.

- **Une seule règle** : `climat::famille_du_lieu` donne la famille ; `climat::profil_du_lieu` donne le profil lissé. Dans le lissage, chaque rivière ou plage lue (le point comme un voisin) prend le **profil moyen des terres lues autour** (toutes les terres, pondérées) ; les terres et les mers gardent le leur ; sans terre lue, une eau garde son profil. `lecture::climat_lu` appelle les deux. Le reste suit sans autre changement, puisque tout lit `ClimatChunk::profil` et `famille` : air, ressenti, chaleur des pièces, bêtes, cultures, neige du sol, HUD, `/survie meteo`.
- **Pourquoi le profil moyen des terres plutôt que celui de la seule famille dominante** : à la lisière de deux terres (plaine et désert), le profil de la rivière glisse avec la part de chacune ; avec la famille dominante, il basculerait d'un coup quand elle change. Un voisin qui passe de la plaine au désert fait monter l'air moyen d'au plus un tiers de l'écart entre les deux (test `entre_deux_terres_l_air_de_la_riviere_glisse_sans_saut`). La famille, elle, reste celle qui pèse le plus (la pluie est oui ou non).
- **Rivière du désert, difficulté normale (×1,2)** : l'air est celui du désert, -3,6 °C à l'aube du cœur de l'hiver, 49,1 °C l'après-midi du cœur de l'été (test `sur_une_riviere_du_desert_l_air_est_celui_du_desert`, à 0,001 °C près du désert seul). Plus d'oasis.
- **Une mer voisine compte encore** : dans essai-lot-a1, la rivière en 1729 -2169 a de l'océan chaud à l'ouest et au sud ; ces deux voisins gardent l'air de la mer, la rivière et le désert celui du désert (4 parts sur 6).
- **Tortue** : sa plage a maintenant l'air des terres qui la bordent ; une plage de plaine descend à -16,9 °C (aube d'hiver, ×1,4, vague de froid). Selon la décision « plages élargies », sa borne de survie passe de -11 à **-19 °C** (`elevage.rs`, `ESPECES`), et le test des biomes d'origine compte la plaine pour la plage. Une plage de taïga (-30 °C) la tue encore.
- **Cultures** : sur une rivière ou une plage, elles ont l'air des terres voisines ; la canne à sucre d'une rivière du désert a donc les gels et les chaleurs du désert (tableau des cultures plus haut). Plages des cultures non retouchées.

**Essais de cette décision** : `cargo test --lib` : 481 réussis, 0 échec, 4 ignorés ; `cargo clippy --all-targets` : seul l'avertissement de `src/jeu/ecran_titre.rs` (hors de ce lot). Tests nouveaux : `climat::sur_une_riviere_du_desert_l_air_est_celui_du_desert`, `climat::entre_deux_terres_l_air_de_la_riviere_glisse_sans_saut` ; `climat::une_riviere_ou_une_plage_suit_la_pluie_des_terres_voisines` devient `une_riviere_ou_une_plage_a_la_famille_des_terres_voisines`. Rien reconstruit ni lancé en jeu (une partie d'une autre session est ouverte).

**Essais** (autorisés pour ce retour) : `cargo test --lib` : 479 réussis, 0 échec, 4 ignorés (tous les tests écrits plus haut dans ce lot compris) ; `cargo clippy --all-targets` : un seul avertissement, dans `src/jeu/ecran_titre.rs` (hors de ce lot, non touché). Tests nouveaux : `climat::une_riviere_ou_une_plage_suit_la_pluie_des_terres_voisines`, `meteo::au_desert_il_ne_pleut_jamais_meme_quand_le_jeu_arrose` ; `etat::l_octet_des_tropiques_garde_le_conseil_et_fait_l_aller_retour` et `meteo::hors_des_tropiques_ou_sans_meteo_la_pluie_est_celle_du_jeu` mis à jour. Rien n'a été reconstruit ni lancé en jeu : à vérifier sur la rivière du village (716 63 -248) après la prochaine construction.

## Pluie des savanes : « Faire de vraies traînées » (décision de Kolann du 16/12/2026)

L'essai en jeu montrait, en savane, des carrés bleus épars (`minecraft:falling_water`) au lieu d'une averse.

**Pistes, dans l'ordre demandé**
1. **La pluie du jeu elle-même : retenue.** Côté client, l'API ne donne ni crochet de rendu de la pluie ni moyen de changer la précipitation d'un biome. `sky_environment` ne règle que la force de la pluie et de l'orage, que le jeu ne dessine que là où le biome a de la précipitation. En revanche, l'API permet au mod de déclarer un modificateur de biome (`declare_biome_modifier`, `ModifyBiome { has_precipitation }`). Les trois savanes du jeu reçoivent donc la précipitation au chargement du monde. Le jeu y dessine alors l'averse et la mousson par le même chemin qu'en jungle : traînées, son, éclaboussures, arrêt sous un toit.
2. **Une particule propre au mod : écartée.** L'API n'a pas de traînée de pluie à poser comme particule, et la particule ne saurait pas s'arrêter sous un toit : le client ne lit pas la hauteur de pluie.
3. **Une particule du jeu réglée : écartée.** Les gouttes du jeu restent des points, quelle que soit leur vitesse.

**Essai en jeu du 16/12/2026 (16 h 10 à 16 h 40) : échec, retiré.** Le modificateur était déclaré dans `register` (`client::declarer_pluie_des_savanes`), construit par `outils/essai-seul.ps1` et essayé dans `essai-lot-a1`, en savane (1889 -2009), hors écran, une partie à la fois.
- Le serveur voyait bien la précipitation : `TROPIQUES_SANS_PLUIE_DU_JEU` était tombé, et les gouttes du mod avaient disparu.
- Le client ne dessinait pas la pluie : à 18 h 30 (jour 30), ciel assombri, « Ici : pluie » dans `/survie meteo`, mais ni traînée ni goutte. C'était pareil avec la pluie du monde, et l'après-midi de la mousson (jour 45, 15 h).
- Le seul signe côté client : quelques gouttes du jeu sous les feuilles quand le monde pleut, même hors des heures d'averse (12 h). Elles contredisaient « temps sec ».
- La savane restait donc sans pluie visible. Le rendu de la pluie du client ne tient pas compte du biome modifié.
- Le modificateur, son test et son appel ont été retirés : retour aux gouttes en particules (`gouttes`, `minecraft:falling_water`). Revu en jeu après une nouvelle construction : à 18 h 30, les gouttes tombent de nouveau.
- Points non atteints, faute de pluie dessinée : l'arrêt sous un toit et le contraste avec la pluie du monde hors des heures.
- Aucune coupure « Backpressure » dans `logs/latest.log`, aux cinq lancements.

**État du code** : celui d'avant la décision. Seul le commentaire de `client::gouttes` nomme l'essai. `cargo test --lib` : 482 réussis, 0 échec, 4 ignorés. `cargo clippy --all-targets` : seul l'avertissement de `src/jeu/ecran_titre.rs`.

**Ce qui reste possible** (à trancher par Kolann) :
- une particule propre au mod, en trait allongé, avec une texture de goutte étirée, posée haut et lancée vite vers le bas ; elle ne saurait pas s'arrêter sous un toit sans lire la hauteur de pluie ;
- des quads dessinés par le mod au stade `AfterWeather`, comme les astres (`ciel.rs`), avec une colonne par case autour du joueur, arrêtée au premier bloc plein lu côté client ; c'est plus lourd ;
- demander à Horizon que le rendu de la pluie suive la précipitation du biome synchronisé.

## La savane est sèche (décision de Kolann du 16/12/2026)

Mot pour mot : « on oublie la pluie en savane c'est un endroit sec aussi ». La savane rejoint le désert : jamais de pluie, d'orage ni de neige quand le module Météo est allumé. Pas d'averse de 18 h, pas de mousson, pas de message d'arrivée sous les tropiques, et « temps sec » dans `/survie meteo`. Les tropiques humides restent la jungle, la bambouseraie et la mangrove.

**Une seule règle**
- Une famille de climat de plus, `Famille::Savane`, pour les biomes dont le nom contient « savanna ». Elle a la chaleur des tropiques (moyenne 26 °C, saisons de ±2 °C, vagues pour moitié) et la sécheresse du désert.
- Deux méthodes portent la règle :
  - `Famille::seche` (désert, badlands, savane) : pas de pluie dans `meteo::temps_ici`, et pluie du jeu masquée sur leurs rivières et plages (`serveur::montrer_le_lieu`) ;
  - `Famille::chaleur_tropicale` (jungle, mangrove, savane) : saisons, moyenne, part des vagues, teinte et brume de l'image.
- `meteo::tropiques` ne vaut plus que pour `Famille::Tropicale`.
- Le ciel de la savane est celui du jour (nuages tirés), comme au désert, et non plus celui de l'heure.
- Une rivière ou une plage de savane prend la famille des terres (`climat::famille_du_lieu`) : elle est sèche, et le client masque la pluie que le jeu y dessinerait.
- Code de la famille dans l'état du joueur : 7, ajouté en fin de liste, sans changer les codes des autres familles.

**Retiré**
- Les gouttes en particules : `client::gouttes`, `GOUTTE`, `retenir_goutte`, `GOUTTES_PAR_TIC`, et la particule `minecraft:falling_water` déclarée dans `lib.rs`.
- Le bit `TROPIQUES_SANS_PLUIE_DU_JEU` (4) : il s'efface à la lecture d'un état ancien. `etat::code_tropiques` perd son paramètre.
- Les arbitrages B, F6 et E2 (gouttes de la savane) n'ont plus d'objet.

**Effets en chaîne** (calcul hors jeu, ×1 / ×1,2 / ×1,4)
- **Air** : les extrêmes ne bougent pas (savane 11,9 / 37,9, 9,2 / 40,4, 6,5 / 42,9 °C ; plateau 8,9 / 34,9 à 3,5 / 39,9), car le tableau était déjà celui d'un jour sec. Seule disparaît la fraîcheur de l'averse (-1,5 °C de 18 h à 19 h) et de la mousson (-1,5 °C de 12 h à 22 h, -3 sous l'orage).
- **Bêtes** : aucune nouvelle sortie de plage. Le plus chaud reste 46,5 °C avec une vague, sous la borne de 49 °C du lama, de l'âne, du cheval, du loup et des bêtes de ferme ; le tatou monte à 55 °C.
- **Cultures** : jours de chaleur mortelle du blé (au-dessus de 38 °C à 14 h) :

  | Lieu | ×1 | ×1,2 | ×1,4 |
  |---|---|---|---|
  | Savane, avant | 0 | 53 | 80 |
  | Savane, sèche | 0 | 67 | 94 |
  | Plateau de savane, avant | 0 | 0 | 26 |
  | Plateau de savane, sèche | 0 | 0 | 40 |

  Melon et canne : toujours aucun jour de gel ni de chaleur mortelle, sans vague. Avec une vague d'été moyenne chaque jour, compte pessimiste : à ×1,4, 55 jours au lieu de 41.
- **Joueur** : plus de fraîcheur ni de mouillure le soir en savane. L'après-midi de 40 à 43 °C sans vague y reste le danger principal, comme au désert.

**Valeurs qui paraissent déraisonnables**
- Le blé en savane cuit 94 jours sur 112 en difficile, et 67 en normale (avant : 80 et 53). Il y était déjà mal placé ; ses plages ne sont pas retouchées.
- Une savane réelle (Bamako, Niamey) a une saison des pluies de juin à septembre. Une savane sans aucune pluie est un choix de jeu.

**Essais**
- `cargo test --lib` : 483 réussis, 0 échec, 4 ignorés.
- Test nouveau : `meteo::la_savane_est_seche_sans_averse_ni_mousson`.
- Tests mis à jour :
  - `saisons::les_familles_se_deduisent_du_biome` : les trois savanes, `seche` et `chaleur_tropicale` ;
  - `etat::l_octet_des_tropiques_garde_le_conseil_et_fait_l_aller_retour` : l'ancien bit 4 s'efface ;
  - `etat::la_famille_se_relit_de_son_code` : `Savane` ajoutée.
- `cargo clippy --all-targets` : seul l'avertissement de `src/jeu/ecran_titre.rs`, hors de ce lot.
- **En jeu, le 16/12/2026** (`essai-lot-a1`, hors écran, une partie à la fois, construit par `outils/essai-seul.ps1`) :

  | Lieu et moment | Résultat |
  |---|---|
  | Savane (1889 -2009), jour 30, 18 h 28, monde au beau | rien ne tombe, ni pluie ni gouttes ; « Ici : temps sec, air à 32 °C », mouillé 0 % ; pas de message des tropiques |
  | Même savane, jour 45, 14 h 54, pluie du monde | « temps sec, 33 °C » |
  | Jungle (1800 -2175), jour 30, 18 h 28, monde au beau | la pluie tombe (traînées du jeu) ; « Ici : pluie, air à 30 °C » |

  Aucune coupure « Backpressure » dans `logs/latest.log`.

## Blé élargi (décision de Kolann du 16/12/2026)

Mot pour mot : « Élargir le blé ». La chaleur mortelle du blé passe de **38 à 46 °C** (`cultures::plage`).
- Le blé passe l'après-midi d'été le plus chaud de la savane à ×1,2 : 44,0 °C avec une vague moyenne, compté comme pour les bêtes. Il reste 2 °C de marge. Le plateau de savane, plus haut, est plus frais.
- Il reste sensible au désert : 49,2 °C à ×1,2 sans vague. Dans les badlands, il meurt sous une vague (48,2 °C à ×1,2), pas un jour ordinaire (41,2 °C).
- Le confort ne bouge pas : l'optimum reste 12–24 °C, et la pousse s'arrête toujours au-dessus de 32 °C, sous la nouvelle chaleur mortelle. Dans la savane, le blé survit donc à l'été mais n'y pousse pas l'après-midi.
- Effet de bord : en plaine à ×1,4, le pire après-midi avec une vague (39,2 °C) ne le tue plus.

**Jours de chaleur mortelle du blé par an**, à 14 h, sans vague, calculés hors jeu (savane sèche) :

| Biome | Avant (38 °C) ×1 / ×1,2 / ×1,4 | Après (46 °C) ×1 / ×1,2 / ×1,4 |
|---|---|---|
| Plaine, forêt, taïga, marais, jungle | 0 / 0 / 0 | 0 / 0 / 0 |
| Savane | 0 / 67 / 94 | 0 / 0 / 0 |
| Plateau de savane (Y 110) | 0 / 0 / 40 | 0 / 0 / 0 |
| Désert | 37 / 54 / 69 | 0 / 20 / 30 |
| Badlands | 0 / 20 / 30 | 0 / 0 / 0 |

Avec une vague, d'après l'après-midi le plus chaud : savane 41,5 / 44,0 / 46,5 °C (le blé meurt donc encore à ×1,4 sous une vague), badlands 44,0 / 48,2 / 52,4, désert 52,0 / 56,2 / 60,4.

**Autres cultures, non retouchées.** Aucune ne meurt de chaleur dans ses biomes favorables. Certaines gèlent : jours de gel à 5 h sur toute l'année, hiver compris, ×1 / ×1,2 / ×1,4.

| Culture | Biome | Jours de gel |
|---|---|---|
| Orge | taïga ; taïga enneigée | 18 / 26 / 31 ; 85 / 85 / 85 |
| Seigle | taïga ; taïga enneigée | 0 / 17 / 25 ; 75 / 77 / 79 |
| Carotte | plaine ; taïga | 0 / 9 / 22 ; 42 / 48 / 61 |
| Pomme de terre | plaine ; taïga | 18 / 29 / 38 ; 72 / 75 / 76 |
| Betterave | plaine ; forêt | 0 / 16 / 26 ; 0 / 9 / 22 |
| Citrouille | plaine ; forêt | 28 / 38 / 52 ; 25 / 34 / 41 |
| Canne à sucre | marais | 10 / 23 / 31 |
| Baies sucrées | taïga | 0 / 0 / 11 |
| Lin | plaine | 0 / 16 / 26 |
| Cactus | désert ; badlands | 0 / 12 / 23 ; 25 / 34 / 40 |

Le gel d'hiver est voulu pour la plupart. Paraissent déraisonnables : la citrouille, qui gèle 28 matins par an en plaine dès ×1 ; le cactus, qui gèle 25 matins dans les badlands dès ×1 ; et la pomme de terre et l'orge en taïga, ou l'orge et le seigle en taïga enneigée, qui gèlent près de la moitié de l'année ou plus dans un biome dit favorable.

**Essais**
- `cargo test --lib` : 484 réussis, 0 échec, 4 ignorés.
- Test nouveau : `cultures::le_ble_passe_l_ete_de_la_savane_mais_pas_celui_du_desert`.
- Quatre tests du blé se règlent désormais sur sa chaleur mortelle, au lieu de 38 °C écrit en dur : `l_irrigation_repousse_la_chaleur`, `une_culture_mure_ne_recule_pas_elle_meurt_sous_son_gel`, `la_cause_suit_l_ordre_du_verdict`, `l_ombriere_retire_cinq_degres_contre_la_chaleur_seulement`.
- `cargo clippy --all-targets` : seul l'avertissement de `src/jeu/ecran_titre.rs`.
- Pas d'essai en jeu, comme convenu.

## Automne roux, hiver brun-gris, neige en forêt tempérée

Décision de Kolann du 16/12/2026 : « les trois, teinte brun-gris pour l'hiver ».

**Feuillus caducs.** Une seule règle, `ambiance::feuillage_caduc` : repères dans l'année, couleur visée et part du mélange, en ligne droite entre deux repères.

| Moment | Couleur visée | Part |
|---|---|---|
| Été, jusqu'au jour 47 | aucune | 0 |
| Début de l'automne (jour 58) | vert-jaune | 0,5 |
| Cœur de l'automne (jour 70) | orange-roux `E45E1A` | 0,85 |
| Fin de l'automne (jour 81) | brun-roux `A44A22` | 0,85 |
| Cœur de l'hiver (jour 98) | brun-gris `8C6C54` | 0,9 |
| Début du printemps (jour 0) | brun-gris | 0,6 |
| Avant le cœur du printemps (jour 11) | aucune | 0 |

- Elle s'applique au feuillage du biome (chêne, chêne noir, lianes) dans les familles tempérée et froide (`client::couleurs_biome`). L'herbe garde la règle d'avant (`ambiance::vegetation`) ; les tropiques aussi.
- Le bouleau a une couleur fixe dans le jeu (`80A755`), hors du biome. Le mod lui donne une source de teinte (`register_block_tint_sources`, `client::TeinteBouleau`) qui lit la teinte du jour dans un atomique, posé quand les couleurs des biomes sont rafraîchies. La même teinte partout : le bouleau ne lit pas le biome. Sans module Saisons ou Ambiance, il garde sa couleur du jeu.
- Ne changent pas : l'épicéa (couleur fixe `619961`, conifère, laissé tel quel), le sapin, la jungle, la mangrove (couleur fixe), l'acacia (famille savane). Le cerisier, l'azalée et le chêne pâle ont des feuilles sans teinte : le mod ne peut pas les colorer.
- Aucun bloc de feuilles n'est retiré.
- Couleurs réglées en jeu : un brun-gris neutre (`786C5E`) paraissait gris-vert sous la lumière froide du matin d'hiver ; il est réchauffé.

**Hiver tempéré.** `coeurs_saison(Temperee)` passe de `[-0,5 ; 8 ; 1 ; -7]` à `[0 ; 10 ; 2 ; -12]` (printemps, été, automne, hiver). La moyenne de l'année baisse de 0,4 °C ; l'écart été-hiver passe de 15 à 22 °C. Cela vaut pour la plaine, la forêt, la forêt de bouleaux, la forêt sombre, la forêt de fleurs, la prairie, et les rivières et plages qui les bordent.

Simulation (météo tirée au hasard, fonte du sol), ×1 / ×1,2 / ×1,4 :

| Biome | Jours de neige au sol par an (avant) | Aube moyenne, cœur de l'hiver | Aube la plus froide | Après-midi moyen, cœur de l'hiver | Après-midis au-dessus de 0 °C | Après-midi d'été le plus chaud |
|---|---|---|---|---|---|---|
| Plaine | 15 / 19 / 22 (3 / 9 / 14) | -6,1 / -9,5 / -12,9 | -18 / -22 / -26 | 4,6 / 3,4 / 2,1 | 94 / 93 / 62 % | 37,3 / 40,7 / 44,0 |
| Forêt, forêt sombre, forêt de fleurs | 18 / 22 / 26 (5 / 11 / 15) | -5,8 / -8,9 / -12,1 | -18 / -21 / -25 | 2,3 / 0,9 / -0,6 | 93 / 59 / 54 % | 34,7 / 37,7 / 40,7 |
| Forêt de bouleaux | 23 / 27 / 29 (13 / 18 / 20) | -8,2 / -11,5 / -14,7 | -20 / -24 / -28 | 1,2 / -0,1 / -1,5 | 62 / 54 / 54 % | 33,8 / 36,9 / 40,1 |
| Prairie (Y 110) | 39 / 42 / 44 (38 / 41 / 43) | -12,4 / -15,5 / -18,6 | -24 / -28 / -31 | -4,2 / -5,7 / -7,2 | 0 % | 28,2 / 31,2 / 34,2 |

L'hiver dure 28 jours. À ×1,2, la neige tient donc la plupart de l'hiver en forêt, avec des redoux.

Vu en jeu, forêt au jour 99 (×1,2) : -5 °C à l'aube claire, 0 °C à 14 h, -6,5 °C sous la précipitation, qui tombe en neige ; 64 % du sol couvert après un peu plus d'une minute de neige.

**Bêtes** (règle « plages élargies » : ne monter que ce qu'il faut). Avant l'élargissement, des bêtes mouraient dans leur biome d'origine. Le test `les_betes_d_origine_aux_saisons_extremes_selon_la_difficulte` est inchangé : seul le lapin sort encore, l'été du désert et des badlands.

| Bête | Avant | Après | Pourquoi (×1,4, vague moyenne) |
|---|---|---|---|
| Cochon, poule | -33 | -34 | taïga -31,7 °C |
| Âne | -22 | -28 | prairie -26,0 °C |
| Abeille | -22 / 42 | -28 / 44 | prairie -26,0, plaine 42,2 °C |
| Grenouille | -17 / 39 | -23 / 41,5 | marais -20,9 et 39,4 °C |
| Tortue | -19 / 40 | -26 / 44 | plage de plaine -23,7 et 42,2 °C |
| Renifleur | -20 / 42 | -26 / 44 | plaine -23,7 et 42,2 °C |
| Chat | 42 | 44 | plaine 42,2 °C |

**Cultures** (gel accepté : « Laisser le gel »). Jours de gel à 5 h par an, ×1 / ×1,2 / ×1,4 (avant entre parenthèses) :

| Culture (gel) | Plaine | Forêt |
|---|---|---|
| Blé (-6) | 13 / 22 / 28 (0 / 0 / 18) | 10 / 20 / 26 (0 / 0 / 13) |
| Carotte (-5) | 16 / 25 / 31 (0 / 9 / 22) | 14 / 22 / 28 (0 / 0 / 18) |
| Pomme de terre (-1) | 28 / 35 / 39 (18 / 29 / 38) | 26 / 32 / 37 (14 / 25 / 32) |
| Betterave, lin (-4) | 20 / 27 / 33 (0 / 16 / 26) | 18 / 25 / 30 (0 / 9 / 22) |
| Citrouille (1) | 34 / 40 / 45 (28 / 38 / 52) | 32 / 37 / 42 (25 / 34 / 41) |

Ces gels tombent l'hiver et au début du printemps. Ils ne tuent qu'une culture restée en terre. La pomme de terre cuit aussi 11 après-midis par an en plaine à ×1,4, ce qui est nouveau.

**Danger pour le joueur.** En forêt tempérée, l'aube d'hiver est vers -9 °C en normale et peut descendre à -21 °C sous une vague de froid : il faut des vêtements d'hiver et un abri chauffé, comme déjà en taïga. L'été de la plaine monte à 40,7 °C en normale et 44 °C en difficile, sans vague : coup de chaleur l'après-midi.

**Valeurs qui paraissent rudes**
- Plaine à 44 °C l'après-midi d'été en difficile, sans vague. C'est le prix d'un écart été-hiver plus large.
- Aube la plus froide en plaine : -26 °C en difficile. C'est un hiver continental, pas français.
- La pomme de terre cuit en plaine en difficile.
- Tortue et renifleur qui survivent à -26 °C : c'est l'effet de la règle des plages élargies.

**Essais**
- `cargo test --lib` : 486 réussis, 0 échec, 4 ignorés.
- Tests nouveaux : `ambiance::le_feuillage_caduc_roussit_puis_brunit_puis_reverdit` et `client::le_bouleau_roussit_en_automne_et_garde_sa_couleur_sans_ambiance`.
- Tests revus : `la_foret_francaise_suit_les_normales` (nouvelles valeurs), `la_pluie_de_printemps_reste_fraiche_sans_geler` (prise au cœur du printemps : au début, l'aube d'un orage est vers 0 °C et il peut neiger), `les_coeurs_de_saison_donnent_les_valeurs_du_tableau`.
- `cargo clippy --all-targets` : seul l'avertissement de `src/jeu/ecran_titre.rs`.
- En jeu : captures d'une forêt de chênes et de bouleaux au cœur de l'automne et au cœur de l'hiver, le matin, par temps clair.

## Ramener l'été, seul l'hiver refroidit

Décision de Kolann du 16/12/2026 : « Ramener l'été ». Dans la famille tempérée, seul l'hiver refroidit.

`coeurs_saison(Temperee)` passe de `[0 ; 10 ; 2 ; -12]` à `[-0,5 ; 8 ; 1 ; -12]` : printemps, été et automne reprennent leurs valeurs d'avant le lot ; l'hiver garde -12. L'automne reste à +1 : la descente vers l'hiver (13 °C en 28 jours) reste aussi douce que la remontée du printemps (11,5 °C). La moyenne de l'année baisse d'environ 1,2 °C, ce qui est accepté. La section précédente garde ses chiffres d'été pour mémoire ; ceux-ci la remplacent.

**Après-midi d'été des plaines** (14 h, ciel clair), ×1 / ×1,2 / ×1,4 :

| | Avant le lot `[-0,5 ; 8 ; 1 ; -7]` | Été élargi `[0 ; 10 ; 2 ; -12]` | Été ramené `[-0,5 ; 8 ; 1 ; -12]` |
|---|---|---|---|
| Pic, sans vague | 26,4 / 29,3 / 32,1 | 28,4 / 31,8 / 35,1 | 26,4 / 29,5 / 32,6 |
| Pic, vague moyenne (+7) | 33,4 / 36,3 / 39,1 | 35,4 / 38,8 / 42,1 | 33,4 / 36,5 / 39,6 |
| Après-midi moyen de l'été | 25,0 / 27,6 / 30,1 | 26,8 / 29,8 / 32,8 | 25,0 / 27,8 / 30,6 |
| Le plus chaud de l'année (simulation, météo tirée au hasard) | 35,3 / 38,2 / 41,0 | 37,3 / 40,7 / 44,0 | 35,3 / 38,4 / 41,5 |

Le pic de 40,7 °C en normale venait de l'été élargi, avec une vague forte : il redescend à 38,4 °C. L'été ramené reste un peu au-dessus d'avant le lot à ×1,2 et ×1,4 (0,2 à 0,5 °C), car le coefficient creuse l'écart à la moyenne de l'année, qui a baissé.

**Jours de neige au sol par an**, ×1 / ×1,2 / ×1,4 : plaine 16 / 20 / 22, forêt 18 / 23 / 25, forêt de bouleaux 24 / 27 / 30, prairie (Y 110) 43 / 45 / 45. Hiver inchangé : aube moyenne du cœur de l'hiver en forêt -5,9 / -8,8 / -11,8 °C.

**Bêtes.** Bornes de froid gardées. Bornes de chaleur redescendues à leur valeur d'avant : abeille 42, grenouille 39, renifleur 42, chat 42 °C. La tortue garde 42 °C au lieu de 40 : la plage de plaine atteint 39,7 °C à ×1,4 sous une vague moyenne, et 40 °C laissait 0,3 °C de marge (« ne monter que ce qu'il faut », environ 2 °C de marge). Le test des bêtes d'origine reste inchangé : seul le lapin sort, l'été du désert et des badlands.

**Cultures.** Jours de gel à 5 h par an, ×1 / ×1,2 / ×1,4 ; plus aucune ne cuit en plaine ni en forêt (la pomme de terre ne cuit plus à ×1,4).

| Culture (gel) | Plaine | Forêt |
|---|---|---|
| Blé (-6) | 13 / 23 / 29 | 10 / 20 / 26 |
| Carotte (-5) | 17 / 26 / 31 | 15 / 23 / 28 |
| Pomme de terre (-1) | 30 / 35 / 41 | 28 / 33 / 37 |
| Betterave, lin (-4) | 20 / 28 / 33 | 18 / 26 / 30 |
| Citrouille (1) | 35 / 41 / 48 | 34 / 39 / 42 |

**Danger pour le joueur.** L'hiver reste rude : aube vers -9 °C en forêt en normale, -11,3 °C en plaine par ciel clair, jusqu'à -22 °C sous une vague de froid. L'été redevient celui d'avant le lot : coup de chaleur seulement sous une vague, en difficile.

**Essais**
- `cargo test --lib` : 486 réussis, 0 échec, 4 ignorés.
- Tests revus : `les_coeurs_de_saison_donnent_les_valeurs_du_tableau` (été +8), `la_foret_francaise_suit_les_normales` (été 24 et 13 °C).
- `cargo clippy --all-targets` : seul l'avertissement de `src/jeu/ecran_titre.rs`.
- Pas d'essai en jeu : l'hiver ne change pas.

## Revues du lot saisons des feuillus

Commit : `d7aea12` (« Lot des saisons des feuillus et contre-revue passe 5 », 16/12/2026). Un seul commit, avec l'accord de l'auteur : les constats touchent les mêmes fichiers et ne se séparent pas en commits qui compilent ; son message nomme chaque constat.

Trois revues du lot « automne roux, hiver brun-gris, hiver tempéré » (ergonomie E1 à E13, factorisation et fonctionnel F1 à F10, cybersécurité S1 à S7). Les arbitrages sont ceux du coordinateur ; ceux qui touchent au jeu sont notés au cahier et dans la note 13 du vault comme choix de Claude, à valider par Kolann. Le dépôt n'a reçu aucun commit : chaque constat cite le fichier et la fonction qui le corrigent.

### Ergonomie

| Constat | Suite |
|---|---|
| E1 couleurs diluées par l'intensité, désaturées l'hiver | Corrigé. `domaine/ambiance.rs`, `teinte_feuillus` : la teinte des feuillus prend la force 1 (0 seulement coupe, par `client::couleurs_actives`), ni désaturation ni éclat d'hiver ; l'éclat du printemps reste hors des biomes enneigés. Parts de `FEUILLAGE_CADUC` réglées pour être vues telles quelles (0,8 à 0,85). `jeu/client.rs`, `colorer`. |
| E2 « arbres nus » ; brun-gris trop sombre ; pas de neige sous les arbres | Corrigé. Cahier §7.3 : « feuilles sèches restées sur l'arbre ». `BRUN_GRIS` = `9A8470` (`ambiance.rs`). Neige au sol sous la cime des feuillus caducs de la nature : `jeu/sol.rs`, `passer_la_neige` (deuxième lecture `MotionBlockingNoLeaves` des colonnes sous une cime caduque), `place_sous_la_cime` (sol par `sol::sol_sous_les_branches`), `neiger_la_colonne` (la même règle de pose et de fonte pour les deux places) ; masque `neige_sous_feuillus` de `etat::SolDuChunk`, gardé dans la sauvegarde. |
| E3 bouleau et chêne identiques | Corrigé. `ambiance.rs`, `Essence` (`Chene`, `Bouleau`) : bouleau doré `D8B030` puis brun doré, avance de 3 jours sur 112 ; chêne orange-roux puis brun-roux. |
| E4 herbe d'hiver gris-vert bleuté en famille tempérée | Corrigé. `ambiance.rs`, `vegetation(date, famille)` : cible d'hiver `PAILLE` (`A89C6C`) en famille tempérée, gris-vert ailleurs. |
| E5 l'hiver n'est pas annoncé | Corrigé. `domaine/climat.rs`, `aube` (aube claire de 5 h, la seule règle). `jeu/serveur.rs`, `noter_les_aubes`, `aubes_du_lieu`, `annonce_de_l_hiver`, `coeur_de_l_hiver` : message trois jours avant et au premier jour de l'hiver (clés `hiver_bientot`, `hiver_arrive`), une fois par jour (`EtatJoueur::annonce_hiver`), là où l'aube du cœur de l'hiver passe sous 5 °C. `jeu/commandes.rs`, `cette_nuit` : « Cette nuit : jusqu'à X °C ». `jeu/jour.rs`, `conseiller_la_nuit` : clé `jour_conseil_nuit_froid` avec le froid de l'aube. |
| E6 « vague de froid (-8 °C) » se lit comme une température | Corrigé. `commandes.rs`, `ligne_du_temps` (clés `meteo_vague_*`) et `meteo_des_tropiques` ; `contenu.py`, `tropiques_vent_chaleur` et `tropiques_vent_froid` : « 8 °C sous la normale », « above normal », « below normal ». |
| E7 hiver trop dur en normale | Écarté : le relecteur juge l'équilibre juste ; le manque était l'annonce, que E5 apporte. |
| E8 commentaires du fichier de réglages périmés | Corrigé. `domaine/reglages.rs`, `TEXTE_PAR_DEFAUT` : chiffres du §7.2 (plaine -7,6 / 26,4, -11,3 / 29,5, -15,0 / 32,6 °C ; hiver -12 °C, été +8 °C) et liste des feuillus du §7.3. |
| E9 pas de réglage des feuillus ni de l'hiver | Corrigé. `reglages.rs` : `[ambiance] feuillus = true`, `[climat] hiver_tempere = "franc" \| "doux"` (autre valeur refusée et écrite au journal). `domaine/saisons.rs`, `coeurs_saison_regles`, `HIVER_TEMPERE_DOUX` (-7) ; `climat::Profil::du_biome` les lit. |
| E10 bouleau gardé roux après la partie | Corrigé avec F1. |
| E11 bouleau teint partout | Corrigé avec F3. |
| E12 textes en dur, virgule en anglais, libellés | Corrigé (agent d'appui, puis relu). `outils/contenu.py`, `MESSAGES_LANGUE` (93 clés) et `MESSAGES_AMPLITUDES` (easy / normal / hard, « seasonal and day–night ranges ») ; `jeu/langue.rs` (nouveau : tables des noms du domaine, `Langue`, cache `client(host)` refait au changement de langue) ; `commandes.rs`, `ligne_de_la_saison`, `ligne_du_temps`, `cette_nuit`, `ici_maintenant` ; `format.rs`, `nombre_texte` (clé `nombre_decimal`) et `barometre` ; `hud/textes.rs`, cartes et médaillon ; `serveur.rs`, `climat_traduit` (annonce du changement de climat) ; `sol.rs`, `pour_le_joueur` passe par `ici_maintenant`. Cahier §7.2 : noms du jeu (accessible / modérée / exigeante) et équivalence facile / normale / difficile. Restent en français, faute de clé : la dernière ligne de la carte Soif (`serveur::conseil_eau`, `Stade::message`), le corps des pages du carnet, `lignes_apport`, et les branches de `commandes.rs` hors du lot (`etat_joueur`, `chaleur`, `saison fixer`, `corps`, `soif`, `maladie`). |
| E13 captures | Faites, ci-dessous. |

### Factorisation et fonctionnel

| Constat | Suite |
|---|---|
| F1 bouleau jamais remis à la couleur du jeu | Corrigé. `jeu/client.rs`, `poser_les_feuillus(None)` appelé par `oublier_les_couleurs` et par `rendre_les_couleurs_du_jeu` (branche du `tick` sans état reçu, avec un repeint si la teinte était posée). Test `le_bouleau_reprend_sa_couleur_en_quittant_le_monde`. |
| F2 deux règles pour le chêne et le bouleau | Corrigé. `ambiance::teinte_feuillus(base, essence, date, force, enneige)`, appelée par `client::colorer` (chêne) et `client::teinte_bouleau` (bouleau) ; une condition d'activation, `client::couleurs_actives` ; `famille_des_couleurs` lue une fois par biome. Écart à la signature demandée : un argument `essence` en plus, pour E3. |
| F3 bouleau sans biome | Corrigé : l'API le permet. `client::BouleauDuBiome` (`BiomeColorResolver`, enregistré par `lib.rs`, `register_color_resolvers`) applique la règle par biome ; `TeinteBouleau::color_in_world` le lit par `level.block_tint`, mêlé sur le rayon des biomes comme le feuillage du chêne. Hors du monde (un bloc porté), la teinte de la famille du joueur. |
| F4 jaunissement trop tard | Corrigé. `ambiance.rs`, `FEUILLAGE_CADUC` : départ à 0,50, premier jour de l'automne. |
| F5 cahier faux sur la jungle et l'acacia | Corrigé au cahier §7.3 : leur feuillage change à moitié, règle de l'herbe. |
| F6 rivières et plages hors de la famille de leurs terres | Corrigé. `client::famille_des_couleurs` : rivière et plage prennent la famille du lieu du joueur (`v.famille`, envoyée par le serveur d'après `climat::famille_du_lieu`) ; `froid_du_jeu` : rivière gelée, plage enneigée, rivage de pierre, taïgas et collines venteuses comptent pour froids. Limite au cahier : une rivière loin du joueur prend aussi ses terres. |
| F7 biomes des autres mods | Corrigé. `client::feuillus_ici` : biomes `minecraft:` seulement ; ailleurs, l'ancienne règle. Écrit au cahier. |
| F8 enregistrement du bouleau sans condition | Corrigé avec S3. |
| F9 bêtes hors de leurs biomes de naissance | Corrigé. `domaine/elevage.rs`, `AUTRES_ORIGINES` complété (100 couples bête et biome de plus). Sonde à ×1,4 : vache, mouton, cochon, poule meurent dans la taïga enneigée (aube -47,7 °C ; le jeu les y fait naître), loup dans les badlands boisées (52,4 °C). Survie de froid de la vache, du mouton, du cochon et de la poule à -49 °C (le cochon et la poule étaient à -34, la demande disait « vers -40 » : -40 ne suffisait pas) ; loup à 53 °C. Le test fige les seules sorties gardées (lapin du désert et des badlands l'été). |
| F10 tests manquants | Écrits et passés : `jours_par_saison` à 1, 2 et 3 et passage de 0,999 à 0 et NaN (`le_feuillage_caduc_tient_aux_saisons_courtes_et_aux_positions_limites`) ; saisons coupées (`les_couleurs_n_agissent_qu_avec_les_saisons_du_serveur`) ; `couleurs_biome` par famille (`les_couleurs_suivent_la_famille_du_biome`) ; chêne et bouleau (`le_chene_et_le_bouleau_suivent_la_meme_regle`, `le_bouleau_est_dore_et_en_avance_sur_le_chene`) ; remise du bouleau (F1) ; bêtes sur tous leurs biomes (`les_betes_d_origine_aux_saisons_extremes_selon_la_difficulte`). En plus : `la_teinte_des_feuillus_n_est_pas_diluee`, `l_herbe_d_hiver_temperee_est_paille`, `rivieres_et_plages_prennent_les_terres_du_joueur`, `la_neige_sous_la_cime_tombe_sur_le_sol`, `l_aube_attendue_est_claire_et_suit_l_hiver_choisi`, `l_hiver_s_annonce_trois_jours_avant_et_le_premier_jour`, et ceux de la langue (E12). |

### Cybersécurité et robustesse

| Constat | Suite |
|---|---|
| S1 teinte du bouleau gardée d'un serveur à l'autre | Corrigé avec F1. |
| S2 coût du bouleau inconnu | Mesuré (ci-dessous). Compteurs du mod : `client::Cout`, `noter_le_cout_du_bouleau` (journal toutes les 10 s où des feuilles ont été teintées). |
| S3 bouleau pris même modules coupés | Corrigé. `lib.rs`, `prendre_le_bouleau` : source enregistrée seulement si saisons, ambiance et feuillus sont allumés ; ligne au journal (« bouleau : teinte prise par le mod… », et si les réglages étaient lus). Limite vue en jeu : l'enregistrement passe **avant** la lecture du fichier de réglages (journal de l'essai : « réglages pas encore lus, valeurs par défaut ») ; il suit donc les valeurs par défaut, où tout est allumé. Un fichier qui coupe les feuillus n'enlève pas la source, mais `poser_les_feuillus(None)` y rend la couleur du jeu au bouleau ; seul reste le petit coût mesuré en S2. Limite avec un autre mod écrite au cahier et dans le commentaire du crochet. |
| S4 le repeint ne change rien si aucune couleur de biome ne change | Commentaire dans `client::rafraichir_couleurs` : défaut accepté, rare, l'API n'a pas de reconstruction forcée. |
| S5 état mutable lu par les ouvriers du maillage | Commentaire au-dessus de `FEUILLUS_ACTIFS` : ce que le contrat dit, ce que le mod suppose, comment le recontrôler à chaque montée du SDK. |
| S6 couleurs d'après les réglages du client | Corrigé. `jeu/etat.rs`, bit `SAISONS_DU_SERVEUR` (0x20) de l'octet `tropiques`, posé par `code_tropiques` ; `client::couleurs_actives` le lit. Test adapté `l_octet_des_tropiques_garde_le_conseil_et_fait_l_aller_retour`. |
| S7 plages des bêtes au-delà de ×1,4 | Corrigé. `reglages.rs`, `AMPLITUDE_PLAGES_BETES`, `au_dela_des_plages_des_betes`, et commentaire du réglage ; `serveur::noter_le_climat` écrit un avertissement au journal au-delà. |

### Essais

- `cargo test --lib` : 516 réussis, 0 échec, 4 ignorés (avec la contre-revue passe 5, voir `revue-antigravity-generale.md`).
- `cargo clippy --all-targets` : seul l'avertissement de `src/jeu/ecran_titre.rs`, hors du lot.

### Essai en jeu (16/12/2026)

Instance `essai-realistic-survival`, monde `essai-lot-a1`, hors écran, le mod seul. Le `.hmod` installé est vérifié par son empreinte md5 avant chaque essai ; un premier passage de l'étape des bouleaux, fait avec le mod d'une autre session installé entre-temps, n'est pas compté et a été refait. Fichier de réglages de l'instance inchangé (comparé à sa copie avant essai).

- **Annonce de l'hiver** : `survie saison fixer 82` donne « L'hiver arrive dans trois jours : aubes vers -10 °C ici… » ; `fixer 85`, « L'hiver arrive : aubes vers -10 °C ici… ». `/survie meteo` en hiver en forêt : « Cette nuit : jusqu'à -10 °C ».
- **Journal du bouleau** : « teinte prise par le mod, au rythme des saisons (réglages pas encore lus, valeurs par défaut) » (voir S3).
- **S2, coût du bouleau**, en forêt de bouleaux (compteurs du mod, `logs/realistic_survival-bouleau.txt`) :

| Mesure | Au repos (20 s) | Pendant un repeint |
|---|---|---|
| Feuilles teintes | 214 en 0,40 ms | 13 797 + 792 en 32,71 + 1,39 ms (2,3 µs par feuille, mélange du jeu compris) |
| Couleurs de biome | 1 117 en 0,30 ms | 63 433 + 4 013 en 24,84 + 1,02 ms (0,4 µs chacune) |
| Images par seconde | 30 (plafond) | 30 |
| Fil principal, moyenne (p99) | 2,25 ms (3,35) | 2,98 ms (6,05) |

  Environ 34 ms de travail par repeint, réparties sur les ouvriers du maillage : négligeable. En forêt mêlée, au point d'arrivée : 4 894 + 390 feuilles en 12,14 + 1,09 ms, 24 572 + 2 000 couleurs en 8,95 + 0,83 ms.

- **Savane** (contre-revue passe 5, AMP-B1) : en hiver, ciel et brume d'hiver présents ; `/survie meteo` dit « rien ne tombe » alors que le monde a la pluie, avant et après avoir quitté puis rouvert le monde (la famille savane se relit bien, elle ne devient plus l'End). Sous la pluie du monde, le ciel de la savane est gris, comme celui du désert dans le jeu : le mod ne masque la pluie que là où le jeu la dessine (rivière, plage). À trancher : masquer aussi le ciel de pluie en savane et au désert.

Captures (gardées hors du dépôt, dans le dossier temporaire de la session d'essai) :

| Capture | Ce qu'on voit |
|---|---|
| `foret-automne-debut.png` | Encore vert, léger jaunissement. |
| `foret-automne-coeur.png` | Chêne brun-roux ; bouleau moutarde olive plutôt que doré vif. |
| `foret-automne-fin.png` | Fin de l'automne, brun. |
| `bouleaux-automne-coeur.png` | Forêt de bouleaux au cœur de l'automne. |
| `foret-hiver-coeur-neige.png` | Cimes gris olive sombre, plus sombres que `9A8470` attendu ; neige au sol sous les arbres. |
| `foret-hiver-sous-les-arbres.png` | Neige sous la cime des feuillus. |
| `foret-printemps-reverdi.png` | Reverdi. |
| `savane-hiver-matin.png`, `savane-hiver-midi.png`, `savane-hiver-soir.png` | Savane en hiver, ciel et brume. |
| `savane-hiver-apres-reconnexion.png` | Même lieu après réouverture du monde, pluie du monde en cours. |

Pas valables : `lisiere-epiceas-automne*.png` (la téléportation vers la lisière n'a pas pris : chunks non chargés, puis le pilote s'est figé deux fois après une téléportation près de 3254 -479), `riviere-foret-hiver.png` et `riviere-foret-hiver-0.png`, `-90.png`, `-180.png` (le joueur a coulé : vues sous l'eau). La rivière en forêt l'hiver n'est donc pas vue en jeu.

Remarques visuelles, à faire juger : le bouleau lit moutarde olive plutôt que doré, et les cimes d'hiver sont plus sombres qu'attendu (le mélange du jeu avec la texture des feuilles assombrit `9A8470`).

### Bouleau plus doré, cimes d'hiver plus claires (16/12/2026, demande de Kolann : « plus doré et clair »)

La texture des feuilles du jeu, grise et mouchetée de sombre, multiplie la teinte : la couleur vue à l'écran est
nettement plus sombre que la constante. Les constantes visent donc la couleur affichée.

- `domaine/ambiance.rs` :
  - `DORE` passe de `D8B030` à `FFD039` (même rapport rouge sur vert, 1,23, à pleine lumière) ;
  - `Essence::part` : le bouleau prend la couleur de la saison à 95 % au lieu de 80 % (le vert du bouleau du jeu,
    gardé à 20 %, tirait l'or vers le moutarde olive) ;
  - `BRUN_GRIS` passe de `9A8470` à `E7C6A8` (une fois et demie la lumière, même teinte) ;
  - le chêne en automne ne change pas.
- Tests :
  - `le_bouleau_est_dore_et_en_avance_sur_le_chene` : part de 95 %, teinte où le rouge passe le vert d'au moins 15 %,
    bleu bas, rouge au-dessus de 230 ;
  - `la_teinte_des_feuillus_n_est_pas_diluee` : la teinte d'hiver a au moins 1,3 fois la lumière de `9A8470` ;
  - les bornes de part (0,95) sont ajustées.
- En jeu (instance d'essai, monde `essai-lot-a1`, la forêt en 1858 -2040, midi, même lieu en automne et en hiver ;
  captures dans `docs/revues/captures/passe5/`) :
  - `feuillus-automne-coeur.png`, `feuillus-automne-coeur-dessus.png` (jour 69) : les bouleaux sont jaune doré, bien
    séparés des chênes brun-roux. Au 9ᵉ décile des pixels d'une cime de bouleau au soleil : `766227`, contre `493E17`
    sur la capture d'avant (lumière et cadrage différents : ordre de grandeur seulement).
  - `feuillus-hiver-coeur.png`, `feuillus-hiver-coeur-dessus.png` (jour 98) : cimes gris-brun clair, taupe, au lieu
    de l'olive-gris foncé. Pixels les plus clairs (5 %) : `716A53`.
- **Limite** : la teinte ne peut pas dépasser 255 par canal. À la médiane des pixels, une cime reste environ deux fois
  plus sombre que la constante, à cause des taches sombres de la texture. `D8B030` et `9A8470` ne sont atteints que
  par les pixels les plus clairs. Pour aller plus loin, il faudrait une texture de feuilles plus claire dans le pack
  du mod : c'est à décider par Kolann.
- Le bouleau en hiver, mêlé à 95 % de brun-gris clair, paraît légèrement rosé à côté des chênes : à juger.
