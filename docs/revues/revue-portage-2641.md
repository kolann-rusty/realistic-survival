# Revue du portage sur la Nightly du 24/12 (ee172b7, Minecraft 26.4.1), 0.1.0-alpha.4

Deux relectures indépendantes de `lot-air..lot-2641` (fonctionnel et factorisation ; ergonomie et
cybersécurité), puis deux passages en jeu.

Portage : `0741997` (SDK, version, documents) et `579ec4f` (blocs, biome et monstre de 26.4).

## Constats

| Constat | Suite |
|---|---|
| Fonctionnel 1 (moyen) : la neige du jeu, posée sur la glace compactée depuis 26.4, ne fondait jamais | Corrigé (`7dd0f43`), avec un test ; vu en jeu |
| Fonctionnel 2 et ergonomie 1 (moyen) : une grotte de glace est à 12 °C comme une autre grotte | Tranché par l'auteur : -30 °C (voir « Grottes de glace ») |
| Fonctionnel 3 (mineur) : `attack_entity` se déclenche aussi pour les cibles secondaires | Écarté : la musique de combat s'arme un peu plus souvent, sans autre effet |
| Fonctionnel 4 (mineur) : une glace taillée ralentissait la fonte de la glace voisine | Corrigé (`a95f23e`), sans test propre |
| Fonctionnel 5 et ergonomie 3 (mineur) : glaçon et stalactite classés à l'inverse | Corrigé (`b63b290`), avec un test |
| Fonctionnel 6 (mineur) : pas de test pour le givré | Corrigé (`67326bf`) ; `flowing_water` dans le test de `mer.rs` laissé, sans effet |
| Ergonomie 2 (mineur) : tailler la glace compactée lui fait perdre son froid, sans avertissement | Ouvert |
| Ergonomie 4 et 6 : retour en 26.3 non annoncé, version imprécise dans ARCHITECTURE | Corrigé (`ac152b5`) ; les commentaires « Horizon c666da0 » du code datent l'arrivée d'un crochet et restent |
| Ergonomie 5 : choisir une ancienne version par *Install from GitHub* | Vérifié le 24/12/2026 sur des instances neuves : l'alpha.4 et l'alpha.3 s'installent et se compilent depuis leur lien de release |
| Cybersécurité | Conforme ; dépendances inchangées, aucune trace personnelle |

## Essai en jeu (ee172b7, hors écran, son coupé, instance d'essai)

- Monde créé en 26.3 : le jeu signale le changement de version du mod, propose une sauvegarde, et le monde s'ouvre.
- Aucun fichier de données du mod ignoré au chargement, ni erreur ni panic au journal.
- Les 17 tables de butin des blocs du mod donnent leur objet ; `/survie`, `/survie saison`, `/survie sol` et
  `/survie elevage` répondent ; HUD, bulles d'air ternies et température d'un coffre affichés.
- Neige du jeu en plein air à 5 °C, 9 cases de chaque : 2 restent sur la glace compactée, 4 sur l'herbe, 9 sur les
  planches (décor gardé).
- Tonte au distributeur : 8 laines en 4 tontes.
- Pièce close creusée dans une grotte de glace naturelle : -3 °C dedans, 12 °C dehors (avant le passage à -12 °C) ; aucun bloc de glace fondu
  après environ deux jours de jeu.

Le premier passage portait sur `579ec4f`, le second sur `b63b290` et la suite (même code de jeu).

## Grottes de glace à -12 °C (`9aec202`, `b5946f2`)

Réglage `[climat] temperature_grotte_glace`. Une relecture indépendante de `9aec202` ; `b5946f2` n'a pas été relu.

| Constat | Suite |
|---|---|
| 1 (majeur) : à -12 °C, un joueur sec sans vêtements est ralenti mais ne perd pas de vie | Ouvert : choix de l'auteur |
| 2 (moyen) : climat gardé par tranche de chunk, un coffre ou une bête d'une grotte voisine prenait -12 °C | Corrigé (`b5946f2`) : biome lu au bloc près. Les cultures, la neige et le gel gardent la tranche |
| 3 (moyen) : saut de 24 °C à la frontière | Corrigé (`b5946f2`) : moyenne sur 4 blocs de chaque côté |
| 4 (moyen) : le froid s'effaçait sous un plafond haut | Corrigé (`b5946f2`) : 64 blocs regardés au lieu de 24 |
| 5 à 7 (mineurs) : commentaires, bornes du réglage, tests | Corrigé (`b5946f2`), sauf un test de survie du joueur |

En jeu (été) : 12, -5, -9 puis -12 °C en traversant la frontière ; -12 °C dans une grotte naturelle et dans une salle
de 24 blocs de haut ; grottes voisines d'un autre biome inchangées. Joueur habitué au
froid, sec et sans vêtements : 35,8 à 34,6 °C de corps en un peu plus de 6 minutes (hypothermie), vie intacte.

### Passage à -30 °C (`5578f7f`)

Demandé par l'auteur le 24/12/2026. 666 tests passent. Une relecture indépendante de `b5946f2`, faite avec -30 °C en vue ;
`5578f7f` a été relu avant publication (voir « Relecture avant publication »).

| Constat | Suite |
|---|---|
| F1 (majeur) : un joueur nu déjà habitué au froid se stabilise à 32,08 °C de corps, au-dessus du seuil de dégâts (32) ; celui qui mine ou sprinte sans arrêt aussi | Accepté par l'auteur (24/12/2026) : -30 °C est gardé, -35 °C écarté |
| F2 (moyen) : frontière en un saut d'environ 30 °C | Corrigé (`5578f7f`) : huit points, quatre marches |
| F3 (moyen) : dans l'eau d'une grotte de glace, on ressent 0 °C | Ouvert, défaut ancien |
| F4 (moyen) : âne, abeille, tatou, tortue, renifleur, grenouille et dromadaire n'y survivent pas ; cheval et mule sont à leur limite exacte | Ouvert : choix de l'auteur |
| C2 (mineur) : `lecture::sous_terre` sans appelant | Supprimé (`5578f7f`) |
| F5 à F8, C1 (mineurs) : hauteur de recherche qui change à la frontière, tranche de chunk pour les cultures, zone thermique d'une grotte voisine, puits ouvert, lectures de biome du vent | Laissés, notés ici |
| R1 (mineur) : un fichier de réglages déjà écrit garderait -12 | Écarté : absent du fichier d'essai, version jamais publiée |

En jeu (été) : air à 12, 2, -14, -20, -25 puis -30 °C en traversant la frontière. Corps mis à 31,8 °C, faim à 11 : 6 points de
vie perdus en 24 s ; rassasié, la régénération du jeu compense. Corps mis à 32,1 °C, joueur habitué au froid : aucun dégât.
Ensemble de fourrure, corps mis à 36 °C : stable sur 14 s (frissons), aucun dégât. La descente complète depuis 37 °C est
calculée (test `une_grotte_de_glace_blesse_sans_fourrure`), pas jouée. Chauffage d'un abri à -30 °C : non essayé.

## Relecture avant publication, 24/12/2026

Une relecture indépendante de `5578f7f` et de tout ce qui sépare l'alpha.3 de l'alpha.4. Aucun constat bloquant ; aucune
trace personnelle dans les fichiers, les messages et les auteurs des commits.

| Constat (tous mineurs) | Suite |
|---|---|
| Les quatre marches de la frontière ne valent que pour une frontière droite ; en biais, une marche peut atteindre 21 °C (25 °C à Y −64) | Ouvert : seul l'air affiché saute, le corps suit lentement |
| Huit lectures de biome dès que le ciel est caché, même loin d'une grotte de glace | Laissé, coût non mesuré |
| -30 °C non annoncé aux joueurs | Corrigé : README |
| Traite refusée : un client distant peut voir un seau plein que le serveur n'a pas donné | Ouvert, supposé, multijoueur non essayé |
| Un four déjà bloqué sous l'alpha.3 le reste tant qu'on ne le vide pas à la main ; un vivre déplacé sous l'alpha.3 peut ne pas s'empiler avec un vivre déplacé sous l'alpha.4 | Laissés, sans perte |

En jeu (ee172b7) : la copie d'un monde commencé sous l'alpha.1 en 26.3 s'ouvre après l'avertissement et la sauvegarde
proposés par le jeu ; position, inventaire, saison et état du corps présents, aucune erreur du mod au journal.

## Non essayé

Multijoueur, écoute des sons, écran titre, carnet, récolte de lait et d'œufs, effet du givré sur la température du
corps, partie longue. Contrôle croisé par l'autre orchestrateur : non fait.
