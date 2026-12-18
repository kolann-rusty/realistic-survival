# Revue du lot « journal du bouleau » (constat C4-portage)

Correction du constat **C4-portage** signalé dans `docs/revues/revue-portage-13.md`, demandée par Kolann le 17/12/2026 avant la sortie en alpha `0.1.0-alpha.1`.

- **Point de départ** : `073d5a0` (version `0.1.0-alpha.1`, Horizon `nightly-2026-12-13-7ec3f5b`).
- **Branche** : `lot-journal-bouleau` (worktree dédié, sans toucher au dossier principal du mod).

## Problème corrigé et choix d'architecture

`rapport_bouleau` (`src/jeu/client.rs`) ouvrait jusqu'ici `logs/realistic_survival-bouleau.txt` en ajout (`append(true)`) en chemin relatif au répertoire courant, sans plafond ni rotation, et `noter_le_cout_du_bouleau` y ajoutait une ligne toutes les 200 tics client (~10 s) chez chaque joueur (~50 Kio/h).

**Choix retenu et justifié** : cumuler les **deux** protections demandées :
1. **Éteint chez le joueur par défaut** : `rapport_bouleau` écrit toujours dans `serveur::journal` (`stderr`, préfixe `[realistic_survival]`), mais n'ouvre, ne crée ni ne fait grossir aucun fichier sur disque tant que la variable d'environnement `REALISTIC_SURVIVAL_JOURNAL_BOULEAU` n'est pas posée explicitement (`1`, `true` ou `oui`, lu une fois via `OnceLock`).
2. **Remis à zéro, résolu dans `<instance>/logs/` et plafonné à 64 Kio même en mode d'essai** : quand la variable est active, le chemin est résolu dans `host.instance_dir().join("logs/realistic_survival-bouleau.txt")` (la ligne de démarrage précoce de `lib.rs` est mise en attente jusqu'au premier `client::tick`), ouvert une seule fois sans fenêtre TOCTOU (`FILE_FLAG_OPEN_REPARSE_POINT` sous Windows, `O_NOFOLLOW` sous Unix, contrôle du dossier parent et du descripteur avant `set_len(0)`), et plafonné strictement à 64 Kio avis final compris.

Ce choix garantit zéro écriture disque et zéro bruit de fichiers chez les joueurs tout en conservant un diagnostic borné, répétable et sûr pour les essais.

## Chaîne des commits (par groupe thématique de constats)

Certains commits regroupent plusieurs constats liés sur un même sous-mécanisme (`e5e4caa` : 6 constats, `a6be92d` : 2 constats, `0074332` : 2 constats).

| Commit | Objet |
|---|---|
| `4dbbbe7` | Correctif initial **C4-portage** : arrêt de l'écriture fichier chez le joueur, activation par `REALISTIC_SURVIVAL_JOURNAL_BOULEAU`, remise à zéro et plafond, premiers tests unitaires (`src/jeu/client.rs`). |
| `e5e4caa` | Revues **F1 / C1 / E3 / F2 / F5 / E6** (6 constats regroupés ; `F5` et `E6` inclus dans le même lot que le formatage de l'avis et le plafond) : réservation de la taille de l'avis dans `plafond` (invariant strict `taille <= plafond`), avis formaté depuis `plafond` citant `la sortie d'erreur [realistic_survival]`, formulation de l'absence de création du dossier parent (`E6`), lecture de la taille disque réelle, écriture atomique par `write_all`, `Mutex::new` constant (`F5`). |
| `a6be92d` | Revues **C2 / C5** (2 constats regroupés) : ouverture sans fenêtre TOCTOU (`FILE_FLAG_OPEN_REPARSE_POINT` / `O_NOFOLLOW`, contrôle du dossier parent et du descripteur avant `set_len(0)`), descripteur unique gardé dans l'état et fermé au plafond ou sur refus, signalement unique d'erreur au journal. |
| `dc0f03c` | Revue **C3** : résolution du fichier dans `host.instance_dir()` (mémorisé une fois au premier `client::tick`, sans allocation ensuite) et mise en attente de la ligne de démarrage précoce plutôt que d'utiliser le CWD. |
| `b5fcdf9` | Revue **C4-cyber** : nettoyage complet des caractères de contrôle (`c.is_control()` + `\u{2028}`/`\u{2029}`) avant `serveur::journal` et avant le fichier ; visibilité réduite à `pub(crate)`. |
| `9435a45` | Revue **E4** : avertissement unique au journal si `REALISTIC_SURVIVAL_JOURNAL_BOULEAU` contient une valeur non reconnue, et documentation de la variable dans `ARCHITECTURE.md` (§9). |
| `0074332` | Revues **F3 / C6** (2 constats regroupés) : essais unitaires complémentaires (plafonds `0` et `< avis`, UTF-8 multi-octets, contrôles ANSI/NUL/Unicode, refus d'un répertoire cible, reprise après dossier parent absent, garde `Drop` de nettoyage). |
| `2d80cf2` | Contre-contrôle Q143 (point 1) : constante `O_NOFOLLOW` définie par architecture Linux sans dépendance externe (`0x8000` sur `aarch64`/`arm`/`powerpc`/`powerpc64`, `0x20000` sur `x86`/`x86_64`/`riscv`/`loongarch`/`s390x`/`mips`/`sparc`, `0x0100` sur macOS/BSD). |

## Trois revues adverses indépendantes (sur `4dbbbe7`)

### 1. Factorisation et fonctionnel

| Constat | Gravité | Suite |
|---|---|---|
| F1. L'avis de plafond (`53` octets) dépassait `plafond` et n'actualisait pas `octets_ecrits` | majeur | corrigé (`e5e4caa`) |
| F2. `writeln!` en deux écritures non tamponnées + allocation avant `open` | mineur | corrigé (`e5e4caa`) |
| F3. Angles morts des tests (borne stricte, plafonds extrêmes, UTF-8, répertoire, nettoyage `Drop`) | mineur | corrigé (`0074332`) |
| F4. `ecran_titre.rs` écrit encore `logs/realistic_survival-ecran-titre.txt` sans plafond | mineur | écarté (hors périmètre C4-portage ; signalé en suivi pour Kolann) |
| F5. `LazyLock<Mutex<...>>` remplaçable par `Mutex::new` const ; « 64 Kio » codé en dur dans l'avis | observation | corrigé (`e5e4caa`) |

### 2. Ergonomie logicielle et maintenance

| Constat | Gravité | Suite |
|---|---|---|
| E1. `noter_le_cout_du_bouleau` continue d'écrire toutes les 10 s dans `serveur::journal` et d'appeler `Instant::now()` par feuille | majeur | écarté pour ce lot : la consigne demande explicitement de garder la ligne au journal du mod (`serveur::journal`) ; point remonté à Kolann pour décision ultérieure |
| E2. Asymétrie avec `logs/realistic_survival-ecran-titre.txt` (non borné chez le joueur) | majeur | écarté (hors périmètre C4-portage ; signalé à Kolann avant ou après alpha) |
| E3. Avis de plafond ambigu (« journal du mod ») et « 64 Kio » en dur | mineur | corrigé (`e5e4caa`) |
| E4. `REALISTIC_SURVIVAL_JOURNAL_BOULEAU` absente de `ARCHITECTURE.md` et faute de frappe silencieuse | mineur | corrigé (`9435a45`) |
| E5. Ancien `logs/realistic_survival-bouleau.txt` laissé figé chez les testeurs existants | mineur | écarté : sans impact pour les nouveaux joueurs ; effacement manuel suffisant |
| E6. Formulation « n'en crée pas le dossier parent » | observation | corrigé (`e5e4caa`) |

### 3. Cybersécurité et robustesse

| Constat | Gravité | Suite |
|---|---|---|
| C1. Dépassement du plafond par l'avis final, écriture partielle et taille disque ignorée | majeur | corrigé (`e5e4caa`) |
| C2. Fenêtre TOCTOU entre `symlink_metadata` et `open(truncate)` + parent `logs/` non vérifié | majeur | corrigé (`a6be92d`) |
| C3. Chemin relatif au CWD au lieu de `host.instance_dir()` | majeur | corrigé (`dc0f03c`) |
| C4-cyber. Nettoyage incomplet des contrôles (ANSI/NUL/Unicode) et `pub fn` trop large | mineur | corrigé (`b5fcdf9`) |
| C5. Bouclage silencieux sur erreur persistante / refus de type | mineur | corrigé (`a6be92d`) |
| C6. Tests unitaires incomplets sur les invariants de plafond et sécurité | mineur | corrigé (`0074332`) |
| C7. Concurrence, absence de panique, `etat::verrou`, pas de nouvelle dépendance ni capacité (`registries`), pas de prénom ni chemin local | observation | vérifié conforme |
| C8. Fichier analogue non borné dans `ecran_titre.rs` | observation | hors périmètre C4-portage ; signalé en suivi |

## Suites du contre-contrôle Q143 (Claude, 17/12/2026)

1. **`O_NOFOLLOW` par architecture Linux** : corrigé dans `2d80cf2` (`0x8000` sur `aarch64`/`arm`/`powerpc`/`powerpc64`, `0x20000` sur `x86`/`x86_64`/`riscv`/`loongarch`/`s390x`/`mips`/`sparc`, `0x0100` sur macOS/BSD ; sans dépendance externe `libc`).
2. **Mention de la chaîne de commits** : corrigée ci-dessus pour indiquer fidèlement les regroupements (`e5e4caa` : 6 constats dont `F5` et `E6`, `a6be92d` : 2, `0074332` : 2).
3. **Homonymie « C4 »** : distinguée entre **C4-portage** (`docs/revues/revue-portage-13.md`) et **C4-cyber** (nettoyage des contrôles / visibilité `pub(crate)`).

## Vérifications

- **`cargo test --lib`** (sur `0074332`) : **569 réussis, 0 échec, 4 ignorés** (+3 nouveaux essais sur le journal du bouleau).
- **`cargo clippy --all-targets`** (sur `0074332`) : propre (**0 avertissement nouveau**, seul l'avertissement préexistant `src/jeu/ecran_titre.rs:295` reste).
- **Empaquetage et construction native** : `cargo horizon-mod build` + `horizon-launcher native-build` sur `essai-realistic-survival` (`nightly-2026-12-13-7ec3f5b`) → build `native-7ec3f5b-916f0acf0d54` réussie (16 s).

## Essai en jeu muet hors écran

17/12/2026, instance `essai-realistic-survival` en `nightly-2026-12-13-7ec3f5b`, mod seul (`native-7ec3f5b-916f0acf0d54`), monde `essai-seul`, `--offscreen`, son coupé (`soundCategory_master:0.0`), aucun autre `horizon-client` actif :

1. **Passe joueur normal (variable absente, 2 min 15 s)** :
   - `logs/realistic_survival-bouleau.txt` : **absent** (`0` octet, aucun fichier créé ni grossissant après 2 min 15 s de maillage).
   - Journal du mod (`stderr`, 18 lignes `[realistic_survival]`) : la ligne de démarrage (`[realistic_survival] bouleau : teinte prise par le mod, au rythme des saisons (réglages pas encore lus, valeurs par défaut)`) et 12 relevés périodiques de maillage sont bien présents, aucune erreur ni panique.
2. **Passe mode d'essai (`REALISTIC_SURVIVAL_JOURNAL_BOULEAU=1`, 30 s)** :
   - `<instance>/logs/realistic_survival-bouleau.txt` créé (`229` octets), contenant la ligne de démarrage différée puis la mesure de maillage. Fichier nettoyé après vérification.
3. Instance libérée, aucun processus `horizon-client` restant.

## Suivis signalés à Kolann (hors ce lot)

- **`ecran_titre.rs` (`E2 / F4 / C8`)** : `logs/realistic_survival-ecran-titre.txt` est encore écrit en `append(true)` sans plafond ni garde chez le joueur ; à traiter par le même mécanisme si souhaité avant ou après l'alpha.
- **Mesures par feuille hors mode d'essai (`E1`)** : si le relevé toutes les 10 s dans `serveur::journal` n'est plus nécessaire en partie normale, les `Instant::now()` par feuille pourront être conditionnés à `fichier_bouleau_active()` dans un lot ultérieur.
