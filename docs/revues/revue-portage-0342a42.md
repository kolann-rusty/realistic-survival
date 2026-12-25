# Revue du portage sur la Nightly du 25/12 (0342a42, Minecraft 26.4.1)

Branche `lot-nightly-0342a42`, partie de `lot-alpha5`. Ni publié, ni versionné : les numéros restent 0.1.0-alpha.4.

Portage : `cdaade5` (épinglage) et `a02e9d9`. Aucun autre changement de code : sur les 2233 éléments de l'API que le mod
utilise, `cargo horizon-mod update` n'en signale qu'un (`text::Text`, qui ne se construit plus champ par champ), et le mod
ne le construit pas ainsi.

`a02e9d9` : `cargo horizon-mod check` échouait, car il compile aussi en WebAssembly, où Horizon ne propose pas
`entity_part` (mouton stressé, `f92b48a`). L'appel est réservé aux constructions natives ; le jeu reçoit le même code.

## Relecture

Une relecture indépendante : diff du mod, et les 401 commits d'Horizon entre `ee172b7` et `0342a42`, triés par titre, une
quarantaine de diffs lus.

| Constat | Suite |
|---|---|
| Moyen : `outils/essai-seul.ps1` visait encore la build du 24/12 | Corrigé, dans le commit de ce compte rendu |
| Mineur : ARCHITECTURE visait encore `ee172b7` | Corrigé, dans le même commit |
| Mineur : README vise encore la Nightly du 24/12 | Ouvert, à faire à la publication : il décrit la version publiée |
| Mineur, supposé : taches de neige au loin hors saison, là où un joueur est passé en hiver (Horizon `999e410`) | Ouvert, non essayé en jeu |

## Essai en jeu (0342a42, hors écran, son à 0, instance d'essai)

- Le monde d'essai de la build précédente s'ouvre ; ni erreur ni panic au journal, aucun avertissement qui vise le mod.
- `/survie`, `/survie saison`, `/survie sol` et `/survie elevage` répondent ; HUD, titre et température d'un coffre affichés.
- Four : trois steaks vus cuits, laissés deux jours, prennent un jour d'âge, stable sur trois ouvertures ; four fermé, la
  marque part et la cuisson suivante s'empile.
- Distributeur : stress 80 pas encore vu, 1 laine ; vu, tonte refusée ; stress 50, 8 laines en 8 tontes ; calme, 20.
- Œufs l'été : 40 pour 40 poules, deux fois.
- Ramassage : trois lots de bœuf font une pile ; inventaire plein, la pile monte à 64 et 3 restent au sol.
- Pièce close à deux feux : l'air tombe à 76 % en une trentaine de secondes, les bulles ternissent.
- Une tisane se boit et rend sa bouteille.

669 tests réussis, 5 ignorés. Non essayés : deux joueurs, un serveur, le pack de textures et un shader, la gourde, la neige
au loin.
