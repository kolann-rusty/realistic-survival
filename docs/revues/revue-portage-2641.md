# Revue du portage sur la Nightly du 24/12 (ee172b7, Minecraft 26.4.1), 0.1.0-alpha.4

Deux relectures indépendantes de `lot-air..lot-2641` (fonctionnel et factorisation ; ergonomie et
cybersécurité), puis deux passages en jeu.

Portage : `0741997` (SDK, version, documents) et `579ec4f` (blocs, biome et monstre de 26.4).

## Constats

| Constat | Suite |
|---|---|
| Fonctionnel 1 (moyen) : la neige du jeu, posée sur la glace compactée depuis 26.4, ne fondait jamais | Corrigé (`7dd0f43`), avec un test ; vu en jeu |
| Fonctionnel 2 et ergonomie 1 (moyen) : une grotte de glace est à 12 °C comme une autre grotte | Ouvert : choix de jeu à trancher par l'auteur. La fonte crainte n'a pas été vue en jeu (voir plus bas) |
| Fonctionnel 3 (mineur) : `attack_entity` se déclenche aussi pour les cibles secondaires | Écarté : la musique de combat s'arme un peu plus souvent, sans autre effet |
| Fonctionnel 4 (mineur) : une glace taillée ralentissait la fonte de la glace voisine | Corrigé (`a95f23e`), sans test propre |
| Fonctionnel 5 et ergonomie 3 (mineur) : glaçon et stalactite classés à l'inverse | Corrigé (`b63b290`), avec un test |
| Fonctionnel 6 (mineur) : pas de test pour le givré | Corrigé (`67326bf`) ; `flowing_water` dans le test de `mer.rs` laissé, sans effet |
| Ergonomie 2 (mineur) : tailler la glace compactée lui fait perdre son froid, sans avertissement | Ouvert, avec le choix sur les grottes de glace |
| Ergonomie 4 et 6 : retour en 26.3 non annoncé, version imprécise dans ARCHITECTURE | Corrigé (`ac152b5`) ; les commentaires « Horizon c666da0 » du code datent l'arrivée d'un crochet et restent |
| Ergonomie 5 : choisir une ancienne version par *Install from GitHub* | Non vérifié, à essayer avant publication |
| Cybersécurité | Conforme ; dépendances inchangées, aucune trace personnelle |

## Essai en jeu (ee172b7, hors écran, son coupé, instance d'essai)

- Monde créé en 26.3 : le jeu signale le changement de version du mod, propose une sauvegarde, et le monde s'ouvre.
- Aucun fichier de données du mod ignoré au chargement, ni erreur ni panic au journal.
- Les 17 tables de butin des blocs du mod donnent leur objet ; `/survie`, `/survie saison`, `/survie sol` et
  `/survie elevage` répondent ; HUD, bulles d'air ternies et température d'un coffre affichés.
- Neige du jeu en plein air à 5 °C, 9 cases de chaque : 2 restent sur la glace compactée, 4 sur l'herbe, 9 sur les
  planches (décor gardé).
- Tonte au distributeur : 8 laines en 4 tontes.
- Pièce close creusée dans une grotte de glace naturelle : -3 °C dedans, 12 °C dehors ; aucun bloc de glace fondu
  après environ deux jours de jeu.

Le premier passage portait sur `579ec4f`, le second sur `b63b290` et la suite (même code de jeu).

## Non essayé

Multijoueur, écoute des sons, écran titre, carnet, récolte de lait et d'œufs, effet du givré sur la température du
corps, partie longue. Contrôle croisé par l'autre orchestrateur : non fait, à faire avant publication.
