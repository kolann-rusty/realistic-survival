# Revue du lot B (l'eau) — 15/12/2026

Lot codé par un agent de Claude, essayé en jeu seul. Les trois revues adverses sont rendues ; leurs constats sont traités plus bas, chacun avec sa correction (fichier et fonction) ou la raison de l'écarter. Le dossier n'est pas sous Git : aucun commit, donc pas de commit par constat.

Contenu (cahier §9.2, §9.3, §11.1 ; `vault/13`, section 2, sel, sel gemme et bouilloire) : gourde en cuir, gourde isotherme, filtre à charbon, tisane chaude, boisson fraîche, jus de fruits, sels de réhydratation, sel, sel gemme, bouilloire, chaudron posé sur un feu. Report du lot A1 : l'anti-rebond de `jeu/eau.rs` passe par `contenu::accepte` (constat F6).

## Fichiers touchés

- `src/domaine/eau.rs` (nouveau) : les règles, sans `mod_api`.
  - Mélange de deux eaux : la pire l'emporte.
  - Gourde : contenu, gorgées, capacité ; lecture bornée d'une valeur venue de l'objet.
  - Eau versée sur soi : mouillure +50 %, corps -1 °C.
  - Tisane et boisson fraîche : efficaces 2 min en bouteille, 10 min dans l'isotherme.
  - Filtre : refuse l'eau de mer.
  - Ce qui chauffe : feu de camp allumé, feu, lave, magma ; pas le feu des âmes.
  - Bouilloire, dont l'état du bloc se relit tel qu'il a été écrit.
  - Chaudron : bout en 2 min ; une eau brute ajoutée le rend à faire bouillir.
  - 15 tests (après la revue).
- `src/domaine/mod.rs` : `pub mod eau`.
- `src/domaine/nutrition.rs` : le jus de fruits nourrit (végétaux 12, glucides 6) ; un test.
- `src/domaine/maladie.rs` : l'eau pure se dit « Eau potable : bouillie ou filtrée ».
- `src/jeu/gourde.rs` (nouveau) :
  - les gestes de la gourde : remplir à une source ou à un chaudron, boire, verser sur soi, transvaser la bouteille de l'autre main ;
  - le refroidissement de la tisane et de la boisson fraîche ;
  - le filtre ;
  - les recettes du feu de camp pour les gourdes ;
  - ce que boit le joueur (`ce_qui_est_bu`) ;
  - 2 tests.
- `src/jeu/bouilloire.rs` (nouveau) :
  - la bouilloire (verser, puiser, prendre le sel, chauffe) ;
  - le chaudron sur le feu : suivi en mémoire par dimension et gardé dans la pièce jointe du niveau ;
  - un test.
- `src/jeu/etat.rs` : pièce jointe `EAUX` (`eaux_sur_le_feu`, v1, 512 eaux au plus par dimension, valeurs bornées au décodage) ; un test.
- `src/jeu/eau.rs` :
  - anti-rebond par `contenu::accepte` (F6) ;
  - `attendre_remplissage` pour la bouteille puisée au chaudron ;
  - les gourdes sur le feu de camp, avec le même refus de l'eau de mer et de l'eau déjà bouillie ;
  - aides passées en `pub(crate)` ;
  - les anciennes lignes « Eau bouillie : saine » sont retirées des bouteilles.
- `src/jeu/contenu.rs` :
  - `user_de` (usure de N coups), réutilisé par la serviette et le filtre ;
  - les infobulles du filtre, du jus, des sels, du sel, du sel gemme et de la bouilloire ;
  - `blocs()` : déclaration en code de la bouilloire (propriétés `contenu` et `niveau`, forme) et du sel gemme.
- `src/jeu/serveur.rs` : `objet_consomme` lit la boisson par `gourde::ce_qui_est_bu`. Une gourde dit son contenu ; une tisane refroidie ne réchauffe plus.
- `src/jeu/mod.rs` : les deux modules.
- `src/lib.rs` (routage seul) :
  - parts des objets ;
  - crochet `blocks` ;
  - gorgée de gourde (`living_entity_use_item_finish`, même réponse des deux côtés) ;
  - clic sur la bouilloire et le chaudron ;
  - `block_changed` ;
  - tic du niveau ;
  - gourdes acceptées par le feu de camp ;
  - oubli au départ du serveur.
- `outils/contenu.py` : objets, textures, modèles, butins, étiquettes, génération du sel gemme, recettes et avancements, langues ; relancé.
- `ARCHITECTURE.md` : carte des modules.

## Recettes proposées (notées dans `vault/13`, à valider en jeu)

| Objet | Recette | Origine |
|---|---|---|
| Gourde en cuir | 2 cuirs + 1 ficelle | inventaire |
| Gourde isotherme | 1 lingot de fer + 1 laine + 1 gourde en cuir | inventaire, un seul lingot proposé |
| Filtre à charbon | charbon de bois + papier + ficelle | inventaire |
| Tisane chaude | eau bouillie ou filtrée + petite fleur | **proposée** (l'inventaire dit « chaudron ou table de cuisson », que le mod n'a pas) |
| Boisson fraîche | eau bouillie ou filtrée + glace | inventaire, eau potable précisée |
| Jus de fruits | 3 fruits (pomme, baies, baies lumineuses, tranche de pastèque) + bouteille vide | **proposée** |
| Sels de réhydratation | eau bouillie ou filtrée + sel + sucre | inventaire |
| Bouilloire | 5 lingots de fer en cuve, 1 bâton au-dessus | **proposée** |

Chaque recette a son avancement du livre de recettes. L'eau potable d'une recette est reconnue par le composant de la bouteille (`neoforge:components`). L'essai montre que ce type d'ingrédient, à l'établi, ne casse pas les butins, contrairement au four (A1, J3).

## Décisions prises en codant

- **Gourde bouillie au feu de camp, pas au four** : comme la bouteille, une recette de feu de camp par provenance et par nombre de gorgées (40 recettes). Les gorgées sont écrites en texte dans l'objet pour que la recette les reconnaisse.
- **Gourde bue** : le jeu la consomme comme un aliment (`minecraft:consumable`) ; le mod rend la gourde moins une gorgée à la fin de la gorgée. Une gourde vide ne se boit pas : viser une source la remplit.
- **Mélange** : verser une eau dans une gourde qui en contient garde la pire des deux. Une tisane ne se mêle pas à de l'eau.
- **Bouilloire** : son contenu est l'état du bloc. On verse des bouteilles, on puise à la bouteille vide, on prend le sel à main nue. Clic à main nue : ce qu'elle contient. L'eau ajoutée repart de zéro sur le feu. Un seul modèle pour tous les états : on ne voit pas l'eau ni le sel dans la bouilloire.
- **Chaudron sur le feu** : le jeu ne garde pas cette eau. Le mod suit les chaudrons d'eau posés sur un feu, par dimension, en mémoire et dans la pièce jointe du niveau.
  - Le chaudron bout en 2 min ; ce qu'on y puise (bouteille ou gourde) est potable.
  - Une eau brute versée dans un chaudron bouilli le rend à faire bouillir ; un seau le remet à zéro.
  - Hors du feu, une eau qui n'a pas bouilli n'est plus suivie.
  - Le chaudron rempli par la pluie n'est pas traité : son eau reste d'origine inconnue.
- **Sel gemme** : filons de 8 blocs au plus, 6 par tronçon, entre Y 40 et 80. Ils remplacent la pierre, le grès et la terre cuite, dans le désert et les trois badlands. Pioche requise. Butin : 1 à 3 sels, plus avec Fortune ; avec Toucher de soie, le bloc.
- **Textures** : les dessins de la planche, sans dessin nouveau. Le dessin `cool_drink` sert à l'objet `cold_drink`, l'identifiant que le code connaissait déjà. Le modèle de la bouilloire reprend les boîtes de `communication/objets/blocs.py` ; ses trois textures (fonte, chêne, chêne vertical) sont celles de la planche.

## Factorisation et fonctionnel

Arbitrages du coordinateur, notés dans `vault/13` comme choix de Claude à valider par Kolann : mélange des eaux, ordre des gestes, eau de mer au chaudron, pluie, écart de la bouilloire.

| Constat | Traitement |
|---|---|
| F1 Eau de mer bouillie au chaudron devenue potable | Corrigé. `domaine/eau.rs`, `Chaudron` garde sa provenance ; `Chaudron::a_chauffer` est faux pour l'eau de mer, `bouilli` la laisse salée. Test `le_chaudron_garde_la_provenance_et_l_eau_de_mer_reste_salee`. |
| F2 Remplir passe avant boire | Corrigé. `domaine/eau.rs`, `geste` : remplir seulement si la gourde est vide ou contient la même eau, sinon boire ; se verser l'eau dessus seulement accroupi et le regard à plus de 45° vers le haut. Le serveur décide (`jeu/gourde.rs`, `GourdeObjet::use_item`). Test `l_ordre_des_gestes_de_la_gourde`. |
| F3 Règle du mélange écrite trois fois | Corrigé. `melanger` est la seule règle : `Gourde::verser`, `Bouilloire::verser`, `Chaudron::ajout` l'appellent. La bouilloire garde la provenance de son eau (`Bouilloire::Eau(Provenance, n)`) au lieu de `Brute`. Le commentaire qui citait mal le cahier est réécrit. |
| F4 File de 256 places saturée | Corrigé. `jeu/bouilloire.rs` : verser une bouteille ou une gourde fait entrer l'eau au feu tout de suite (`apres_changement`) ; `bloc_change` ne pousse une source de chaleur que si une bouilloire ou un chaudron d'eau est au-dessus (lecture du bloc par le `LevelHost` du crochet) ; `FileParDimension::pousser_une_fois` (`jeu/file.rs`) évite les doublons. |
| F5 Chaudron rempli par la pluie | Corrigé en partie. Le crochet `cauldron_level_changed` (`lib.rs`) passe la pluie à `bouilloire::niveau_change` ; `Chaudron::pluie` donne une eau pure datée, `Chaudron::a_jour` la fait croupir en eau de lac après 2 jours. **Écarté** : deux fois plus vite au-dessus de 20 °C, pas du tout gelée ; il faudrait relire la température de chaque chaudron de pluie, dette notée dans `vault/13`. Test `l_eau_de_pluie_est_pure_deux_jours_puis_croupit`. |
| F6 Gourde bue qui disparaît | Corrigé. `outils/contenu.py` : `use_remainder` des deux gourdes = la gourde vide ; `gourde::apres_gorgee` écrit au journal une gourde non reconnue ; le geste se décide côté serveur. La cause de la disparition vue au premier essai n'est pas trouvée. |
| F7 Gourde bouillie au feu de camp | Corrigé en partie. Le message dit où la gourde tombe (`feu_chauffe_gourde` : « dans une minute, la gourde tombe à côté du feu ») ; `eau::sur_le_feu` n'annonce « l'eau chauffe » que si les données de la gourde sont exactement celles d'une recette (`gourde::reconnue_par_le_feu`), sinon refus expliqué. Test `les_donnees_ecrites_dans_la_gourde_sont_celles_que_le_feu_reconnait` : `avec` et les recettes lisent le même `donnees_de_gourde`. **Écarté** : remettre la gourde dans l'inventaire ; le crochet `block_cook` ne donne ni la dimension ni le joueur. |
| F8 Refus du feu de camp sans explication | Corrigé. `eau::sur_le_feu` : eau déjà potable, tisane ou boisson fraîche, eau de mer, feu des âmes, gourde non reconnue arrêtent le clic avec un message (`Feu::Refus`), le joueur ne boit plus sa bouteille par mégarde. |
| F9 `encore_efficace` (avec S1) | Corrigé. `domaine/eau.rs`, `encore_efficace` : date passée, nulle, négative ou plus lointaine que l'isotherme ne peut garder : refroidie ; `saturating_sub`. Test `une_tisane_refroidit_sauf_en_isotherme`. |
| F10 Tisane datée au premier tic (avec S5, E9) | Corrigé en partie. `domaine::eau::date_en_bouteille` arrondit la date à la minute (`BoissonObjet::inventory_tick`) : deux tisanes faites dans la même minute portent la même date et s'empilent. Test `deux_tisanes_de_la_meme_minute_portent_la_meme_date`. **Écarté** : dater à l'établi même ; essayé par le crochet `prepare_item_craft`, mais son `name` est le nom du joueur (vu en jeu : « GuideSuprem »), pas la recette, et il ne donne pas le résultat d'origine ; retiré. |
| F11 Main gauche à la bouilloire | Corrigé. `bouilloire::main_nue` : la main nue ne regarde le bloc que si l'autre main est vide aussi ; sinon le clic de l'autre main garde son tour. La même règle sert au client (`clic_retenu`). |
| F13 Plafond de 512 (avec S3) | Corrigé. `etat::EauxSurLeFeu` sépare les eaux qui chauffent (`feu`, 512) des chaudrons dont l'eau est connue (`chaudrons`, 4 096) : un chaudron bouilli sort du feu. Table pleine : le chaudron le plus ancien d'un chunk déchargé laisse sa place (`noter_chaudron`) ; sinon une ligne au journal, une fois (`plein_dit`). |
| F14 Doublons | Corrigé. Une liste des sources de chaleur (`domaine::eau::SOURCES_DE_CHALEUR`, lue par `bouilloire::retenir`) ; `ce_qui_est_bu` réutilise `eau::eau_bue` ; une réécriture des données (`eau::donnees_changees`) ; `dire`, `son`, `module_actif`, `remplacer` partagés dans `jeu/eau.rs` ; un gabarit de recette du feu (`eau::recette_du_feu`) ; un type de gourde (`domaine::eau::Modele`) ; l'effet versé dans l'isotherme au domaine (`effet_verse`). |
| F15 Tests manquants | Ajoutés : ordre des gestes, eau versée sur soi (plancher), date à la minute, eau de pluie, chaudron (mer, niveau), pièce jointe v1 → v2 et version inconnue, données de gourde = recette, clés de message dans les deux langues, butins au format de 26.x, raison de pluie. 266 tests passent (4 ignorés, d'avant). |

## Ergonomie

| Constat | Traitement |
|---|---|
| E1 « Eau potable » et ligne de l'eau brute | Corrigé. `Provenance::libelle` : « Eau potable : bouillie, filtrée ou de pluie » ; `eau::COMMENT_BOUILLIR` donne les quatre moyens (feu de camp, bouilloire, chaudron sur le feu, filtre). Les anciennes lignes sont retirées des bouteilles (`ANCIENNES_LIGNES`). |
| E2 Boisson fraîche sans glace | Corrigé. `outils/contenu.py`, recette `cold_drink_neige` : 4 boules de neige + eau potable ; la recette à la glace reste. |
| E3 Gourde à la bouilloire | Corrigé. `bouilloire::gourde_a_la_bouilloire` : accroupi, la gourde s'y vide ; sinon elle y puise, si elle est vide ou contient la même eau. |
| E4 Objets dans les deux mains | Corrigé avec F11 (`main_nue`). |
| E5 Anti-rebond, geste vers le haut, module température coupé | Corrigé. `GourdeObjet::use_item` passe par `contenu::accepte` (4 tics) ; verser sur soi demande le regard vers le haut ; `gourde::asperger` refuse avec un message si le module température est coupé. |
| E6, E7 État du chaudron et de la bouilloire | Corrigé en partie. Clic à main nue sur la bouilloire ou un chaudron d'eau : contenu, secondes de chauffe restantes ou conseil de feu (`decrire_bouilloire`, `clic_chaudron`) ; sifflement de vapeur quand l'eau bout (`bouilloire::bout`), au chaudron aussi. **Écarté** : un modèle par état ; la bouilloire de la planche a un couvercle, l'eau ne s'y verrait pas. |
| E8 « Cassée, elle perd son eau » | Corrigé. Infobulle de la bouilloire (`outils/contenu.py`, `INFOBULLES_B`). |
| E10 à E14 Infobulles et français | Corrigé. Les textes du lot B sont réécrits dans `outils/contenu.py` (`MESSAGES_B`, `INFOBULLES_B`) ; la tisane en bouteille dit deux minutes (`EFFET_EN_BOUTEILLE`), plus une. |
| E15 Clés de traduction | Corrigé pour le lot B. Messages et infobulles passent par `Text::translate` (`eau::message`, `eau::dire`, `contenu::infobulle_traduite`), textes français et anglais écrits par le générateur. Test `chaque_message_du_lot_b_a_son_texte_en_francais_et_en_anglais`. **Écarté** : la description posée sur les bouteilles reste en français ; elle est écrite dans l'objet et partagée avec les lots d'avant. |
| E16 Sel « bientôt » | Corrigé : « Pour les sels de réhydratation ; salaison et fromage bientôt. » |
| E17 Fleurs toxiques | Corrigé. Étiquette `realistic_survival:fleurs_a_tisane` : les petites fleurs sans rose de wither ni muguet. |
| E18 Infobulle de l'isotherme | Corrigé. Ligne `ligne_isotherme`, gorgées « n sur 5 ». |
| E19 Gourde vide bue module coupé | Corrigé. `GourdeObjet::use_item` refuse une gourde vide des deux côtés, module coupé ou non. |
| E20 Couleur de la barre | Corrigé. `gourde::couleur` : potable, à rendre potable, mer, tisane, boisson fraîche. |
| E21 Message de mélange | Corrigé. `gourde::annoncer_l_eau` : « Eaux mêlées, la plus sale l'emporte. » quand le mélange gâte l'eau (`Gourde::gatee_par`). |

## Cybersécurité

| Constat | Traitement |
|---|---|
| S1 Valeur hostile dans `encore_efficace` | Corrigé avec F9. |
| S2 File saturable | Corrigé avec F4. |
| S3 Plafond | Corrigé avec F13. |
| S4 Niveau du chaudron | Corrigé. `Chaudron::niveau` noté ; `Chaudron::relu` : un niveau monté sans bouteille ni pluie (seau, distributeur, goutte) mêle une eau inconnue, l'eau n'est plus bouillie. Relu à chaque changement de bloc (`bouilloire::regarder`) et au clic. |
| S5 Date de la tisane | Corrigé avec F10. |
| S6 Anti-rebond et plancher de `t_corps` | Corrigé. Anti-rebond avec E5 ; `domaine::eau::corps_apres_verse` : pas sous 33 °C par ce geste. |
| S7 Butins au format de 26.x | Corrigé. Test `les_butins_du_mod_sont_au_format_de_26` : relit les trois tables du mod et les pools ajoutés aux bêtes, refuse `conditions`, `functions`, `function` et un `condition` en texte. Essai en jeu plus bas. |
| S8 Eau potable des recettes | Corrigé. `EAU_POTABLE` demande aussi `potion_contents` = eau. |
| S9 Pile de gourdes | Corrigé. `Geste::Pile` : une pile est refusée avec un message ; le filtre et la bouilloire la refusent aussi. |
| S10 Prédiction du client | Corrigé. Le client fait le même calcul (`geste`) sur ce qu'il voit et ne commence à boire que s'il dit « boire » ; sinon il attend le serveur. Le module allumé ou non vient des réglages partagés, comme pour tout le mod. |
| S11 Version inconnue réécrite | Corrigé. `etat::EAUX` (v2) garde une pièce jointe plus récente telle quelle (`inconnu`) et la réécrit à l'identique ; `bouilloire::appliquer` ne suit rien dans cette dimension. Test `l_eau_sur_le_feu_survit_a_la_fermeture`. |
| S12 Coût par seconde | Corrigé. Seules les eaux sur le feu sont relues chaque seconde (`chauffer_les_eaux`) ; la chauffe reste en mémoire (`garder_la_chauffe`), la pièce jointe n'est réécrite qu'à un changement d'état (`Dimension::change`). |

## Essai en jeu (15/12/2026, instance d'essai, mod seul, monde `essai-lot-a1`)

Chargement : aucune erreur du mod dans `logs/latest.log` (objets, blocs déclarés en code, butins, recettes, génération).

| Vérifié | Comment, et ce qu'on a vu |
|---|---|
| Les 10 objets et blocs existent | `/give` de chacun, capture de l'inventaire : noms français et dessins. |
| Recette réelle | Tisane faite à l'établi de l'inventaire : bouteille d'eau bouillie + pissenlit. |
| Butins intacts | Après ces recettes à composant, `/loot` d'une bûche donne la bûche. |
| Butin du sel gemme | 2 et 3 sels sans outil spécial ; avec Toucher de soie, le bloc. |
| Butin de la bouilloire | La bouilloire, avec son sel quand elle en contient. |
| Sel gemme dans le désert | 298 blocs dans un cube de 64 blocs autour de (604, 60, -1636) ; 342 un peu plus loin. Un peu plus de 4 fois moins que le charbon (1 167 au même endroit). |
| Bouilloire, eau douce | 4 bouteilles d'eau de rivière versées (`brute`, 1 à 4), puis bouillie en 30 à 34 s. Une bouteille puisée est « Eau potable ». |
| Bouilloire, eau de mer | 4 bouteilles d'eau de mer : du sel en 60 à 63 s. Pris à main nue, la bouilloire redevient vide. |
| Gourde | Remplie à une source : rivière, 3 gorgées. |
| Gourde bouillie au feu de camp | Lac, 2 gorgées → potable, 2 gorgées, en une minute. |
| Gourde bue | Eau 5 → 9, une gorgée de moins, la gourde reste en main. |
| Gourde versée sur soi | Accroupi : mouillure 0 → 50 %, corps 35,3 → 34,3 °C, une gorgée de moins. |
| Chaudron sur le feu | Chaudron d'eau posé sur un feu de camp plus de 2 min : la gourde vide y puise une eau potable (3 gorgées), le chaudron se vide. |
| Filtre à charbon | Eau de marais dans l'autre main → potable ; le filtre passe à 7 usages. |
| Tisane dans l'isotherme | Accroupi, tisane dans l'autre main : la gourde reçoit 1 gorgée de tisane efficace 12 000 tics (10 min). La tisane gardée en bouteille est datée à +2 400 tics (2 min). |
| Tisane, jus | Tisane : eau +6. Jus : eau +7, végétaux +12, glucides +6 ; la bouteille vide revient. |

Deux incidents vus à l'essai :
- **Une gourde a disparu une fois à la sortie du feu de camp** (rivière, 3 gorgées). Le feu était à un bloc du bord d'une plateforme suspendue à Y 119 : l'objet a dû tomber de la plateforme. Ce n'est pas vérifié. La même gourde (lac, 2 gorgées) est revenue au second essai, et la bouteille bouillie aussi.
- **Une fois, dans la première partie, boire la gourde l'a fait disparaître sans désaltérer.** Après relance du jeu, deux gorgées bues l'une après l'autre ont marché, trace à l'appui : le crochet reçoit la gourde des deux côtés et le mod la rend moins une gorgée. La cause de la première fois n'est pas trouvée. **À surveiller.**

Non essayé en jeu :
- les infobulles et la barre de gorgées (l'infobulle est couverte par un test) ;
- boisson fraîche et sels de réhydratation bus ;
- remède de la dysenterie ;
- refroidissement effectif d'une tisane après 2 min ;
- eau de mer refusée par le feu pour une gourde ;
- mélange de deux eaux dans une gourde ;
- filtre sur une gourde ;
- recettes de la bouilloire, des gourdes, du filtre, du jus et des sels ;
- vapeur au-dessus de l'eau qui chauffe ;
- chaudron retrouvé après fermeture du monde (la pièce jointe est couverte par un test).

`/place feature` d'Horizon annonce la pose du filon sans rien poser, pour le sel gemme comme pour un filon du jeu de base : la génération a été vérifiée sur des tronçons neufs.

La trace de diagnostic ajoutée pendant l'essai est retirée du code ; le mod de l'instance d'essai est reconstruit sans elle.

## Essai en jeu des corrections (15/12/2026, même instance, même monde)

Trois parties de jeu, mod seul. La trace de diagnostic posée pour lire la raison de la pluie et le crochet de l'établi est retirée du code ; le mod de l'instance est reconstruit sans elle.

| Vérifié | Ce qu'on a vu |
|---|---|
| S7, butins | Aucune ligne « loot tables unavailable » dans les journaux des trois parties. `/loot` de la pierre : 1 pierre taillée. Zombies tués : leurs objets au sol. `/recipe give` des recettes à composant (tisane, sels, boisson fraîche aux boules de neige) : acceptées. Le filon de sel gemme n'a pas été revu (inchangé depuis le premier essai). |
| F2, ordre des gestes | Gourde de marais entamée, visée sur une eau de rivière : on boit (eau 5 → 8, gorgées 2 → 1), elle ne se remplit pas. Gourde vide visée : remplie, « Gourde remplie. Eau de rivière : à faire bouillir ». |
| Verser sur soi | Accroupi, regard vers le haut : « Vous vous versez de l'eau sur la tête. », mouillure 0 → 50 %, corps 34,6 → 33,6 °C, une gorgée de moins. |
| E3, gourde à la bouilloire | Accroupi, gourde de lac (3) : la bouilloire passe à `contenu=lac,niveau=3`, message « 3 eaux à faire bouillir. Elle chauffe : encore 30 s. » ; 30 s plus tard `contenu=pure` ; la gourde vide y puise : « Gourde remplie. Eau potable : bouillie, filtrée ou de pluie ». |
| F1, eau de mer au chaudron | Bouteille d'eau de mer versée dans un chaudron vide, puis puisée : la bouteille reprise porte « Eau de mer : salée, elle donne soif ». |
| E6, chaudron sur le feu | Chaudron d'eau d'origine inconnue posé sur un feu de camp : après plus de 2 min, et après fermeture et réouverture du monde, la main nue dit « L'eau du chaudron est potable. » (la pièce jointe v2 a gardé l'eau). |
| F5, pluie | 121 chaudrons vides sous la pluie : la raison donnée par le jeu est `rain` ; le chaudron rempli dit « L'eau du chaudron est potable. ». La croupissure après 2 jours n'est pas essayée en jeu (test du domaine). |
| F7, gourde au feu de camp | Gourde de lac (2) posée sur le feu de camp : elle est dans ses objets avec ses données exactes ; 2 min plus tard un objet est au sol près du feu. |
| F10, tisane | Faite à l'établi : datée de 90 000 tics, un multiple de la minute. Le crochet `prepare_item_craft` donne le nom du joueur, pas la recette : abandonné. |
| E15, textes | Les messages s'affichent par leurs clés traduites (textes français vus ci-dessus). |

Non essayé en jeu après les corrections : le refus d'une gourde potable au feu de camp (la commande de l'essai est arrivée dans le désordre), la pile de gourdes (le jeu ne fait pas de pile d'un objet à pile de 1 ; couvert par le test du domaine), le plancher de 33 °C, la couleur de la barre, la recette aux boules de neige faite pour de bon, l'anglais.

## À montrer à Kolann

- Aucun dessin nouveau. Le modèle de la bouilloire en jeu est celui de la planche (boîtes de `blocs.py`) ; il ne montre ni l'eau ni le sel (couvercle) : la bouilloire dit son contenu au clic à main nue.
- Les choix de la revue notés dans `vault/13` (mélange, ordre des gestes, eau de mer, pluie, écart de la bouilloire) attendent son accord.
- Abondance du sel gemme : environ un quart du charbon dans les déserts et badlands. À régler si Kolann le trouve trop commun.

## Contre-contrôle

(à faire)
