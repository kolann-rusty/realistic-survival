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
