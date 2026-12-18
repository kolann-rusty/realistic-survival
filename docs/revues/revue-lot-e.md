# Revue du lot E (réserves et élevage) — 15/12/2026

Lot codé par un agent de Claude ; trois revues adverses (factorisation et fonctionnel, ergonomie, cybersécurité) l'ont relu, et leurs constats sont traités plus bas, avec les arbitrages du coordinateur (A1 à A10) et trois demandes de Kolann. Le dossier n'est pas sous Git : aucun commit ; chaque changement est cité par son fichier et sa fonction.

Contenu (cahier §10 B et §10 C ; `vault/13`, sections 6 et 7) : meule et farine, tonneau (salaison, fromage), bocal et conserves, séchoir (fruits secs, viande séchée), viande et poisson salés, viande et poisson fumés au fumoir du jeu, râtelier, litière. La fraîcheur des aliments (§10 C) n'était pas branchée : elle l'est. Le sel et le sel gemme (lot B) sont repris tels quels. Le bassin d'évaporation, le collecteur de pluie et la table de couture sont retirés par Kolann : rien n'est codé pour eux.

## Fichiers touchés (première passe ; les changements des revues sont décrits dans les trois sections de revue)

- `src/domaine/conservation.rs` (réécrit, sans `mod_api`) :
  - durées des objets du mod (farine 60 j, puis 120 j après la revue E19, fromage 40, fruits secs 36, viande séchée 18, salés 30, fumés 25, conserves 120 ; orge, seigle et graines 60) ; facteurs `FACTEUR_FUME` (5), `FACTEUR_SECHE` (6), `FACTEUR_SALE` (10) ;
  - `vitesse` selon la température (NaN → 1), `gele`, `vieillir` (tics négatifs → 0 ; pomme de terre gelée → avariée), `age_lu` borné, `avarie`, `jours_restants`, `PART_AVARIE` (0,5) ;
  - `harmoniser` : les piles d'un même aliment d'âges proches (moins d'un jour) prennent l'âge du plus vieux, pour se réempiler ;
  - tests.
- `src/domaine/reserves.rs` (nouveau, sans `mod_api`) : règles de la meule (`moulu` : blé, orge, seigle), du tonneau (`Tonneau` : vide, lait, fromage, cru, salaison ; sel requis, affinage 4 jours, salaison 1 jour, 4 seaux et 16 morceaux au plus), du séchoir (`Sechoir`, `temps_sec` : ciel ouvert, pas de pluie, pas d'hiver humide ; 1 jour ; 8 au plus), du râtelier (8 balles, 1/16 de balle par bête et par jour, portée 8 blocs et ±3 en hauteur) ; `Reserve` et son passage en nombres bornés pour la sauvegarde ; `MAX_RESERVES` (4096 par niveau ; remplacé à la revue S6 par un quota par chunk) ; les erreurs sont des clés de message ; tests.
- `src/domaine/reglages.rs` : module `conservation` (vrai par défaut), lu dans `[modules]`, écrit dans le texte par défaut ; test `le_module_conservation_se_coupe`.
- `src/domaine/nutrition.rs` : apports des aliments du mod (fromage riche en graisses, salés et fumés en protéines, fruits secs et conserves en glucides et végétaux) ; `manger_en_partie` (aliment avarié : moitié) ; test.
- `src/domaine/hydratation.rs` : la viande et le poisson salés retirent 1 point de soif ; test `la_salaison_donne_soif`.
- `src/domaine/elevage.rs` : `Conditions.litiere`, `CHALEUR_LITIERE` (+4 °C) dans `stress` ; test `la_litiere_rechauffe_de_quatre_degres`.
- `src/jeu/etat.rs` : pièce jointe `RESERVES` (nom `reserves`, version 1, 9 entiers par bloc ; lecture bornée par `MAX_RESERVES`).
- `src/jeu/fraicheur.rs` (nouveau) : âge dans `minecraft:custom_data` (clé `realistic_survival:frais`, `{age, vu}`) ; `inventaire` (chaque minute, sauf la main) ; `conteneur` (à l'ouverture, par la capacité `ITEMS`, 256 cases au plus, température de la pièce par `serveur::temperature_de_stockage`) ; `reunir_les_piles` ; `infobulle` (clés traduites) ; `avarie`.
- `src/jeu/reserves.rs` (nouveau, sur le modèle de `foyer.rs`) : table par niveau plafonnée (`garder` : refus dit au joueur par `reserves_trop_nombreuses` et écrit une fois au journal) ; `appliquer` (toutes les 20 ticks : séchage, contenu lâché si le bloc a disparu, sauvegarde) ; `retire` ; `geste_retenu` (même réponse au client et au serveur) ; `clic` et `clic_client` (spectateur : rien ; créatif : rien n'est consommé ; `may_build` et `may_use_item_at` par `peut_construire` du clic du serveur, `may_build` côté client) ; `nourrir` (le râtelier garni le plus proche) ; `sur_litiere` ; `infobulle`.
- `src/jeu/serveur.rs` :
  - `temperature_de_stockage` (pièce suivie, sinon point du monde) ;
  - `objet_consomme` : aliment avarié (hors créatif, module `conservation`) → message `aliment_avarie`, risque de maladie, apport à moitié ;
  - `tick_bete` : `nourrie` passe par `reserves::nourrir` en hiver ; `litiere` par `reserves::sur_litiere`, sous une étable ou un toit ;
  - retirés : `CleZone`, `FOURRAGE`, `fourrage_proche` (une balle de foin par terre ne nourrit plus).
- `src/jeu/bouilloire.rs` : `main_nue` devient `pub(crate)` (repris par les réserves, pas copié).
- `src/jeu/contenu.rs` : `blocs_des_reserves` (meule, tonneau, séchoir, râtelier, litière, déclarés en code) ; infobulles ; tests : infobulles du lot E, clés de fraîcheur, `chaque_message_des_reserves_est_traduit`, format des butins des cinq blocs.
- `src/lib.rs` (routage seul) :
  - `reserves::appliquer` au tic du niveau, `fraicheur::inventaire` une fois par minute et par joueur, nouveau hook `container_opened` → `fraicheur::conteneur` ;
  - clic sur bloc : `reserves::clic` (serveur), `reserves::clic_client` (client) ; `bloc_retire` → `reserves::retire` ; `server_stopped` → `reserves::oublier_le_monde` ; infobulle de fraîcheur ;
  - **nouveau hook `entity_tick_listened`** (oui si le module `elevage` est actif) : sans lui, Horizon ne dit le tic d'aucune bête. Voir « Trouvé en jeu ».
- `outils/contenu.py`, relancé (aucune sortie retouchée à la main) : objets (farine, bocal, fromage, salés, fumés, viande séchée, fruits secs, conserve qui rend son bocal), blocs (modèles, états, butins, étiquettes d'outils), étiquettes d'objets (`viandes_cuites`, `poissons_cuits`, `a_conserver`), recettes et avancements, fumage, noms FR/EN, messages, infobulles, onglets ; l'infobulle du sel parle de la salaison et du fromage.
- `ARCHITECTURE.md` : modules `domaine::reserves`, `jeu::reserves`, `jeu::fraicheur` ; pièce jointe `reserves` ; âge des aliments ; R12 revu ; R14 nouveau.
- `vault/13` : lignes du lot E « codé », recettes proposées, choix à valider. `vault/Journal.md` : ligne du 15/12.

## Recettes (notées dans `vault/13`, « proposée, à valider en jeu »)

| Objet | Recette | Conflit avec le jeu |
|---|---|---|
| Meule | ` K ` / `SSS` / `CCC` : bâton, pierres lisses, pierres taillées | aucun |
| Tonneau | `PIP` / `P P` / `PIP` : planches, 2 lingots de fer | aucun (le baril du jeu : `PSP` / `P P` / `PSP` avec des dalles) |
| Séchoir | `KSK` / `K K` : bâtons et ficelle | aucun |
| Râtelier | `F F` / `PPP` : 2 clôtures en bois, 3 planches | aucun |
| Litière ×3 | `SSS` : 3 pailles en ligne | aucun (la paille est un objet du mod) |
| Bocal | 1 dalle en bois sur 1 verre → 1 bocal (revue E19) | aucun (la bouteille du jeu : 3 verres en V) |
| Conserve | bocal + 3 fruits ou légumes (`#a_conserver`), sans forme | aucun |
| Pain | 3 farines en ligne | aucun : le pain du jeu demande du blé |
| Viande, poisson fumés | fumoir du jeu, une recette par pièce **cuite** (`smoked_meat_from_cooked_beef`…, 7 recettes) ; le résultat porte la faim de la pièce cuite (revue E19) | aucun : le fumoir du jeu cuit le cru |

Chaque recette a son avancement dans le livre de recettes, une infobulle et ses noms FR/EN. Farine, fromage, salés et séchés n'ont pas de recette d'établi : ils sortent de la meule, du tonneau et du séchoir.

## Décisions (à valider par Kolann)

Après les revues ; les arbitrages du coordinateur et les demandes de Kolann sont notés dans `vault/13` comme « choix de Claude, à valider par Kolann ».

- **Fraîcheur au regard** : l'aliment vieillit quand le mod le voit (inventaire chaque minute, ramassé, coffre à l'ouverture et à la fermeture), d'après les jours du calendrier passés (une nuit dormie compte) et la température du lieu. Un coffre vieillit à la plus basse des deux températures : celle notée à sa fermeture, celle de maintenant (E16).
- **Gel (A5), ce que fait le code** (`conservation::vieillir`) : dans l'inventaire, sous 0 °C, l'aliment vieillit comme à 0 °C (pièce froide) et ne gèle jamais. Dans un conteneur, les heures sous 0 °C s'additionnent dans la marque (`gel`) et ne redescendent pas ; jusqu'à 6 heures cumulées, l'aliment vieillit comme à 0 °C ; au-delà, il est gelé et vieillit à la vitesse du gel ; une pomme de terre gelée en conteneur est perdue.
- **Joueur hors ligne** : son inventaire ne vieillit pas ; à la connexion, la marque repart de maintenant (E16).
- **Cuisson et établi** : le résultat est neuf. L'API ne donne pas les ingrédients d'une recette (`item_crafted`, `item_smelted` ne font qu'écouter) : l'âge du plus vieux ingrédient (A8) n'est pas repris. La meule, le tonneau et le séchoir rendent, eux, l'âge du plus vieux.
- **Avarié** : il ne nourrit les réserves du corps qu'à moitié et peut rendre malade ; la maladie garde sa cause dans le HUD (« aliment avarié »). Les points de faim du jeu restent entiers : pas d'API au moment de manger.
- **Gâté** (A7) : un objet qui ne se mange pas garde sa fraîcheur ; gâté, l'infobulle dit « Gâté : ne sert plus qu'au compost » ; la meule, le tonneau et le séchoir le refusent.
- **Piles** : seules les piles d'aliments réécrits pendant la passe sont réunies (F12) ; l'infobulle compte les jours par tranches (1 jour sous 20 jours de garde, 5 au-delà, E13).
- **Séchoir** : chunk chargé, à ciel ouvert, sans pluie, hors hiver humide ; toujours dans le Nether, jamais dans l'End (A9). Il dit pourquoi rien ne sèche, une clé par cause.
- **Tonneau** : jours du calendrier, chunk chargé ou non ; une seule sorte à la fois ; accroupi main vide, ce qui n'a pas commencé se reprend ; un seau vide reprend un seau de lait.
- **Râtelier** : foin, grain et légumes ; il nourrit l'hiver les bêtes d'élevage qui le voient, à 8 blocs, selon leur espèce (A1, A10, F13) ; accroupi, toute la pile.
- **Litière** : sous un toit ou dans une étable suivie, elle réchauffe une bête jusqu'au bas de son confort, jamais au-delà (A4).
- **Élevage** : climat pour toutes les bêtes, faim d'hiver pour les seules bêtes d'élevage (A1), trois jours de grâce (A2), étable qui vaut le ciel (A3), apparitions naturelles refusées hors de la plage de survie (demande de Kolann).
- **Salaison** : -1 point de soif à chaque morceau salé mangé.

### Plages des espèces, à valider par Kolann

Une seule table, `ESPECES` dans `src/domaine/elevage.rs`, avec sa source à chaque ligne. Confort : la bête n'a ni froid ni chaud (zone de neutralité thermique de la zootechnie, ou climat de son aire de vie). Survie : au-delà, elle perd 120 points de vie par jour (une vache de 10 points meurt en deux heures du jeu environ). Test `chaque_espece_vit_dans_son_biome_d_origine_a_la_saison_douce` : pour chaque espèce, la moyenne de la saison douce de son biome d'origine est dans le confort, l'aube et l'après-midi dans la survie.

| Espèce | Confort (°C) | Survie (°C) | Fourrage l'hiver |
|---|---|---|---|
| vache, champimeuh | 0 à 24 | -25 à 38 | foin |
| mouton | -10 à 22 | -30 à 38 | foin |
| cochon | 8 à 26 | -10 à 35 | légumes |
| poule | 10 à 28 | -10 à 38 | grain |
| chèvre | -15 à 20 | -35 à 35 | foin |
| lapin | -10 à 25 | -35 à 38 | légumes |
| lama, lama de marchand | -15 à 28 | -30 à 38 | foin |
| dromadaire | 5 à 42 | -5 à 50 | foin (cactus à la main) |
| cheval, mule | -5 à 28 | -30 à 40 | foin |
| âne | 0 à 32 | -20 à 42 | foin |
| renard | -20 à 25 | -45 à 38 | — (sauvage) |
| loup | -25 à 30 | -45 à 42 | — |
| ours polaire | -40 à 15 | -50 à 25 | — |
| panda | 5 à 28 | -10 à 35 | — |
| chat | 5 à 32 | -15 à 40 | — |
| ocelot, perroquet | 10 à 35 | 0 à 42 | — |
| grenouille | 5 à 30 | -5 à 38 | — |
| tortue | 15 à 32 | 5 à 40 | — |
| abeille | 10 à 35 | -5 à 42 | — |
| tatou | 15 à 38 | 5 à 45 | — |
| renifleur | 0 à 28 | -20 à 38 | — |
| chauve-souris, axolotl, calmar luisant, arpenteur, hoglin | bêtes des caves : ni saison ni plage | | — |

## Ce qui n'est pas fait, et pourquoi

- **Refus à l'établi d'un ingrédient gâté (A7)** : `prepare_item_craft` ne donne pas la grille et ne peut pas vider le résultat.
- **Âge du plus vieux ingrédient à la cuisson et à l'établi (A8)** : `item_crafted` et `item_smelted` ne font qu'écouter, sans les ingrédients ; le résultat est neuf.
- **Écriture des réserves à `server_stopping` (F9)** : la pièce jointe `Holder::Level` désigne « le niveau du tic en cours » ; hors du tic d'un niveau, rien ne garantit lequel. Les réserves s'écrivent au tic du niveau qui suit chaque changement, avant la sauvegarde de fin de tic.
- **Relire la table depuis un clic (F10)** : même raison ; tant que la table n'est pas relue, le clic dit « Les réserves de ce monde se chargent : réessayez dans un instant » et ne change rien.
- **Points de faim du jeu réduits pour l'avarié**, compost et cochons pour l'avarié : pas d'API au moment de manger ; hors du cahier minimal.
- **Le petit d'un couple** n'est pas marqué à la naissance : `baby_entity_spawn` ne donne pas le petit. Ses parents sont marqués ; le petit devient bête d'élevage près de leur litière ou de leur râtelier, ou nourri.
- **Étable loin des joueurs** : la litière y demande un toit au-dessus de la bête.

## Revue factorisation et fonctionnel

Il n'y a pas de dépôt Git : pas de commit par constat ; chaque correction est citée par son fichier et sa fonction.

- **F1/E2, F2 — faim d'hiver pour toutes les bêtes, stress dès l'installation.** Corrigé (A1, A2). `domaine::elevage::faim_d_hiver` (bête d'élevage, hors caves, Overworld seulement) ; `jeu::serveur::est_d_elevage` (étiquette `realistic_survival.elevage`, apprivoisée, maître, laisse, persistante, ou `reserves::dans_une_etable`) ; `bete_cliquee` (nourriture à la main par espèce, `elevage::nourriture_a_la_main`, nourrie pour un jour) ; `parents_d_elevage` (au hook `baby_entity_spawn`). Grâce : pièce jointe `ELEVAGE` (`etat.rs`), `serveur::allumer_l_elevage`, `elevage_en_grace`, `prevenir_de_la_grace` (message `elevage_grace`), `elevage::en_grace`. Tests du domaine : `une_saison_d_hiver_selon_la_bete` (bête sauvage, d'élevage, des caves, Nether), `la_grace_dure_trois_jours`. À la demande de Kolann, le **climat** vaut pour toutes les bêtes (`degats_hors_survie`, 120 points par jour hors de la survie), seule la faim est limitée à l'élevage ; tests `une_vache_sauvage_meurt_dans_un_biome_trop_froid` et, dans `une_saison_d_hiver_selon_la_bete`, la vache sauvage qui passe un hiver tempéré sans perdre un point.
- **F3/E3 — bête d'étable sans ciel.** Corrigé (A3) : `serveur::tick_bete`, `ciel` vrai dans une pièce suivie ou près d'une litière ou d'un râtelier.
- **F4/E15 — temps du jeu au lieu du calendrier.** Corrigé (A6) : `etat::calendrier()` (`day_time` + décalage) partout dans la fraîcheur, le tonneau et le râtelier ; `None` tant que le monde n'est pas prêt (S10).
- **F5/S3/E6 — reprise, identité et âge du contenu.** Corrigé : `domaine::reserves::Tonneau` et `Sechoir` gardent l'objet exact (`source`, table `SOURCES`) et l'âge du plus vieux ; `Tonneau::reprendre`, `jeu::reserves::Geste::tonneau_main_nue`, `sechoir_main_nue` (accroupi main vide) ; seau vide → lait (`Geste::tonneau`) ; aliment gâté refusé (`reserves::clic`, `gate_refuse`). Vérifié en jeu.
- **F6/S4/E14 — mains et objets ramassés jamais marqués.** Corrigé : `fraicheur::marquer_les_mains` (marque une fois, sans réécrire ensuite), `fraicheur::ramasse` au hook `item_picked_up`.
- **F7/E11 — gel de l'inventaire.** Corrigé (A5) : `conservation::vieillir(…, conteneur)` ; comportement exact au § Décisions.
- **F8 — module coupé.** Corrigé : `fraicheur::mettre_a_jour(…, actif)` fait avancer `vu` sans vieillir.
- **F9/S1 — table écrite seulement de temps en temps.** Corrigé : chaque prise, dépôt ou casse marque `change`, écrit au tic du niveau qui suit (`reserves::appliquer`). Écriture à `server_stopping` écartée : voir « Ce qui n'est pas fait ».
- **F10/S2 — lecture ratée prise pour une table vide.** Corrigé : `reserves::charger` ne marque `charge` qu'après une lecture réussie ; rien n'est écrit avant ; les entrées non lues sont gardées telles quelles (`ReservesSuivies.illisibles`), une table d'une version plus récente aussi (`inconnu`, figée) ; refus et lectures ratées au journal (`journal_une_fois`) ; réserves vides retirées de la table (`garder`). Appel de `charger` depuis le clic écarté (raison plus haut) : le clic attend (`reserves_attente`). Le plafond annoncé dans la première passe (4096) n'existe plus : quota par chunk (S6). Tests `etat::les_reserves_ne_perdent_rien_a_la_relecture`.
- **F11 — séchoir dans le Nether et l'End.** Corrigé (A9) : `reserves::Lieu`, `reserves::mouille` ; `jeu::reserves::lieu`.
- **F12 — toutes les piles réunies.** Corrigé : `fraicheur::de_meme_sorte`, seules les sortes réécrites.
- **F13 — un fourrage pour toutes.** Corrigé : `elevage::Fourrage` par espèce, `Ratelier::manger(fourrage)` ; doc de `Conditions.nourrie` mise à jour.
- **F14 — code répété.** Corrigé : température du joueur (`fraicheur::temperature_du_joueur`, reprise par les réserves), `donner` et `lacher` sur une seule `piles`, une seule table des viandes et fruits (`domaine::sources::SOURCES`, écrite par `outils/contenu.py`) ; une seule table des espèces (`ESPECES`).
- **F15 — infobulle sur un objet non marqué, décidée côté client.** Corrigé : `fraicheur::infobulle` n'écrit rien sans marque ; l'âge n'est écrit que par le serveur.

## Revue ergonomie logicielle

- **E1 — l'état d'une bête ne se voit pas.** Corrigé : accroupi main droite vide sur une bête (`serveur::bete_cliquee`, hook `entity_interact`) → calme ou stressée, causes (`cause_froid`…), plage de confort et de survie, grâce. Particules au-dessus de 60 (`SEUIL_DETRESSE`, `minecraft:angry_villager`). Premier dégât du jour : message `bete_souffre` au maître ou au joueur le plus proche à 32 blocs (`prevenir_l_eleveur`, une fois par bête et par jour). L'état au clic est vérifié en jeu ; les particules et le message de dégâts non.
- **E4 — litière qui réchauffe en été.** Corrigé (A4) : `elevage::temperature_sentie`, plafonnée au bas du confort.
- **E5 — blocs sans état visible ni son.** Corrigé : propriétés `etat` (tonneau : vide, rempli, travail, pret ; séchoir : vide, frais, sec) et `niveau` (râtelier : 0 à 4) dans `contenu::blocs_des_reserves`, modèles par état écrits par `outils/contenu.py` depuis `communication/objets/blocs.py` (`ETATS`) ; `reserves::montrer` ; sons de dépôt, de prise et de fin. Planche `communication/objets/etats-reserves-lot-e.png`, à montrer à Kolann. Vérifié en jeu.
- **E7 — « une seule sorte » sans dire laquelle.** Corrigé : `tonneau_contient`, `sechoir_contient`.
- **E8 — la main gauche prise.** Corrigé : `reserves::retenu`, main droite seulement.
- **E9 — un aliment cliqué mangé au lieu d'être refusé.** Corrigé : `geste_retenu` retient tout aliment qui s'abîme et le refuse avec sa raison (`meule_refuse`, `tonneau_refuse`, `sechoir_refuse`, `ratelier_refuse`).
- **E10 — une raison pour tout.** Corrigé : `Mouille::cle` (toit, pluie, hiver humide, End) ; infobulle du séchoir « Ne sèche que si vous restez dans les parages ».
- **E12 — objets non comestibles.** Corrigé (A7) : `conservation::comestible`, infobulle `fraicheur_compost`, refus à la meule, au tonneau et au séchoir ; refus à l'établi écarté (pas d'API).
- **E13 — piles qui ne se réempilent pas.** Corrigé : `conservation::jours_affiches` par tranches ; piles réunies à l'ouverture d'un coffre (`fraicheur::conteneur`).
- **E16/S5 — vieillissement hors ligne, coffre refroidi.** Corrigé : `fraicheur::connexion` (hook `player_logged_in`), `conservation::temperature_du_passage`, `fraicheur::conteneur_ferme` (hook `player_container_close`).
- **E17 — message d'avarié.** Corrigé : `aliment_avarie` « ne nourrit vos réserves du corps qu'à moitié » ; `Maladie.avarie`, cause montrée par `hud::textes::malade`.
- **E18 — pluriels, virgule, durées.** Corrigé : clés `_1` au singulier (`reserves::accorde`), `nombre_decimal` (virgule en français, point en anglais), `duree_heures`, `duree_jours`, `duree_et` ; textes anglais relus.
- **E19 — farine, bocal, faim des produits.** Corrigé : farine 120 jours, infobulle de la meule ; 1 verre → 1 bocal ; faim par source (`SOURCES`, composant `minecraft:food` posé par `reserves::piles` et par les recettes du fumoir), poulet et lapin salés à la valeur de la pièce cuite.
- **E20 — geste accroupi de la meule, remplissage du râtelier.** Vérifié en jeu : meule accroupie 5 blés → 5 farines ; râtelier accroupi, 3 bottes d'un coup.
- **E21 — capture.** Refaite : `communication/objets/reserves-lot-e-en-jeu.png` (sans chat, de jour, les cinq blocs côte à côte, séchoir et râtelier garnis).

## Revue cybersécurité

- **S1, S2** : voir F9, F10.
- **S3** : voir F5 ; une reprise rend l'objet exact, pas un objet choisi par le client.
- **S4** : voir F6.
- **S5** : voir E16.
- **S6 — table sans borne, balayage d'un coup.** Corrigé : quota de 64 réserves garnies et 256 litières par chunk (`Niveau::place_pour`, refus dit par `reserves_chunk_plein`, `litieres_chunk_plein`, et au journal) ; réserves vides retirées ; balayage étalé sur 20 tics selon la position (`tic_de`), 256 au plus par tic (`PASSE_MAX`) ; râteliers et litières indexés par chunk (`Niveau::chunks`, `autour`). Lecture bornée à 16 384 entrées (`MAX_RESERVES_LUES`), le surplus gardé tel quel.
- **S7 — donner avant de prendre.** Corrigé : `Geste::prendre` retire d'abord et vérifie la main ; `peut_ecrire` vérifie le quota avant ; la réserve est vidée avant de donner ; le lait passe par `shrink(1)` (`Geste::echanger`) ; un dépôt refusé après coup est rendu (`Geste::rendre`).
- **S8 — conteneur aux milliers de cases.** Corrigé : fenêtre tournante de 256 cases (`fraicheur::emplacements`, `PASSES`).
- **S10 — horloge à zéro au chargement.** Corrigé : `etat::calendrier()` rend `None` tant que le monde n'est pas prêt ; rien ne vieillit ni ne se décide.
- **S11 — réécritures inutiles.** Corrigé : mémo de 30 s par conteneur (`VUS`, `REVU_APRES`), réécriture seulement si l'âge bouge d'au moins 0,01 jour (`ECART_REECRITURE`).
- **Apparitions** (demande de Kolann) : `mob_spawn_placement_check` reçoit un hôte en lecture seule ; `serveur::apparition_refusee` ne lit que le monde et les réglages, ne refuse que `SpawnReason::Natural` sans générateur, et se coupe avec le module `elevage`. La génération des chunks passe par un autre hook (`mob_spawn_position_check`), non touché ; l'œuf, la commande, la naissance et les générateurs ne passent pas par ce contrôle.

## Essai en jeu

Instance `essai-realistic-survival`, mod seul (`outils/essai-seul.ps1`), monde `essai-lot-a1`, piloté par MCP (`mcpc.py`), 15/12/2026. Aucun autre jeu ni aucune compilation ne tournait avant chaque installation.

Vérifié :
- **Chargement** : `latest.log` sans erreur ; `decode_errors: 0`.
- **/give des 15 objets** : noms français, dessins, infobulles ; sur les fruits secs, « Fraîcheur : 36 jour(s)… », la provenance et les apports.
- **Tonneau, salaison** : 5 bœufs crus → « 5 morceau(x) sur 16 : ajoutez 1 sel(s) » ; 1 sel → « En saumure : encore 24 heure(s) » ; après `tick sprint 24100`, main vide → « Vous en sortez 5. » : 5 viandes salées, 1 sel consommé.
- **Meule** : un clic avec du blé → 1 farine, 1 blé de moins.
- **Séchoir** : sous un plafond, « ça ne sèche pas (ciel couvert…) » ; à ciel ouvert, en été, 3 pommes → « un jour de temps sec » ; 10 % après 2 400 ticks, 84 % après 22 000 de plus, puis 3 fruits secs repris à la main.
- **Aliment avarié** : un bœuf cuit d'âge 9 jours (`custom_data`) mangé → « Cet aliment était avarié : il nourrit à moitié et peut rendre malade. »
- **Fraîcheur dans l'inventaire** : une minute plus tard, l'aliment neuf porte `realistic_survival:frais {age: 0, vu: …}`.
- **Fraîcheur d'un coffre** : un bœuf cru dont `vu` remontait à 24 000 ticks a pris l'âge 0,26 jour à l'ouverture du coffre (pièce fraîche), la carotte son marquage.
- **Recette réelle** : bocal fait dans la grille 2 × 2 de l'inventaire (dalle de chêne sur verre) → 2 bocaux.
- **Râtelier** : 1 balle posée → « 1.0 balle(s) de foin sur 8 » ; en hiver (jour 90 puis 99), 7 vaches autour, après le correctif ci-dessous et `tick sprint 6000` : 0,9 balle.
- **Litière** : posée en jeu, botte de paille jaune bien distincte du paillage (`communication/objets/essai-lot-e-blocs.png`).

### Trouvé en jeu : le tic des bêtes n'était jamais dit

Le râtelier ne baissait pas. Un compteur provisoire dans `tick_bete` (retiré depuis) a montré 0 appel : Horizon ne dit `entity_tick_post` qu'aux mods qui répondent oui à `entity_tick_listened` (`hooks/notes.rs` du SDK). Le mod ne le faisait pas : **le stress des bêtes (lots précédents) ne tournait pas en jeu**. Correctif : `entity_tick_listened` dans `src/lib.rs`. Après lui, 1,3 million d'appels en 6 000 ticks, 3 045 bêtes traitées jusqu'au bout, le foin mangé. Effet de bord à surveiller : le stress, les dégâts de froid et les naissances refusées des bêtes vont maintenant agir pour de vrai (R3 : coût à mesurer sur un grand élevage).

Un second correctif est venu de l'essai : `reserves::appliquer` et `reserves::retire` ne prennent plus un bloc illisible (chunk en chargement) pour un bloc disparu, ce qui aurait fait tomber le contenu d'un tonneau au rechargement.

Pas vérifié en jeu :
- **Fromage** (lait + sel, 4 jours) : même chemin que la salaison, couvert par les tests du domaine.
- **Effet de la litière** sur le stress d'une bête : la pièce jointe des bêtes ne se lit pas par commande ; couvert par le test du domaine.
- **Fumoir** : recette au format de 26.x (test du générateur), pas cuite en jeu.
- **Conserve** à l'établi et son bocal rendu.
- **Explosion d'un tonneau plein**.

Remise en état : blocs d'essai retirés (y = 180), herbe remise en 3252 199 -1221, vaches et objets au sol retirés, effets et inventaire vidés, calendrier remis au jour 35.

Tests : `cargo test --lib` 344 réussis, 0 échec (4 ignorés) ; `cargo clippy --all-targets` sans avertissement.

### Second essai, après les revues (15/12/2026, soir)

Même instance, même monde ; aucun autre jeu ni aucune compilation ne tournaient avant chaque installation. Le joueur était mort d'une chute en arrivant : ressuscité.

Vérifié :
- **Grâce de l'élevage** : à la connexion, « Élevage : le froid, la chaleur et la faim d'hiver compteront pour les bêtes dans 3 jours… ».
- **États des blocs** : posés vides (`etat=vide`, `niveau=0`) ; après dépôt, `cask[etat=rempli]`, `drying_rack[etat=frais]`, `hay_rack[niveau=2]` ; gardés après une relance du jeu, contenu compris (râtelier : 3 balles).
- **Meule accroupie** : 5 blés → 5 farines marquées `{age: 0, vu: 822000}` (jours du calendrier).
- **Râtelier accroupi** : 3 bottes posées d'un coup ; « Râtelier : 3 balles de foin sur 8, 0 grains, 0 légumes… ».
- **Séchoir sous un surplomb** : « Rien ne sèche sous un toit : il faut le ciel au-dessus du séchoir. »
- **Tonneau** : 2 bœufs posés un par un, puis accroupi main vide → « Vous reprenez 2 : Bœuf cru. » ; seau de lait versé (« 1 seau de lait sur 4… »), puis repris avec un seau vide.
- **Aliment gâté** : un bœuf cru d'âge 99 jours refusé au tonneau et au séchoir (« Bœuf cru est gâté : il ne sert plus qu'au compost. »).
- **État d'une bête** : vache, accroupi main vide → « Calme · à l'aise de 0 à 24 °C, survit de -25 à 38 °C · grâce des premiers jours », puis sans la grâce trois jours plus tard.
- **Contrôle d'apparition** : appelé (`survie elevage` : 37 874 contrôles d'espèces de la table en quelques jours accélérés, 0 sans température lisible, lieu le plus froid -34,8 °C). **Aucun refus observé** : en hiver, sur la montagne enneigée (-29 °C), la plaine (-7 °C) et la plage (-14 °C), les bêtes que le jeu a tentées étaient dans leur plage (chèvres, lapins, renards survivent à -35 °C ; une vache, -25 °C, n'est pas tentée en montagne). Le refus lui-même n'est couvert que par les tests.
- **Fumoir** : la recette générée `smoked_meat_from_cooked_beef` porte `minecraft:food` (8, 12,8) ; pas cuite en jeu.

Pas vérifié en jeu : particules de détresse et message de dégâts d'une bête ; mort d'une bête hors de sa plage ; nourriture à la main l'hiver ; fromage ; litière sur le stress ; séchoir dans le Nether et l'End ; gel en coffre ; marque à la ramasse.

Remise en état : blocs retirés, contenu tombé ramassé par `kill`, plateforme de béton blanc posée sous les blocs retirée, vache retirée, calendrier remis au jour 38 (il était au jour 39 à l'arrivée), heure 18000, mode survie, joueur à son point de réapparition.

Tests : `cargo test --lib` 363 réussis, 0 échec (4 ignorés) ; `cargo clippy --all-targets` sans avertissement.

## À montrer à Kolann

- **Les états des blocs** : `communication/objets/etats-reserves-lot-e.png` ; **les cinq blocs en jeu après la revue** : `communication/objets/reserves-lot-e-en-jeu.png`.
- **Les cinq blocs en jeu (première passe)** : `communication/objets/essai-lot-e-blocs.png` (litière jaune, séchoir en bois). Meule, tonneau, séchoir et râtelier sont des modèles en boîtes faits de textures du jeu (pierre, chêne), pas de dessins neufs.
- **La litière** : une botte de paille jaune de 2 pixels de haut, à comparer au paillage redessiné du lot D.
- **Le correctif du tic des bêtes** : le stress des bêtes agit désormais ; à regarder en partie réelle.
- **Les choix ci-dessus et la table des plages des espèces**, notés dans `vault/13`.
- **Commande `survie elevage`** (nouvelle) : grâce, apparitions permises et refusées depuis le lancement.
