# 0001 — Séparer les règles pures des adaptateurs Horizon

- **État** : acceptée
- **Date** : 2026-12-13
- **Décideurs** : Claude, sur la demande de Kolann de « coder le mod en entier »

## Contexte

Le mod porte beaucoup de règles chiffrées (climat, corps, saisons, cultures, bêtes, vivres). L'API
d'Horizon change souvent (une Nightly par semaine) et le seul moyen de faire tourner un hook est de
lancer le jeu. Il faut pouvoir vérifier les règles vite et sans le jeu.

## Critères

Tests rapides et sans jeu ; peu de code à reprendre quand l'API change ; lecture simple pour un
nouveau venu.

## Options considérées

1. **Tout dans les hooks** : simple au début ; règles intestables hors du jeu, couplées à l'API.
2. **Noyau pur `src/domaine/` + adaptateurs `src/jeu/`** : un peu plus de code (structures d'entrée) ;
   règles testées par `cargo test`, seule la couche `jeu` suit l'API.
3. **Deux crates (noyau et mod)** : séparation forcée par le compilateur ; le lanceur compile le projet
   comme un seul paquet et une crate locale de plus complique `native-build`.

## Choix

Option 2. La règle « `src/domaine/` n'importe pas `mod_api` » se vérifie par recherche de texte.

## Conséquences

- Les tests du noyau tournent en quelques secondes.
- Toute lecture du monde passe par `jeu::lecture`, qui remplit des structures du noyau.
- Si la règle de dépendance est enfreinte un jour, passer à l'option 3.
