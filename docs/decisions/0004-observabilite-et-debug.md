# 0004 — Le mod se laisse observer, pour une boucle d'amélioration

- **État** : acceptée par Kolann (direction du 13/12/2026), pas encore codée
- **Date** : 2026-12-13

## Contexte

Kolann veut que Claude puisse collecter le maximum d'informations du mod par l'API, le journal et le MCP, en activant un lancement debug. Le but : une boucle d'amélioration où Claude analyse le mod, en direct ou par le journal, et propose des améliorations.

Constats du 13/12 :
- Le mod écrit par `eprintln!`, et ces lignes n'apparaissent pas dans `logs/latest.log`.
- `/survie` ne montre qu'un résumé.
- Le MCP du lanceur offre déjà beaucoup : `game_state`, `game_events`, `game_logs`, `game_profile`, `game_stats`, `game_memory`, `game_record_start` et `game_repro_export`.

## Critères

- Tout ce que le mod décide doit pouvoir se relire, avec ses entrées.
- Rien ne doit coûter en partie normale.
- Pas de donnée personnelle dans les traces.
- Les traces doivent se rapprocher des événements et des profils du MCP.

## Options

1. **Journal seul, toujours bavard.** Simple, mais il noie le jeu et coûte en partie normale.
2. **Debug par thème, coupé par défaut, plus des commandes d'instantané** (choisie).
3. **Serveur de télémétrie propre au mod** (port réseau, fichier de mesures). Trop lourd, et c'est une surface d'attaque de plus dans un code natif.

## Choix

Option 2 :
- **Section `[debug]`** de la configuration : un drapeau par thème (`climat`, `corps`, `cultures`, `betes`, `abri`, `perf`) et un plafond de lignes par seconde.
- **Commandes** `/survie debug on|off <thème>` et `/survie debug etat` (instantané JSON), réservées aux opérateurs.
- **Lignes du journal** : `[realistic_survival] DBG <thème> {json}`, écrites par la caisse `log` (le canal du SDK, à vérifier). Le temps est en ticks ; le joueur est désigné par la fin de son UUID.
- **Mesure du coût** de chaque hook dans le thème `perf`.
- **Relevés de chaque tour de boucle** rangés dans `docs/mesures/`.

## Conséquences

- Un module adaptateur de plus (`jeu/debug.rs`). Le noyau `domaine/` n'écrit rien : il rend des détails, comme `DetailRessenti`, que l'adaptateur trace.
- Chaque nouvelle règle vient avec sa ligne de trace et, si elle a un état, sa place dans l'instantané.
- La boucle propose, elle n'applique rien : Kolann valide chaque lot de code (règle du projet).
