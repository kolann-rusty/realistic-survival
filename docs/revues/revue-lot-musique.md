# Revue du lot « musique » — Realistic Survival

| | |
|---|---|
| **Branche** | `lot-musique` (worktree dédié), depuis `main` (`53e630a`), fusionnée sur `main` en `469ae51` |
| **Commits de code** | `d953ec9` à `e92a594` (2 commits initiaux + 17 commits de correction regroupés par thème de constats) ; `ARCHITECTURE.md` : `e6516ba` |
| **Date** | 2026-12-17 |
| **Tests unitaires** | `cargo test --lib --quiet` : **590 passés, 0 échec, 4 ignorés** (+24 tests nouveaux ; base `53e630a` : 566) |
| **Clippy** | `cargo clippy --all-targets` : **0 avertissement** sur le lot (seul l'avertissement préexistant `src\jeu\ecran_titre.rs:295` subsiste) |
| **ADR 0001** | Vérifié : aucune occurrence de `mod_api` ni `crate::jeu` dans `src\domaine\` |
| **Essai en jeu** | Muet (`essai-realistic-survival`, `--offscreen`, `soundCategory_master:0.0`), mod seul, build `native-11cd443-c0d475259a23` — vert, 0 erreur |

---

## Points à confirmer par Kolann

Deux choix par défaut (demandés dans la consigne) restent à valider par l'auteur :

1. **Sous terre (`[musique] sous_terre = true`)** : par défaut, seule la musique **Grotte** joue sous terre (à partir de `profondeur_grotte = 16` blocs sous la surface dans l'Overworld), et aucune autre situation ne joue sous terre. Si le joueur meurt dans une grotte, la musique de grotte se coupe immédiatement sur l'écran de mort.
   - *À confirmer* : souhaites-tu conserver « grotte seule sous terre », ou laisser aussi `Mort`, `Combat` et `Hypothermie` / `Hyperthermie` passer par-dessus la grotte sous terre ?
2. **Nether et End (`[musique] nether = false`, `[musique] end = false`)** : par défaut, le mod reste **muet** dans le Nether et dans l'End (laissant les musiques vanilla de ces dimensions). Si l'opérateur met `true`, seuls les dangers (`Mort`, `Hypothermie`/`Hyperthermie`, `Combat`, `Après le combat`) jouent — jamais `Grotte` ni les ambiances de surface.

---

## Limites et précisions sur les déclencheurs

- **Combat — coup donné à distance (arc/arbalète)** : le hook `living_damage_post` (`LevelRandomHost`) n'expose pas le type de l'entité victime. Pour ne pas lancer la musique de guerre en chassant un animal passif à l'arc (`E-M3`), les coups *donnés* à distance sur un mob non-joueur ne déclenchent le combat que lorsque le monstre hostile prend le joueur pour cible (`living_change_target` ou sonde serveur 1/s à portée `distance_combat`) ou riposte (`living_damage_post` reçu). En mêlée (`attack_entity`) et en JcJ (mêlée ou projectile), le déclenchement est immédiat ; tout coup *reçu* d'une autre entité (hors auto-dégât) reste un combat immédiat.
- **Aube / Crépuscule en pays chauds** : la table de priorité place `PaysChauds` (7, de jour `6 h–18 h`) devant `Aube` (12, `5 h 30–7 h 30`) et `Crepuscule` (13, `17 h 30–19 h 30`). En désert, savane ou tropiques, une aube démarrée à 5 h 30 est donc remplacée en fondu par `PaysChauds` à 6 h 00 (`F-M4`, conservé tel quel pour respecter l'ordre de priorité demandé).
- **Écran titre** : `music.titre` (`assets\realistic_survival\sounds\music\titre.ogg`) reste entièrement géré par `src\jeu\ecran_titre.rs` et ne suit pas `[musique] actif` ni `[musique] volume`.
- **Écoute réelle** : conformément à la consigne, l'essai en jeu s'est fait son coupé (`--offscreen` + `soundCategory_master:0.0`). L'équilibre de volume et le rendu auditif des fondus croisés de 3 s restent à apprécier à l'oreille en partie normale.

---

## Ressources audio embarquées

- Script de conversion : `outils\musiques.py` (ffmpeg via `imageio_ffmpeg`, Vorbis qualité 5, validation préalable, reprise incrémentale, écriture atomique `.tmp` + `os.replace`).
- **26 fichiers OGG** générés dans `assets\realistic_survival\sounds\music\` (57,23 Mio au total), incluant les **8 thèmes refaits avec Google Flow Music le 17/12/2026** (`balade-a/b`, `combat-a/b`, `pays-chauds-a/b`, `grand-froid-a/b`, ~3 min chacun).
- **43 événements** dans `assets\realistic_survival\sounds.json` : `music.titre` préservé, 16 événements de situation (`music.<situation>`) et 26 événements individuels (`music.piste.<slug>`), tous en `"stream": true`.
- Aucun fichier de `originaux\`, `archives-elevenlabs\` ou d'anciennes prises écartées n'est embarqué (vérifié à la fois par `outils\musiques.py` et par le test unitaire `jeu::musique::tests::sounds_json_et_fichiers_ogg_sont_complets_et_en_stream`).

---

## Trois revues adverses indépendantes

Les trois revues ont été menées de façon indépendante en lecture seule sur le diff initial `53e630a..c170fad` :
1. **Revue #1 — Factorisation et fonctionnel** (`F-B1..F-B2`, `F-M1..F-M7`, `F-m1..F-m5`, `F-o1..F-o2`)
2. **Revue #2 — Ergonomie** (`E-B1..E-B2`, `E-M1..E-M6`, `E-m1..E-m4`, `E-o1..E-o2`)
3. **Revue #3 — Cybersécurité, sûreté mémoire et robustesse** (`S-B1..S-B2`, `S-M1..S-M4`, `S-m1..S-m4`, `S-o1`)

### Tableau des constats et corrections

| Constats | Gravité | Résumé | Statut / Commit |
|---|---|---|---|
| `F-B1`, `S-B1` | Bloquant | Retour à zéro des compteurs `MUSIQUE` (réapparition, retour End, reconnexion) provoquant `wrapping_sub` → faux déclenchement simultané Combat + Jardinage ×16 + Bûcheronnage ×16 | Corrigé — `09d8f4a` (`generation: u32` dans `ActiviteMusique`, resynchro silencieuse sur changement de génération ou recul, test unitaire) |
| `F-B2`, `E-B1`, `E-B2`, `S-B2` | Bloquant | Gel définitif du lecteur (et coupure permanente de la musique vanilla) sur fin de piste pendant la pause, `volume = 0.0`, échec `play_local_sound`, `local_player == None` ou `SoundRef` coincé | Corrigé — `736f6c1` (`piste_terminee` traité avant `if ctx.en_pause`, coupure propre sur `volume <= 0`, `abandonner_piste`, `interrompre`, garde-fou `duree_tics + 30 s`, 2 tests unitaires) |
| `F-M1`, `E-M2`, `S-M3` (domaine) | Majeur | Bloc `if` vide dans `arreter_si_en_cours` (aucun silence après arrêt forcé → relance 50 ms plus tard sans fondu) et effet yo-yo aux seuils 35/38 °C et bords de grotte | Corrigé — `ba7319b` (démarrage du silence sur arrêt forcé en jeu, grâce anti-rebond de 5 s sur hypothermie/hyperthermie/grotte, test unitaire) |
| `F-M2`, `E-M2` (après-combat) | Majeur | `apres_combat_en_attente` armé même sous terre / Nether / End / musique coupée et sans expiration (déclenchement tardif 30 min plus tard) | Corrigé — `0f5848d` (`apres_combat_jusqua` expirant au bout de 5 s, armé seulement si le combat pouvait jouer, test unitaire) |
| `F-M5`, `E-M3`, `F-m5` | Majeur | `Grotte` continuait sur l'écran de mort sous terre et jouait dans le Nether si `nether = true` ; frapper un animal passif ou s'auto-blesser déclenchait le combat | Corrigé — `43842e2` (`Grotte` réservée à l'Overworld, coupure immédiate sur écran de mort, combat réservé aux hostiles/joueurs/mobs qui ciblent, exclusion auto-dégât, test unitaire) |
| `F-M3`, `F-M7`, `E-m3` | Majeur | `pumpkin_stem`/`melon_stem`/`mushroom_stem` classés en bûches ; manger une carotte sur l'herbe ou casser `farmland`/`moss_block` comptés en jardinage ; buisson de baies âge 0 compté | Corrigé — `3a5ec1c` (`est_buche`, `est_bloc_culture`, `est_semis_valide`, `buisson_baies_mur` `age >= 2`, test unitaire) |
| `F-M4`, `S-m1` (`jour`) | Majeur | `ctx.jour` bascule à 6 h 00 au milieu de l'aube `5 h 30..7 h 30` (risque de double aube le même matin) et `ctx.jour + 1` sans saturation | Corrigé — `0836c40` (`jour_d_aube`, `saturating_add(1)`, test unitaire) |
| `F-M6`, `S-M2` | Majeur | `block_tool_modification` (`side = "both"`) mutait `SERVEUR` sans filtre serveur (risque G-C4) ; hooks annulables sans `priority = i32::MIN` | Corrigé — `0ea6925` (labourage déplacé dans `right_click_block` serveur seul avec `may_build` et air au-dessus, `#[listener(priority = i32::MIN)]` sur `attack_entity` et `living_change_target`) |
| `S-M1`, `F-m1`, `F-m3` | Majeur | Appels FFI (`h.state`) et verrou croisé (`vent::RECU`, `SERVEUR`) sous `CLIENT` ; `fade(0.0)` ignoré sur piste `Waiting` ; allocations `Vec` et `client_surface_heights` à 20 Hz | Corrigé — `00ba919` (interrogations FFI et `vent_du_hud` hors verrou `CLIENT`, `drop` avant `SERVEUR`, `stop` immédiat si `Waiting` ou `!fade`, `MORCEAUX.iter().any`, cache surface par colonne/seconde) |
| `S-M4`, `F-m4`, `S-m1`, `S-m2` | Majeur | Scan de blocs feu de camp non caché, `est_hostile` avant `mob.target`, hooks serveur actifs musique coupée, pas de limite de débit `MUSIQUE`, tables sans plafond, `saturating_sub().abs()` | Corrigé — `4b8a057` (cache dernier feu de camp 1 appel FFI + sondage 3 s + rayon ≤ 12, filtre `mob`/`target` avant `est_hostile`, `suivi_serveur_actif()` partout, débit `MUSIQUE` ≤ 4/s, plafond 4 096 joueurs, `abs_diff` et `checked_add`) |
| `E-M1` | Majeur | Risque de superposition avec une musique vanilla encore active au démarrage à plein volume d'un morceau du mod | Corrigé — `cd5e281` (`host.sound_source_stop(SoundSource::Music)` avant le premier morceau du mod quand aucune piste/extinction du mod ne tourne, fondu d'entrée doux de 1,5 s) |
| `E-M5`, `S-M3` (journal) | Majeur | Fins naturelles et silences absents du journal ; `logs\realistic_survival-musique.txt` non horodaté, non tronqué, sans `create_dir_all` ni plafond | Corrigé — `d1d9b0c` (journalisation des fins naturelles + silence tiré, horodatage `[J<jour> HH:MM]`, `create_dir_all`, troncature de session et plafond 2 000 lignes) |
| `E-M4`, `E-m1`, `E-m2`, `S-m3` | Majeur | `climat {:?}`, `corps en mort de froid`, masque hex `0x04` exposé aux non-opérateurs, slugs internes dans `/survie`, ligne > 130 car., virgules/accords/espaces insécables | Corrigé — `8cbb6a9` (libellés français propres, décimales à la virgule, `\u{a0}`, en-tête `/survie musique` sur 2 lignes, drapeaux décodés en clair, compteurs `#seq` réservés aux opérateurs, distinction `[modules] ambiance` vs `[musique] actif`) |
| `E-M6` | Majeur | Commentaires incomplets ou inexacts dans `[musique]` de `realistic_survival.toml` (client/serveur, écran titre, Nether/End, orage blizzard, bornes et types) | Corrigé — `44f8f90` (documentation complète des 20 seuils, portée client/serveur, ordre de priorité, `rayon_feu_camp` borné à `1..=12`) |
| `F-m2`, `F-o1` | Mineur | Code mort (`evenement_groupe`, `une_fois`), helpers dupliqués (`fondu_en_tics`, `climat::de_jour`, constantes `ecran_titre`), test `sounds.json` par sous-chaînes | Corrigé — `effa878` (nettoyage, factorisation, test structurel par événement `music.<situation>`) |
| `E-m4`, `S-m4` | Mineur | `outils\musiques.py` sans `argparse`/`--help`, validation tardive, `glob("*.ogg")` incomplet, fuite `.tmp` sur Ctrl-C, pas de `-nostdin` ni timeout | Corrigé — `3a1fb7f` (`argparse` `--ffmpeg`/`--forcer`, validation préalable et `iterdir()`, regex slug, reprise incrémentale, `-nostdin`, timeouts, `except BaseException:`) |
| Clippy | Mineur | Expression `!mob.target(host).is_some_and(...)` signalée par `clippy::nonminimal_bool` | Corrigé — `e92a594` |
| `F-o2` | Observation | Points solides vérifiés (ADR 0001, 26 OGG valides en stream, `titre.ogg` intact, seuils `[corps]`, validation TOML, protection `NaN`/`Inf` et téléportation) | Vérifié conforme |
| `E-o1` | Observation | Suffixes `_s` / `_kmh` dans `[musique]` vs clés plus longues dans d'autres sections | Conservé tel quel : cohérent dans toute la section `[musique]`, unités et bornes explicitées en commentaires (`44f8f90`) |
| `E-o2` | Observation | Ligne Musique de `/survie` en français en dur (i18n) et comportement en mode spectateur | Conservé pour V1 : aligné sur les autres commandes de diagnostic (`/survie jour`, `/survie sol`), à passer en `fr_fr.json`/`en_us.json` lors d'une passe i18n dédiée |
| `S-o1` | Observation | `sync: true` sur `MUSIQUE` diffuse les compteurs/drapeaux aux clients proches (même modèle que `JOUEUR` et `VENT`) | Accepté : données purement cosmétiques d'ambiance, sans impact de jeu |

---

## Résultats de l'essai en jeu muet

Instance : `essai-realistic-survival` (mod `realistic_survival` seul, préparée via `outils\essai-seul.ps1`), lancée en `--offscreen` avec `soundCategory_master:0.0` sur le monde `essai-seul`.

### Sorties en jeu vérifiées

- `/survie` : affiche la ligne `Musique : aucune (aucune musique lancée) (muette hors écran)`.
- `/time set 100` → `/survie musique` :
  - `Musique du mod : active · volume 100 % · fondu 3,0 s · silence 60–180 s`
  - `Lieux : sous terre (grotte seule) · Nether (silence) · End (silence)`
  - `En cours : « Ce que la nuit rend » (aube) — lever du soleil (jour 95) [muette hors écran]`
- `/survie corps 34` → remplacement immédiat par **Hypothermie** (`« Le Dernier Frisson »`).
- `/survie corps 39` → remplacement immédiat par **Hyperthermie** (`« La Fièvre blanche »`).
- `/survie corps 37` → après la grâce anti-rebond de 5 s, arrêt en fondu et démarrage d'un silence de 92 s (`En cours : silence (encore 92 s) — fin de la situation « hyperthermie »`).
- `/time set 18000` (nuit) pendant le silence → le silence reste respecté (`encore 86 s`), aucune ambiance ne coupe le silence.

### Extrait de `logs\realistic_survival-musique.txt`

```text
[J95 06:06] [aube] « Ce que la nuit rend » (aube) — lever du soleil (jour 95) [muette hors écran]
[J95 06:13] [hypothermie] « Le Dernier Frisson » (hypothermie) — hypothermie [muette hors écran]
[J95 06:20] [hyperthermie] « La Fièvre blanche » (hyperthermie) — hyperthermie [muette hors écran]
[J95 06:34] arrêt — fin de la situation « hyperthermie »
```

### Contrôle de `logs\latest.log`

Aucune erreur, aucune exception, aucun avertissement de chargement sur `assets\realistic_survival\sounds.json` ni sur les 26 fichiers OGG Vorbis.
