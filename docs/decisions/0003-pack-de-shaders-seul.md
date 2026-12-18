# 0003 — Le pack de shaders du mod marche seul

- **État** : acceptée
- **Date** : 2026-12-12
- **Décideurs** : Kolann

## Contexte

La balance des blancs et l'exposition de toute l'image demandent un pack de shaders. Horizon dessine
avec un seul pack choisi, et les valeurs de `shader_params` ne vont qu'au pack nommé
`native-<id du mod>`.

## Options considérées

1. **Pack du mod seul** : rendu maîtrisé ; un joueur qui garde son propre pack n'a que le niveau 1
   (ciel, brouillard, couleurs de végétation).
2. **Fusion avec le pack du joueur** (copie de son pack + passe finale du mod) : questions de licence,
   de budget de passes, de mise à jour.

## Choix

Option 1, pour la raison donnée par Kolann : « C'est l'ambiance qu'il faut maîtriser. »

## Conséquences

Deux niveaux seulement : sans shader, et pack du mod. Détail au §7.4 f du document de conception.
