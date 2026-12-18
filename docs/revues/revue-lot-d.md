# Revue du lot D (cultures) — 15/12/2026

Lot codé par un agent de Claude, puis relu par trois relecteurs indépendants. Leurs constats et leur suite sont dans les trois sections de revue, avec, pour chacun, le fichier et la fonction de la correction ou la raison de l'écarter. Le dossier n'est pas sous Git : aucun commit, donc pas de commit par constat ; chaque correction est citée par son fichier et sa fonction.

Contenu (cahier §10 A ; `vault/13`, section 6) : orge et seigle (graines, cultures, grain), culture morte, paillage, voile d'hivernage, ombrière. Le lin du lot A1 a servi de modèle.

## Fichiers touchés

État du premier rendu. Les changements faits après la revue sont dans les trois sections de revue, avec leurs fichiers et fonctions.

- `src/domaine/cultures.rs` : les règles, sans `mod_api`.
  - Nouvelles constantes : `PERTE_POUSSE_VOILE` (0,2), `PROTECTION_OMBRIERE` (5 °C), `HAUTEUR_OMBRIERE` (3 blocs) et `SEUIL_BIOME_FROID` (8 °C de moyenne annuelle).
  - `Situation.ombriere`.
  - `temperature_vue` : l'ombrière retire 5 °C au-dessus de l'optimum, sans descendre sous lui.
  - `vitesse_situee` : la vitesse sous l'ombrière ; le voile en retire 20 %.
  - `biome_froid`.
  - `verdict` lit la température sous l'ombrière pour la chaleur et la sécheresse. Le paillage (+3 °C) et le voile (+4 °C) contre le gel y étaient déjà.
  - 5 tests nouveaux.
- `src/jeu/cultures.rs` :
  - la situation de chaque pousse lit la terre paillée dessous, le voile au-dessus et l'ombrière jusqu'à 3 blocs au-dessus (`paillage: false` est remplacé) ;
  - la pousse passe par `vitesse_situee` ;
  - `remplacant` : la culture tuée laisse `realistic_survival:dead_crop` (avant : `minecraft:dead_bush`), sauf le cacao, qui tombe ;
  - le geste du paillage (`clic`, `clic_client`, `terre_visee`) ;
  - les règles de pose, en parties de bloc : `SolPaille`, `SolDeCultureMorte`, `VoileSurCulture`, `OmbriereTendue`, attachées par `retenir` ;
  - `infobulle` (clés traduites) ;
  - 4 tests.
- `src/jeu/contenu.rs` :
  - `blocs_des_champs` déclare en code la terre paillée, la culture morte, le voile et l'ombrière ;
  - pool de graines d'orge ou de seigle ajouté à l'herbe (courte et haute) et aux fougères (petite et grande) ;
  - `filtrer_chute` retire l'orge et le seigle hors des biomes froids ;
  - l'infobulle de la paille passe en clé traduite (elle était écrite en dur) ;
  - un test nouveau ; les tests du format de butin couvrent les six nouvelles tables.
- `src/jeu/lecture.rs` :
  - `moyenne_du_biome` : la moyenne annuelle d'un biome, réglages compris, par `climat::temperature_biome` (pas de deuxième calcul) ;
  - orge, seigle, voile et ombrière laissent passer l'air.
- `src/jeu/hud/textes.rs` : la page des saisons ajoute la ligne de l'ombrière.
- `src/lib.rs` : routage seul. Les parties de bloc sont enregistrées ; le clic sur bloc passe par `cultures::clic` côté serveur et par `cultures::clic_client` côté client.
- `outils/contenu.py`, relancé (aucune sortie retouchée à la main) :
  - `culture_lin` devient `culture(...)`, commune au lin, à l'orge et au seigle ; la sortie du lin n'a pas changé ;
  - objets, cultures, blocs (modèles, états, butins), étiquettes, recettes et avancements, noms, messages et infobulles, onglets ;
  - `fermiers()` vaut pour les trois cultures : terre labourée gardée, `#minecraft:crops`, graines que les villageois plantent ;
  - `ecrire_dessin_d_objet` : le voile et l'ombrière sont les objets de leurs blocs. Ils n'ont pas de déclaration d'objet à part (la double déclaration faisait planter le jeu au premier essai), seulement leur dessin.
- `communication/objets/blocs.py` : paillage redessiné et flanc du paillage (`paillage_cote`, `PAILLAGE_COTE`).
- `communication/objets/comparaison-litiere-paillage-lot-d.png` (nouveau) : la litière à côté du nouveau paillage. L'ancienne comparaison est gardée.

Fichiers écrits par le générateur :
- `data/realistic_survival/` : objets et blocs `horizon/`, butins (`barley`, `rye`, `mulch`, `dead_crop`, `winter_fleece`, `shade_cloth`), recettes et avancements, étiquette `cereales_rustiques` ;
- `data/minecraft/tags/` : `crops`, `maintains_farmland`, `villager_plantable_seeds`, `mineable/shovel` ; toutes les entrées du mod y sont en `"required": false` ;
- `assets/realistic_survival/` : états, modèles, textures, langues ;
- `src/jeu/onglets.rs`.

## Recettes (notées dans `vault/13`, « proposée, à valider en jeu »)

| Objet | Recette | Conflit avec le jeu |
|---|---|---|
| Pain | 3 orges ou seigles en ligne (mélange permis, étiquette `cereales_rustiques`) | aucun : le pain du jeu demande du blé |
| Paille | 3 orges ou seigles en colonne | aucun (aucune colonne de 3 grains dans le jeu) ; la paille du lot A1 (3 blés, sans forme) reste |
| Voile d'hivernage ×6 | 3 laines en haut, 2 bâtons aux coins du bas (`WWW` / `S S`) | aucun : le lit prend des planches sous la laine, la bannière 6 laines |
| Ombrière ×6 | 3 lins en haut, 2 bâtons aux coins du bas (`FFF` / `S S`) | aucun |
| Paillage | pas de recette : clic droit de paille sur une terre labourée ou sur sa culture | — |

Chaque recette a son avancement dans le livre de recettes. L'inventaire disait seulement « laine + bâtons » et « lin + bâtons » : les quantités sont proposées.

## Décisions (à valider par Kolann)

- **Paillage : sur la terre.** La paille, posée d'un clic droit sur une terre labourée, la change en « terre paillée » (`realistic_survival:mulch`). Le clic peut viser la terre ou la culture qui pousse dessus.
  - La terre paillée copie la terre labourée du jeu : elle garde son humidité, s'assèche et redevient de la terre comme elle.
  - Une paille par terre, rien en créatif ; un deuxième clic dit « déjà paillée ».
  - On sème dessus comme sur la terre labourée, et la culture déjà en place reste.
  - Raisons : le dessin validé (`mulch`, planche des blocs) est une terre vue de dessus, et le cahier dit « paille sur la terre ». Poser un bloc sur la culture aurait pris la place du voile.
- **Voile d'hivernage : dans le bloc au-dessus de la culture.**
  - Son modèle retombe sur la culture, comme sur la planche : un voile laiteux qui la couvre.
  - Il ne se pose que sur une culture du ciel, vivante ou morte, et tombe (et se ramasse) quand on la récolte ou la casse.
  - On le traverse : pas de collision.
  - C'est la place que demande le cahier (« posé sur la culture »).
- **Ombrière : à plat en hauteur.**
  - Une toile fine, comme un tapis, posée sur un appui (piquet, clôture, mur) ou contre une ombrière voisine : on la tend entre des piquets.
  - Elle protège les cultures jusqu'à 3 blocs sous elle.
  - Elle tombe quand on retire son appui.
  - La lumière du ciel passe : une culture dessous n'est pas en cave.
  - C'est ce que dit le cahier (« posée à plat en hauteur sur des piquets ou des clôtures, comme un tapis »).
- **Effets** :
  - le voile retire 20 % de pousse ;
  - l'ombrière agit seulement au-dessus de l'optimum de la culture et ne fait pas descendre sous lui (« pas de perte de pousse ») ;
  - sous l'ombrière, la sécheresse se compte avec la température ombragée.
- **Culture morte** :
  - elle copie le buisson mort : une plante qui ne pousse pas, sur terre labourée ou paillée ;
  - cassée, elle donne une paille ;
  - le cacao mort tombe sans rien laisser, car il n'a pas de terre dessous.
- **Graines d'orge et de seigle** :
  - une herbe ou une fougère cassée à la main dans un biome froid en donne une fois sur vingt (le lin a la même chance) ;
  - c'est l'orge ou le seigle, au hasard ;
  - un biome est froid si sa moyenne annuelle (calcul du climat du mod, réglages compris) est **strictement sous 8 °C**, ou s'il est nommé (prairie d'altitude, bosquet, collines venteuses) ; une rivière prend la température des terres voisines, une grotte n'est jamais froide (revue F5) ; la plaine (12,5 °C) et la forêt n'en sont pas ;
  - le seuil de 8 °C est un choix du lot.
- **Usage du grain** : le pain, et la paille (le cahier en demande pour le paillage, la litière et les vêtements de paille).
- **Paillage et litière** : le paillage est redessiné (demande de Kolann du 14/12). La terre reste sombre et l'on voit les sillons ; la paille est hachée, en rangs, vieillie et gris-beige, sans jaune. La litière reste une botte de paille jaune et pleine.

## Ce qui n'est pas fait, et pourquoi

- **Fermiers des villages (F11)** : pas vérifiés en jeu. Il faut un village et des journées de jeu ; l'essai de ce lot ne l'a pas fait. Les étiquettes sont en place (`villager_plantable_seeds`, `maintains_farmland`, `crops`).
- **Annonce « Gel en vue » d'une culture mûre** : codée et couverte par le test du domaine (`gel_menace`), pas vue en jeu. Au point d'essai, il faisait -18 °C, bien sous le gel : les cultures mouraient sans passer par l'alerte.
- **Ombrière et voile prédits par le client** : le client les pose d'abord avec la règle du tapis, le serveur corrige. Un fantôme bref reste possible (accepté, revue S10).

## Revue factorisation et fonctionnel

Relecteur indépendant, le 15/12/2026. Arbitrages du coordinateur notés dans `vault/13` (« choix de Claude, à valider par Kolann »).

- **F1, terre paillée 9 fois plus lente : corrigé.**
  - Elle entre dans `#minecraft:grows_crops` (`outils/contenu.py`, `blocs_d`), et la partie `SolPaille::is_fertile` (`src/jeu/cultures.rs`) répond « humide ».
  - Elle garde son humidité : hook `moisture_change` (`src/lib.rs`), décision par `cultures::garde_l_humidite`. Vu en jeu : la terre paillée reste à `moisture=7` sans eau, la terre labourée voisine sèche.
- **F2, la poudre d'os contourne le gel : corrigé.**
  - Hook `bonemeal` (`src/lib.rs`), côté serveur, qui appelle `cultures::poudre_d_os`.
  - La décision est dans le domaine : `domaine::cultures::poudre_d_os_permise`, avec le test `la_poudre_d_os_ne_force_ni_le_gel_ni_la_chaleur_ni_la_cave`.
  - Vu en jeu : refusée sur un blé à -18 °C, avec le message.
- **F3, culture mûre immortelle : corrigé, selon l'arbitrage.**
  - Elle ne recule plus. Elle meurt seulement sous son gel ou au-dessus de sa chaleur, une fois sur quatre : `domaine::cultures::mure_meurt`.
  - Le jeu ne fait plus tiquer une culture mûre (relevé en jeu : la partie `random_tick` d'abord prévue n'était jamais appelée). Le mod la sonde donc lui-même autour des joueurs, 256 blocs par seconde dans un carré de 65 blocs sur 13 de haut : `cultures::sonder_les_mures`, appelé par `level_tick_post`. L'âge mûr de chaque culture est dans `cultures::age_mur`.
  - Vu en jeu : 6 blés mûrs sur 16 morts en 5 minutes à -18 °C.
- **F4, l'ombrière flotte : corrigé.**
  - `cultures::ombriere_appuyee` cherche un appui réel de toile en toile, à 8 blocs au plus. Une plante, un voile ou une culture morte ne comptent pas comme appui, et une ombrière n'est jamais acceptée sur une autre (`cultures::classer`).
  - Test : `l_ombriere_cherche_un_appui_reel_a_huit_blocs_au_plus`.
  - Vu en jeu : la clôture retirée, toute la toile tombe.
- **F5, rivières et grottes au seuil : corrigé.**
  - Le seuil est maintenant strictement sous 8 °C : `domaine::cultures::biome_froid`.
  - `domaine::cultures::biome_des_graines` exclut les grottes et le deep dark, et juge une rivière par ses voisins. `lecture::froid_pour_les_graines` relit ces voisins à 16 et 32 blocs.
  - Test `biomes_froids` : rivière, grotte luxuriante, cerisaie.
- **F6, le paillage fait tomber les plantes : corrigé.** `cultures::terre_visee` refuse quand la plante au-dessus n'est pas une culture des champs (`Visee::PlanteRefusee`), avec un message.
- **F7, champs des villages morts pour de bon : corrigé.**
  - La culture morte entre dans `maintains_farmland` (`outils/contenu.py`, `fermiers`).
  - Elle tombe en poussière en 3 jours environ : propriété `fane` (0 à 3) et partie `CultureMorte::random_tick`. Constante `CHANCE_FANER`, fonction `prochain_fane`, test `la_culture_morte_tombe_en_poussiere_en_quatre_etapes`.
  - Vu en jeu, avec les tics accélérés : la terre labourée reste sous la culture morte, puis la culture morte disparaît.
- **F8, voile sur cactus, canne et cacao : corrigé.** `cultures::porte_un_voile` n'accepte que les cultures des champs, le buisson de baies et la culture morte (test `le_voile_se_pose_sur_les_cultures_des_champs_les_baies_et_la_culture_morte`). Vu en jeu : refusé sur un cactus, avec le message.
- **F9, factorisation : corrigé.**
  - Un seul lecteur de nom de bloc côté niveau, `cultures::nom_en`, et un côté serveur, `cultures::nom_ici`. L'air passe par `lecture::est_air`, sorti de `lecture.rs`.
  - `verdict` passe par `cause`, `gel_protege` et `chaleur_mortelle` : les seuils ne sont écrits qu'une fois.
  - Le test `les_textes_suivent_les_constantes_du_domaine` relit les deux fichiers de langue contre `PROTECTION_*`, `HAUTEUR_OMBRIERE`, `PERTE_POUSSE_VOILE` et `plage()`.
  - `cultures::infobulle` reste : il sert aussi d'aiguillage, car il dit quels objets ont une infobulle du lot D.
- **F10, biomes favorables : corrigé.** Dans `domaine::cultures::plage`, la liste `FROIDS` contient la taïga, les pics, les pentes, la prairie, le bosquet et les collines venteuses. Le fragment `mountain`, qui ne correspondait à rien, est retiré.
- **F11, fermiers : non vérifié en jeu.** Voir « Ce qui n'est pas fait ».
- **Tests manquants : ajoutés.**
  - `remplacant` pour toutes les cultures et tiges, `sans_stade`, et une tige attachée sans `age` : `une_culture_tuee_laisse_une_culture_morte_sauf_le_cacao`.
  - Poudre d'os, ombrière, biomes et textes : tests nommés plus haut.
  - Le paillage sous une plante est vérifié en jeu, pas en test, car `terre_visee` lit le monde.
  - Page Saison : les lignes et les conseils sont dans le test des pages (`textes.rs`).

## Revue ergonomie logicielle

Relecteur indépendant, le 15/12/2026.

- **E1, cause de la mort jamais dite : corrigé.**
  - `cultures::appliquer` annonce chaque mort dans la discussion, pas sur la barre d'action : une mort de nuit doit pouvoir se relire. L'annonce dit la cause, la culture, la température et le seuil.
  - Une annonce au plus par champ (chunk), par cause et par jour (`annoncer_une_fois`, table bornée), aux joueurs à 48 blocs au plus.
  - Les quatre clés sont `mort_gel`, `mort_chaleur`, `mort_secheresse` et `mort_ombre`, plus `gel_menace`. La fonction d'envoi, commune, est `eau::ecrire`, posée à côté de `eau::dire`.
  - La page Saison (`hud/textes.rs`, `page_saison`) dit les quatre morts, la mort au stade 0 et la paille qui reste.
  - Vu en jeu : « Le gel tue vos plants (Seigle) ici : -18 °C, gel sous -15 °C. Ils laissent de la paille. »
- **E2, récolte mûre perdue sans avertissement : corrigé.**
  - L'alerte « Gel en vue » part à 2 °C du seuil (`domaine::cultures::gel_menace`, `ALERTE_GEL`), par la même sonde que F3.
  - La page Saison dit « Récoltez avant les gelées » en automne (`conseil_cultures`).
- **E3, pousse lente sur terre paillée : corrigé** (voir F1). La terre paillée a deux dessins, sèche et mouillée : modèles `mulch` et `mulch_moist`, états `moisture` 0 à 7.
- **E4, paille perdue et culture morte trompeuse : corrigé.**
  - La terre paillée cassée rend de la terre et une paille (butin `mulch`).
  - La culture morte est redessinée couchée, brune et grise (`communication/objets/blocs.py`, `culture_couchee`, `CULTURE_MORTE`, `CULTURE_MORTE_FANEE`), puis plus basse quand elle se défait (`fane` 2 et 3).
  - Vu en jeu : terre paillée cassée, terre et paille ; capture `culture_morte_couchee.png`.
- **E5, citrouilles et pastèques sur terre paillée : corrigé.**
  - Relevé en jeu : le fruit d'une tige demande `#minecraft:supports_stem_fruit` sous lui. La terre paillée y entre (`outils/contenu.py`, `blocs_d`), et `SolPaille::can_sustain_plant` accepte les fruits.
  - Vu en jeu : une citrouille pousse sur la terre paillée, comme sur le témoin en terre labourée.
- **E6, seuils et protections invisibles : corrigé.**
  - Chaque graine, celles du jeu comprises, a sa ligne de seuils dans l'infobulle : `cultures::seuils_de_la_graine`, tirée de `plage()`, branchée dans `item_tooltip` (`src/lib.rs`).
  - Accroupi, main vide, un clic droit sur une culture donne son état : la température ici, ses seuils protections comprises, sa vitesse (`cultures::dire_l_etat`). Vu en jeu : « Plants de blé : -18 °C ici ; meurt sous -6 °C et au-dessus de 38 °C ; pousse à 0 % de la vitesse normale. »
- **E7, conseil de la page Saison trop pauvre : corrigé.** `hud/textes.rs`, `conseil_cultures`, calcule le conseil depuis la température de l'air, au seuil du blé : paillez ou voilez près du gel, arrosez et tendez une ombrière près de la chaleur, récoltez avant les gelées en automne. Il est testé.
- **E8, où trouver l'orge et le seigle : corrigé.** Les infobulles des graines nomment les biomes, et celle du lin passe en clé traduite (`flax_seeds`), qui dit « en cassant l'herbe des plaines ».
- **E9, tendre une ombrière en l'air : corrigé.** Un clic droit sur le dessus d'une ombrière, une ombrière en main, la prolonge d'une case vers où l'on regarde (`cultures::tendre`, `direction_du_regard`, avec un test). Vu en jeu.
- **E10, refus silencieux : corrigé.**
  - Messages `paillage_terre`, `paillage_plante`, `voile_refuse`, `ombriere_refusee`, `ombriere_occupee` et `poudre_refusee`.
  - Ces refus ne valent que là où l'on pose ces toiles (`cultures::pose_de_toile`) : un voile en main n'empêche pas d'ouvrir un coffre (test `les_toiles_n_empechent_pas_d_ouvrir_un_coffre`).
- **E11, français et anglais : corrigé** dans `outils/contenu.py` (`MESSAGES_D`, `INFOBULLES_D`) :
  - « Graines trouvées… », « meurt de gel sous… », « 3 °C de plus contre le gel » ;
  - « sur des clôtures ou des piquets », « Retirez-le au printemps » ;
  - « Farmland mulched », « This farmland is already mulched », « dies of frost below », « safe from drought », « on fences or posts ».
  - Le test des langues vérifie aussi que le français et l'anglais ont autant d'arguments.
- **E12, économie de la paille : corrigé.**
  - L'orge et le seigle rendent un grain, comme le blé (`culture(..., recolte=(1, 1), paille=True)`).
  - Une céréale mûre donne aussi 0 ou 1 paille.
- **E13, orge et seigle identiques : corrigé.**
  - Le seigle tient jusqu'à -15 °C, et l'orge pousse 20 % plus vite (`Plage.facteur`).
  - Le grain entre dans `cow_food`, `sheep_food`, `goat_food`, `horse_food` et `llama_food`, les graines dans `chicken_food` et `parrot_food`, toutes les entrées facultatives.
  - Le composteur prend le grain : il hérite du gabarit du blé. Vu en jeu : le composteur monte au niveau 5.
- **E14, cacao qui disparaît sans trace : corrigé.** `cultures::appliquer` le casse par `destroy_block`, sans butin : éclats et son. La culture morte est redessinée (E4).
- **E15, voile sur des plantes sans objet : corrigé** (voir F8).
- **E16, mode créatif : gardé tel quel**, comme le propose le relecteur et l'arbitrage. La terre paillée et la culture morte n'ont pas d'objet ; le geste de la paille suffit.

## Revue cybersécurité

Relecteur indépendant, le 15/12/2026.

- **S1, butin du serveur lié au contenu du mod : corrigé.**
  - `contenu::completer_butin` reçoit un témoin d'existence et n'ajoute un pool que si tous ses objets sont au registre `minecraft:item` (`loot_table_load`, `src/lib.rs`).
  - Test `les_pools_s_ajoutent_sans_effacer_ceux_du_jeu` (objet absent). Le test `chaque_objet_nomme_par_un_butin_du_mod_est_declare` relie chaque nom de butin aux objets déclarés.
- **S2, entrées requises dans des étiquettes : corrigé.**
  - `data/minecraft/tags/fluid/water.json` : les deux entrées de l'eau de mer passent en `"required": false`. Le fluide sert toujours (`jeu::mer`), donc l'étiquette reste. Ce fichier n'est pas écrit par le générateur.
  - `cereales_rustiques` : entrées facultatives (`outils/contenu.py`, `blocs_d`).
- **S3, filtre de biome contourné : corrigé.** Les pools injectés ont la condition `minecraft:entity_properties` sur `this` (`contenu::pools_ajoutes`) : sans entité qui casse (eau, piston), pas de graines. Le test le vérifie.
- **S4, aucun droit vérifié : corrigé.**
  - `right_click_block` (`src/lib.rs`) écoute en dernier (`priority = i32::MIN`).
  - Côté serveur, les gestes du mod passent par `peut_construire` (`may_build` et `may_use_item_at`), pour toute la chaîne : eau sur le feu, bouilloire, foyer, pompe et cultures.
  - Côté client, sans droit de construire, le clic n'est pas arrêté.
- **S5, dates « sans ciel » non effacées : corrigé.** `block_changed` met la position d'une culture partie dans une file (`cultures::bloc_change`, file `PARTIES`, bornée). `cultures::appliquer` l'efface au tic du niveau, et la file est vidée à l'arrêt (`oublier_le_monde`).
- **S6, paille bon marché : corrigé.** Une culture morte au stade 0 est posée avec `jeune=true`, et son butin ne rend une paille qu'une fois sur trois (`cultures::appliquer`, butin `dead_crop`).
- **S7, l'ombrière tient en l'air : corrigé** (voir F4).
- **S8, voile sur trop de plantes : corrigé** (voir F8).
- **S9, coût par tic : corrigé.**
  - `situation` compare des noms empruntés sans allouer, et ne cherche l'ombrière que si `t > optimum_haut`.
  - `CULTURES` n'est lu que dans le noir, ou une fois sur huit pour effacer une date restée.
  - La sonde des cultures mûres est bornée : 256 lectures par joueur et par seconde.
- **S10, prédiction du client : corrigé**, en partie.
  - Le client n'arrête pas le clic quand le joueur ne peut pas construire.
  - `cultures::clic_client` ne prédit que la paille sur une terre et le prolongement d'une ombrière.
  - Les fantômes brefs du voile sont acceptés, comme le propose la revue.
- **S11, Nether et End : corrigé.** La règle des caves ne vaut que dans l'Overworld (`cultures::dimension_a_ciel`). Ailleurs, la lumière du ciel vaut toujours 0, et une culture n'y meurt plus de ne pas voir le ciel.

## Essai en jeu

Fait le 15/12/2026, de 20 h 10 à 20 h 45, dans l'instance `essai-realistic-survival` (mod seul, pack de textures 64 en place, `options.txt` intact), monde `essai-lot-a1`. Les scripts sont `<dossier de travail>\essai_d.py` et `essai_d_1.py` à `essai_d_10.py`, les captures sont dans `<dossier de travail>\captures\lot-d\`.

Avant chaque installation et chaque lancement, j'ai vérifié qu'aucun jeu ni aucune compilation ne tournait. Chaque essai finit par `game_quit`, et aucun processus du jeu ne reste ouvert.

Hors du jeu : `cargo test --lib` donne 314 tests verts et 4 ignorés ; `cargo clippy --all-targets` ne donne aucun avertissement. Le dossier de compilation est à part.

**Deux fautes trouvées à l'essai, corrigées :**
1. Au premier lancement, le jeu a planté : « block realistic_survival:winter_fleece is declared twice ». Le voile et l'ombrière avaient un objet déclaré par fichier, alors que leur bloc en déclare déjà un. Les fichiers d'objet sont retirés, le générateur écrit seulement leur dessin, et les noms passent par `block.realistic_survival.*`.
2. La terre paillée était rose et noire : Horizon n'a pas le modèle `template_farmland`. Le modèle est maintenant écrit en entier : un pavé de 15 pixels, comme la terre labourée.

**Journal du jeu** après correction : un seul avertissement, sans rapport avec le mod (particule `ambient_entity_effect`). Aucune erreur, aucun refus.

| Essai | Résultat |
|---|---|
| `/give` des 7 objets (graines d'orge et de seigle, orge, seigle, voile, ombrière, paille) | Noms français, dessins en place (capture `inventaire.png`) |
| Clic droit de paille sur une terre labourée | Elle devient `mulch[moisture=7]`, la paille est prise ; le message s'affiche, et au deuxième clic « Cette terre est déjà paillée. » |
| Clic droit de paille sur l'orge mûre | La terre dessous devient paillée, l'orge reste en place |
| Graines d'orge sur la terre paillée | `barley[age=0]` est semée |
| Voile sur une culture | Il se pose au-dessus d'elle ; il est refusé sur la terre nue |
| Récolte d'une carotte voilée | La carotte tombe et le voile tombe avec elle (`winter_fleece` ×1) |
| Ombrière sur une clôture | Elle se pose ; seule en l'air, elle est refusée ; quand on retire la clôture, elle tombe |
| Blé paillé récolté | La terre reste paillée |
| Orge mûre récoltée | 1 orge et 4 graines d'orge |
| Recette du pain (3 orges en ligne, à l'établi) | Le résultat est un pain, fabriqué et rangé dans l'inventaire |
| Recette du voile (3 laines, 2 bâtons) | Le résultat est 6 voiles, fabriqués |
| Hiver (jour 99) en plaine enneigée, à y 200, temps accéléré | Les 8 cultures meurent en moins de 20 s, toutes changées en culture morte : 4 blés (nus, paillé, voilé) et 4 seigles |
| Culture morte cassée | Elle donne une paille |
| 80 herbes cassées à la main en plaine enneigée | 5 chutes d'orge ou de seigle (moyenne du biome relevée : -2 °C, froid). Une trace temporaire du filtre a été retirée du code ensuite, et son fichier effacé |
| 210 herbes cassées à la main, en quatre essais, près du point d'essai (biome non relevé : l'outil ne le donne pas ; la plaine la plus proche est à 340 blocs) | Aucune graine d'orge, de seigle ou de lin |
| Vue du champ (captures `champ_final.png`, `champ_de_cote.png`, `paillage_contre_terre_labouree.png`) | Orge et seigle à leurs stades, culture morte, voile laiteux sur la culture, ombrière en treillis sur la clôture ; la terre paillée se distingue de la terre labourée voisine |

**Pas vérifié en jeu :**
- **Les protections du voile et du paillage contre le gel.** Il faisait beaucoup plus froid que leur seuil (le blé gèle sous -6 °C, avec protection sous -9 ou -10 °C), et tout est mort. La température au pied des cultures n'a pas été relevée. Ces règles sont couvertes par les tests du domaine.
- **L'ombrière contre la chaleur, et les 20 % de pousse en moins du voile** : couverts par les tests seulement.
- **La recette de l'ombrière, celle de la paille par le grain, et le pain fait de seigle** : écrites comme celles qui ont été essayées, mais pas fabriquées en jeu.
- **Les graines dans les fougères** : la table est essayée en test, pas en jeu.
- **Le décompte des graines ramassées** : l'outil de l'essai ne voyait pas toujours les objets ramassés. Les chutes ont été comptées sur ce que rend chaque casse (`drops`) et dans la trace.

### Essai en jeu après la revue (15/12/2026, soir)

Même instance, même monde. Avant chaque installation et chaque lancement, j'ai vérifié qu'aucun jeu ni aucune compilation ne tournait. Chaque essai finit par `game_quit`. Scripts : `essai_d_11.py` à `essai_d_15.py`, dans le même dossier que les premiers. Deux traces temporaires (clic et tic des cultures mûres) ont servi au diagnostic ; elles sont retirées du code et leurs fichiers effacés.

Hors du jeu : `cargo test --lib` donne 325 tests verts et 4 ignorés ; `cargo clippy --all-targets` ne donne aucun avertissement. Le journal du jeu est sans erreur du mod.

| Essai | Résultat |
|---|---|
| Terre paillée humide, sans eau, tics accélérés | Elle reste à `moisture=7` ; la terre labourée voisine sèche |
| Culture morte, tics accélérés | La terre labourée reste dessous ; `fane` passe de 0 à 3, puis la culture morte disparaît en 20 s environ (3 jours de jeu à la vitesse normale) |
| Tige de citrouille sur terre paillée | Une citrouille pousse sur la terre paillée, comme sur le témoin |
| Culture morte cassée ; terre paillée cassée | 1 paille ; 1 terre et 1 paille |
| Paille sur de la terre | Refus : « Labourez d'abord cette terre à la houe… » |
| Ombrière sur une clôture, puis clic sur son dessus | Elle se pose, puis se prolonge d'une case vers où l'on regarde |
| Ombrière sur un blé | Refus, avec le message |
| Clôture retirée | Toute la toile tombe |
| Voile sur un cactus ; sur un blé | Refusé, avec le message ; posé |
| Accroupi, main vide, clic sur un blé en hiver | « Plants de blé : -18 °C ici ; meurt sous -6 °C et au-dessus de 38 °C ; pousse à 0 % de la vitesse normale. » |
| Orge dans le composteur | Le niveau monte (5 après 6 grains) |
| Poudre d'os sur un blé à -18 °C | Refusée, avec le message ; le blé ne pousse pas |
| 16 blés mûrs en plaine enneigée, hiver, 5 minutes | 6 morts, changés en culture morte |
| Seigles jeunes, même lieu | Morts en culture morte `jeune=true` ; dans la discussion : « Le gel tue vos plants (Seigle) ici : -18 °C, gel sous -15 °C. Ils laissent de la paille. », une seule fois |

**Pas vérifié en jeu :** les fermiers (F11), l'alerte « Gel en vue » (couverte par le test), les infobulles de seuils (la clé est testée dans les deux langues), le Nether et l'End.

## À montrer à Kolann

- **Le paillage redessiné**, bien distinct de la litière : `communication/objets/comparaison-litiere-paillage-lot-d.png`, et en jeu `paillage_contre_terre_labouree.png`. Le flanc de la terre paillée (`paillage_cote`) est aussi un dessin neuf.
- **Deux stades nouveaux par céréale** : la pousse et l'épiaison verte de l'orge et du seigle, entre les dessins validés `ORGE_JEUNE` et `ORGE_MUR` (et leurs pareils du seigle). Ils sont dans `outils/contenu.py` (`STADES_ORGE`, `STADES_SEIGLE`).
- **La culture morte redessinée**, couchée, brune et grise : `<dossier de travail>\captures\lot-d\culture_morte_couchee.png` (de nuit) ; le dessin est dans `communication/objets/blocs.py` (`culture_couchee`).
- **Les arbitrages de la revue** (culture mûre, biomes froids, culture morte, terre paillée, paille et céréales) : notés dans `vault/13` comme choix de Claude à valider.
- **Le voile en jeu** : une boîte laiteuse qui couvre la culture d'un bloc de haut (`champ_de_cote.png`). Kolann peut préférer un voile plus bas ou plus transparent.
