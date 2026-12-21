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
| En jeu 2 (rendu) : le poêle (`realistic_survival:stove`) occultait les murs et le sol adjacents (cube plein hérité de la terre cuite émaillée) | Corrigé (`7402933`) : `occludes: Some(false)` et 3 boîtes `shapes` alignées sur `stove.json`, avec un test ; cheminée inchangée |
| Cybersécurité | Conforme |
| Six éléments du SDK signalés par le lanceur | Sans effet sur le code (relecture fonctionnelle) |

## Améliorations c666da0 ajoutées après relecture

| Amélioration | Détail | Commit |
|---|---|---|
| Nuages de saison, d'hiver et d'orage | `domaine::ambiance::teinte_nuages` branché sur `compute_cloud_color` (composantes finies `0..=1`, Nether/End intacts) | `34aec05` |
| Masquage local pluie / éclaboussures / son | `domaine::ambiance::masquer_meteo_jeu` branché sur `render_weather` et `tick_weather_effects` (neige du mod, grotte, rivière/plage de désert, heure sèche des tropiques) | `58fdc81` |
| Filtres et réverbération audio météo / vent | `domaine::ambiance::effets_son_meteo` branché sur `play_sound` (`SoundEffects`, cache atomique sans verrou `ETAT_SON` : passe-bas + `room` à l'abri ou en maison sans fenêtre, passe-bas + `cavern` en grotte profonde `>= 12` blocs sous la surface, musiques et filtres tiers intacts) | `8670e57`, `1c92f08`, `5d67134` |

Non retenus sur ce lot (vérifiés dans le SDK `c666da0`) :
- `can_see_sky` reste `Side: server` (`None` côté client) — le mod envoie déjà `sous_terre` et `abri` depuis le serveur.
- `GoalContext::add_delta_movement` / `set_delta_movement` ne s'appliquent qu'aux buts personnalisés d'un mod, pas à la vitesse de marche vanilla des animaux.
- Aucun hook `natural_regen` / `difficulty_damage` n'est exposé dans le SDK `c666da0`.

## Essai en jeu (c666da0, hors écran, son coupé)

- Portage de base (copie d'un monde d'essai) : le jeu signale le changement de version du mod et propose une sauvegarde ; le monde s'ouvre ; `/survie saison` et `/survie` répondent ; HUD en survie ; seau d'eau visé sur la case (bouilloire intacte) ; la bouilloire salée rend la bouilloire et le sel.
- **Essai des 3 nouveaux hooks `c666da0`** (build `native-c666da0-65ffa08a57e3`, `.hmod` `58 630 390` octets, SHA-256 `d85db49f3b677cd1cb08be77ed450ae4d38d98a64800e756632552c1e767cba4`, monde créatif `essai-hooks-c666`, biome plaine `[-352, y, -288]`, shaders temporairement coupés puis restaurés) :
  - **`compute_cloud_color`** : nuages pâles en hiver clair (luminance moyenne bande haute `154,8`), gris ardoise franc en orage d'été (`62,9`).
  - **`render_weather` + `tick_weather_effects`** :
    - témoin pluie d'été (`21 °C`, 103 tics) : `rain_part = +10 197`, `snow_part = 0`, `rain_heard = +35` (colonnes + éclaboussures visibles) ;
    - neige du mod en hiver (`-8 °C`, 103 tics) : `rain_part = 0`, `snow_part = +2 472`, `rain_heard = 0` (flocons seuls, aucune colonne ni éclaboussure de pluie).
  - **`play_sound` + `SoundEffects`** :
    - pièce fermée sans fenêtre en surface sous pluie d'été (`y = 95`, 103 tics, `abri = 12 °C`, tempête `130 km/h`) : `rain_heard = +34` (le son reste actif pour être étouffé par `lowpass 900 Hz + room 0.25`) ;
    - grotte profonde (`y = 30`, 69 blocs sous la surface, 83 tics) : `rain_heard = 0`, musique `grotte` déclenchée, `30,0 fps` stables.
  - **`logs/latest.log`** : aucune erreur, aucun panic, aucun refus des hooks ni de `SoundEffects`.
- **Essai visuel du poêle (`7402933`)** (build `native-c666da0-aaa8665abbb5`, monde `essai-hooks-c666`, hors écran, son coupé) : deux poêles posés contre des murs en terre cuite sur plancher de chêne (un éteint dans l'angle `[-353, 111, -289]`, un allumé `[-351, 111, -289]`). Capture d'écran vérifiée : les faces des murs et du sol derrière et sous les deux poêles restent totalement opaques (plus d'effet X-ray). `logs/latest.log` : aucune erreur ni panic du mod.

## Non essayé

Carnet, écran titre à l'écran, multijoueur, écoute réelle au casque de l'étouffement audio (essai hors écran muet), et les autres mécaniques en jeu.
