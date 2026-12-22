# Revue du lot « lait, œufs et laine », 22/12/2026

Un relecteur indépendant, en lecture seule, sur `335ef9f..6a55141`, trois angles : fonctionnel, ergonomie, robustesse.

## Constats corrigés

| Constat | Commit |
|---|---|
| F1 : un distributeur tond un mouton trop stressé, et reçoit toute la laine d'un mouton à demi stressé | `f92b48a`, `b2cabfe`, `056c3c9` |
| F2, F3 : données de chaque mouton lues en toute saison ; test du monde du dessus écrit deux fois | `d06f856` |
| E1 : le refus donnait une cause de stress parfois fausse | `3f7e10a` |
| E2 : longue attente du lait dite en heures | `5db0251` |
| E3 : pas d'avertissement pour une tonte d'automne | `e451fcd` |
| E4 : README muet sur la chèvre, le champimeuh et l'étable éclairée | `d0cdbee` |
| F5 : part de laine laissée par le stress non testée | `d2f3252` |

## Écartés ou laissés

- F3, tirage au sort proche de celui des naissances : deux lignes, laissées.
- F4, « ×1,2 après un veau » : le lait de printemps vaut pour toute vache, sans attendre un veau. Simplification.
- F5, refus de tonte et bête sans saison : vérifiés en jeu ou par lecture, sans test unitaire.
- S1, seau de lait fantôme : pas en solo (inventaire du client relu après un refus). Non essayé en réseau local.
- S2, soupe tirée d'un champimeuh avec un bol : reste sans limite, à trancher par l'auteur.
- Les produits gardent leur sort même pendant les jours de grâce : seul le stress y est suspendu.

## Vu en jeu (instance d'essai, hors écran)

- Œufs de 40 poules : 40 l'été, 51 au printemps, 26 en automne, 13 l'hiver, 32 l'hiver en étable éclairée, 8 sans lumière.
- Lait : second seau refusé, attente de deux jours l'hiver, quatre à 37 et 42 de stress, refus à 65.
- Mouton : avis d'automne et d'hiver ; tondu, son confort passe de −10 à 0 °C l'hiver ; tonte refusée à 64 et 89.
- Distributeur : 29 blocs en 15 tontes au calme, 22 en 20 tontes à 39 de stress, aucun à 89.
