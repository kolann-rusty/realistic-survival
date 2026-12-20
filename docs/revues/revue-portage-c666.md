# Revue du portage sur la Nightly du 20/12 (c666da0), 0.1.0-alpha.2

Trois relectures indépendantes de `main..lot-nightly-c666`, puis un essai en jeu.

## Constats

| Constat | Suite |
|---|---|
| Ergonomie 1 (majeur) : le README laissait croire que le registre propose la version portée | Corrigé (`dffa5c8`) |
| Ergonomie 2 (majeur) : le lecteur ne savait pas quelle version prendre, ni protéger son monde | Corrigé (`3b140bc`) |
| Ergonomie 3 : date de portage et instance d'essai fausses dans ARCHITECTURE.md | Corrigé (`00862ff`) |
| Ergonomie 4 (mineur) : double espace dans le README | Corrigé (`dffa5c8`) |
| Fonctionnel 1 : la bouilloire n'était plus « solide » ; un seau d'eau l'aurait détruite | Corrigé (`cb387ad`, `1814b90`), avec un test |
| En jeu 1 (bloquant) : le monde plantait à l'ouverture sur la condition de butin `block_state_property` | Corrigé (`0334fc2`), avec un test |
| Cybersécurité | Conforme |
| Six éléments du SDK signalés par le lanceur | Sans effet sur le code (relecture fonctionnelle) |

## Améliorations c666da0 ajoutées après relecture

| Amélioration | Détail | Commit |
|---|---|---|
| Nuages de saison, d'hiver et d'orage | `domaine::ambiance::teinte_nuages` branché sur `compute_cloud_color` (composantes finies `0..=1`, Nether/End intacts) | `34aec05` |
| Masquage local pluie / éclaboussures / son | `domaine::ambiance::masquer_meteo_jeu` branché sur `render_weather` et `tick_weather_effects` (neige du mod, grotte, rivière/plage de désert, heure sèche des tropiques) | `58fdc81` |
| Filtres et réverbération audio météo / vent | `domaine::ambiance::effets_son_meteo` branché sur `play_sound` (`SoundEffects`, cache atomique sans verrou `ETAT_SON` : passe-bas + `room` à l'abri, passe-bas + `cavern` sous terre, musiques et filtres tiers intacts) | `8670e57` |

Non retenus sur ce lot (vérifiés dans le SDK `c666da0`) :
- `can_see_sky` reste `Side: server` (`None` côté client) — le mod envoie déjà `sous_terre` et `abri` depuis le serveur.
- `GoalContext::add_delta_movement` / `set_delta_movement` ne s'appliquent qu'aux buts personnalisés d'un mod, pas à la vitesse de marche vanilla des animaux.
- Aucun hook `natural_regen` / `difficulty_damage` n'est exposé dans le SDK `c666da0`.

## Essai en jeu (c666da0, hors écran, son coupé, copie d'un monde d'essai)

- Le jeu signale le changement de version du mod et propose une sauvegarde ; le monde s'ouvre.
- `/survie saison` et `/survie` répondent ; le HUD s'affiche en survie.
- Seau d'eau visé sur la case : l'eau est posée si la case est vide, la bouilloire reste intacte.
- La bouilloire salée rend la bouilloire et le sel.

## Non essayé

Carnet, écran titre à l'écran, multijoueur, rendu en jeu des 3 nouveaux hooks `c666da0` (`compute_cloud_color`, `render_weather`/`tick_weather_effects`, `play_sound`), et les autres mécaniques en jeu.
