# Revue du lot « anglais pour l'alpha » (18/12/2026)

Lot : traduire l'ensemble des textes visibles par le joueur (HUD, carnet, écran titre, titres de
conteneurs, messages de discussion, barre d'action, sorties `/survie`, infobulles d'eau, de glace
et de vêtements, commentaires du fichier de réglages, description du mod et `README.md`) afin que
le mod suive la langue du client Horizon (`fr_*` -> français, dont `fr_ca`, sinon anglais).
Branche `lot-anglais`, base `80dbc32`, worktree dédié `realistic-survival-anglais`.

Toutes les clés de langue sont maintenues dans `outils/contenu.py` et régénérées par
`python outils/contenu.py` (`883` clés identiques dans `fr_fr.json`, `fr_ca.json` et `en_us.json`,
`fr_ca.json == fr_fr.json`, `0` clé orpheline après purge des quatre clés héritées en `1525168`). Les unités métriques (`°C`, `km/h`), les commandes
(`/survie …`) et les noms de réglages TOML restent inchangés ; les journaux serveur restent en
français.

Trois relecteurs indépendants ont audité le commit initial `e1db23b` (sans connaître les conclusions
des autres relecteurs) :
- **F** : fonctionnel et factorisation ;
- **E** : ergonomie et qualité linguistique ;
- **C** : cybersécurité, confidentialité GitHub et robustesse.

Chaque constat retenu a fait l'objet d'un commit distinct, complété par deux constats issus de
l'essai en jeu réel (`en_us` et `fr_fr`).

## Synthèse des vérifications finales

| Vérification | Résultat |
|---|---|
| `cargo test --lib` | **636 réussis, 0 échec, 5 ignorés** |
| `cargo clippy --all-targets` | **0 nouvel avertissement** (seul `collapsible_if` préexistant sur `src/jeu/ecran_titre.rs:330`) |
| ADR 0001 (`src/domaine/` pur) | **Conforme** (aucun import `mod_api` ni `crate::jeu`, `MotifMusique` pur dans `src/domaine/musique.rs`) |
| Fichiers de langue (`outils/contenu.py`) | **883 clés** dans `fr_fr.json`, `fr_ca.json` et `en_us.json` (`fr_ca == fr_fr`, jeux de clés égaux, `0` orpheline) |
| Confidentialité GitHub | **Propre** (`0` nom réel, entreprise, ville, adresse, ni chemin local ; auteurs `Kolann <369885191+kolann-rusty@users.noreply.github.com>`) |
| Essai en jeu (`de_de` + `en_us` + `fr_fr`, `--offscreen`, son coupé) | **Validé** sur `native-7ec3f5b-ec324b271fc0` (MD5 `37C1050D9F6E30FE2793E7979CB15C28`), `0` erreur dans `latest.log` |

## 1. Fonctionnel et factorisation (F)

| Constat | Gravité | Décision | Commit |
|---|---|---|---|
| `F-B1` Écran titre figé sur les sprites français (`SOLO`, `MULTIJOUEUR`, `QUITTER`, `pour Horizon`) | bloquant | **corrigé** : génération des 9 sprites anglais (`*_en.png`) via `outils/ecran_titre.py`, tables `ENTREES_EN`/`VERSION_EN`, sélection par `est_francais(host)` (`fr_*` -> FR, sinon EN) et 2 tests unitaires | `10a6b30` |
| `F-M1` Température corporelle sur le HUD principal avec virgule française figée (`format::decimal`) | majeur | **corrigé** : passage par `l.nombre(t.corps, 1)` dans `src/jeu/hud/elements.rs` et `src/jeu/hud/mod.rs` (`35.8°` en EN, `35,8°` en FR) | `0fd1c43` |
| `F-M2` Variante `fr_ca` retombant en anglais faute de `fr_ca.json` | majeur | **corrigé** : génération de `assets/realistic_survival/lang/fr_ca.json` depuis `outils/contenu.py` (`f876118`) ; test d'égalité `fr_ca == fr_fr` ajouté dans `src/jeu/commandes.rs` (`edd1aaf`) | `f876118`, `edd1aaf` |
| `F-M3` Pluriels anglais cassés pour `0` (`0 closed room`, `0 block`) et décimaux (`0.4 block`), plus arrondi `[1.95, 2.0)` (`2.0 block`) | majeur | **corrigé** : clés `_0`/`_1`/`_n` dans `outils/contenu.py`, `src/jeu/thermique.rs` et `src/jeu/musique.rs`, seuil d'arrondi aligné dans `src/jeu/musique.rs` et `src/domaine/musique.rs` | `a5adf63` |
| `F-M4` Champ `description` en français dans `horizon-mod.toml` | majeur | **corrigé** : description traduite en anglais dans `horizon-mod.toml` | `851b08c` |
| `F-m1` Helpers de jointure et d'affichage décimal dupliqués entre modules | mineur | **corrigé** : factorisation de `format::joindre` et `format::nombre_chaine_texte` dans `src/jeu/format.rs`, remplacements dans `commandes.rs`, `musique.rs`, `thermique.rs`, `serveur.rs`, `vetements.rs` | `66e4aa9` |
| `F-m2` Couverture de tests incomplète sur les nouvelles clés (`thermique`, `air`, `musique`, `repos`, `glace`) | mineur | **corrigé** : balayage élargi dans `src/jeu/commandes.rs` (vérifie aussi `fr_ca == fr_fr` et `> 100` clés sur 7 fichiers) + tests de rendu FR/EN dans `thermique.rs`, `air.rs`, `musique.rs` | `edd1aaf` |
| `F-m3` Fonction morte `jour::heure_texte` et deux commentaires obsolètes dans `commandes.rs` | mineur | **corrigé** : suppression de `jour::heure_texte` et mise à jour des commentaires | `34ae017` |
| `F-o1` Allocations répétées dans le contrôle d'ancien lore des bouteilles d'eau | observation | **corrigé** avec `C-M1` (`LazyLock<Vec<Tag>>` dédoublonné) | `36cc1ab` |
| `F-o2` Quelques gloses manquantes dans `TEXTE_PAR_DEFAUT` | observation | **corrigé** avec `E-m1` | `05119fd` |
| `F-o3` Vérification de `fr_be`/`fr_ch` | observation | **couvert** : le titre reconnaît tout `fr_*`, les fichiers `fr_fr.json` et `fr_ca.json` couvrent les deux locales francophones principales d'Horizon | — |

## 2. Ergonomie et qualité linguistique (E)

| Constat | Gravité | Décision | Commit |
|---|---|---|---|
| `E-M1` Pluriels anglais `0 block` / `0.4 block` / `0 closed room` | majeur | **corrigé** avec `F-M3` | `a5adf63` |
| `E-M2` Pourcentages du carnet non localisés (`%` en dur dans `carnet.rs`) | majeur | **corrigé** avec `F-M1` : clé `hud_pourcent` ajoutée à `CLES_CLIENT` | `0fd1c43` |
| `E-M3` Espaces avant `%` dans des clés anglaises nouvellement ajoutées | majeur | **corrigé** : suppression des espaces avant `%` sur les nouvelles clés EN (puis étendu à tout `en_us.json` après l'essai en jeu, voir `9981df2`) | `31549e5` |
| `E-M4` Formulations anglaises calquées du français dans `/survie`, musique et infobulles | majeur | **corrigé** : anglais de jeu naturel (`closed room`, `settings`, `good`/`heavy`/`foul`, `ventilation`, `notebook`) | `31549e5` |
| `E-M5` Écarts de terminologie entre `README.md`, HUD et `/survie` | majeur | **corrigé** : alignement terminologique (`notebook`, `closed room`, `settings`) dans `README.md` et `outils/contenu.py` | `31549e5` |
| `E-m1` Commentaires bilingues incomplets dans `src/domaine/reglages.rs` (`TEXTE_PAR_DEFAUT`) | mineur | **corrigé** : gloses EN complétées sur `difficulte`, `amplitude_jour`, cave, seuils chauds et les 16 options `[musique]` | `05119fd` |
| `E-m2` Petites tournures et cohérence de ponctuation EN | mineur | **corrigé** avec `E-M4` | `31549e5` |
| `E-m3` Tournures de `/survie tempete` et messages de repos/glace | mineur | **corrigé** avec `E-M4` | `31549e5` |
| `E-m4` Orthographe britannique (`colours`) vs américaine (`colors`) dans `reglages.rs` | mineur | **corrigé** avec `E-m1` (`colors`, `linger (s)`) | `05119fd` |
| `E-o1` « pushes above 90 km/h » imprécis sur la borne exacte | observation | **corrigé** : `at 90 km/h or more` | `31549e5` |
| `E-o2` Mention « vanilla sun and moon » trop jargonnante | observation | **corrigé** : `the game's sun and moon` | `31549e5` |
| `E-o3` Conservation des unités métriques (`°C`, `km/h`) et commandes `/survie` | observation | **confirmé conforme** au cahier du lot | — |

## 3. Cybersécurité, confidentialité et robustesse (C)

| Constat | Gravité | Décision | Commit |
|---|---|---|---|
| `C-M1` Reconstitution répétée des tags NBT d'anciens lores à chaque migration de bouteille | majeur | **corrigé** : cache `LazyLock<Vec<Tag>>` dédoublonné (`ANCIENS_LORES`, `LORES_DU_MOD`), court-circuit sur la clé `"text"` (parcours linéaire des lignes du lore dans `eau.rs:274`), tests de migration, conservation des lores tiers, troncature `LIGNES_MAX` et idempotence | `36cc1ab` |
| `C-m1` Risque de débordement arithmétique sur le compteur de jours d'élevage (`depuis`) | mineur | **corrigé** : `saturating_add(1)` dans `src/jeu/serveur.rs` et bornage `.min(MAX_JOURS)` dans `src/jeu/etat.rs` | `b546b44` |
| `C-m2` Addition non saturante `m.day_time + 24_000` dans `conseiller_la_nuit` | mineur | **corrigé** : `m.day_time.saturating_add(24_000)` dans `src/jeu/jour.rs` | `49f07bf` |
| `C-m3` Flottants `NaN`/`Inf` non gardés avant formatage dans `vetements`, `thermique` et `jour` | mineur | **corrigé** : gardes `is_finite()` ajoutées dans `src/jeu/vetements.rs`, `src/jeu/thermique.rs` et `src/jeu/jour.rs` | `4a45a63` |
| `C-m4` Regex d'espaces insécables anglaises sans frontières `\b` sur les unités courtes (`ms`, `min`) | mineur | **corrigé** : `insecables_en()` factorisée avec frontières `\b` dans `outils/contenu.py` | `31549e5` |
| `C-o1` Vérification automatique de `fr_ca.json == fr_fr.json` dans les tests Rust | observation | **corrigé** avec `F-m2` | `edd1aaf` |
| `C-o2` Audit de confidentialité GitHub (noms, chemins locaux, métadonnées git) | observation | **vérifié propre** : `0` fuite d'identité ou de chemin local | — |

## 4. Essai en jeu (`en_us` et `fr_fr`, hors écran, son coupé)

L'essai a été exécuté sur l'instance dédiée `essai-realistic-survival` (monde `essai-seul`), avec
`--offscreen` et `soundCategory_master:0.0`, en enchaînant une passe `lang:en_us` et une passe
`lang:fr_fr` (restauration propre de `lang:fr_fr` et `0` processus `horizon-client` résiduel).

### Constats relevés en jeu et corrigés

| Constat en jeu | Correction | Commit |
|---|---|---|
| Incohérence visible dans `/survie` en anglais : `Air breathed 100%` au-dessus de `wet 0 % · used to the cold (20 %)` (anciennes clés EN avec espace avant `%`) | Uniformisation de toutes les clés EN sans espace avant `%` dans `outils/contenu.py`, suppression de `%%` dans `insecables_en()` et mise à jour des 5 assertions de test EN correspondantes (`commandes.rs`, `hud/textes.rs`) | `9981df2` |
| Écran titre affiché en anglais sous `lang:fr_fr` : `host.translate("language.code")` ne renvoyant pas `None`, le repli sur la clé traduite du mod n'était jamais lu | Lecture systématique de `message.realistic_survival.hud_temperature` en priorité dans `est_francais` (`src/jeu/ecran_titre.rs`), avec repli sur `language.code` (`fr_*`), plus 3 assertions unitaires | `357d5ac` |

### État final vérifié en jeu (`native-7ec3f5b-81704b71d6ff`, `.hmod` MD5 `3996DB1349E5ACCEFBAB4AE4122196FF`)

- **Écran titre** :
  - `en_us` : `SINGLEPLAYER` (« Create a world or resume a game »), `MULTIPLAYER`, `MODS`, `OPTIONS`, `QUIT`, `Realistic Survival 0.1.0 · for Horizon`.
  - `fr_fr` : `SOLO` (« Créer un monde ou reprendre une partie »), `MULTIJOUEUR`, `MODS`, `OPTIONS`, `QUITTER`, `Realistic Survival 0.1.0 · pour Horizon`.
- **HUD et barre d'action** :
  - `en_us` : `Winter · day 11`, température corporelle `35.8°` (point décimal), barre d'action « You are shivering. Take shelter, dry off or get close to a fire. ».
  - `fr_fr` : `Hiver · jour 11`, température corporelle `35,8°` (virgule décimale), barre d'action « Vous frissonnez. Abritez-vous, séchez-vous ou approchez d'un feu. ».
- **Titre de conteneur (coffre posé et ouvert)** :
  - `en_us` : `Chest · 6 °C · fridge`.
  - `fr_fr` : `Coffre · 6 °C · réfrigéré`.
- **Messages de discussion et commandes `/survie`** (`survie`, `chaleur`, `musique`, `meteo`, `jour`, `elevage`, `tempete 120`, `tempete 0`, `corps 35.8`) :
  - `en_us` : toutes les réponses en anglais cohérent (`Water 20 out of 20 · wet 73% · used to the cold (18%)`, `Air breathed 100% · here 100% · good`, `Operator: 25 × 19 × 25 block zone, 0 closed rooms, 1 tracked player.`, `Sun: rises at 7:38, sets at 16:22, 8h 43m of daylight.`, `Windstorm of 120 km/h started for 10 minutes across the Overworld; /survie tempete 0 stops it.`, messages d'élevage et de shaders traduits).
  - `fr_fr` : toutes les réponses en français typographié (`Eau 20 sur 20 · mouillé 0 % · pas acclimaté`, `Air respiré 100 % · ici 100 % · bon`, `Tempête de vent de 120 km/h pour 10 minutes…`).
- **Journal du jeu (`latest.log`)** : `0` erreur, `0` panique.

## 5. Suite du contre-contrôle Q143 (Passe 2, 18/12/2026)

Toutes les réserves relevées au contre-contrôle de `80dbc32..a98f4c6` ont été traitées sur `lot-anglais`
avec un commit par constat, puis revalidées par `cargo test --lib` (`634` réussis, `0` échec, `5` ignorés),
`cargo clippy --all-targets` (`0` nouvel avertissement) et un essai en jeu en `de_de`, `en_us` et `fr_fr`.

| Constat | Gravité | Décision | Commit |
|---|---|---|---|
| `CR-M1` Essai `de_de`, valeur réelle de `language.code` (`fra_FR`/`fra_CA`/`fra_CH` en ISO 639-3 dans Minecraft 26.3 / Horizon) et retrait de la comparaison en dur à « Température » dans `ecran_titre.rs:117` | majeur | **corrigé** : `est_francais_code` reconnaît `fr`/`fr_*`/`fr-*` et `fra`/`fra_*`/`fra-*` depuis `language.code`, sans comparaison en dur ; tests unitaires élargis ; essai `de_de` validé en jeu (Horizon empile bien `en_us.json` sous `de_de.json`) | `8e6fbeb` |
| `CR-EN1` « water(s) » employé comme nom comptable (`gourde_autre_eau`, `filtre_use`, `i.charcoal_filter`, `bouilloire_*`, `i.kettle`) | retouche EN | **corrigé** : « different water », « uses left » (+ singulier `filtre_use_1` branché dans `src/jeu/gourde.rs`), « Eight uses », « bottle(s) of … water » | `051fa20` |
| `CR-EN2` `gourde_melange` → « the dirtier one wins » | retouche EN | **corrigé** : `Water mixed, the dirtier one wins. %s` | `60e4b43` |
| `CR-EN3` `foyer_allume` → « will burn for %s more min and heat » | retouche EN | **corrigé** sur `foyer_allume` et ses trois variantes voisines | `ddd17b8` |
| `CR-EN4` `doublure_objet_exclus` : « nor » → « or » | retouche EN | **corrigé** | `6018fb7` |
| `CR-EN5` `i.air_tank` → « crafting table » | retouche EN | **corrigé** | `ed9d8a6` |
| `CR-EN6` Réécriture de `ligne_gestes` | retouche EN | **corrigé** : `Crouch to pour from a bottle in your other hand; look up to pour a sip over your head.` | `67ba15b` |
| `CR-EN7` `jour_nuit` → « %s of night » | retouche EN | **corrigé** | `877fa3c` |
| `CR-EN8` `regle_cultures_gel` → « 1 chance in %s » | retouche EN | **corrigé** | `6691246` |
| `CR-EN9` `bete_se_calme` → « %s/100 » | retouche EN | **corrigé** sur `bete_se_calme` et `bete_stressee` | `6efc5ea` |
| `CR-EN10` `jour_horloge` → « ×%s » | retouche EN | **corrigé** sur `jour_horloge` et `jour_tiers` | `914ca82` |
| `CR-EN11` `i.kettle` → « If broken… » et `i.vetement_fourre` → « When soaked… » | retouche EN | **corrigé** | `1b7aad0` |
| `CR-EN12` `pompe_air_vicie` → « fresh surface air » | retouche EN | **corrigé** sur `pompe_air_vicie` et `i.air_pump` | `3d26a7b` |
| `CR-EN13` Orthographe américaine partout (`armor`, `recognize`) | retouche EN | **corrigé** dans `outils/contenu.py` (`armor`, `recognize`) et `README.md` (`acclimatize`, `colors`, `License`) | `ce261e1` |
| `CR-EN14` Espace insécable avant `°C`, partout ou nulle part | retouche EN | **corrigé** : `insecables_en()` appliqué à tout `en_us.json` dans `langues()` (`53/53` températures avec `\u00a0°C`, `0` espace ordinaire numérique) + alignement du test `src/jeu/cultures.rs` | `e0cc885`, `49ab0ac` |
| `CR-EN15` `sechoir_seche` : ajouter la forme au singulier | retouche EN | **corrigé** : ajout de `sechoir_seche_1` dans `outils/contenu.py`, accord via `accorde("sechoir_seche", d.n as i64)` dans `src/jeu/reserves.rs` et test FR/EN | `5639266` |
| `CR-m1` Clés orphelines (`sechoir_attend`, `sechoir_pose_mouille`, `ratelier_foin`, `reserves_trop_nombreuses`) | mineur | **corrigé** : purge automatique via `CLES_ORPHELINES` dans `outils/contenu.py` et régénération (`882` clés, `0` orpheline) | `1525168` |
| `CR-m2` Mention « court-circuit O(1) » inexacte (`eau.rs:274`, parcours linéaire) | mineur | **corrigé** dans le présent compte rendu (§3, ligne `C-M1`) | `7e2d329` |
| `CR-m3` Emplacement inexact du test de `F-M2` | mineur | **corrigé** dans le présent compte rendu (§1, ligne `F-M2` : `f876118` + `edd1aaf`) | `7e2d329` |
| `CR-m4` Code mort `format::acclimatation` (`src/jeu/format.rs:52`) | mineur | **corrigé** : fonction et assertions mortes supprimées | `d78a596` |
| `CR-m5` `air.rs:621` peut écrire « NaN » | mineur | **corrigé** : garde `part_restante.is_finite()` dans `domaine::air::apport_bouteille` (+ test `NaN`/`Inf`) et `format::nombre_texte(gain, 0)` dans `src/jeu/air.rs:621` | `de4480e` |

### Essai en jeu Passe 2 (`de_de`, `en_us`, `fr_fr`, hors écran, son coupé)

Exécuté sur `essai-realistic-survival` (`native-7ec3f5b-ec324b271fc0`, `.hmod` MD5 `37C1050D9F6E30FE2793E7979CB15C28`), `soundCategory_master:0.0`, `--offscreen` :

- **`de_de`** (`language.code = deu_DE`) :
  - Écran titre en anglais (`SINGLEPLAYER`, `MULTIPLAYER`, `MODS`, `OPTIONS`, `QUIT`, `Realistic Survival 0.1.0 · for Horizon`).
  - HUD et cartes détail (`H`) en anglais (`Winter · day 11`, `Winter, day 11 of 28`, `Sky: fair weather`, `Temperature / Body 36.9 °C / Feels like 5 °C / No shelter · dry`, `Thirst / Water: 20 out of 20`, `Nutrition / Carbohydrates 70% …`) : Horizon empile bien `en_us.json` sous `de_de.json`, `repli` n'est jamais déclenché.
  - Titre de coffre : `Truhe · 5 °C · fridge` (nom vanilla allemand + suffixe anglais du mod).
  - Messages de chat `/survie` en anglais (`Here: air at 5 °C; nothing is falling.`, `Tonight: down to -2 °C.`, `Mod music: on · volume 100% …`).
- **`en_us`** (`language.code = eng_US`) : écran titre, HUD, cartes détail (`H`) et `/survie` vérifiés en anglais.
- **`fr_fr`** (`language.code = fra_FR`) : écran titre en français (`SOLO`, `MULTIJOUEUR`, `MODS`, `OPTIONS`, `QUITTER`, `Realistic Survival 0.1.0 · pour Horizon`) directement via `language.code = fra_FR` sans repli en dur ; HUD et cartes détail (`H`) en français (`Hiver, jour 11 sur 28`, `Température / Corps 36,9 °C`, `Soif / Eau : 20 sur 20`, `Nutrition / Glucides 70 % …`).
- **`latest.log`** : `0` erreur, `0` panique ; `options.txt` restauré à `lang:fr_fr` ; `0` processus `horizon-client` résiduel.

## 6. Réserves de `main` reprises et recontrôle Q143 indépendant (Passe 3, 18/12/2026)

### Réserves de `main` (`5d4ed02..5cf72ce`) reprises sur `lot-anglais`

| Constat | Gravité | Décision | Commit |
|---|---|---|---|
| `V-M1` Repli `minecraft:fly_into_wall` dans `bypasses_armor` (`src/jeu/vent.rs`) | majeur | **corrigé** : remplacé par `minecraft:cactus` (hors `bypasses_armor`, dans `no_knockback` et `bypasses_shield`, même profil que `tempete`) ; `revue-lot-vent.md` mis à jour | `ed8b4e3`, `61c31fb` |
| `FR-M2` Test du tonneau ouvert ne couvrant pas `src/jeu/lecture.rs` | mineur | **corrigé** : factorisation `est_ouvert`/`est_passable`/`info_de_texte` partagée par `info` et `passable_dans` + test `un_tonneau_ouvert_reste_plein_dans_info_et_passable` | `8a7728f`, `c3d1633` |
| `FROID-M4` Température gardée au titre si le module est coupé coffre ouvert | mineur | **corrigé** : `fraicheur::nettoyer_conteneur` purge `OUVERTS` et `etat::CONTENEUR` quand `!module_actif()` | `f839094`, `754d3cb` |
| `FR-m3`/`FR-m4` Identifiant `FR-m3` en double dans `revue-frigo.md` | mineur | **corrigé** : second constat renuméroté `FR-m4` | `c3d1633` |

### Recontrôle Q143 indépendant (3 relecteurs indépendants sur `a98f4c6..754d3cb`)

Trois relecteurs indépendants en lecture seule ont audité la concordance SHA, le fonctionnel,
l'ergonomie linguistique, la robustesse et la confidentialité GitHub (`0B / 1M / 4m` relevés,
tous corrigés ci-dessous, un commit par constat) :

| Constat | Gravité | Décision | Commit |
|---|---|---|---|
| `F2-M1` Mentions « non commité » résiduelles (`revue-lot-vent.md:14-18, 283-284`), attribution inexacte `53e630a`/`0adc083` (`:403, 436, 476`) et `ce commit` flottant | majeur | **corrigé** : mentions purgées, `53e630a` (4e passe) et `0adc083` (vent brûlant + tempête v2) attribués exactement, SHA `79a2f83` et `61c31fb` cités | `a43dfda` |
| `F2-m2` Référence flottante `ce commit` dans `revue-froid.md:141` | mineur | **corrigé** : remplacé par le SHA explicite `5cf72ce` | `2a08fb1` |
| `E2-m1` Directions intercardinales avec trait d'union britannique (`north-east`…) dans `en_us.json` | mineur | **corrigé** : `northeast`, `southeast`, `southwest`, `northwest` dans `outils/contenu.py` et `en_us.json` | `2637f1a` |
| `F2-m1`, `E2-m2` `filtre_use_1` sans test unitaire, élision « qu'1 eau » et bordure `restant == 0` | mineur | **corrigé** : `filtre_use_0` / `filtre_use_1` (« qu'une eau » / « only 1 use left ») / `filtre_use`, helper `cle_et_args_filtre_use` et test unitaire FR/EN (`0`, `1`, `3`) dans `src/jeu/gourde.rs` | `0e90296` |
| `C3-m1` `domaine::air::air_apres` propageait `NaN` via `f32::NAN.clamp(0.0, 100.0)` | mineur | **corrigé** : garde `!air.is_finite()` et `!apres.is_finite()` + tests `NaN` dans `src/domaine/air.rs` | `57f24cc` |

Verdict final du recontrôle Q143 indépendant : **GO** (`0` bloquant, `0` majeur, `0` mineur ouvert ;
**636 tests réussis, 0 échec, 5 ignorés** ; `cargo clippy --all-targets` sans nouvel avertissement ;
`883` clés identiques dans `fr_fr`/`fr_ca`/`en_us` ; confidentialité GitHub et ADR 0001 vérifiés).
