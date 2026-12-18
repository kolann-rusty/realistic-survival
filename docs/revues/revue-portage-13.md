# Revue du portage sur Horizon du 13/12/2026 (7ec3f5b)

Portage du mod de la build Horizon du 6/12/2026 (`11cd443`) vers celle du 13/12/2026 (`7ec3f5b`), demandé par
Kolann le 17/12/2026 (« Porter sur le 13 ») avant la sortie en alpha. Point de départ : commit `413c223`.

Commit : `09e752f`.

## Ce qui change

- `horizon-mod.toml` : `horizon = 7ec3f5b46c2cd06bff377e8080bffef3e7edff19` (`cargo horizon-mod update`).
  `mixins` ne change pas : le SDK du 13 garde la même révision.
- `Cargo.lock` : dépendances du nouveau SDK (`horizon-simd`, `rustix` et ses dépendances), identiques au
  `Cargo.lock` du SDK.
- `README.md`, `ARCHITECTURE.md`, `outils/essai-seul.ps1` : la build citée.
- Aucun fichier de `src/` ne change. Le mod compile tel quel sur le SDK du 13.

Le refus du lanceur (« `text::Text` can no longer be built with a literal, and `src/jeu/hud/carnet.rs:249`
builds it ») venait de sa comparaison de surface entre la build pour laquelle le mod était fait et celle de
l'instance, pas du compilateur : la ligne 249 construit la variante `GuiDraw::Text`, toujours constructible.
Une fois le mod épinglé sur le 13, le lanceur le compile.

## Vérifications

- `cargo check`, `cargo test --lib` : 566 réussis, 0 échec, 4 ignorés.
- `cargo clippy --all-targets` : seul l'avertissement connu de `src/jeu/ecran_titre.rs:295`.
- `horizon-launcher native-build` sur une instance neuve `essai-portage-13` en `nightly-2026-12-13-7ec3f5b` :
  « Your mods are built », version `native-7ec3f5b-9a717b679389`.
- `cargo horizon-mod sdk diff 11cd443 7ec3f5b` : 1 changement cassant (`BlockPart::entity_inside` passe du
  serveur seul au client et au serveur), 11 conditionnels, 353 ajouts. Le mod n'utilise ni `entity_inside`, ni
  `LivingBreatheEvent`, ni `server_list_ping`, ni `Scene` ou `SceneBlock`, et n'implémente aucun des traits d'hôte
  qui demandent de nouveaux traits. Ses blocs passent par `Block::new`, sans littéral.

## Trois revues adverses

Trois relecteurs indépendants ont reçu le diff, le dépôt porté et la sortie du `sdk diff`.

### Factorisation et fonctionnel

Aucun constat bloquant ni majeur.

| Constat | Gravité | Suite |
|---|---|---|
| F1. `ARCHITECTURE.md` cite la build du 13 dans un document daté du 13/12 et dit « brouillon, avant le premier essai en jeu » | mineur | corrigé : la ligne dit que le portage date du 17/12 et que le reste du document date du 13/12 |

### Ergonomie logicielle

| Constat | Gravité | Suite |
|---|---|---|
| E1. `outils/essai-seul.ps1` ne fixait la version que pour une instance neuve : l'instance d'essai existante serait restée sur le 6 | majeur | corrigé : `instance version` passe à chaque exécution |
| E2. Le README ne dit pas clairement sur quelle build jouer ni que le 6/12 n'est plus pris en charge | majeur | corrigé : libellé du lanceur « Nightly 2026-12-13 · 7ec3f5b » et mention des builds plus anciennes |
| E3. La partie française du README n'a pas de ligne de compatibilité | majeur | corrigé : une ligne de compatibilité ajoutée |
| E4. HUD en français seulement | mineur | écarté : déjà dit dans le README, sans lien avec le portage |
| E5. Empreinte à 8 caractères dans `ARCHITECTURE.md`, 7 ailleurs ; deux parenthèses de suite | mineur | corrigé : 7 caractères partout, une seule parenthèse |
| E6. Les comptes rendus datés citent encore `11cd443` | mineur | écarté : ce sont des comptes rendus historiques |

Le relecteur ne trouve rien dans le SDK du 13 qui change ce que le mod dessine (HUD, carnet, écran titre).

### Cybersécurité et robustesse

Aucun constat bloquant ni majeur.

| Constat | Gravité | Suite |
|---|---|---|
| C1. Les paquets ajoutés au `Cargo.lock` viennent tous du SDK épinglé, avec leur somme de contrôle ; le mod n'ajoute aucune dépendance | — | rien à corriger |
| C2. Le manifeste garde `capabilities = ["registries"]` ; le mod n'utilise aucune des nouvelles capacités (HTTP, diagnostics, connexions) | — | rien à corriger |
| C3. Aucun nom de personne, chemin de poste ni secret dans le diff | — | rien à corriger |
| C4. Hors portage, déjà présent : `rapport_bouleau` (`src/jeu/client.rs:599`) ajoute une ligne toutes les 10 s à `logs/realistic_survival-bouleau.txt`, sans plafond ni rotation | mineur | hors de ce lot : signalé à Kolann |

## Essai en jeu

17/12/2026, instance neuve `essai-portage-13` en `nightly-2026-12-13-7ec3f5b`, mod seul (paquet construit depuis
le dépôt porté), copie du monde `essai-seul`, hors écran, son à 0, build `native-7ec3f5b-b2e5348d39a4`.

- Le mod se charge : 16 lignes `[realistic_survival]` au journal, aucune erreur (bouleau, atlas de l'écran titre,
  climat de la partie, saisons, horloge du jour réglée par le mod).
- `/survie`, `/survie saison`, `/survie meteo`, `/survie jour` répondent comme sur le 6/12.
- HUD du mod affiché (saison, vent, température du corps, eau, nutrition).
- Titre « Fabrication » du carnet, récrit en couleur parchemin par `carnet.rs:249` : affiché.
- Tempête de 180 km/h (`/survie tempete 180`) sur une dalle à découvert : le joueur est poussé d'environ 4 m en
  6 s ; le vent entre dans le ressenti (« vent -9 »).

## Reste à faire

- Contre-contrôle d'Antigravity (Q143).
