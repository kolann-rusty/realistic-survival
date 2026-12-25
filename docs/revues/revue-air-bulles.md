# Revue du lot « air » (bulles, souffle, vertiges, mauvaise nuit), 22/12/2026

Trois relecteurs indépendants, en lecture seule, sur `lot-peremption..lot-air` : fonctionnel, ergonomie, sécurité.

## Constats corrigés

| Constat | Commit |
|---|---|
| Air montré non mis à jour sans température, soif ni nutrition (fonctionnel 1, ergonomie 4, sécurité 1) | `214b4f7` |
| Bulle vide presque invisible, ne couvrant pas la rangée du jeu (ergonomie 1, fonctionnel 4) | `67a428c` |
| Des bulles restent alors que la vie baisse : la rangée tremble (ergonomie 2) | `65a5525` |
| Seuils des paliers recopiés (fonctionnel 6) | `e4448a3` |
| Souffle entendu en pause (fonctionnel 3) | `e96cc24` |
| Souffle relancé à chaque sortie d'eau (fonctionnel 5) | `88e9675` |
| Gêne permanente en mine profonde : un souffle toutes les 25 s, plus bas (ergonomie 5) | `79d4103` |
| Réveil « lourd » sans conseil (ergonomie 7) | `4bc3ef7` |
| Pas de sous-titres (ergonomie 3) | `2f56246` |
| Nouveauté non expliquée dans le README (ergonomie 6) | `5e2ff72` |
| Tests du champ `air` (fonctionnel 7) | `4135cf3` |

## Écartés ou laissés

- Le handicap au réveil ne vaut que pour une pièce close (fonctionnel 2) : règle d'origine, l'air d'une grotte ouverte
  ne « passe pas la nuit ». À trancher par l'auteur.
- Bulles et souffle lisent le seuil brut, les effets ont une marge de 2 % : en remontant, la fatigue peut durer un peu
  après la disparition des bulles.
- La valeur d'air d'un joueur part avec le reste de son état aux clients qui le voient (sécurité 2) : comme tout
  l'état du mod.

## Limites

- Sons provisoires, synthétisés (`outils/souffles.py`), jamais écoutés : à remplacer par des bruitages.
- En jeu (nightly c666da0, hors écran, son à 0) : bulles vues à 75, 54 et 35 % ; vertiges, mauvaise nuit, rangée
  sous 20 % et sons non essayés en jeu.
- Contrôle croisé d'Antigravity (Q143) à demander avant publication.

# Seconde relecture, avant installation, 22/12/2026

Deux relecteurs indépendants, en lecture seule : le lot « air » (`f969a52..6ac6031`) et les corrections des périssables
de l'alpha.3 (`f5d719e..f969a52`). Aucun constat bloquant.

| Constat | Commit |
|---|---|
| A1. Une petite chambre close avec une torche (75 % au matin) devenait une mauvaise nuit : seuil à 70 % | `f3f080f` |
| A2. « Aérez » impossible en profondeur | `9c09779` |
| A3. Sous 20 %, la rangée cachait le souffle qui reste et ne tremblait plus | `1a5819e` |
| A4. Souffle relancé à chaque passage du seuil de 80 % | `26101ac` |
| A5. Le son restait derrière le joueur | `0f458e5` |
| A6. Bulles de l'ancien lieu au retour dans le monde (départ normal ; pas après un arrêt brutal) | `2d0a67e` |
| P1. Un aliment tenu au froid puis rangé au gel gelait d'un coup, pomme de terre perdue | `3e5de2f` |
| P2. L'hiver, chaque aller-retour au coffre froid séparait les piles | `a17a95a` |
| P3. Un four ouvert en cours de cuisson s'arrêtait (reproduit en jeu : sortie marquée, cuisson bloquée) | `eaac1ed` |

Laissés : deux vieilles piles sans `lot`, de part et d'autre d'un changement de jour, restent à part (P4) ; des piles
rangées avant et après la mise à jour de l'alpha.3 ne se rejoignent pas (P5). Aucune perte de vivres.

## Essai en jeu de la seconde relecture

Nightly c666da0, hors écran, son à 0, build `native-c666da0-aaf651f22ac1` : four ouvert en cours de cuisson, la cuisson
continue ; rangée d'air et bulles crevées lisibles à 31 et 44 % ; vertige de 4 s sur 10 à 43 % après une longue exposition ;
nuit à 44 %, réveil avec 2 min de nausée et de faiblesse ; aucune erreur au journal du jeu. Dans une petite pièce à
trois feux, l'air ne reste vicié que 50 s environ avant l'asphyxie : le vertige n'a pas le temps d'y venir. Non essayés
en jeu : l'air sous 20 %, les sons, P1 et P2 (tests unitaires seulement).

## Rectification du 25/12/2026

La contre-revue de l'alpha.4 a montré que E7, A2, P1, P2, P3 et A6 n'étaient pas entièrement corrigés dans l'alpha.3 ni
l'alpha.4. Les corrections sont dans `revue-contre-revue-alpha4.md`.
