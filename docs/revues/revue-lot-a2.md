# Revue du lot A2 (vêtements) — 15/12/2026, revues traitées le 16/12/2026

Lot codé par un agent de Claude. Le dossier n'est pas sous Git : aucun commit ; chaque changement est cité par son fichier et sa fonction.

Contenu (cahier `08` §6 ; `vault/13`, section 1) : vêtements de lin (chemise, pantalon, chapeau, bottes), chapeau de paille, manteau, chapeau et bottes fourrés, portés comme une armure ; doublures de laine et de fourrure et enduit imperméable, posés et ôtés à l'établi. Les matières, les doublures, l'enduit, la serviette et le bilan thermique des pièces existaient depuis le lot A1 : ils sont repris, pas refaits.

## Fichiers touchés

- `src/domaine/vetements.rs` :
  - `Doublure` (laine, fourrure ; `nom`, `depuis_nom`, `valeurs` : +2/-1 et +3/-2), `Ajout` (doublure ou enduit), `Couture` (`poser`, `retirer`, `est_vide`) : une doublure au plus, un enduit au plus ; on ôte la doublure d'abord ;
  - `piece_cousue` : valeurs de la pièce plus celles de ses couches, tirées de la table du domaine ;
  - `Equipement.impermeable` passe de `bool` à une part du corps (`f32`, 0,25 par pièce enduite, au plus 1) ; `PROTECTION_ENDUIT` (1/3), `VENTILATION_ENDUIT` (-1) ;
  - tests : valeurs du cahier pour les huit pièces, doublure ajoutée, enduit par quart, une couche de chaque, noms relus.
- `src/domaine/corps.rs` : `mouillure` prend la part enduite (bornée à [0, 1], NaN → 0) ; tests mis à jour (0, 0,25, 1, 9, NaN).
- `src/jeu/vetements.rs` (nouveau) :
  - données de l'objet : `minecraft:custom_data` → `realistic_survival:couture` = `{doublure: "laine"|"fourrure", enduit: 1b}` ; seules la sorte de doublure et la marque d'enduit sont gardées, une valeur inconnue est ignorée ; `cousu` reprend `eau::donnees_changees` et `eau::composant` ;
  - `piece_portee` (lue par `lecture::pieces_portees`) ;
  - `Patron`, sorte de recette d'artisanat du mod (`realistic_survival:couture`), décision pure `issue` : exactement deux cases pleines ; « coudre » = une pièce portée seule + une doublure ou un enduit ; « découdre » = la pièce + une cisaille, la couche ôtée revient dans la case de la pièce, la cisaille s'use d'un point (rien si elle casse) ;
  - pièces cousables : les 29 armures du jeu, carapace de tortue comprise, et les neuf pièces portées du mod (scaphandre compris) ;
  - `ligne_survie` : ligne « Vêtements : isolation … (… mouillés) · ventilation … · enduit sur … % du corps » de `/survie` ;
  - `infobulle` : valeurs de la pièce et couches posées, par clés traduites ;
  - tests : chaque pièce cousable compte pour le domaine, couture gardée et relue, couture forgée bornée, patron (deux cases, une pièce à la fois, pile de deux refusée), cisaille qui rend la couche, geste lu dans la recette, infobulle.
- `src/jeu/lecture.rs` : `pieces_portees` lit les couches de chaque pièce.
- `src/jeu/commandes.rs` : `/survie` dit la ligne des vêtements.
- `src/jeu/contenu.rs` : `infobulle` (textes français en dur du lot A1) retirée ; `infobulle_traduite` couvre les matières, doublures, enduit, serviette et vêtements ; test étendu (clés présentes en français et en anglais).
- `src/lib.rs` (routage seul) : `jeu::vetements::retenir` à l'enregistrement ; lignes de `vetements::infobulle` dans l'infobulle ; repli sur les textes en dur retiré.
- `src/jeu/mod.rs` : `pub mod vetements`.
- `outils/contenu.py`, relancé (aucune sortie retouchée à la main) : section « lot A2 » — `VETEMENTS_A2`, `objets_a2` (objets, assets `equipment/<id>.json`, dessins portés copiés de `communication/objets/textures/equipment/` vers `textures/entity/equipment/humanoid[_leggings]/`, étiquettes `head_armor`, `chest_armor`, `leg_armor`, `foot_armor` en `"required": false`), `textes_a2`, `recettes_a2` (huit recettes et leurs avancements, `coudre.json` et `decoudre.json`) ; onglet Combat.

## Recettes proposées (à valider en jeu, notées dans `vault/13`)

- Chemise, pantalon, chapeau, bottes de lin : fibre de lin aux formes des armures du jeu (8, 7, 5, 4).
- Chapeau de paille : 5 pailles en forme de casque.
- Manteau de fourrure : 7 fourrures, 1 cuir au centre. Chapeau fourré : `FFF` / `FCF`. Bottes fourrées : `F F` / `C C`.
- Coudre : pièce + doublure ou enduit, sans forme. Découdre : pièce + cisaille.

Aucune n'entre en conflit avec le jeu : les ingrédients sont du mod (lin, paille, fourrure), le cuir n'y est qu'en appoint.

## Décisions

- **Patron d'artisanat du mod plutôt que des recettes de transmutation** : `crafting_transmute` aurait demandé une recette par pièce et par couche (environ 150) et écrase les données de l'objet. Le patron tourne des deux côtés, sans hôte ; le serveur refait le calcul à la prise. Comme la teinture d'armure, ces recettes n'ont pas de place fixe dans le livre de recettes : les infobulles des doublures et de l'enduit disent le geste.
- **Valeur bornée** : l'objet ne garde que la sorte de doublure et l'enduit ; le serveur tire les valeurs de sa table. Une donnée forgée ne donne jamais plus qu'une doublure de fourrure et un enduit (test `une_couture_forgee_ne_donne_que_ce_que_le_domaine_connait`).
- **Une couche de chaque** ; pour changer de doublure, on ôte l'ancienne.
- **Enduit par quart du corps** : le cahier dit « divise la mouillure par 3 ». Avec un booléen, une seule botte enduite protégeait tout le corps ; désormais chaque pièce enduite apporte un quart, les quatre donnent la division par 3.
- **Équilibrage** (formule d'usure du jeu, base 11/16/15/13 par emplacement) :

  | Pièce | Armure | Usure | Enchantabilité | Réparation |
  |---|---|---|---|---|
  | Lin : chapeau, chemise, pantalon, bottes | 0, 1, 1, 0 | 44, 64, 60, 52 (×4) | 15 | fibre de lin |
  | Chapeau de paille | 0 | 33 (×3) | 10 | paille |
  | Fourrure : chapeau, manteau, bottes | 1, 3, 1 (comme le cuir) | 66, 96, 78 (×6) | 15 | fourrure |

  Le cuir du jeu : 1/3/2/1, ×5. Le lin, léger, protège moins et s'use plus vite ; la fourrure dure plus que le cuir mais coûte de la chasse.
- **Après les revues (arbitrage B1)** : la fourrure isole 6 (manteau) et 3 (chapeau, bottes) au lieu de 4 et 2 ; une doublure ne donne que la moitié de son isolation sur une armure du jeu ; aucune pièce ne dépasse 8 d'isolation. Le chapeau de lin ne couvre plus la tête du soleil (E12).
- **Pas de jambières fourrées** : le cahier n'en prévoit pas.
- **Rendu porté** : le pantalon de lin est sur la couche `humanoid_leggings`, les autres sur `humanoid`.

## Vérifié en jeu, première passe (instance `essai-realistic-survival`, monde `essai-lot-a1`, mod seul)

Par le MCP du lanceur (scripts `essai_a2*.py` du bloc-notes de session) :

- Journal : aucune erreur de chargement des données du mod (objets, assets, étiquettes, recettes, `realistic_survival:couture`).
- `/give` des huit vêtements, des deux doublures, de l'enduit et d'une cisaille ; capture de l'inventaire (dessins des objets). Usure lue par l'inventaire : 64, 60, 44, 52, 33… comme prévu.
- **Recette réelle** en survie à l'établi : 7 fourrures + 1 cuir → manteau de fourrure, pris dans l'inventaire.
- **Patron appelé par le jeu** (grille 2×2 de l'inventaire, en survie) : manteau + doublure de laine → manteau doublé ; + enduit → manteau doublé et enduit ; + cisaille → la doublure de laine revient dans la grille, la cisaille garde `damage: 1`, le manteau garde `{enduit: 1b}` (lu par `/data get entity @s Inventory`).
- **Effet thermique** par `/survie`, hiver (jour 99), nuit, air -18 °C : sans rien, aucune ligne de vêtements et le corps tombe de 37,0 à 35,8 °C en 60 s ; ensemble fourré : « isolation +8 · ventilation -4 » (4 + 2 + 2, valeurs d'avant l'arbitrage B1) ; ensemble fourré doublé de fourrure : « isolation +17 · ventilation -10 ».
- Quatre pièces de lin enduites : « ventilation +8 · enduit sur 100 % du corps ».
- Captures de face, de jour, sans le chat (F1, vue de face) : chaque ensemble porté.

## Non vérifié en jeu, première passe (repris après les revues, voir plus bas)

- **Mouillure sous la pluie avec et sans enduit** : l'essai a eu lieu par temps froid (neige, pas de pluie) ; la mouillure est restée à 0 % dans les deux cas. La règle est couverte par les tests du domaine (`l_enduit_protege_un_quart_du_corps_par_piece`, `la_pluie_mouille_et_le_feu_seche`).
- Le ressenti après 60 s avec la fourrure : la ligne du corps est sortie des cinq messages lus ; seules les valeurs des vêtements ont été lues.
- L'infobulle au survol (valeurs et couches) : couverte par un test, pas capturée.
- Réparation à l'enclume et enchantement des vêtements.

## Vérifié en jeu après les revues (16/12/2026)

Mêmes règles, même instance et même monde, le mod reconstruit à chaque fois (scripts `essai_a2_5.py` à `essai_a2_9.py` du bloc-notes de session) :

- **Infobulles** (captures) :
  - pièce cousue : nom suivi de ses couches, puis « Froid · Chaleur (étouffe) · Pluie », la doublure (« dont froid +2 » sur le manteau, au plafond de 8), l'enduit, le geste à l'établi et la réparation ;
  - casque de fer doublé de laine : ligne du métal, tête couverte, « dont froid +1 » ;
  - doublure de fourrure, enduit, chapeau de paille.
  - Trouvé en jeu : l'infobulle ne revient pas à la ligne. Les textes ont été coupés en lignes courtes, puis recapturés.
- **Chapeau de paille** : avec une doublure de laine, la grille ne donne rien ; avec l'enduit, il est enduit.
- **Réparation en grille** : un manteau cousu et un manteau simple, abîmés, ne donnent rien ; deux manteaux simples donnent le manteau réparé (usure 60 + 70 → 30).
- **Enclume** : à gauche un manteau doublé de laine, à droite un manteau doublé de fourrure et enduit. Le résultat porte la doublure de fourrure et l'enduit, et il est pris.
- **Cisaille** : une cisaille à 237 d'usure décout un manteau enduit. L'enduit revient, la cisaille disparaît, et le son `minecraft:entity.item.break` est entendu (compte du lanceur, `heard`).
  - Le crochet `item_crafted` est bien appelé, avec la recette `realistic_survival:decoudre` et une grille de 4 cases. Je l'ai vu par une trace temporaire, retirée depuis.
  - Trouvé en jeu : joué sur l'entité du joueur (`eau::son`), le son n'était pas entendu par lui ; il est désormais joué au joueur (`PlayerRef::play_sound`).
- **Pluie** (plaine, à ciel ouvert, été, `/weather rain` 20 s, en partant de 0 %) : quatre pièces de lin enduites, mouillé 16 % ; les mêmes sans enduit, 48 %. On retrouve le tiers. Les essais en hauteur (neige au-dessus de 80 environ, puis un îlot de glace) ne mouillaient pas : il y neigeait.
- **Été sous la fourrure** (ressenti 19 °C) : `/survie` dit « confort habillé de -19 à 16 °C · trop couvert ». Le corps passe de 37,0 à 37,1 °C en deux minutes. L'écart est faible à 19 °C : je n'ai pas trouvé d'endroit plus chaud dans ce monde sans chercher un désert.
- Journal : aucune erreur du mod.

## Non vérifié en jeu après les revues

- La nage avec un enduit (règle B3) : couverte par le test `l_enduit_n_arrete_pas_l_eau_ou_l_on_nage`.
- La Solidité de la cisaille, le compte des coupes et `unbreakable` : couverts par le test `la_cisaille_s_use_casse_et_suit_solidite`.
- Le module de température coupé (S5) : ni infobulle, ni couture. Le code est lu, pas essayé en jeu.
- Le gel de la neige poudreuse avec les pièces fourrées (F7) : l'étiquette est chargée sans erreur, l'effet n'est pas essayé.
- L'onglet du livre de recettes (catégorie `equipment`).

## Dessins à montrer à Kolann

Aucun nouveau dessin : les dessins des objets et des pièces portées sont ceux de `communication/objets/textures/` et `textures/equipment/`, copiés tels quels. Captures, copiées dans `docs/revues/captures/lot-a2/` (le bloc-notes de session peut être vidé) :

- `docs/revues/captures/lot-a2/inventaire.png`
- `docs/revues/captures/lot-a2/recette_manteau.png`
- `docs/revues/captures/lot-a2/couture_laine_resultat.png`, `docs/revues/captures/lot-a2/decousure_resultat.png`
- `docs/revues/captures/lot-a2/ensemble_lin.png`, `docs/revues/captures/lot-a2/ensemble_paille.png`, `docs/revues/captures/lot-a2/ensemble_fourrure.png`

- après les revues : `infobulle_manteau_cousu.png`, `infobulle_casque_fer_double.png`, `infobulle_doublure_fourrure.png`, `infobulle_enduit.png`, `infobulle_chapeau_paille.png`, `reparation_grille_simple.png`, `enclume_couture.png`, `pluie_enduit.png`, `pluie_sans_enduit.png`, `ete_sous_la_fourrure.png`.

## Revue factorisation et fonctionnel

Constats transmis par le coordinateur, avec ses arbitrages (B1 à B4). Aucun commit (dossier hors Git) : chaque correction est citée par son fichier et sa fonction.

- **F1 (avec E1), équilibrage des doublures** — arbitrage B1. Corrigé :
  - `src/domaine/vetements.rs` :
    - `Doublure::valeurs_sur` : une doublure ne donne que la moitié de son isolation, arrondie au-dessus, sur une pièce qui n'est pas un vêtement du mod (laine +1, fourrure +2) ; la ventilation reste entière ;
    - `piece` : manteau de fourrure 6, chapeau et bottes fourrés 3 ;
    - `piece_cousue` : isolation bornée à `ISOLATION_MAX_PIECE` (8) par pièce.
  - Tests :
    - `aucune_piece_ne_depasse_huit_d_isolation`, `une_doublure_s_ajoute_a_la_piece` (métal doublé compris) ;
    - `le_corps_bouge_encore_sous_l_ensemble_le_plus_isolant` (`src/domaine/corps.rs`) borne `cible` et `pas` avec la tenue la plus isolante (+23). Sec à -40 °C, la cible reste au-dessus de 36,5 °C. Trempé, le corps perd plus d'un demi-degré en dix minutes. En été, il en gagne plus d'un demi.
- **F2 (avec E9, S3), réparation** — arbitrage B2. L'API permet de garder la couture à l'enclume, pas en grille :
  - **enclume** : `src/jeu/vetements.rs`, `enclume`, appelé par le crochet `anvil_update` (`src/lib.rs`). Le résultat garde la plus riche des deux coutures (`Couture::plus_riche`, `Couture::richesse`, domaine ; test `la_couture_la_plus_riche_l_emporte`).
  - **grille** : `prepare_item_craft` n'est pas appelé quand le jeu a déjà un résultat ; le résultat de la réparation du jeu ne se change donc pas. Une pièce cousue est refusée par la pièce d'objet `PieceCousable` (`is_combine_repairable`), attachée à chaque pièce cousable dans `retenir`. L'infobulle d'une pièce cousue le dit (« décousez avant de réparer »).
- **F3, une seule liste des vêtements** — corrigé. `VETEMENTS_DU_MOD` et `est_vetement_du_mod` sont passés dans `src/domaine/vetements.rs` ; `jeu::vetements` les reprend. Le test `la_liste_des_vetements_suit_les_onglets` compare cette liste à l'onglet Combat écrit par le générateur, dans les deux sens. `src/jeu/contenu.rs` : le module `onglets` devient `pub(crate)` pour ce test.
- **F4, valeurs en arguments** — corrigé :
  - Les lignes des doublures et de l'enduit viennent de `lignes_ajout` (`src/jeu/vetements.rs`), avec les valeurs du domaine en arguments.
  - Elles sont retirées de `infobulle_traduite` (`src/jeu/contenu.rs`) et de son test.
  - « Ventilation +1 » est retiré du texte du chapeau de paille (`outils/contenu.py`, `INFOBULLES_A2`).
- **F5 (avec S2, E13), usure de la cisaille** — corrigé dans `src/jeu/vetements.rs` :
  - `coupe` (pure, test `la_cisaille_s_use_casse_et_suit_solidite`) : usure bornée ; `max_damage` lu sur l'objet, 238 par défaut ; incassable ; Solidité.
  - `coupe_de` et `solidite` lisent l'objet ; `cisaille_apres` rend la cisaille seule.
  - Solidité sans hasard, une coupe sur (niveau + 1). Le client et le serveur voient ainsi la même cisaille, et `apres_la_prise` refait la même coupe. Le compte est gardé dans les données de la cisaille (`realistic_survival:coupes`), seulement si elle est enchantée.
  - Son de casse : `apres_la_prise`, par le crochet `item_crafted` (`src/lib.rs`), joué au joueur (`PlayerRef::play_sound`).
- **F6, nage** — arbitrage B3. Corrigé : `src/domaine/corps.rs`, `mouillure` n'applique la protection de l'enduit qu'à la pluie ; test `l_enduit_n_arrete_pas_l_eau_ou_l_on_nage`.
- **F7, gel** — corrigé : `outils/contenu.py`, `objets_a2` écrit `data/minecraft/tags/item/freeze_immune_wearables.json` avec les trois pièces fourrées, en `"required": false`.
- **F8 (avec S4), préfixe `minecraft:`** — corrigé : `src/domaine/vetements.rs`, `piece`, ne reconnaît les armures du jeu que sous `minecraft:` ; test `les_armures_du_jeu_ne_comptent_que_sous_leur_nom`.
- **F9, documentation** — corrigé :
  - en-têtes de `src/jeu/vetements.rs` ;
  - champ `Piece::impermeable` (« divise par 3 » devenu « le quart du corps ») ;
  - `mouillure` ;
  - ce compte rendu : tableau d'équilibrage et valeurs de la fourrure mis à jour plus bas.
- **F10, pile de deux** — corrigé : `case_de` (pure) ; test `une_pile_ne_se_coud_pas`.
- **F11, catégorie `equipment`** — corrigé : `outils/contenu.py`, `avec_forme` prend `categorie` ; les huit recettes de `recettes_a2` sont en `equipment`.
- **F12, tests manquants** — ajoutés :
  - `la_decousure_rend_la_couche_et_la_cisaille_a_leur_place` (`plan_des_restes`, le cœur de `remaining_items`) ;
  - `une_doublure_s_ajoute_a_la_piece` (métal doublé) ;
  - `le_corps_bouge_encore_sous_l_ensemble_le_plus_isolant` (`cible` et `pas`) ;
  - `la_ligne_de_survie_dit_le_confort_habille` (mise en forme) ;
  - `la_couture_se_garde_et_se_relit` (ce qu'écrit `cousu`).
  - `cousu` lui-même n'est pas testé hors du jeu : il faut une `ItemStack`, donc une clé d'objet que seul le jeu donne (`ItemKey` n'a pas de constructeur public, et l'outil de test du SDK, `testing`, n'est pas activé dans le crate). Il est vérifié en jeu.
- **B4, couches absurdes** (constat E14) — corrigé :
  - `accepte` (domaine) : le chapeau de paille et le casque de scaphandre ne prennent que l'enduit ;
  - `piece_cousue` ignore une doublure forgée sur eux, et `issue` la refuse (`Sorte::Piece { doublable }`) ;
  - tests `la_paille_et_le_scaphandre_ne_prennent_que_l_enduit` et `le_chapeau_de_paille_ne_prend_que_l_enduit`.

## Revue ergonomie

- **E2, infobulle** — corrigé : `lignes` (`src/jeu/vetements.rs`) écrit « Froid +N · Chaleur ±N (étouffe quand négatif) · Pluie : oui/non », puis une ligne sur le métal et une sur la tête couverte ; test `l_infobulle_dit_froid_chaleur_pluie_et_les_couches`.
- **E3, confort habillé** — corrigé :
  - `ligne_vetements` (pure) et `ligne_survie` donnent la zone de confort habillée (`corps::confort_habille`), et « trop couvert » quand le ressenti en dépasse le haut avec une ventilation négative ;
  - `/survie` passe ressenti et acclimatation (`src/jeu/commandes.rs`) ;
  - l'infobulle des pièces fourrées dit « en été, fait suer » (`INFOBULLES_A2`, `vetement_fourre`).
- **E4, texte de l'enduit** — corrigé, en français et en anglais : `enduit_objet`, `enduit_objet_quatre`, `enduit_objet_chaleur`, `vetement_enduit`.
- **E5 et E11, doublure** — corrigé : « Doublure : laine (dont froid +N, chaleur -N) ». La part est calculée par différence, plafond compris : un manteau doublé de fourrure dit « dont froid +2 », pas +3. Plus d'accord en genre, plus de double compte.
- **E6 et E7, ligne commune et textes des doublures** — corrigé :
  - toute pièce cousable a « Établi : se double ou s'enduit ; une cisaille ôte une couche » ;
  - le chapeau de paille et le scaphandre ont « Établi : s'enduit ; une cisaille ôte l'enduit » ;
  - doublures : `doublure_objet`, `doublure_objet_jeu`, `doublure_objet_exclus`, `ajout_geste`, en français et en anglais.
  - Trouvé en jeu : l'infobulle ne revient pas à la ligne ; les textes sont donc coupés en lignes courtes.
- **E8, nom d'une pièce cousue** — corrigé en partie :
  - Le nom d'une pièce cousue, dans l'infobulle, prend ses couches : « Manteau de fourrure (doublure de fourrure, enduit) » (`nom_cousu`, `etiquette`, test `l_etiquette_dit_ce_qui_est_cousu`).
  - L'objet n'est pas renommé : écrire un nom dans ses données demande un hôte (`ItemStack::set_display` passe par `text_to_nbt`), et le patron d'artisanat tourne sans hôte. Le nom affiché au-dessus de la barre d'objets reste donc celui du jeu.
- **E10, ligne de /survie** — corrigé dans `ligne_vetements` :
  - « Vêtements : aucun » ;
  - virgule décimale (`format::decimal` dans `signe`) ;
  - « réduite à +N car mouillés ».
- **E12, chapeaux** — corrigé : `piece` (domaine). Le chapeau de lin ventile (+3) sans couvrir la tête ; le chapeau de paille (+1) et le chapeau fourré la couvrent. L'écart entre les deux chapeaux est gardé. Le texte du chapeau de paille dit qu'il protège du soleil, celui du lin qu'il ne l'arrête pas.
- **E14** — voir B4 plus haut.
- **E15** — noté pour Kolann, sans changement de code. Le texte du constat ne m'a pas été transmis, seulement l'arbitrage.
- **E16, essais en jeu** — voir « Vérifié en jeu après les revues ».

## Revue cybersécurité

- **S1, cisaille seule** — corrigé : `case_de` ne reconnaît une cisaille que seule dans sa case (`count == 1`) ; `cisaille_apres` rend la cisaille à 1 (`set_count(1)`) ; test `une_pile_ne_se_coud_pas`.
- **S2** — voir F5 (usure bornée, `max_damage` et `unbreakable` lus).
- **S3** — voir F2 (réparation).
- **S4** — voir F8 (préfixe `minecraft:`).
- **S5, module coupé** — corrigé : `issue_de` ne donne rien quand le module de température est coupé ; l'infobulle et le nom cousu se taisent aussi.
- **S6, risque noté** — le texte du constat ne m'a pas été transmis. Risque que je note :
  - le patron d'artisanat tourne aussi chez le client, qui calcule son propre résultat ;
  - le serveur refait la correspondance sur sa grille à la prise, et les valeurs viennent de sa table : un client modifié ne peut que s'afficher un faux résultat, pas l'obtenir ;
  - en créatif, un joueur peut se donner une couture par `/give` ou par l'inventaire créatif, comme tout objet ; elle reste bornée à une doublure de fourrure et un enduit, sous 8 d'isolation par pièce.
