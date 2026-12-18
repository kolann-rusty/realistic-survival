# Revue du lot C (chauffage et air) — 15/12/2026

Lot codé par un agent de Claude. Les trois revues adverses sont faites et leurs constats traités (sections plus bas) ; l'essai en jeu est en fin de document. Le dossier n'est pas sous Git : aucun commit, donc pas de « commit par constat » : chaque correction est citée par fichier et fonction.

Contenu (cahier §8.2 et §8.4 ; `vault/13`, sections 4 et 5) : cheminée, poêle, grille d'aération (grille de cuivre du jeu), masque filtrant, casque de scaphandre, bouteille d'air, pompe à air, et la qualité de l'air elle-même, qui n'était pas codée (vérifié : aucune trace d'air dans `src/` avant ce lot). Le braséro est retiré (Kolann, 15/12/2026) : non codé.

## Fichiers touchés

- `src/domaine/air.rs` (nouveau) : les règles de l'air, sans `mod_api` ; 10 tests.
  - Air du lieu : surface et grottes 100 %, -1 % tous les 2 blocs sous Y 0, grotte luxuriante +30 %, plantes proches +3 % chacune (30 % au plus), Nether par biome (80, 65, 45), End 0.
  - `thermique::source_du_nom` : une seule table de ce que chaque bloc fait à l'air (feu de camp -6, fours -2, torche et bougie -0,2, cheminée sans conduit -6, poêle 0, mousse et azalée +0,5, azalée fleurie et fleur de spores +1, grilles de cuivre).
  - Bilan d'une pièce close (`air_apres`), rapporté au volume ; grille : 10 % de l'écart au dehors par minute.
  - Stades (bon, lourd, vicié, asphyxie, plus d'air) et leurs effets ; l'air senti remonte en 30 s.
  - Masque (+30 % contre fumée et soufre, pas contre le manque d'oxygène), scaphandre (puise sous 60 % ou sous l'eau ; Respiration : 2 secondes sur 3), bouteille (240 s, alarme à 20 %, +10 % pour 100 blocs ouverte), pompe (20 coups ou 10 s ; air pur seulement), réveil enfumé, stress des bêtes.
- `src/domaine/chauffage.rs` (nouveau) : combustible des foyers (charbon 4 charges, bûche 2, planche 1, bloc de charbon 16 ; pas le bois du Nether), 16 charges au plus, une charge dure 60 s dans la cheminée et 90 s dans le poêle ; lecture bornée de l'état du bloc ; 3 tests.
- `src/domaine/thermique.rs` : l'air des pièces closes tient dans la zone de chaleur, sans deuxième détection de pièce.
  - `Bloc::souffle` ; par pièce, `air` et `bilan` (feux, plantes, occupants, grilles) ; par case, `qa`, gardé d'un reclassement à l'autre comme la température.
  - `initialiser_air`, `fixer_air_dehors`, `pas_air`, `noter_plantes`, `noter_occupants`, `feux_etouffes`, `ajouter_air`, `conduit`, `foyers_allumes`, `plantes_des_pieces`.
  - Cheminée (2 000 W, rayonnement +12) et poêle (1 600 W, +10), allumés seulement ; leur puissance va aux seules pièces closes qu'ils touchent, pas au conduit.
  - Grille de cuivre : paroi de verre percée (transparence 0,5), qui ne ferme ni n'ouvre la pièce.
  - `Air::qualite` ; 7 tests.
- `src/domaine/reglages.rs` : module `air` (`[modules] air = true`), coupable ; 1 test.
- `src/domaine/vetements.rs` : casque de scaphandre, isolation 1, ventilation -2 ; 1 test.
- `src/jeu/lecture.rs` : `source` lit la table de `thermique::bloc_du_nom` (risque R19 : une seule table des sources pour les deux modèles d'habitat). Le modèle simple voit donc aussi cheminée, poêle, bougies et glace givrée.
- `src/jeu/thermique.rs` : `seconde_d_air`, `releve_air`, `noter_air`, `ouvrir_bouteille`, `air_suivi`, `conduit` ; la nuit au lit fait aussi passer l'air de la pièce.
- `src/jeu/air.rs` (nouveau) : respiration du joueur chaque seconde, bulles tenues chaque tic, effets, lanterne, masque qui s'use, scaphandre qui puise, bouteille ouverte, pompe (clic et redstone), feux étouffés, réveil enfumé, ligne de `/survie` ; 2 tests (dont : chaque message dit a sa clé dans les deux langues).
- `src/jeu/foyer.rs` (nouveau) : chargement au clic (combustible, briquet, main nue pour voir), combustion chaque seconde, suivi plafonné à 512 foyers avec une ligne au journal, foyers retrouvés par la zone après un redémarrage.
- `src/jeu/serveur.rs` : `effet_pour` ; `effet`, `degats`, `couper_regeneration`, `journal_une_fois` partagés ; stress des bêtes dans une étable à l'air vicié ; réveil enfumé.
- `src/jeu/bouilloire.rs` : `proprietes`, `etat_texte`, `poser` partagés avec les foyers et l'air (pas de copie).
- `src/jeu/contenu.rs` : blocs déclarés en code (cheminée, poêle : `lit`, `charge`, lumière allumée ; pompe : forme) ; infobulles ; test étendu.
- `src/jeu/commandes.rs` : ligne de l'air dans `/survie`.
- `src/jeu/mod.rs`, `src/domaine/mod.rs`, `src/lib.rs` (routage seul : tic du niveau, tic et seconde du joueur, clic sur bloc des deux côtés, clic d'objet, départ, réapparition, arrêt du serveur).
- `outils/contenu.py` : `objets_declares` (une seule écriture des objets des lots B et C), `modele_en_boites` généralisé (façade, variante éteinte), objets, blocs, états, butins, étiquettes (pioche, enchantements de casque), recettes et avancements, messages et infobulles ; relancé.
- `communication/objets/blocs.py` : deux dessins neufs, cheminée et poêle éteints.
- `ARCHITECTURE.md` : carte des modules, R19.

## Recettes (notées dans `vault/13`)

| Objet | Recette | Origine |
|---|---|---|
| Masque filtrant | laine + charbon de bois + ficelle | inventaire |
| Recharge du masque | masque + charbon de bois → masque neuf | **proposée** |
| Casque de scaphandre | 5 lingots de cuivre en casque, une vitre au milieu du bas | inventaire (« verre » lu comme une vitre) |
| Bouteille d'air | 2 lingots de cuivre autour d'une bouteille en verre, en colonne ; sort **vide** (`minecraft:damage` 240) | **changée** (revues E1 et F7 : 3 lingots en colonne sont le paratonnerre du jeu) |
| Cheminée | 7 blocs de briques en U autour d'un feu de camp | **proposée** |
| Poêle | 7 lingots de fer autour d'un fourneau | **proposée** |
| Pompe à air | `C C` / `CPC` / `CRC` : 6 lingots de cuivre, un piston au milieu, une redstone en bas | **proposée** (la première version en prenait 7, revue F10) |

Chaque recette a son avancement du livre de recettes.

## Décisions et écarts (à valider par Kolann)

- **Minute du cahier = minute réelle** : un feu de camp vide une pièce de 100 blocs de 6 % par minute de temps réel (une minute de jeu ne dure pas une seconde : l'air y fondrait d'un coup).
- **L'air des pièces vit dans la zone de chaleur** : il faut le modèle d'habitat thermique (par défaut) et au moins un des modules température, hydratation, nutrition. Sans zone, seul l'air du lieu compte (profondeur, Nether, End, plantes).
- **L'air des pièces est partagé et gardé** (arbitrage du coordinateur, revues F3, F4, S2) : une valeur par dimension et par case de pièce close, que toutes les zones lisent ; elle survit au retrait d'une zone, et elle est écrite chaque minute dans une pièce jointe du niveau (reconnexion, redémarrage).
- **Pièce close pour l'air** (revues F1, E6, S11) : un volume qui ne touche ni les côtés ni le fond de la zone, de 1 000 blocs au plus. Une galerie de mine ou une grotte prend l'air du lieu (cause : manque d'oxygène).
- **Feux étouffés** sous 30 % : feux de camp, torches, bougies, fours, cheminée et poêle, seulement s'ils touchent une pièce close. Le feu posé sur un bloc ne s'étouffe pas. Un four étouffé perd son feu et sa cuisson.
- **Fuite naturelle** (revue E5) : toute pièce close fuit vers le dehors de 2 % de l'écart par minute.
- **Grille d'aération** : seulement une grille qui touche à la fois une pièce close et l'air libre. Les barreaux et la trappe ouverte comptent comme des grilles (revue F8).
- **Conduit de la cheminée** : la case juste au-dessus du foyer doit être de l'air qui monte jusqu'au dehors, muré du côté de la pièce ; sinon la cheminée fume comme un feu de camp.
- **Combustible** : tout combustible ajouté rallume le foyer ; un foyer éteint encore chargé se rallume au briquet. Le cahier ne chiffre pas la durée : 1 min par charge pour la cheminée, 1 min 30 pour le poêle (« plus économe »), **16 charges** au plus (revue E13), un bloc de charbon remplit le foyer. Les foyers brûlent leur bois pendant une nuit sautée.
- **Bouteille ouverte accroupi** (clic droit seul : rien), pour ne pas vider une bouteille pleine par mégarde.
- **Pompe à la redstone** : faute de bloc qui garde un objet, la pompe alimentée remplit la bouteille **tenue en main** à un bloc d'elle, en 10 s. La pompe refuse hors de l'air pur (Nether, End, sous Y 0).
- **Réveil** : sous 60 %, nausée et faiblesse 2 min et 2 cœurs (4 points fixes, revue F15) ; sous 40 %, réveil à un demi-cœur. « Peut mourir en exigeante » est tranché ainsi : en exigeante, sous 20 %, le dormeur ne se réveille pas (type de dégâts `realistic_survival:asphyxie`, « est mort étouffé »). La nuit ne compte que si elle saute vraiment (`sleep_finished_time`).
- **End** (revue E2) : l'air y vaut 0 %, mais l'air senti baisse en 30 s à l'arrivée, avec un message propre à l'End ; l'œil de l'Ender le dit dans son infobulle.
- **Masque et casque portés** : ils s'équipent sur la tête, rendus avec l'apparence du casque de cuir (masque) et du casque de cuivre (scaphandre) du jeu ; pas de dessin porté à eux (comme les vêtements du lot A2).
- **Gabarit des foyers** : la terre cuite émaillée, pour la direction à la pose sans menu ni bloc-entité. **À vérifier en jeu** : qu'Horizon accepte des propriétés à soi sur ce gabarit, et que la façade se tourne vers le joueur.

## Ce qui manque du §8.4, et pourquoi

- Bords d'écran assombris, toux, fumée noire : pas d'effet du jeu qui les donne sans dessin ni son nouveau ; la nausée et l'obscurité par moments en tiennent lieu.
- Oxydation du casque de cuivre : non codée.
- Trou à fumée : un trou d'un bloc dans un plafond (ses quatre voisins de côté pleins, de l'air dessus et une pièce dessous) laisse la pièce close ; elle perd de la chaleur par le trou (30 W/K) et s'aère comme par une grille (`thermique::Zone::est_trou`, revue F8). Un trou plus large ouvre la pièce.
- Le masque recharge reste possible sur un masque neuf (la recette sans forme ne lit pas l'usure) : gaspillage d'un charbon, sans gain.
- Les plantes et les occupants d'une pièce sont relus toutes les 10 s, et seulement autour d'un joueur.

## Revue factorisation et fonctionnel

Relue sur le code par un relecteur indépendant (17 constats). Corrections :

- **F1** grotte comptée comme pièce close : `domaine/thermique.rs`, `Piece::coupee` et `Piece::close` (ni côté, ni fond, 1 000 blocs au plus), utilisés par `reclasser`, `fixer_air_dehors`, `pas_air_sauf`, `bilan_des_blocs`, `feux_etouffes`, `ajouter_air` ; `domaine/air.rs`, `Cause::ici` reçoit « pièce close ». Test `une_galerie_ouverte_avec_des_torches_garde_l_air_du_lieu`.
- **F2** foyer qui brûle sans fin : logique pure `domaine/chauffage.rs::seconde_de_foyer` (un chunk déchargé garde l'entrée et ses secondes) ; `jeu/foyer.rs::appliquer` et `charger` (secondes brûlées gardées dans la pièce jointe `etat::FOYERS`) ; `foyer::retrouver`, appelé toutes les 10 s par `lib.rs::player_tick_post`, sans dépendre du module air, éteint un foyer qu'il ne peut pas suivre. Test `un_foyer_suivi_garde_ses_secondes_quand_son_chunk_dort`.
- **F3** un air par joueur : `jeu/thermique.rs`, table `Etat::airs` (par dimension et par case), `seconde_d_air` (une pièce déjà avancée à ce tic par une autre zone est figée : `Zone::pas_air_sauf`), `ouvrir_bouteille` (toutes les zones qui contiennent la position), `air_suivi`. Test `l_air_d_une_piece_est_partage_et_garde`.
- **F4** air perdu à la relecture : même table, reprise dans `seconde_d_air` (`Zone::fixer_air_piece`), sauvegarde par `garder_les_airs` dans la pièce jointe `etat::AIR_DES_PIECES` (chaque minute, 65 536 cases au plus). Porte ouverte : les cases d'un volume ouvert vont vers le dehors au rythme de la température (`Zone::pas_air_sauf`, mélange `MELANGE_DEHORS`) ; test existant `une_porte_ouverte_un_instant_ne_vide_pas_la_piece`.
- **F5** nuit d'un seul bloc : `Zone::nuit` (pas d'au plus 30, feux étouffés exclus sous 30 % par `air::air_apres`, foyers éteints quand leur bois finit), appelée par `serveur::nuit_sautee`. Tests `sous_trente_pour_cent_les_feux_etouffes_ne_brulent_plus_l_air`, `la_nuit_eteint_le_foyer_quand_son_bois_finit`.
- **F6** régénération ralentie à l'horloge : `serveur::soin_refuse` refuse un soin sur deux, compté soin par soin (`REGENERATION_RALENTIE`, `ralentir_regeneration`), réglé chaque seconde par `air::seconde` et `appliquer_effets`.
- **F7** bouteille pleine à l'établi : `outils/contenu.py::recettes_c` (résultat `minecraft:damage` 240) ; réparation par assemblage exclue (`air::NonReparable`, `is_combine_repairable`, posé dans `lib.rs::register`). Test `les_objets_de_l_air_ont_les_durees_du_code`. À vérifier en jeu : que la grille refuse l'assemblage.
- **F8** barreaux, trappe ouverte, trou à fumée : `domaine/air.rs::est_grille` (barreaux), `thermique::bloc_du_nom` (trappe ouverte = grille, barreaux retirés des petits objets), `Zone::est_trou` et `fuites_des_trous`. Tests `grilles_et_barreaux`, `les_blocs_ont_leur_famille_et_leur_couleur`, `un_trou_a_fumee_chauffe_moins_sans_tout_perdre`. Compte rendu corrigé (« Ce qui manque »).
- **F9** pompe trop permissive : `domaine/air.rs::pompe_remplit` (surface, Y ≥ 0, air pur, hors pièce close), `jeu/air.rs::pompe_remplit_ici`. Test `la_pompe_ne_prend_que_l_air_libre_de_la_surface`.
- **F10** deux sources : test Rust `jeu/air.rs::les_objets_de_l_air_ont_les_durees_du_code` sur les fichiers produits ; le lot A1 passe par `objets_declares` (`contenu.py::objets`, `BLOC_POSE`). Pompe ramenée à 6 lingots partout.
- **F11** code mort, plantes relues deux fois : `est_foyer` et `de_la_famille` retirés ; plantes comptées par la zone (`jeu/thermique::plantes_autour`), le monde n'est relu qu'en repli (`air::plantes_du_monde`) ; `plantes_des_pieces` plafonné à 128.
- **F12** table des feux en trois exemplaires : une seule table `thermique::source_du_nom` (puissance, rayonnement, souffle), lue par `bloc_du_nom`, `lecture::source` et l'air ; bougies comptées par nombre pour l'air aussi ; torches de cuivre ajoutées (et à `lecture::laisse_passer_l_air`).
- **F13** noms courts : `thermique::nom_de_table` garde l'identifiant entier des blocs du mod ; utilisé par `LecteurMonde::bloc`, `lecture::source`, `air::plantes_du_monde`.
- **F14** seconde offerte avec Respiration : `domaine/air.rs::puiser_dans`, `jeu/air.rs::puiser`. Test `le_casque_ne_donne_pas_d_air_sans_bouteille_pleine`.
- **F15** dégâts du réveil : `domaine/air.rs::DEGATS_REVEIL` (4 points), `jeu/air.rs::reveil` sans facteur de difficulté et sans tuer.
- **F16** l'End éteint tout : `Zone::feux_etouffes` n'éteint que ce qui touche une pièce close ; les supports d'armure ne respirent plus (S6).
- **F17** tests manquants : ajoutés ci-dessus, plus `une_grille_sur_la_cheminee_bouche_le_conduit` et la cheminée de l'End dans `la_nuit_eteint_le_foyer_quand_son_bois_finit`. Écarté : un test de `jeu/foyer.rs` avec un faux hôte ; la logique est sortie dans `domaine/chauffage.rs` et testée là.

## Revue ergonomie logicielle

Relue par un relecteur indépendant (20 constats). Corrections :

- **E1** recette de la bouteille en conflit avec le paratonnerre : nouvelle recette (tableau plus haut). Aucune recette du jeu ne met une bouteille en verre entre deux lingots de cuivre.
- **E2** l'End tue sans prévenir : `domaine/air.rs::air_senti` symétrique (30 s pour sentir le vide) ; message `air_end` à l'arrivée (`jeu/air.rs::seconde`) ; infobulle de l'œil de l'Ender (`air::infobulle`, module allumé seulement) ; conseil `conseil_vide`. Écarté : le message à l'allumage du portail (pas de crochet utile sans détecter le cadre).
- **E3** nuit mortelle : comme F5.
- **E4** mort annoncée comme noyade : type `realistic_survival:asphyxie` (`contenu.py::blocs_c`, étiquettes `bypasses_armor`, `no_knockback`, `bypasses_shield`), messages de mort dans les deux langues, `air::blesser` (repli sur la noyade si le type manque) ; pas de message de réveil à un mort ; le réveil grave dit la cause (« un feu brûlait l'air de la chambre »).
- **E5** maison qui s'empoisonne, salle de fours : `domaine/air.rs::FUITE` ; fours étouffés (`Souffle::Feu { etouffe: true }`, `jeu/air.rs::etouffer_four` et `garder_les_fours_eteints`). Test `une_piece_close_sans_rien_fuit_lentement_vers_le_dehors`.
- **E6** galeries : comme F1.
- **E7** fatigue en profondeur : `domaine/air.rs::effets(stade, cause)`, pas de fatigue au stade lourd dû au manque d'oxygène ou au vide ; icônes montrées (`serveur::effet_visible`, 210 tics pour ne pas clignoter). Test `l_air_lourd_des_profondeurs_ne_fatigue_pas`.
- **E8** messages sans cause : `Cause::conseil`, quatre clés, passées en argument de l'annonce du stade.
- **E9** lanterne bavarde : `air::tenir_la_lanterne` parle à la prise en main, puis au changement de stade, 15 s au plus souvent.
- **E10** bouteille gâchée : refusée au-dessus de 95 % (`AIR_DEJA_BON`, `air::clic_objet`, message `bouteille_air_bon`).
- **E11** cheminée muette : `foyer::decrire` dit la pièce chauffée et son volume (`thermique::piece_chauffee`), ou « ne chauffe aucune pièce close » ; infobulles « chauffe toute la pièce close » et règle du conduit.
- **E12** combustibles refusés sans mot : `chauffage::combustible` (bois du Nether, bâton et dalle de bois : messages) ; « pas la place : 5 charges sur 16 » ; bloc de charbon accepté.
- **E13** autonomie et nuit gratuite : 16 charges ; `foyer::nuit`.
- **E14** « air lourd » en double : le poste de `/survie` s'appelle « chaleur moite » (`commandes.rs`).
- **E15** masque usé au bon air : `masque_utile` sous 80 % ; infobulle « une heure de filtrage ». Écarté : la recharge sur un masque neuf (voir « Ce qui manque »).
- **E16** pompe : message `pompe_tenir_bouteille` main vide, main secondaire acceptée à la redstone, pièce enfumée refusée (F9). À vérifier en jeu : le clic accroupi sur la pompe.
- **E17** casque sans armure : 2 points (`minecraft:attribute_modifiers`) et infobulle précise.
- **E18** anglais : « 30% », « goes out ».
- **E19** annonces qui clignotent : `Stade::avec_marge` (2 %). Test `on_ne_remonte_d_un_stade_qu_avec_deux_pour_cent_de_marge`.
- **E20** partie à plusieurs : comme F3.

## Revue cybersécurité

Relue par un relecteur indépendant (11 constats). Corrections :

- **S1** étiquettes du jeu rejetées en bloc : toute entrée du mod dans une étiquette `minecraft:` est facultative (`contenu.py::facultatifs`) : pioche, enchantements de casque, graines des villageois, `maintains_farmland`, `crops`, types de dégâts.
- **S2** air perdu ou contourné par une reconnexion : comme F4.
- **S3** réveil jugé sur la zone d'un autre : `jeu/thermique::air_du_dormeur` lit la zone du dormeur.
- **S4** nuit sans saut du temps : la nuit des pièces, des foyers et le réveil passent par `sleep_finished_time` (`lib.rs`, `serveur::nuit_sautee`), avec les seuls joueurs endormis du niveau ; `player_deep_sleep` ne garde que la nourriture et la maladie.
- **S5** combustible infini : secondes gardées (F2), `push_reaction` `Immoveable` pour la cheminée, le poêle et la pompe (`contenu::blocs`), allumage refusé avec un message quand la table est pleine (`foyer::suivre`, `foyer_trop_nombreux`).
- **S6** occupants : seules les créatures qui respirent comptent (`domaine/air.rs::respire` : ni supports d'armure, ni morts-vivants, ni golems), seulement dans une pièce close, plafond de 64 après le tri, ligne au journal (`air::regarder_la_zone`). Test `seules_les_creatures_qui_respirent_comptent`. Reste : `entities_in` parcourt les entités de la boîte de la zone toutes les 10 s par joueur.
- **S7** plantes : comme F11.
- **S8** compteur du masque remis à zéro : gardé dans le masque (`custom_data` `realistic_survival:filtrage`), écrit toutes les 10 s de filtrage (`air::seconde`, `filtrage_du_masque`). Test `domaine/air.rs::filtrer`.
- **S9** spectateur : refusé dans `foyer::clic`, `air::clic_pompe` et `air::clic_objet`.
- **S10** réparation par assemblage : comme F7.
- **S11** End et galeries : comme F1 et F16.

Contrôles faits par l'auteur : pas d'`unwrap` hors des tests dans le code touché ; les valeurs lues des pièces jointes sont bornées (`etat::AIR_DES_PIECES`, `etat::FOYERS`) ; les tables neuves sont plafonnées et le disent au journal (`MAX_AIRS_GARDES`, `MAX_FOYERS`, occupants, plantes, fours).

**Hors lot** : pendant ce travail, le coordinateur a changé, à la demande de Kolann, la moyenne du désert (24 → 25, `domaine/climat.rs`) et l'écart d'Aride (`domaine/saisons.rs`), puis la borne du test `une_lisiere_ne_fait_pas_sauter_la_temperature`. Non touché ici.

## Essai en jeu

Fait le 15/12/2026 vers 19 h 30, dans l'instance `essai-realistic-survival` (mod seul, pack de textures 64 installé), monde `essai-lot-a1`, avec le script `<dossier de travail>\essai_c.py`. Avant l'installation et avant le lancement, j'ai vérifié qu'aucun jeu ni aucune compilation native ne tournait. L'installation (`outils/essai-seul.ps1`) a réussi. **Le jeu a été fermé à la fin de l'essai** (`game_quit`), et aucun processus du jeu ne reste ouvert.

Vérifié hors du jeu : `cargo test --lib` (304 tests verts, 4 ignorés) et `cargo clippy --all-targets` (aucun avertissement), avec le dossier de compilation à part.

**Écran titre** (session de l'écran titre, pas mon lot) : capturé au lancement, avant d'entrer dans le monde. La capture est `<dossier de travail>\captures\lot-c\ecran_titre.png`. On y voit le logo, le menu Solo, Multijoueur, Mods, Options et Quitter, l'illustration et la version « Realistic Survival 0.1.0 ». Le journal `logs/realistic_survival-ecran-titre.txt` de l'instance dit :
- atlas assemblé : 52 images trouvées, 0 manquantes ;
- écrans vus : `title`, `creative`, `disconnected`.

**Journal du jeu** : deux avertissements sans rapport avec le mod (particule `ambient_entity_effect` absente, clé de session de discussion). Aucune erreur, aucun refus de gabarit, et les composants `equippable` sont acceptés.

| Essai | Résultat |
|---|---|
| `/give` des six objets | Les six objets sont donnés avec leur nom français. Inventaire capturé. |
| Pièce close de 16 blocs avec un feu de camp | L'air baisse de 6 points toutes les 10 s : 94, 88, 82, 75 (lourd), 69, 63, 57 (vicié), 51. Les effets arrivent : fatigue de minage avec icône, faiblesse, puis nausée. |
| Masque porté | Air respiré 78 % pour 48 % dans la pièce. |
| Grille de cuivre dans le mur | L'air continue de baisser (42, 37, 32) : une grille ne suffit pas contre un feu de camp dans 16 blocs, ce qui est attendu. Il se stabilise vers 29 à 30 % : le feu s'éteint sous 30 %. |
| Scaphandre et bouteille | Air respiré 100 % ; la bouteille perd 8 s d'air toutes les 8 s (usure 8, 16, 24, 32 sur 240). |
| Cheminée chargée de bûches | Elle s'allume (charge 2, une bûche prise) ; la pièce monte à 42 °C au premier relevé. |
| Poêle au charbon | « Le feu brûle encore 6 min et chauffe la pièce close (16 blocs) », charge 4. |
| Pompe à air | 3 clics : bouteille pleine à 31 %. Avec la redstone : 71 %, puis 100 %. |
| `/survie` | La ligne d'air s'affiche (« Air respiré 100 % · ici 100 % · bon »). |

**Reprise des trois points en échec** (même soir, 19 h 40 à 20 h 05, demande du coordinateur). Pour la bouteille et les feux étouffés, une trace temporaire écrivait dans `<dossier de travail>\trace_lot_c.txt`. Elle a été retirée du code et le fichier a été effacé. L'instance a ensuite été réinstallée sans elle.

- **Cheminée et conduit : la faute venait du script, pas du mod.**
  - *Ce que faisait le premier script* : il posait la cheminée dans la pièce, contre le mur, puis une brique juste au-dessus d'elle. Il creusait le conduit dans le mur, derrière elle. La règle du mod (`domaine/thermique.rs::a_un_conduit`) demande de l'air **juste au-dessus** du foyer, qui monte jusqu'au dehors, et l'infobulle le dit. La cheminée avait donc raison de dire « pas de conduit ».
  - *Reprise* : cheminée dans le mur du fond, conduit d'air muré de briques juste au-dessus d'elle, sur huit blocs, jusqu'au ciel, et un manteau de brique côté pièce. Le jeu a relevé la colonne : de l'air de y 181 à 191. Une capture prise d'en haut montre le conduit de briques jusqu'au foyer.
  - *Résultat* : « Le feu brûle encore 2 min et chauffe la pièce close (17 blocs) ». La pièce monte de 15 à 38 °C (2 000 W reçus). L'air ne baisse que par le souffle du joueur : 100, puis 98 % en une minute.
  - *Conduit bouché* : en remettant une brique au-dessus de la cheminée, elle dit « n'a pas de conduit » et enfume la pièce, de 3 points toutes les 10 s.
- **La chute de 42 à 19 °C au premier essai** : la cheminée s'est étouffée.
  - Au premier essai, la pièce était déjà à 30 % d'air, à cause du feu de camp d'avant. Sans conduit, la cheminée l'a fait passer sous 30 %, et le mod l'a éteinte, comme le veut le §8.4.
  - La reprise l'a reproduit et tracé. La pièce passe de 100 à 30 % en 210 s. La trace note alors « feu étouffé en [440, 180, 442] », la cheminée passe à `lit=false`, et la pièce retombe de 39 à 15 °C (le dehors) en moins de 10 s.
  - La chute est si rapide parce que l'air d'une petite pièce garde très peu de chaleur, et que les murs de pierre n'avaient pas eu le temps de chauffer en quelques minutes. Ce n'est pas un défaut.
  - Le message « feu étouffé » n'a pas été relevé, parce qu'un autre message l'a recouvert dans la barre d'action. Ce point reste à regarder.
- **Recette du masque : la faute venait du script, pas du mod.**
  - Le premier essai s'était fait en mode créatif. L'inventaire créatif n'a pas de grille de fabrication : la capture `recette_masque.png` montre les onglets créatifs.
  - `/recipe give @s realistic_survival:filter_mask` répond « Aucune nouvelle recette n'a été apprise » : la recette est connue du jeu et déjà débloquée. Une recette refusée donnerait une erreur, et il n'y en a aucune au journal.
  - En mode survie, avec la grille 2 × 2 de l'inventaire, laine, charbon de bois et ficelle donnent **1 masque**, et les trois ingrédients sont consommés.
- **Bouteille ouverte dans la pièce : elle marche.** La trace montre que le geste arrive bien au serveur :
  - debout : `right_click_item`, accroupi `false`, aucun effet (c'est voulu) ;
  - accroupi : `right_click_item`, accroupi `true`, pièce close de 17 blocs à 29,7 %.
  - Message : « La bouteille se vide dans la pièce : +59 % d'air pour 17 blocs ». C'est bien 10 % pour 100 blocs (1 000 / 17 = 58,8).
  - La pièce passe de 30 à 88 %, et la bouteille est vide (usure 240).
  - Au premier essai, le clic est sans doute parti avant que le jeu ait reçu l'accroupissement : la touche était tenue 0,3 s, contre 0,6 s ici. Un clic debout ne fait rien, sans message, et c'est ce que le relevé a montré.
- **Défaut du mod trouvé à la reprise, et corrigé.**
  - *Défaut* : une bouteille ouverte moins d'une minute avant de quitter le monde était perdue. L'air gardé ne s'écrivait qu'une fois par minute, et la pièce est revenue à 30 % après un redémarrage.
  - *Correction* : `jeu/thermique.rs`. `ouvrir_bouteille` note la dimension dans `Etat::airs_presses`, et `garder_les_airs` écrit l'air dès la seconde suivante. Le reste de l'air garde son rythme d'une minute : au plus une minute d'évolution lente perdue si l'on quitte.
  - *Test* : un cas ajouté à `l_air_d_une_piece_est_partage_et_garde`.
  - *Vérifié en jeu* : bouteille ouverte, monde quitté 3 s plus tard puis rouvert. La pièce est à 89 % au chargement.
  - J'ai écarté l'écriture au crochet `level_save` : la documentation ne dit pas dans quel niveau il range l'attache `Holder::Level`.

**Reste non vérifié** :
- la lanterne : son message n'a pas été vu séparément ;
- le message « feu étouffé » ;
- les onglets créatifs et la réparation à la grille.

Après la correction : `cargo test --lib` donne 304 tests verts et 4 ignorés, et `cargo clippy --all-targets` ne donne aucun avertissement. Le jeu a été fermé à la fin de chaque essai, et aucun processus du jeu ne reste ouvert.

Captures de la reprise : `<dossier de travail>\captures\lot-c-reprise\` :
- `conduit_vu_d_en_haut.png` : le conduit de briques vu du ciel, jusqu'au foyer ;
- `cheminee_avec_conduit.png` : « chauffe la pièce close (17 blocs) » ;
- `cheminee_allumee_premiere_fois.png` ;
- `bouteille_ouverte.png`.

Scripts : `essai_c2.py`, `essai_c3.py` et `essai_c4.py` dans le même scratchpad, avec le journal `essai_c2.log`. Le dossier `captures\lot-c2\` contient des copies mal nommées, à ignorer.

Captures : `<dossier de travail>\captures\lot-c\` (`ecran_titre.png`, `inventaire_objets.png`, `recette_masque.png`, `piece_enfumee.png`, `cheminee_allumee.png`, `pompe.png`).

## À montrer à Kolann

- Deux dessins neufs de Claude : la cheminée éteinte (`CHEMINEE_FACE_ETEINTE`, cendres au lieu des flammes) et le poêle éteint (`POELE_PORTE_ETEINTE`, sans lueur), dans `communication/objets/blocs.py`.
- Les quatre recettes proposées.
- Les décisions ci-dessus.
