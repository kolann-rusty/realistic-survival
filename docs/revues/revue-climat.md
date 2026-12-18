# Revue adverse — recalage du climat (13/12/2026)

Demande de Kolann : *« Revois condition climatique pour les rendre plus proche de la réalité. Forêt française au printemps = plutôt 12 ° »*.

## Le changement

- **Moyenne annuelle** (`domaine/climat.rs`, `temperature_biome`). L'ancienne formule `25 × t − 5` est remplacée par des moyennes annuelles réelles 1991-2020 :
  - forêt 11,5 °C, plaine 12,5, taïga 4 ;
  - désert 24, jungle et savane 26 ;
  - océans de -3 à 25 selon leur nom.
- **Saisons** (`domaine/saisons.rs`, `coeurs_saison`). Écarts aux normales de janvier, avril, juillet et octobre ; pour un climat tempéré : -7, -0,5, +8 et +1.
- **Écart du jour.** Désert ±10, forêt ±4,4. Le rayonnement des nuits claires (jusqu'à -2 °C) n'a plus de saut à 6 h et 18 h.
- **Pluie et orage.** -1,5 et -3 °C au lieu de -3 et -5.
- **Vagues** (`domaine/meteo.rs`). Vagues de froid de -6 à -11 °C. Vent de pluie de 15 à 35 km/h.
- **Ressenti.**
  - Le vent suit l'indice de Météo-France et d'Environnement Canada, sans saut à 4,8 km/h ni à 15 °C.
  - Le soleil varie avec l'heure.
  - La mouillure est continue : -6 °C trempé à froid, rafraîchit au-dessus de 28 °C.
- **Lissage** (`Profil`, `jeu/lecture.rs`). Moyenne, saisons et écart du jour sont calculés pour cinq points (le point et quatre voisins à 32 blocs), puis moyennés.
- **Explications au joueur.**
  - `/survie` explique le ressenti : « Ressenti : air 7 · vent -3 · habits trempés -4 ».
  - L'affichage montre l'air quand il s'écarte d'au moins 4 °C du ressenti.

## Vérifications

| Vérification | Résultat |
|---|---|
| `cargo test --lib` | 78 tests réussis. Normales de la forêt mois par mois, lisière plaine et désert, taïga et forêt, vent, mouillure, NaN, rayonnement |
| `cargo clippy --all-targets` | 3 remarques, toutes antérieures au recalage |
| Construction | `native-11cd443-8f91ab150772` (essais en jeu), puis `native-11cd443-cb13df1daea9` après des retouches de commentaires de configuration ; cinq mods |

En jeu (client hors écran, monde « essai-survie ») :

| Moment, temps | Air | Ressenti | Remarque |
|---|---|---|---|
| Cœur du printemps, beau, 14 h | 14 °C | 17 °C | |
| Cœur du printemps, beau, aube | 3 °C | 2 °C | |
| Début du printemps, beau, 14 h | 12 °C | 15 °C | |
| Début du printemps, beau, aube | 2 °C | 2 °C | |
| Début du printemps, orage, 14 h | 6 °C | -3 °C | trempé, vent 37 km/h |
| Cœur du printemps, pluie, aube | 7 °C | -1 °C | « vent -3 · habits trempés -4 » |

Dans tous ces cas, le corps reste normal (36,8 à 37 °C).

## Constats

Trois relecteurs indépendants ont reçu le code, pas la conclusion de l'auteur. Le dossier n'est pas un dépôt Git : il n'y a donc pas de commit par constat, et chaque correction est citée par son fichier.

### Factorisation et fonctionnel

| # | Constat | Suite |
|---|---|---|
| F1 | Les valeurs fixes (désert, jungle, océans) échappaient au lissage : 11,5 °C de saut à une lisière | **corrigé** : `Profil::du_biome` par voisin, puis `Profil::lisser` (`climat.rs`, `lecture.rs`) ; test `une_lisiere_ne_fait_pas_sauter_la_temperature` |
| F2 | Changer de famille faisait sauter la saison et l'écart du jour (plaine et plage +6 °C, taïga et forêt 7 °C d'hiver) | **corrigé** : saisons et écart du jour lissés avec la moyenne ; fondu taïga-forêt de 0,2 à 0,4 |
| F3 | Vent coupé net sous 4,8 km/h | **corrigé** : effet proportionnel de 0 à 4,8 km/h ; test de continuité |
| F4 | Rayonnement nocturne cumulé à la pluie quand le module Météo est coupé | **corrigé** : une seule règle `couvert` = pluie sur le point ou nuages de la météo du mod |
| F5 | Règle de neige écrite deux fois ; l'orage est ignoré pour les cultures | **en partie** : `climat::neige` est unique. L'orage des cultures est **reporté** : le hook de pousse ne reçoit pas l'hôte du monde |
| F6 | Table plate au-delà de 1 ; NaN rendu sans signal | **corrigé** : la table va jusqu'à 2 (26 °C) ; les NaN sont filtrés à la source (`lecture::proprietes`) |
| F7 | « ocean » cherché dans tout le nom (biomes de mods) | **corrigé** : le nom doit finir par « ocean » (`saisons.rs`, `climat.rs`) |
| F8 | Chiffres de la note 08 et du test en désaccord | **corrigé** : la note donne les valeurs du modèle et les normales qui servent au test |
| F9 | Poules et cochons stressés presque toutes les nuits de printemps ; pommes de terre gelées à l'aube de mars par une vague froide | **reporté, à arbitrer par Kolann** : réaliste pour des bêtes dehors, mais cela demande l'étable (R12) ou des seuils sur la moyenne du jour |
| F10 | Tests manquants | **corrigé** : océans, badlands, rivière, interpolation, lisières, rayonnement, Météo coupée, NaN |

### Ergonomie

| # | Constat | Suite |
|---|---|---|
| E1 | L'affichage montre le ressenti sans l'air ni la cause | **corrigé** : « ressenti -1 °C (air 7 °C) » dès 4 °C d'écart ; « mouillé » s'affiche aussi saisons coupées (`client.rs`) |
| E2 | `/survie` n'explique pas l'écart | **corrigé** : ligne « Ressenti : air · vent · soleil · habits trempés · feu » (`commandes.rs`, `DetailRessenti`) |
| E3 | `/survie meteo` ne donne que le vent moyen | **en partie** : l'effet réel du vent est dans la ligne Ressenti ; le vent du moment n'est pas affiché |
| E4 | Mouillure calculée après le vent, sans le dire | **corrigé** : commentaire de `detail_ressenti` ; c'est voulu, les habits trempés refroidissent plus dans le vent |
| E5 | Aucun avertissement avant 36,5 °C de corps | **reporté** : cela relève du modèle du corps, pas du climat |
| E6 | Commentaire `[biomes]` incomplet | **corrigé** : toutes les valeurs par défaut et l'effet du lissage (`reglages.rs`) |
| E7 | La surcharge de biome est mal expliquée | **corrigé** : ce qui s'ajoute, la saison de la famille, et la surcharge sans effet sous terre |
| E8 | Commentaires de `confort_bas` et de `temperature_cave` | **corrigé** |

### Sécurité et robustesse

| # | Constat | Suite |
|---|---|---|
| S1 | Une humidité NaN d'un biome empoisonne le corps | **corrigé** : filtre `is_finite` dans `lecture::proprietes`, garde-fou dans `tick_joueur` (tour ignoré, une ligne au journal) |
| S2 | Température vanilla NaN ou démesurée | **corrigé** : filtrée, bornée de -2 à 3 |
| S3 | Un vent NaN lu comme un vent maximal | **corrigé** : NaN égale aucun effet ; test |
| S4 | `interpoler` panique sur une table vide | **corrigé** : tableau de taille fixe, vérifié à la compilation |
| S5 | Allocations par tentative de pousse | **reporté** : antérieur au recalage ; à traiter avec R13 (cache du climat) |
| S6 | Allocations par joueur et par seconde | **reporté** : même raison |
| S7 | Clé `'mymod:glacier'` ou en majuscules acceptée en silence | **corrigé** : apostrophes retirées, caractères vérifiés, refus dans le journal ; test |
| S8 | Surcharge jusqu'à 120 °C, sans lissage | **corrigé** : bornée de -50 à 50 °C et lissée avec les voisins |
