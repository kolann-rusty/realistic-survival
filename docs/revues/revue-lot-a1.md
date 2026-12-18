# Revue du lot A1 (matières, lin, recettes, butin, serviette) — 14/12/2026

Trois relecteurs indépendants (agents de Claude) ont reçu le code, pas l'avis de l'auteur. Le dossier n'est pas sous Git : aucun commit. Chaque constat est rattaché à l'endroit du code qui le corrige, ou à la raison qui l'écarte.

Fichiers du lot :
- `src/jeu/contenu.rs` ;
- les appels dans `src/lib.rs` (`loot_table_load`, `right_click_item`, `item_tooltip`, `player_logged_out`, oubli du monde) ;
- `hud::carnet::infobulle_objet` ;
- `"flax"` dans `jeu/lecture.rs` ;
- `outils/contenu.py`, et les fichiers qu'il écrit sous `data/` et `assets/`.

Vérification après correction : `cargo test --lib` donne 237 passés et 4 ignorés ; `cargo clippy --all-targets` ne donne aucun avertissement. L'essai en jeu reste à faire.

## Factorisation et fonctionnel

| Constat | Suite |
|---|---|
| F1 haute : paille = 3 blés sans forme, en conflit avec le pain | Corrigé : recette à forme, 3 blés **en colonne** (`avec_forme("straw", …)` dans `outils/contenu.py`). |
| F2 moyenne : l'enduit copie le rayon de miel et cirerait le cuivre | Corrigé : gabarit `minecraft:leather`. |
| F3 basse : les biomes du lin sont écrits deux fois et diffèrent (prairie) | Corrigé en partie : prairie retirée, il reste `plains` et `sunflower_plains`. Le test `l_herbe_des_plaines_…` vérifie que chaque biome du butin correspond à un biome favorable de `domaine::cultures::plage("realistic_survival:flax")`. Une constante unique demanderait de mettre des identifiants complets dans le domaine : écarté pour ce lot. |
| F4 basse : le commentaire sur Butin promet plus que le code | Corrigé : le commentaire dit « 0 ou 1 de plus par niveau » ; un test fige le format. |
| F5 basse : `killed_by_player` n'est pas dans la conception | Corrigé : condition retirée. Un renard tué par la lave ou par un loup laisse sa fourrure. |
| F6 basse : l'anti-rebond est écrit deux fois (serviette, eau) | Corrigé en partie : fonction pure `contenu::accepte`, testée. Le passage de `eau.rs` sur cette fonction est reporté au lot B, qui retouche l'eau. |
| F7 basse : la serviette ignore le module température et sèche 40 % par seconde au clic tenu | Corrigé : module vérifié (`modules.temperature`) ; Kolann a tranché le 14/12 (« Les serviettes s’usent. ») : vingt usages, un par coup qui sèche (`hurt_and_break`). |
| F8 basse : les fermiers ne replantent pas le lin | Corrigé : `data/minecraft/tags/item/villager_plantable_seeds.json` (`replace: false`). |
| F9 basse : tests manquants | Ajoutés : herbe haute, format de Butin, anti-rebond, cohérence des biomes. La relecture des JSON générés est laissée à l'essai en jeu (journal de chargement). |
| F10 basse : le générateur dépend de `communication/objets` | Écarté : le dossier appartient au projet, et les textures validées par Kolann y vivent. À noter dans `ARCHITECTURE.md` au prochain passage. |

## Ergonomie

| Constat | Suite |
|---|---|
| E1 : les recettes n'apparaissent pas dans le livre | Corrigé : un avancement par recette, débloqué par le premier ingrédient (`data/realistic_survival/advancement/recipes/misc/`). |
| E2 : le lin récolté ne sert à rien | Corrigé par l'infobulle « Servira aux vêtements de lin. » Les vêtements de lin arrivent au lot A2. |
| E3 : les doublures, l'enduit et la fourrure n'ont pas d'infobulle | Corrigé : `contenu::infobulle`, une ligne grise par objet ; un test couvre les 8 objets. |
| E4 : les graines de lin sont introuvables hors des plaines | Corrigé en partie : l'infobulle des graines dit où les trouver. La chance (1 sur 20) est gardée, à revoir après l'essai. |
| E5 : le seuil « sec » de la serviette diffère de celui de l'écran | Corrigé : on reprend `hud::places::SEUIL_MOUILLE`. |
| E6 : les messages sont au masculin | Corrigé : « Rien à sécher. », « Vous voilà au sec. » |
| E7 : un clic refusé n'affiche rien | Écarté pour l'instant : le refus ne dure qu'une seconde. Un son est prévu avec les sons du mod. |
| E8 : l'enduit copie le rayon de miel | Voir F2. |
| E9 : lisibilité des textures | Écarté : dessins validés par Kolann. Les remarques (croix de l'enduit, paille proche du pain) lui sont transmises. |
| E10 : « Lin » est à la fois l'objet et le bloc | Corrigé : l'objet s'appelle « Fibre de lin » (« Flax Fiber »). |
| E11 : le lapin laisse peau et fourrure | Corrigé : le lapin laisse 0 ou 1 fourrure. |
| E12 : pas d'onglet créatif | Reporté : à voir quand le mod aura assez d'objets. |

## Cybersécurité

| Constat | Suite |
|---|---|
| S1 : une table de butin refusée viderait le butin d'origine | Corrigé en partie : `explosion_decay` ajouté au pool de l'herbe. Contrôle à faire à l'essai en jeu (journal de chargement, puis `/loot`). |
| S2 : la table des coups de serviette n'est pas vidée au changement de monde | Corrigé : `contenu::oublier_le_monde`, appelée avec les autres. |
| S3 : `sys.path.insert(0, …)` dans le générateur | Corrigé : `sys.path.append`. |

Aucune faille exploitable n'a été trouvée : l'anti-rebond tourne côté serveur, rien n'est écrit côté client, aucun `unwrap` hors des tests, et aucune recette ne duplique d'objet.

## Essai en jeu (14/12/2026, instance d'essai, mod seul)

Constats de l'essai, chacun corrigé avant la fin de l'essai. Pas de dépôt Git : pas de commit à citer, le correctif est nommé par son fichier.

| Constat | Suite |
|---|---|
| J1 : le butin écrit à l'ancienne (`conditions`, `functions`) est ignoré sans message par Horizon 26.x | Corrigé : `contenu.rs` et `outils/contenu.py` écrivent `condition`, `modifier`, `all_of`, `match_block`. Mesuré par `/loot` : fourrure chez les cinq animaux, rien de plus chez la vache. |
| J2 : le moteur de butin ignore `location_check` par biome | Corrigé : le filtre du biome passe dans le crochet `loot_drops` (`contenu::filtrer_chute`). Herbe cassée à la main, 120 touffes : 7 graines de lin en plaine, 0 en forêt. |
| J3 : une recette de four dont l'ingrédient porte un composant casse **toutes** les tables de butin du serveur | Corrigé : la recette de l'eau bouillie au four est retirée (`eau.rs`) ; seul le feu de camp fait bouillir. Le four reviendra si Horizon accepte ces ingrédients. |
| J4 : l'usure de la serviette appelée depuis le clic droit ne fait rien | Corrigé : l'objet usé est remis en main (`set_hand_item`). Mesuré : 1 usage par séchage, aucun à sec, disparition au vingtième. |
| J5 : `eprintln!` fait planter le jeu quand la sortie d'erreur est fermée | Corrigé : `serveur::journal` écrit par `writeln!` sans paniquer. |
| J6 : le livre de recettes ne débloquait pas serviette et doublure de laine | Corrigé : `contenu.py` garde le `#` de l'étiquette (`#minecraft:wool`) et écrit `recipes`. Mesuré : les deux recettes se débloquent en prenant de la laine. |
| J7 : le lin disparaissait après un ou deux stades | Corrigé : la terre labourée sèche redevenait de la terre et le lin tombait sans rien lâcher, faute de l'étiquette `maintains_farmland`. `contenu.py` ajoute le lin à `maintains_farmland` et à `crops`. Mesuré : le lin pousse jusqu'au stade 7 sur terre sèche, comme le blé. |

Non essayé en jeu : les infobulles (couvertes par un test unitaire) et les fermiers qui replantent le lin.

## Contre-contrôle

À faire par Antigravity avant publication (règle Q143) : relire ce compte rendu contre le code, puis noter le contrôle dans `COORDINATION.md`.
