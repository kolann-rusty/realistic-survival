# Revue du lot « vent » (16/12/2026)

Lot : un vent fort pousse le joueur à découvert, dans les biomes où c'est cohérent. Code :
`src/domaine/vent.rs` (règle), `src/jeu/vent.rs` (serveur et client), branchements dans `lib.rs`,
`reglages.rs` (`[vent]`), `etat.rs` (pièce jointe `VENT`), `commandes.rs` (`/survie meteo`),
`outils/contenu.py` (textes). Branche `lot-vent`, worktree `realistic-survival-vent`.

Trois relecteurs indépendants ont reçu le commit `75e1c05`, sans les conclusions de l'auteur :
fonctionnel et factorisation (F), ergonomie (E), robustesse (S). Leurs comptes rendus complets
sont dans `docs/revues/lot-vent/` (`relecture-fonctionnel.md`, `relecture-ergonomie.md`,
`relecture-robustesse.md`), tels qu'ils ont été rendus, sur le code du commit `75e1c05` ; chaque
constat est ci-dessous corrigé ou écarté avec sa raison.

**État des corrections.** Les corrections de cette première passe ont depuis été commitées et
intégrées sur `main` (passes suivantes en `27ff050`, `53e630a` et `0adc083`). Le tableau ci-dessous
conserve les repères fichier/fonction relevés au moment de la première passe (506 essais réussis).

## Fonctionnel et factorisation

| Constat | Gravité | Décision | Où |
|---|---|---|---|
| F1 poussée sans signe sous la force 0,4 ; poussière à 0 grain dans les creux de rafale | haute | **corrigé** : aucune poussée sous `SENSIBLE` (`vent::force_qui_pousse`), au moins un grain tous les deux tics tant qu'il pousse ; test `rien_ne_pousse_sous_le_seuil_des_signes` | `domaine/vent.rs`, `jeu/vent.rs::tic_client` |
| F2 faux abri sur un chemin, une terre labourée, une dalle (`floor(y)`) | moyenne | **corrigé** : `bloc_des_pieds` arrondit, côté serveur et côté client ; test | `jeu/vent.rs` |
| F3 poussée qui continue jusqu'à 2 s en vol, à la nage, à cheval, sous un abri | moyenne | **corrigé** : ces cas coupent la force sentie tout de suite (`couper`) | `jeu/vent.rs::tic_client` |
| F4 cap par défaut (0, vers le sud) quand le serveur coupe ; état client gardé à la déconnexion | moyenne | **corrigé** : force reçue nulle ⇒ coupure immédiate ; `oublier_client` au départ ; dimension vérifiée côté client | `jeu/vent.rs`, `lib.rs::client_disconnecting` |
| F5 force et altitude écrites une seconde fois à côté de `meteo::vent` | moyenne | **corrigé** : la force du lieu lit le vent du ressenti (`meteo::vent`, seule règle de la force et de l'altitude) ; le multiplicateur d'altitude propre au lot est retiré. La ligne « vent moyen » de `/survie meteo` reste le vent du jour ; « Vent ici » dit le vent local, plus fort dans un biome exposé | `domaine/vent.rs::force_du_lieu`, `jeu/vent.rs::du_joueur` |
| F6 climat et environnement relus chaque seconde, sans le cache, après `tick_joueur` | moyenne | **écarté** : le cache `climat_retenu` est par chunk, et une côte rocheuse ou une pente fait souvent moins de 16 blocs ; le coût est de 5 lectures de biome et d'un `can_see_sky` par joueur et par seconde. Réutiliser l'environnement de `tick_joueur` demanderait de toucher `serveur.rs`, en cours dans le lot des saisons : à reprendre après la fusion. Le vent se juge aux pieds, l'air à la tête : les deux « sous terre » ne disent pas la même chose et n'ont pas à le dire | — |
| F7 désert et savane par leur nom à côté de `Famille::seche` ; badlands oubliés ; nom `Exposition` déjà pris | basse | **corrigé en partie** : `Exposition` renommé `Regime`. Désert et savane restent par leur nom (le cahier dit « jamais », même au-dessus de Y 140, où `Famille::seche` ne suffit pas) ; les badlands restent ordinaires (jamais de tempête, vent des hauteurs seulement), écrit dans la doc ; les noms du Nether et de l'End restent (un pack de données peut les mettre en surface) | `domaine/vent.rs` |
| F8 `/survie meteo` dit « du nord » dans le Nether | basse | **corrigé** : pas de ligne hors du monde principal ni en spectateur | `jeu/vent.rs::ligne_meteo` |
| F9 annonces jamais oubliées ; l'annonce se perd en sortant d'un abri | basse | **corrigé** : `oublier` à la déconnexion ; le vent n'est compté « poussant » qu'à découvert | `jeu/vent.rs::annoncer`, `lib.rs` |
| F10 `ecrire_si_change` ne filtre rien, le cap bouge chaque seconde | basse | **corrigé** : cap arrondi au degré, force au centième (`vent::arrondi`) ; test | `domaine/vent.rs` |
| F11 la physique ignore le frottement du sol et le seuil de 0,003 ; rafales écrêtées par `FORCE_MAX` ; test arithmétique | basse | **corrigé** : test `la_derive_reste_jouable_au_sol_et_en_l_air`, frottements du jeu (0,546 au sol, 0,91 en l'air) : dérive de 0,03 à 0,06 bloc/tic par vent fort, moins d'un demi-bloc par saut. Le seuil de 0,003 annule une poussée accroupie par vent faible, voulu. L'écrêtage des rafales par `FORCE_MAX` est voulu (plafond de jouabilité) | `domaine/vent.rs` |
| F12 un abri ne se voit qu'à une colonne, un bloc au vent | basse | **corrigé** : deux colonnes au vent (`MUR_AU_VENT`) | `jeu/vent.rs::a_decouvert` |
| F13 le cap saute au réveil et après `/time set` | basse | **écarté** : le ciel, la météo et la lumière sautent avec l'heure ; le cap suit la même horloge | — |
| F14 tests manquants | basse | **corrigé en partie** : codec de `VENT`, continuité du cap avec la vraie météo de jours consécutifs, lien seuil et signe. L'adaptateur client ne se teste qu'en jeu (essai prévu) | `domaine/vent.rs`, `jeu/vent.rs` |
| F15 ARCHITECTURE.md pas à jour | basse | **corrigé** : modules, pièce jointe, risque R22 | `ARCHITECTURE.md` |

## Ergonomie

| Constat | Gravité | Décision | Où |
|---|---|---|---|
| E1 le cas le plus courant (vent modéré) n'est jamais expliqué | haute | **corrigé** : annonce dès que le vent pousse (seuil des signes) ; la première fois, une présentation dans la discussion (`vent_presente` : pourquoi, accroupi, abri, signes, `/survie meteo`), ensuite au-dessus de la barre d'objets, au plus toutes les 5 min | `jeu/vent.rs::annoncer`, `contenu.py` |
| E2 sortir de chez soi dans le vent fort n'annonce rien | moyenne | **corrigé** avec F9 | `jeu/vent.rs::annoncer` |
| E3 la poussée joue surtout en l'air et sur la glace | moyenne | **corrigé en l'air** : moitié de la poussée (`PART_EN_L_AIR`), en l'air lu sur la vitesse verticale (le client n'a pas « au sol ») ; **à vérifier en jeu**, avec le bord de bloc accroupi. Sur la glace, la dérive plus forte est gardée (vraisemblable), à juger en jeu | `domaine/vent.rs::poussee` |
| E4 échelles, lianes, élytres non exclus | moyenne | **corrigé** : `is_climbing`, `is_gliding`, et aussi lave, lit, mort (S5) | `jeu/vent.rs::peut_etre_pousse` |
| E5 le son du vol en élytres, fait pour boucler | moyenne | **corrigé** : `minecraft:entity.breeze.whirl`, un son court de vent ; **à vérifier en jeu** | `jeu/vent.rs` |
| E6 `white_ash` ignorerait la vitesse donnée | moyenne | **écarté après vérification** : dans le jeu, la cendre (`BaseAshSmokeParticle`) ajoute la vitesse donnée à la sienne ; **à vérifier en jeu** | — |
| E7 `/survie meteo` : direction dans le Nether, sous terre, « calme » jamais employé, « faible » qui pousse | moyenne | **corrigé** : pas de ligne hors surface ; « Vent ici : aucun, vous êtes à couvert » ; « calme » et « faible » disent « pas assez fort pour pousser » (sous le seuil, il ne pousse plus) | `jeu/vent.rs::ligne_meteo`, `contenu.py` |
| E8 « Le vent forcit, d'ouest » | basse | **corrigé** : « Le vent d'ouest se lève », « The wind from the west is picking up » | `contenu.py` |
| E9 redite « à l'abri là où vous êtes » ; vers où il pousse | basse | **corrigé** pour la redite (« abrité ici, il vous poussera à découvert ») ; la direction d'où il vient suffit, **écarté** pour le reste | `contenu.py` |
| E10 un mur n'abrite qu'au bloc voisin, sans que le joueur le sache | basse | **corrigé** : deux blocs, dit dans la présentation et la doc | `jeu/vent.rs`, `reglages.rs` |
| E11 doc de `[vent]` : noms, savane venteuse, altitudes, clés | basse | **corrigé** : texte réécrit | `reglages.rs::TEXTE_PAR_DEFAUT` |
| E12 médaillon et carnet sans le vent ; `/survie meteo` à deux langues | basse | **écarté** : le HUD et le carnet sont en chantier ailleurs (`client.rs`, `hud/`) ; ligne de vent proposée en suite. Le français en dur de `/survie meteo` précède le lot | — |
| E13 créatif au sol poussé | basse | **corrigé** : le créatif n'est jamais poussé | `jeu/vent.rs::peut_etre_pousse` |

## Robustesse

| Constat | Gravité | Décision | Où |
|---|---|---|---|
| S1 son et poussière à chaque tic si l'horloge est figée ; `game_time` illisible | moyenne | **corrigé** : tic de la dernière annonce retenu ; sans horloge, ni poussée ni signe | `jeu/vent.rs::tic_client` |
| S2 `ANNONCES` sans `oublier_le_monde` | moyenne | **corrigé** | `jeu/vent.rs`, `lib.rs::server_stopped` |
| S3 relecture du climat chaque seconde | moyenne | **écarté**, voir F6 | — |
| S4 pièce jointe renvoyée chaque seconde | basse | **corrigé**, voir F10 | — |
| S5 poussé en dormant, mort, en élytres, dans la lave, sur une échelle | basse | **corrigé**, voir E4 | — |
| S6 état client gardé à la déconnexion, pas de vérification de la dimension | basse | **corrigé**, voir F4 | — |
| S7 annonce de montée rejouée en passant d'abri en abri | basse | **corrigé** : 10 s au moins entre deux souffles de montée ; la poussière, elle, reste toujours | `jeu/vent.rs` |
| S8 poussée décidée par le client seul | information | **accepté**, risque R22 d'`ARCHITECTURE.md` : aucun gain de vitesse, au plus 0,12 bloc par tic | — |
| S9 ARCHITECTURE.md | basse | **corrigé**, voir F15 | — |

## Retours de Kolann sur les choix (16/12/2026)

Changements faits après les trois revues, sur la décision de l'auteur (commit `d87a59e`) ; ils
sont relus par la deuxième passe ci-dessous.

| Choix | Décision | Ce qui change |
|---|---|---|
| Vent courant dans les biomes exposés | Refusé : le vent ne pousse qu'en tempête de vent | `domaine::vent` : plus de régime « courant » ; `tempete` ne lit plus que le vent du lieu (30 km/h, pleine à 45, jusqu'à 130 %), l'orage abaisse le seuil de 10 km/h, la pluie seule ne compte plus ; `force_du_lieu` = 1 (exposé) ou 0,5 à 1 (selon l'altitude) × tempête |
| Biomes | Désert, badlands, tous les océans ajoutés | Désert et badlands passent au vent fort ; la savane reste abritée |
| Altitude, direction, force, abri, signes, report des bêtes et objets | Acceptés (direction : en provisoire) | Rien |
| Monture | Pas sensible | Rien (déjà le cas) |
| Bateau | Voulu par l'auteur, puis abandonné | Pas fait : le client ne règle que la vitesse du joueur ; `entity_push` sur le serveur remplacerait la vitesse du bateau mené à chaque tic et l'arrêterait. Une fonction client pour la vitesse du véhicule mené serait à demander à Horizon |
| Seuil et force (second retour) | Poussée à partir de 90 km/h, proportionnelle au vent ; tempêtes jusqu'à 200 km/h | `tempete(temps, kmh)` remplacé par `tempete_du_jour` (graine et jour : jours de dépression ou d'orage, 2 à 6 h, pic de 90 à 200 km/h) et `vent_de_tempete` (montée, palier, descente) ; `part_du_lieu` (1 exposé, 0,5 à 1 selon l'altitude, +30 % au sommet) ; `force` = km/h ÷ 90 × difficulté × réglage, plafond 4 ; plafond de vitesse porté à 0,3 bloc par tic pour que la dérive reste proportionnelle ; `VentJoueur` porte les km/h (clé `kmh` de la pièce jointe) ; niveaux dits d'après les km/h ; `/survie meteo` annonce la tempête du jour |
| Commande d'essai | Demandée par l'auteur | `/survie tempete <km/h>` (opérateurs, niveau 2) : une tempête de 0 à 200 km/h pour 10 minutes, partout dans le monde principal, à la place de celle du jour ; 0 l'arrête ; tracée au journal ; `/survie meteo` la dit (« déclenchée par un opérateur, encore N min ») |

Textes : la présentation et l'annonce disent « Tempête de vent d'ouest » ; la ligne de
`/survie meteo` donne le vent en km/h et dit « il ne pousse qu'à partir de 90 km/h » ; le
message du vent des tropiques prend lui aussi l'espace insécable avant « km/h » ; section `[vent]` des réglages
réécrite. Essais : 504 tests passés, clippy propre hors l'avertissement connu de l'écran titre.

## Deuxième passe : les retours de Kolann (16/12/2026)

Trois relecteurs indépendants ont relu `git diff 75e1c05 d87a59e` (le vent seulement en tempête, le
seuil de 90 km/h, les tempêtes jusqu'à 200 km/h, les nouveaux biomes à vent fort, la commande
d'essai), en recevant le code et non la conclusion de l'auteur. Un commit par constat corrigé ;
chaque commit nomme son constat. Essais après corrections : 506 tests passés, clippy propre hors
l'avertissement connu de `ecran_titre.rs:295`.

### Fonctionnel et factorisation

| Constat | Gravité | Sort |
|---|---|---|
| F1 Saisons coupées : la date des saisons est figée, chaque jour de dépression avait la même tempête (ou aucune) | importante | Corrigé, `cbbfd5c` : tirage sur le jour du calendrier |
| F2 Les heures de la tempête suivaient l'heure fixe du jeu de base, pas l'horloge du mod | importante | Corrigé, `19c25a9` : `CielDuJour::heure_horloge`, comme `/survie jour` |
| F3 Le vent du jour (plafonné à 90 km/h) pouvait toucher le seuil en altitude, même en biome abrité | mineure | Corrigé, `02b6d1d` : la force ne lit que le vent de tempête ; test à Y 130 |
| F4 Annonce « elle vous pousse » en créatif, à cheval ou en bateau | mineure | Corrigé avec E5, `ba584fd` |
| F5 Au sommet, `/survie meteo` pouvait dire 260 km/h, la règle en promet 200 | mineure | Corrigé, `858c0c6` : `vent_de_tempete_au_lieu` plafonne à 200 km/h ; borne du décodage alignée (F9) |
| F6 Les biomes ordinaires sont poussés à moitié (plaine poussée dès 180 km/h) | mineure | Écarté : choix de l'auteur (« vent fort » dans les biomes exposés, moitié ailleurs), écrit dans le commentaire `[vent]` ; à reconfirmer à l'essai en jeu |
| F7 Réglage `force` sous 0,4 : seuil décalé et message « à partir de 90 km/h » faux | mineure | Corrigé avec E3, `cb2fa36` : texte « trop faible ici (réglage du serveur) », commentaire du réglage, test |
| F8 Vent périmé (sauvé avec le joueur) qui pousse jusqu'à 1 s à la reconnexion | mineure | Corrigé, `1abd4d4` : vent recalculé au premier tic d'un joueur inconnu |
| F9 « Le vent souffle » écrit trois fois ; borne 400 en dur | mineure | Corrigé, `8754609` (`Reglages::vent_souffle`) et `858c0c6` (borne). Le test de dimension côté client reste : le client vérifie seul ce qu'il pousse |
| F10 Tests manquants | mineure | En partie : tests de F3, F5, F7, de la graine (C1) et de l'effacement de la tempête d'essai (C2). Les tests F1 et F2 demanderaient un hôte de jeu : écartés, couverts par la règle pure (`les_tempetes_du_jour`) et l'essai en jeu |

### Ergonomie

| Constat | Gravité | Sort |
|---|---|---|
| E1 « Vent moyen 35 km/h » contredit la ligne de tempête | importante | Corrigé avec E17, `31d51f5` : « vent moyen … hors tempête » ces jours-là |
| E2 « Jusqu'à 150 km/h à découvert » se lisait en jungle ou en plaine | importante | Corrigé, `a0e67d9` : « sur les côtes, les sommets et les terrains dégagés, moitié moins ailleurs » ; plafond de 200 km/h dans le commentaire `[vent]` |
| E3 « Il ne pousse qu'à partir de 90 km/h » faux avec un réglage bas | importante | Corrigé avec F7, `cb2fa36` |
| E4 `/survie tempete 50` ou 120 en plaine : rien ne pousse, sans explication | importante | Corrigé, `68c370f` : vent reçu par lieu, « à ce vent, elle ne pousse nulle part » sous 90 km/h |
| E5 « Elle vous pousse » à qui n'est pas poussé | importante | Corrigé avec F4, `ba584fd` : pas d'annonce hors de la marche ; « à pied et à découvert » |
| E6 Rien ne dit la fin de la poussée ni de la tempête d'essai | importante | Corrigé, `e062e47` : « Le vent tombe : il ne vous pousse plus », fin de la tempête d'essai au journal |
| E7 « Vent ici : tempête » mêle un nom aux adjectifs | mineure | Corrigé, `872f988` : « de tempête » / « storm-force » |
| E8 « Vent ici : aucun » sous un toit par grand vent | mineure | Corrigé, `33d2a30` : le vent du dehors est dit |
| E9 Le seuil rappelé tous les jours par vent calme | mineure | Corrigé, `66e28d4` : rappel à partir du vent modéré |
| E10 « jusqu'à » répété ; fin de tempête après minuit | mineure | Corrigé pour la tournure, `98b273f`. Écarté pour minuit : l'heure de fin reste lisible (« jusqu'à 2 h 15 ») |
| E11 Présentation anglaise maladroite | mineure | Corrigé, `6b157e7` |
| E12 Tournures anglaises (« from 90 km/h », « more min ») | mineure | Corrigé, `4772280` |
| E13 Heures au format français dans l'anglais | mineure | Écarté : `heure_texte` sert à toutes les heures du mod (réveil, `/survie jour`), défaut antérieur au lot ; à traiter pour tout le mod |
| E14 Espaces insécables : « min », réponses de la commande | mineure | Corrigé, `beff399` (entre nombre et unité). Écarté avant « : » et « ; » des réponses d'opérateur : elles suivent la règle des autres commandes d'opérateur, en français seul |
| E15 Lignes trop longues dans la discussion | mineure | Corrigé pour la commande, `80d3721` (deux lignes courtes). Écarté pour `vent_forcit` (environ 90 caractères, une ligne de barre d'action) |
| E16 Valeur ramenée à 200 et arrêt à vide non signalés | mineure | Corrigé, `3fa9c77` |
| E17 La tempête du jour venait après la mesure au lieu | mineure | Corrigé avec E1, `31d51f5` |

### Cybersécurité et robustesse

| Constat | Gravité | Sort |
|---|---|---|
| C1 La graine des rafales (`graine ^ graine >> 32`) livrait 32 bits de relation sur la graine du monde à tout client | importante | Corrigé, `4527e56` : mélange salé (`graine_des_rafales`), test |
| C2 Journal écrit à chaque appel (bloc de commande en répétition) | mineure | Corrigé, `c0f0e34` : journal seulement quand la tempête change ; « arrêtée » |
| C3 Tempête d'essai avant le premier tic du monde : s'éteint aussitôt ; temps gelé | mineure | Corrigé, `cd4dbd8` : refus avant le premier tic ; temps gelé documenté |
| C4 La pièce jointe VENT part aussi aux clients qui voient le joueur (abri, km/h) | mineure | Écarté : le SDK ne propose pas de synchronisation au seul porteur ; l'abri et le vent d'un joueur visible ne disent rien qu'on ne voie déjà, et la graine n'y est plus (C1) |

## À vérifier en jeu

- La poussée dans `windswept_hills`, son absence en forêt et sous un abri (captures).
- Le son `entity.breeze.whirl` existe et se lit comme du vent ; la cendre file dans le sens du vent.
- Un saut, un bord de bloc accroupi, la glace ; le seuil « en l'air » sur les escaliers.
- Le serveur ne refuse pas le mouvement (« moved too quickly »).

## Troisième passe : l'essai en jeu (17/12/2026)

Commit : `27ff050`.

L'essai en jeu du 17/12 (monde d'essai, tempête forcée) a montré que le vent ne poussait personne : chez le client,
`is_passenger` rend toujours `None`, et la règle « inconnu = pas poussé » coupait toute poussée. Une fois corrigé,
le vent dérive le joueur debout d'environ 1,1 m/s en collines venteuses à 182 km/h, de 0,4 m/s accroupi, de rien sous
un toit ni en forêt noire, et de 0,7 à 1 m/s en plaine à 200 km/h.

Les trois relecteurs ont reçu le code, pas la conclusion de l'auteur.

- **Passager** : la décision passe dans une fonction pure, `vent::peut_etre_pousse(&Corps)`. Le client lit la monture
  par `vehicle`, qui marche des deux côtés ; le serveur, qui connaît `is_passenger`, envoie en plus un vent sans force
  avec `en_selle`. Le test `un_joueur_a_pied_est_pousse_meme_si_le_client_ignore_la_monture` échoue avec la règle de
  64bf489 (`unwrap_or(true)`).
- **HUD** : il montre le plus fort du vent du jour et de la tempête reçue (`vent::vent_affiche`, `places::vent_vu`).
- **Cavalier** : `/survie meteo` lui dit qu'il n'est pas poussé parce qu'il est monté (clé `vent_en_selle`).
- **Retour au vent** : un joueur qui sort du mode spectateur ou revient du Nether reçoit le vent tout de suite
  (`Annonce.hors`), au lieu de « calme, 0 km/h » pendant une seconde.

### Fonctionnel et factorisation

| Constat | Suite |
|---|---|
| F1 Le carnet et le son d'ambiance gardaient le vent du jour | Corrigé : `textes::vent` lit `places::vent_vu`, utilisé par le HUD et par le carnet ; le son lit `vent_du_hud` (`client.rs`). |
| F2 Le HUD comptait la tempête dans les causes du froid, que le ressenti ne compte pas ; par temps doux, la tempête ne se voyait pas | Corrigé, voie (b) : `vent_compte` et la cause « vent » gardent le vent du jour (`vent_qui_refroidit`) ; le médaillon et la carte Saison suivent `vent_se_voit`, vrai aussi par tempête à découvert. La voie (a), compter la tempête dans le ressenti, est un choix de Kolann (voir plus bas). |
| F3 Le client connaît la monture par `vehicle` | Corrigé : `passager` vient de `vehicle`, `is_passenger` en secours. |
| F4 « En selle, pas de poussée » écrit deux fois | Corrigé : le client ne teste plus `en_selle` ; reste la force nulle envoyée par le serveur. |
| F5 Lecture de plus à chaque tic pour un joueur hors du vent | En partie : `arrivee` sort tout de suite si le vent est coupé. Un joueur dans le Nether paie encore `a_la_surface_du_monde` à chaque tic (une lecture de dimension) : coût jugé faible, écarté. |
| F6 Réapparition après la mort : vent par défaut une seconde | Corrigé : `player_clone` appelle `jeu::vent::oublier`. |
| F7 Message « monté » par vent calme ou sous un toit | Corrigé : seulement à découvert et à partir de 90 km/h. |
| F8 Tests qui manquent | Ajoutés : décodage d'une pièce jointe sans `en_selle`, lave, échelle, élytres, lit, créatif et santé inconnus. La logique `hors` d'`arrivee` reste sans test : elle demande un hôte. |

### Ergonomie

| Constat | Suite |
|---|---|
| E1 Par temps doux, aucune ligne vent pendant la tempête | Corrigé avec F2 (`vent_se_voit`). |
| E2 « Vent 182 km/h » comme cause du froid, alors que le ressenti ne le compte pas | Corrigé avec F2 ; le choix de compter la tempête dans le ressenti reste à Kolann. |
| E3 Le carnet contredit le HUD | Corrigé avec F1. |
| E4 Message « monté » trop tôt, et « en selle ou en bateau » ne couvre pas le wagonnet ni le cochon | Corrigé : condition de F7, texte « tant que vous êtes monté ou embarqué » / « while you ride ». |
| E5 Le message d'accueil promet une poussière qu'on ne voit pas | Lié à E7 ; laissé tel quel tant que Kolann n'a pas choisi. |
| E6 Le HUD ne dit pas « tempête » | Écarté pour l'instant : le chiffre suffit, `/survie meteo` le dit. |
| E7 La poussière presque invisible | Proposition ci-dessous, à trancher par Kolann. |

### Cybersécurité et robustesse

| Constat | Suite |
|---|---|
| C1 Pendant une seconde, le client pousse un joueur qui vient de monter ; un client à jour sur un serveur ancien le pousse toujours | Corrigé avec F3 (`vehicle` côté client). |
| C2 Champ ajouté sans changer la version du format | Écarté : un champ absent se lit « à pied », et C1 rend le client autonome ; test ajouté (F8). |
| C3 Coût d'`arrivee` à chaque tic | Corrigé en partie avec F5. |
| C4 `seconde` deux fois dans le même tic au retour | Écarté : rare, sans annonce ni écriture en double. |
| C5 Le HUD et le ressenti divergent | Corrigé avec F2. |
| C6 Vent reçu gardé sans joueur local | Corrigé : remis à zéro quand il n'y a plus de joueur local. |

### À trancher par Kolann

- **Tempête et ressenti** : aujourd'hui, la température ressentie ne compte que le vent du jour, même par 182 km/h. La
  compter (la formule plafonne déjà à 90 km/h) rendrait la tempête dangereuse par le froid.
- **Poussière** : `white_ash` est un point gris minuscule, semé jusqu'à 8 blocs en amont et filant vite ; il ne se voit
  pas. Proposition :
  - semer devant la caméra, à 2 à 6 blocs, et ralentir les grains (0,3 à 0,6 bloc par tic) ;
  - doubler le débit, sans dépasser 24 grains par tic.

  Ces deux points ne demandent pas de choix. Le reste en demande un :
  - la particule : poussière de bloc teintée par le sol (sable au désert, neige en hiver), poudre colorée, ou les
    tourbillons `gust` ;
  - montrer un filet de poussière même quand le vent ne pousse pas (en selle, accroupi).

  Le réglage Particules du joueur réduit ou supprime ces grains.

### À vérifier en jeu (troisième passe)

- La poussée avec le correctif, à pied et à cheval, en bateau, au moment de monter et de descendre.
- Le HUD par tempête, en été et en hiver : médaillon, carte Saison, carnet, son.
- `/survie meteo` à cheval, à la sortie du mode spectateur et à la réapparition.

## Quatrième passe : poussière teintée, tempête dans le ressenti, filet annonciateur (17/12/2026)

Demandes de Kolann : « Oui, code les deux » (poussière teintée par le sol, tempête dans le froid ressenti), puis « Oui
un filet annonciateur de tempête ».

### Ce qui change

- **Poussière teintée** : le client lit la couleur de carte du bloc sous le joueur (une colonne par seconde, en cache) et
  teint des traînées (`minecraft:trail`) qui filent dans le sens du vent. Sur l'herbe et les plantes, c'est la terre qui
  vole ; l'eau, la laine, le feu, la glace, les métaux et les bétons de couleur donnent une poussière grise. Les grains
  naissent devant le joueur et traversent son champ de vision : de 16 à 32 tous les deux tics tant que le vent pousse,
  48 dans la bouffée qui annonce une rafale.
- **Filet annonciateur** : quand le vent d'une tempête monte de 30 à 90 km/h au lieu, le serveur envoie un filet de 0 à
  1 (`VentJoueur::filet`, `vent::filet`) ; le client sème de 1 à 6 grains teintés tous les 4 tics, à pied et à
  découvert seulement (mêmes règles que la poussée). Par vent ordinaire, sans tempête, aucun filet ; à 90 km/h, la
  poussière de la poussée prend le relais.
- **Tempête dans le ressenti** : le vent du ressenti est le plus fort du vent du jour et de la tempête au lieu
  (`vent::vent_ressenti`), à découvert et dans le monde principal seulement. La formule du refroidissement éolien
  plafonne déjà à 90 km/h. La forêt dense (vent de tempête nul), un toit et le couvert des arbres (ciel caché) la
  coupent. Le HUD et la carte Température disent « Tempête 182 km/h » au-dessus de 90 km/h ; le message d'arrivée de la
  tempête dit qu'elle glace par temps froid, sauf sous un toit ou sous les arbres.

### Essai en jeu (instance d'essai, monde essai-lot-a1, hors écran, son à 0)

Trois défauts trouvés et corrigés pendant l'essai :

| Défaut vu en jeu | Correction |
|---|---|
| Grains de couleurs pastel au hasard, quel que soit le sol | La teinte n'était jamais relue (écart calculé depuis `i64::MIN` en `wrapping_sub`) ; `teinte_a_jour` sur `Option<i64>`, test `la_teinte_du_sol_se_relit_chaque_seconde`. |
| Couleur mal passée à la traînée | `vent::rgb` rend un `0xRRGGBB` entier, alpha retiré, tests. |
| Grains semés autour du joueur, peu visibles | Ils naissent devant le regard (`regard`, lacet du joueur). |

Relevés après correction :

- Poussière jaune sable au désert, brune sur la terre, claire sur la neige (captures `poussiere-sable.png`,
  `poussiere-terre.png`, `poussiere-neige.png`).
- Filet : aucun sans tempête, quelques grains à 40 km/h, davantage à 60 et 80 km/h, aucun sous le toit (captures
  `filet-sans-tempete.png`, `filet-40.png`, `filet-60.png`, `filet-80.png`, `filet-sous-le-toit.png`).
- Ressenti en hiver, tempête forcée à 150 km/h (182 km/h sur place) : sans tempête, air −30 °C, ressenti −45 °C ; en
  tempête à découvert, air −26 °C, ressenti −47 °C, le corps passe en hypothermie ; sous le toit, ressenti −26 °C, égal
  à l'air.

Limite connue : sur la neige, les grains restent clairs et pastel, le jeu variant lui-même chaque canal de ±12 % ; ils
se voient sur le ciel et les bords, peu sur le sol blanc.

Traces laissées dans le monde d'essai : du sable tombé sous la plateforme et l'inventaire du joueur d'essai vidé par
erreur (`clear`).

### Revues adverses

Trois relecteurs indépendants ont reçu le diff, pas les conclusions de l'auteur. Quatrième passe
commitée en `53e630a`.

#### Fonctionnel et factorisation

| Constat | Suite |
|---|---|
| F1 Sous un arbre isolé ou un auvent, la carte donne « tempête 182 km/h » comme cause du froid alors que le ressenti n'en compte rien | Corrigé : la tempête n'entre dans `e.vent` qu'à ciel visible (`vent_ressenti`). Sous le couvert, la carte peut encore citer le vent du jour : défaut antérieur à ce lot, laissé. |
| F2 `envoyer_calendrier` écrit le vent du jour sans la tempête | Écarté : ce chemin ne sert que modules du corps coupés ou spectateur en échec, sans ressenti ; le médaillon prend le plus fort avec le vent reçu (`vent_vu`). Commentaire de `vent_vu` corrigé. |
| F3 La tempête changeait aussi le modèle thermique des pièces et le séchage | Corrigé : ils gardent le vent du jour (`vents_du_lieu` rend les deux) ; la demande ne portait que sur le ressenti. |
| F4 La tempête refroidissait hors du monde principal | Corrigé avec C1. |
| F5 Liste des couleurs de végétation écrite deux fois | Corrigé : `vent::est_vegetation`. |
| F6 Formatage du vent écrit deux fois dans le HUD | Corrigé : `le_vent`. |
| F7 Tests manquants | Ajoutés : `la_tempete_glace_a_decouvert_dans_le_monde_principal_seulement`, `la_tempete_ne_souffle_ni_sous_terre_ni_vent_coupe`. Le choix de la colonne végétale de `teinte_ici` reste lu par l'hôte ; sa règle est testée par `est_vegetation`. |

#### Ergonomie

| Constat | Suite |
|---|---|
| E1 « Tempête 90 km/h » un jour sans tempête (vent du jour à 90 en altitude) | Corrigé : « tempête » au-dessus de 90 km/h seulement, test. |
| E2 Le texte promet l'abri d'un mur, mais la tempête glace derrière un mur | Corrigé dans le texte : « sauf sous un toit ou sous les arbres ». Le mur coupe la poussée, pas le froid. |
| E3 La bouffée d'une rafale pouvait être plus petite que le flot continu | Corrigé : flot plafonné à 32 grains, bouffée à 48. |
| E4 Poussière dense au milieu de l'écran | Vérifié en jeu : la vue reste dégagée (captures). Le réglage Particules du jeu n'a pas été vérifié avec `add_particle`. |
| E5 Neige : grains blancs sur fond blanc | Corrigé en partie : une teinte très claire ne s'éclaircit plus. Limite restante notée plus haut. |
| E6 Teintes étonnantes (rouge sur le feu, mauve sur la glace, laine de couleur) | Corrigé : ces couleurs donnent la poussière grise ; les terres cuites des badlands restent. |
| E7 « tempête » seul est ambigu en français (« baromètre : tempête ») | Écarté : place comptée dans le médaillon ; les km/h au-dessus de 90 lèvent l'ambiguïté, et le baromètre est dans un autre panneau. |

#### Cybersécurité et robustesse

| Constat | Suite |
|---|---|
| C1 La tempête du monde principal (ou celle d'un opérateur) glaçait les joueurs de l'End | Corrigé : `vents_du_lieu` ne compte la tempête que dans le monde principal, test. |

Vérifié sans constat : index et conversions bornés, NaN, verrous (récupérés s'ils sont empoisonnés), coût par tic,
données réseau (le client ne lit que sa propre pièce jointe ; le filet est borné de 0 à 1 au décodage), état client
remis à zéro à la déconnexion.

### Contrôles

- `cargo test --lib` : 566 réussis, 0 échec.
- `cargo clippy --all-targets` : le seul avertissement connu (`ecran_titre.rs`).

## Vent brûlant au-delà de 37 °C (17/12/2026)

Demande de Kolann : « une tempête avec une température au-delà de 37° réchauffe au lieu de refroidir ».

### Ce qui change

- `climat::effet_du_vent` est la seule règle du vent dans le ressenti :
  - sous 15 °C, le refroidissement éolien, comme avant ;
  - de 15 à 37 °C, rien ;
  - au-delà de 37 °C (`PEAU`), `vent_brulant` : un vent plus chaud que la peau réchauffe.
- Calcul de `vent_brulant` : la moitié de l'écart à 37 °C à 90 km/h, en racine du vent. Le vent est plafonné à 90 km/h et l'écart à 30 °C, soit +4 °C à 45 °C dans une tempête et +15 °C au plus. Pas de saut à 37 °C.
- La règle vaut pour tout vent, tempête ou vent du jour : le ressenti ne les distingue pas.
- Le vent ne compte qu'à découvert, ciel visible, dans le monde principal. Ailleurs, le serveur envoie un vent du ressenti nul, pour que le HUD suive la même règle que le ressenti.
- HUD :
  - le vent est cité comme cause dès que son effet dépasse 1 °C, en froid comme en chaud ;
  - quand il réchauffe, son glyphe et la ligne du médaillon sont en braise ;
  - l'explication du ressenti dit « vent brûlant +4 ».
- Le message d'arrivée de la tempête dit : « Sous le ciel ouvert, elle vous refroidit par temps froid ; quand l'air dépasse 37 °C, elle vous réchauffe au contraire. Un toit ou des arbres au-dessus de vous l'en empêchent. »

Le calibrage (+4 °C à 45 °C dans une tempête) est un choix de l'auteur du code, à confirmer par Kolann. Pas d'essai en jeu.

### Revues adverses

#### Fonctionnel et factorisation

| Constat | Suite |
|---|---|
| B-F1 Sous les arbres, le HUD cite le vent que le ressenti ne compte pas (défaut ancien, étendu au chaud) | Corrigé : `vent::vent_ressenti` rend 0 hors ciel visible et hors monde principal, test. |
| B-F2 Noms et commentaires « cause du froid » périmés | Corrigé : `vent_qui_compte`, commentaires de `places.rs` et des tests. |
| B-F3 Tests manquants | Ajoutés : causes à 45 °C et à 38 °C, carte d'une tempête brûlante, « vent brûlant +4 », non-régression du froid sur une grille de températures et de vents. Le total lourdeur + vent + soleil n'a pas de test : les trois postes sont indépendants et testés chacun. |
| B-F4 « Au-delà de 37 °C elle vous brûle » alors que rien ne s'affiche avant 39 °C environ | Corrigé avec B-E3. |
| B-F5 Plafond de l'écart à 30 °C non documenté | Corrigé dans la doc de `vent_brulant`. |

#### Ergonomie

| Constat | Suite |
|---|---|
| B-E1 Le glyphe et la ligne du vent restent bleu givre quand il réchauffe | Corrigé : `Cause::VentBrulant`, glyphe `VENT_BRULANT` en braise, ligne du médaillon en braise claire. |
| B-E2 Le HUD cite le vent sous les arbres | Corrigé avec B-F1. |
| B-E3 « Vous brûle » promet des dégâts ; « 37 °C » ne dit pas de quoi ; l'abri semble couvrir le mur | Corrigé : texte repris d'après la proposition (« quand l'air dépasse 37 °C, elle vous réchauffe »). Le mur est rattaché à la poussée (« vous en abrite »). |
| B-E4 « vent +4 » surprend | Corrigé : clé `ressenti_vent_chaud` (« vent brûlant +4 »). |
| B-E5 Noms périmés | Corrigé avec B-F2. |

#### Cybersécurité et robustesse

| Constat | Suite |
|---|---|
| B-C1 Le ressenti écrit pouvait dépasser la borne de relecture (120 °C, Nether réglé chaud) | Corrigé : `t_res` borné à [−80, 120] avant l'écriture. |
| B-C2 Brûlure possible sur le toit du Nether si le ciel y est visible | Corrigé : le vent du ressenti est nul hors du monde principal. |
| B-C3 Le HUD et le ressenti divergent sous les arbres | Corrigé avec B-F1. |

Vérifié sans constat : NaN et infini, valeurs reçues bornées au décodage, effet sur le corps borné (+1,5 °C de cible au plus), commande d'opérateur bornée à 200 km/h.

### Contrôles

- `cargo test --lib` : 567 réussis, 0 échec.
- `cargo clippy --all-targets` : le seul avertissement connu (`ecran_titre.rs`).

### Recalibrage demandé par Kolann (17/12/2026)

Kolann : « fait de 0 à +20° en fonction de delta T(37) et de la force du vent de 90 à 200 km/h ; le début de la tempête
étant 90 et le maximum est de 200 km/h ».

- `vent_brulant` vaut 20 °C × part de l'écart × part du vent :
  - part de l'écart : (air − 37) / 20, plafonnée à 1 ;
  - part du vent : (vent − 90) / 110, plafonnée à 1 ;
  - aucune brûlure sous 90 km/h : le vent du jour ne brûle pas.
- Exemples : à 45 °C, +4 °C à 145 km/h et +8 °C à 200 km/h ; +20 °C à 57 °C et 200 km/h.
- L'écart de 20 °C qui donne la brûlure entière (air à 57 °C) : proposé par l'auteur du code, confirmé par Kolann le 17/12/2026 (« Oui, garde-le »).
- Le refroidissement par temps froid ne change pas.
- Effet sur le corps : +20 °C de ressenti donnent environ +2 °C de cible, au lieu de +1,5 °C, toujours borné.
- Le message d'arrivée de la tempête ajoute « d'autant plus qu'elle souffle fort ».
- Tests mis à jour : 567 réussis ; clippy, le seul avertissement connu.

## Tempête qui pousse plus fort et qui blesse (17/12/2026)

Demandes de Kolann en jeu, mot pour mot : « ça ne pousse pas assez », « a 200km/h marcher dois compensé à peine la
marche », « entre 150 et 200 il faudrai prendre des dégat », puis « entre 150 et 200 les joueurs doivent se cacher ».
Commité en `0adc083` (vent brûlant et tempête qui pousse plus fort et qui blesse réunis dans un seul commit, les deux
partageant `textes.rs` et ses tests ; la quatrième passe précédente est `53e630a`). Les trois relecteurs
ont reçu le code, pas la conclusion de l'auteur.

Règle codée :

- **Poussée** : `ACCELERATION` passe de 0,016 à 0,045 (0,034 avant l'essai en jeu) et `VITESSE_DU_VENT` de 0,065 à 0,0375. À 200 km/h en
  difficulté modérée, la marche face au vent avance encore d'environ 0,3 m/s ; immobile, le joueur dérive d'environ
  2 m/s. `ACCELERATION_MAX` (0,092, un peu moins que l'élan de la marche) borne les rafales : debout ou accroupi, au
  sol, on avance toujours un peu.
- **Dégâts** (`vent::degats_par_seconde`, `jeu::vent::blesser`) : rien sous 150 km/h de vent de tempête au lieu ; un
  demi-cœur toutes les 4 s à 150 km/h, un cœur toutes les 2 s à 200 km/h (la vie entière en 80 s puis 20 s, sans
  armure, en modérée). À découvert seulement, même règle que la poussée (`vent::a_decouvert`, désormais partagée par
  le client et le serveur) ; à pied, monté ou en bateau ; ni créatif, ni spectateur, ni endormi. Accroupi, moitié ;
  l'armure réduit (type `realistic_survival:tempete`, hors `bypasses_armor`) ; la difficulté du mod s'applique, et
  l'accessible ne tue pas.
- **Avis** : dès le danger, avant le premier coup, « Tempête dangereuse… » (la première fois dans la discussion,
  ensuite au-dessus de la barre d'objets toutes les 10 s). `/survie meteo`, la présentation de la tempête, la
  prévision du jour, la carte du HUD (« tempête 182 km/h, dangereuse ») et le retour de `/survie tempete` le disent.
  Mort : « a succombé à la tempête ».

### Constats

| Constat | Gravité | Suite |
|---|---|---|
| F1 La cadence des dégâts ne suit plus la règle d'abord annoncée | majeure | Écarté : durcie à la demande « doivent se cacher », annoncée à Kolann |
| F2 Accroupi, on ne peut plus avancer face au vent | majeure | Corrigé : `PART_ACCROUPI` 0,25 et `ACCELERATION_MAX`, test |
| F3 Les rafales font reculer la marche, même en courant | majeure | Corrigé : `ACCELERATION_MAX` ; test à force 4, debout, accroupi, en courant |
| F4 Sur la glace, on recule dès 90 km/h | mineure | Écarté : voulu, la glace n'offre pas de prise ; dit dans le commentaire |
| F5 Modèle des tests : élan 0,098, pas 0,1 | mineure | Corrigé |
| F6 Une seconde à l'abri vide la réserve | mineure | Corrigé : elle baisse de 0,25 par seconde à l'abri ; test |
| F7 Un joueur mort est encore prévenu | mineure | Corrigé : sortie avant tout compte |
| F8 En selle, le mur de deux blocs ne protège plus ; en bateau, jamais de dégâts | mineure | Corrigé : hauteur de la monture ; l'eau au niveau des pieds ne couvre pas ; test. À voir en jeu |
| F9 Une seconde de dégâts en double à l'arrivée | mineure | Corrigé : un compte par seconde au plus |
| F10 Le vent brûlant est mêlé au patch | mineure | Accepté à la publication (`0adc083`, « Vent brûlant et tempête v2 ») : les deux lots partagent `textes.rs` et ses tests et ont été réunis en un seul commit. |
| F11 La présentation ne parle pas des dégâts | mineure | Corrigé avec E2 à E4 |
| F12, C6 Un cap NaN lit la colonne (0, 0) | mineure | Corrigé : aucune colonne, donc à l'abri ; test |
| E1 « Derrière un mur » trop vague | moyenne | Corrigé : « un mur de deux blocs au vent », arbres, accroupi |
| E2 `vent_presente` ne dit pas les dégâts | moyenne | Corrigé |
| E3 `/survie meteo` et la prévision ne préviennent pas | moyenne | Corrigé : `vent_ici_blesse`, phrase dans la prévision |
| E4 Monté, « il ne vous pousse pas » rassure à tort | moyenne | Corrigé : `vent_ici_blesse` dit « même monté ou embarqué » |
| E5 « trop faible (réglage du serveur) » alors qu'elle blesse | moyenne | Corrigé : au-delà de 150 km/h, `vent_ici_blesse` passe avant |
| E6 `/survie meteo` juge l'abri sur le toit seul | basse | Écarté pour ce lot : antérieur ; à reprendre avec la même règle |
| E7 L'avis toutes les 10 s masque les autres ; le premier écrase `vent_forcit` | basse | En partie : le premier va dans la discussion ; la cadence de 10 s reste, voulue pour « se cacher » |
| E8 La carte du HUD ne dit pas le danger | basse | Corrigé : « dangereuse » dès 150 km/h ; test |
| E9 « Emporté » ne colle pas aux coups | basse | Corrigé : « a succombé à la tempête » |
| C1 Le repli « generic » ne se déclenche jamais | moyenne | Corrigé : `serveur::degats` rend vrai seulement si le coup passe (vaut aussi pour l'asphyxie) |
| C2 Un coup refusé consomme le point | faible | Écarté : en faveur du joueur |
| C3 Un opérateur entretient une tempête qui blesse | faible | En partie : le retour de la commande dit qu'elle blesse ; la commande reste aux opérateurs et au journal |
| C4 L'armure s'use à chaque coup | faible | Écarté : voulu, comme sous la grêle d'un combat |
| C5 Un joueur endormi dehors est réveillé | faible | Corrigé : endormi, ni blessé |
| C7 `vent_ressenti` rend 0 à l'abri | info | Écarté : lot du vent brûlant, voulu |
| C8 Pas de triche par la poussée | info | Rien à faire |

Tests : 570 réussis ; clippy, le seul avertissement connu.

### Essai en jeu (17/12, instance d'essai, épingle 11cd443)

- Tempête forcée à 200 km/h, sommet enneigé : 1 point de dégât par seconde à découvert, avis « Tempête dangereuse »
  avant le premier coup, mort « GuideSuprem a succombé à la tempête. ». Bien nourri, la régénération rapide du jeu
  (saturation) compense les coups pendant les premières secondes ; la tempête l'emporte une fois la saturation
  épuisée.
- Sous un toit de planches : ni dégât ni poussée. Immobile à découvert : dérive d'environ 1,9 m/s.
- Face au vent, avec `ACCELERATION` à 0,034 : 0,5 à 2 m/s selon les rafales, 1,1 m/s en moyenne, trop pour « à
  peine ». Avec 0,045 : 0,2 à 0,3 m/s, 1,3 m/s dans un creux entre deux rafales.
- Non vu en jeu : la cadence accroupie (une mesure à 40 tics, à refaire), le cavalier et le bateau.

## Contre-revue Q143 et correctifs (17/12/2026)

Relecture croisée indépendante sur `53e630a` et `0adc083` ; un commit par constat corrigé :

| Constat | Gravité | Sort | Commit |
|---|---|---|---|
| V-M1 Repli `minecraft:generic` (qui perce l'armure) déclenché à tort sur `hurt == Some(false)` (i-frames, Résistance V, protection d'un autre mod) | majeure | Corrigé : `serveur::type_degats_existe` vérifie le registre `minecraft:damage_type` avant tout repli (`a242ef4`, aligné dans `src/jeu/air.rs` avec `minecraft:drown`) ; le repli `minecraft:fly_into_wall` (en fait dans `bypasses_armor`) est remplacé par `minecraft:cactus` (hors `bypasses_armor`, dans `no_knockback` et `bypasses_shield`, même profil que `tempete`) en `ed8b4e3`. | `a242ef4`, `ed8b4e3` |
| V-M2 Compte rendu : mentions « Non commité » périmées et contradiction `F10` | majeure | Corrigé : commits `27ff050`, `53e630a` (4e passe) et `0adc083` (vent brûlant + tempête v2) cités exactement, mentions « non commité » purgées et tableau de contre-revue ajouté. | `79a2f83`, `61c31fb` |
| V-m1 Dégâts de tempête non différés pendant la grâce de reconnexion (`en_arrivee`) | mineure | Corrigé : sortie anticipée sur `serveur::en_arrivee(uuid)` dans `jeu::vent::blesser`. | `060eb80` |
| V-m2 `/survie meteo` n'annonçait pas les dégâts sur une tempête en cours, forcée ou à l'abri | mineure | Corrigé : `vent_tempete_en_cours`, `vent_tempete_forcee` et `vent_ici_blesse_abri` ajoutés via `outils/contenu.py` et utilisés dans `ligne_meteo`. | `3e2576f` |
| V-m3 Glyphe `VENT` (bleu) au lieu de `VENT_BRULANT` (braise) dans `page_saison`, et `VENT_BRULANT` absent des tests de `glyphes.rs` | mineure | Corrigé : `page_saison` sélectionne `VENT_BRULANT` quand `places::vent_brule(e)` est vrai ; `VENT_BRULANT` ajouté à `tous()` et aux tests de dimensions. | `919aa2e` |
| V-m4 Additions non saturantes `pieds + 1` / `pieds + 2` dans `domaine::vent::a_decouvert` | mineure | Corrigé : `saturating_add(1)` et `saturating_add(2)`. | `83a5f0d` |
