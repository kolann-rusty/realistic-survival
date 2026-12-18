# Revue adverse de la V1 — 13/12/2026

Trois relecteurs indépendants ont lu le code du mod (pas la conclusion de l'auteur), selon la règle des
trois revues de `CLAUDE.md` :

- **factorisation et fonctionnel** : 20 constats (F1 à F20) ;
- **ergonomie logicielle** : 15 constats (E1 à E15) ;
- **cybersécurité** : 13 constats (S1 à S13).

Aucun n'était bloquant. Ce compte rendu dit, pour chaque constat, le fichier où il est corrigé ou la
raison de l'écarter ou de le reporter. Il n'annonce rien que le code n'a pas.

**Pas de commit par constat** : le dossier du mod n'est pas un dépôt Git. Le compte rendu cite donc les
fichiers, pas des commits. Il faudra un dépôt avant toute publication.

**Vérifié après corrections** :

- `cargo test --lib` : 71 tests passent ;
- `cargo clippy` : 4 remarques de style, aucun défaut ;
- paquet construit et version du jeu reconstruite avec les cinq mods natifs (`native-11cd443-d59c71db6824`) ;
- essai en jeu par le MCP du lanceur : commandes, bornes, refus, effets, HUD et barre d'action.

Ce que l'essai n'a pas couvert : la pousse des cultures, le stress des bêtes, l'abri sous verrière, le
minage et la déconnexion. Ces corrections ne sont vérifiées que par la compilation et la relecture.

## Factorisation et fonctionnel

| # | Constat | Suite |
|---|---------|-------|
| F1 | Les sources de chaleur s'additionnent sans plafond (lac de lave mortel en 30 s) | **corrigé** : une seule contribution par type de source, somme bornée de -15 à +30 °C (`domaine/climat.rs`, test `un_lac_de_lave_chauffe_sans_tuer`) |
| F2 | Sous une verrière, `can_see_sky` est vrai : une serre n'est jamais un abri | **corrigé** : une case passable n'est « ciel » que si la colonne au-dessus ne rencontre aucune paroi sur 32 blocs (`jeu/lecture.rs`, `LecteurMonde::cellule`) ; pas de test unitaire, le noyau `abri` n'a pas changé |
| F3 | Sans climat en cache, une culture prend celui de la plaine | **corrigé** : le climat est relevé sur 3 × 3 chunks autour de chaque joueur toutes les 5 s (`lecture::retenir_climat_autour`) ; sans climat connu, la culture rend `Default` (`serveur::environnement_culture` rend une `Option`). Risque R13 |
| F4 | Canne à sucre et cactus ont un `age` : une canne gelée meurt et fait tomber la tige | **corrigé** : liste « sans stade » (canne, cactus, bambou, varech, lianes) ; recul et mort deviennent un simple arrêt (`jeu/cultures.rs`, `sans_stade`) |
| F5 | `tick_bete` clone les réglages avant le test de période | **corrigé** : la période se teste d'abord sur `etat::game_time()` (atomique, sans verrou) ; les réglages sont partagés par `Arc` (`jeu/serveur.rs`, `jeu/etat.rs`) |
| F6 | Givre et sprint interdit restent figés après un retour anticipé | **corrigé** : remis à zéro au début de chaque `tick_joueur` (`jeu/serveur.rs`) |
| F7 | La règle « graisses basses → frissons » écrite trois fois, de deux façons | **corrigé** : une seule fonction `EtatJoueur::etat_corps`, appelée par le serveur, la commande et le HUD (`jeu/etat.rs`) |
| F8 | Saisons coupées : décalage fixe de -1 °C au lieu de « fin de printemps » ; fourrage d'hiver exigé sans saisons | **corrigé** : `saisons::date_effective` rend une fin de printemps fixe quand le module est coupé ; climat, bêtes, naissances et client passent par elle |
| F9 | R9 et R10 reposent sur une lecture fausse de l'API (bonus de biome perdu, minage jamais compté) | **corrigé** : `TriState::True` avec la probabilité v − 1 (`jeu/cultures.rs`) ; `player_destroyed_block` pose le minage (`lib.rs`, `serveur::a_mine`) ; R9 et R10 réécrits dans `ARCHITECTURE.md` |
| F10 | Étable et litière codées « absentes » : pas de reproduction en hiver | **reporté** : demande la détection d'abri autour des bêtes, échantillonnée par zone ; risque R12 |
| F11 | Régénération jamais modulée (soif, hypothermie, « bien nourri ») | **reporté** : il faut choisir le hook de soin et l'éprouver en jeu ; risque R15 |
| F12 | Les sources sont comptées à travers les murs | **corrigé** : les blocs pleins entre la source et le joueur sont comptés (jusqu'à 3) et divisent l'apport (÷2 derrière un mur) ; un feu derrière un mur ne sèche plus (`jeu/lecture.rs`, `blocs_entre` ; `domaine/climat.rs`) |
| F13 | NaN ou infini lus d'une sauvegarde : corps en « mort de chaud » à vie | **corrigé** : toute valeur non finie est rejetée au décodage, chaque nombre est borné (`chaleur_interne` ±5) ; test `une_sauvegarde_retouchee_reste_dans_les_bornes` (`jeu/etat.rs`) |
| F14 | « L'erreur s'écrit une fois » : faux, une ligne par seconde | **corrigé** : une ligne par type de pièce jointe pour toute la partie (`serveur::journal_une_fois`) |
| F15 | Mémoire jamais purgée, climat recalculé chaque seconde, nom de bloc cloné à chaque lecture | **corrigé** : purge à la déconnexion (`player_logged_out` → `etat::oublier`) ; climat relu du cache entre deux recherches ; `InfoBloc::nom` en `Arc<str>` |
| F16 | Code mort : `conservation`, `ponte`, `lait`, `facteur_pluie`, `delta_saison_ici`… | **reporté** : la conservation (décision 9) demande les objets et blocs du catalogue §11 ; le code reste pour le lot de contenu (risque R4) |
| F17 | Environnement de culture recopié avec d'autres règles ; `nom_dimension` refait `key()` ; accès directs à `JOUEUR` | **en partie** : `nom_dimension` passe par `Dimension::key()` ; la commande lit par `serveur::lire`. La construction de l'environnement de culture reste à part, car le hook de culture n'a pas accès aux mêmes lectures (`LevelRandomHost`) |
| F18 | Entrées « sans ciel » jamais purgées ; culture morte en buisson mort qui saute | **en partie** : entrée effacée quand le bloc est cassé (`cultures::oublier`), 1 024 entrées au plus par chunk. Le bloc « culture morte » du mod attend le lot de contenu |
| F19 | Chaleur en dégâts de feu (la résistance au feu protège) ; toute potion compte comme de l'eau brute | **en partie** : chaleur en `minecraft:generic`, soif en `minecraft:dry_out`. La lecture du contenu de la potion est reportée |
| F20 | Tests qui manquent | **en partie** : ajoutés pour le plafond des sources, l'atténuation par les murs, l'ordre des seuils, les bornes des réglages, les accents, la sauvegarde retouchée et la mise en forme des nombres. Restent sans test : verrière, verdict de la canne à sucre, dégâts en difficulté accessible, remise à zéro du givre, `heure_apparente` près de minuit |

## Ergonomie logicielle

| # | Constat | Suite |
|---|---------|-------|
| E1 | La commande annonce la valeur demandée, pas la valeur appliquée | **corrigé** et vu en jeu : « Soif fixée à 20 sur 20 (demandé : 50 ; la soif va de 0 à 20). » (`jeu/commandes.rs`) |
| E2 | Les commandes d'opérateur se taisent quand elles échouent | **corrigé** : un message pour la console, l'argument absent et l'état non chargé ; plus de « fixée » si l'écriture échoue |
| E3 | « fin de été » sur le HUD | **corrigé** et vu en jeu : `Saison::complement`, `Date::libelle` (« fin de l'automne ») |
| E4 | Le joueur ne sait pas pourquoi il ralentit ou perd des cœurs | **corrigé** et vu en jeu : un message dans la barre d'action, au seul changement d'état, le plus grave d'abord (`serveur::avertissement`) |
| E5 | Types de dégâts trompeurs | **en partie** : chaleur en `generic`, soif en `dry_out`. Des types de dégâts du mod demandent du contenu de registre ; risque R16 |
| E6 | Icônes d'effet qui clignotent sans arrêt | **corrigé** : icône cachée (`show_icon` faux) ; le HUD et la barre d'action disent la cause |
| E7 | Le HUD couvre la barre de vie sur une fenêtre étroite | **corrigé** et vu en jeu : quand le bloc atteindrait les cœurs, il passe en haut à gauche. La largeur est estimée (6 px par caractère : l'API ne mesure pas le texte côté mod). Non fait : masquer le HUD sous F3 et les menus, changer de couche |
| E8 | L'état n'est dit que par la couleur | **corrigé** et vu en jeu : « Corps 34,0 °C · hypothermie » ; « Soif » devient « Déshydraté » à 6 ou moins. Le marqueur de forme (▲ ▼) n'est pas ajouté : l'état écrit suffit |
| E9 | « modérée » refusé dans les réglages | **corrigé** : accents et majuscules acceptés, apostrophes simples aussi ; test `la_difficulte_accepte_les_accents_et_les_majuscules` |
| E10 | Fichier de réglages incompréhensible | **corrigé** : chaque module et chaque valeur commentés, avec unité et bornes (`TEXTE_PAR_DEFAUT`) |
| E11 | Messages de refus illisibles, seulement dans la console | **en partie** : trois messages distincts (hors bornes avec les bornes, clé hors section, section inconnue). Le résumé aux opérateurs connectés n'est pas fait : le chargement des réglages n'a pas d'accès aux joueurs |
| E12 | Réglages incohérents acceptés | **corrigé** : ordre des seuils et zone de confort vérifiés après lecture, défauts gardés sinon ; nombre de jours entier exigé ; test `des_seuils_dans_le_desordre_reviennent_aux_defauts` |
| E13 | Point décimal anglais, arrondis et mots différents entre commande et HUD | **corrigé** : `jeu/format.rs` (virgule, corps au dixième, air à l'unité), « mouillé » partout, « à l'abri » au lieu de ⌂ |
| E14 | Chiffres sans sens (acclimatation, baromètre, « dépression », vague) | **corrigé** et vu en jeu : « habitué au froid (35 %) », « baromètre 9/15, variable », « pluie et vent », vague de froid ou de chaleur, « Nutrition (sur 100) » avec « (manque) ». La ligne HUD des manques n'est pas ajoutée : la barre d'action les dit |
| E15 | Jours comptés tantôt de 0, tantôt de 1 ; jour négatif accepté ; jargon | **corrigé** et vu en jeu : jours comptés de 1, « Le jour doit être 1 ou plus », « La météo change dans un instant » |

## Cybersécurité

| # | Constat | Suite |
|---|---------|-------|
| S1 | NaN en `Double` : `clamp` panique dans `boire`, le serveur s'arrête | **corrigé** : décodage qui rejette tout non-fini ; `boire` sans `clamp` (`domaine/hydratation.rs`) |
| S2 | L'état complet de chaque joueur est envoyé aux joueurs proches | **en partie** : `sources` retiré de l'état. L'API n'offre pas de synchronisation au seul porteur ; l'envoi par charge utile est reporté. Risque R14 |
| S3 | Entiers 64 bits lus sans bornes : débordement au calcul du jour | **corrigé** : jours bornés à ±10⁹, horodatages positifs, `saturating_add` / `saturating_sub` (`jeu/etat.rs`, `jeu/serveur.rs`, `jeu/cultures.rs`) |
| S4 | Décodage sans bornes de taille ni de valeur | **corrigé** : repas de 96 octets au plus, chaque nombre borné, 1 024 cultures au plus par chunk, positions bornées (`jeu/etat.rs`) |
| S5 | `jours_par_saison = 1e30` accepté | **corrigé** : 1 à 10 000, entier ; bornes sur toutes les valeurs ; test `une_annee_demesuree_est_refusee` |
| S6 | `[biomes]` sans plafond, réglages clonés partout, lignes refusées sans limite | **corrigé** : 512 biomes au plus, réglages partagés par `Arc`, 2 000 lignes lues au plus, lignes et clés tronquées dans les messages |
| S7 | Mémoire par joueur jamais purgée | **corrigé** : `player_logged_out` → `etat::oublier` |
| S8 | Entrées de culture qui gonflent le chunk et nuisent à une replantation | **en partie** : purge au bloc cassé, plafond par chunk. La purge par âge est reportée |
| S9 | Droits revérifiés seulement par l'hôte ; commandes muettes ; valeur non bornée affichée | **corrigé** : niveau revérifié sur chaque branche d'opérateur, refus dit en clair, valeur bornée affichée |
| S10 | `/survie saison fixer` sans trace | **corrigé** : journal avec la source (joueur par son UUID, console ou bloc de commande), l'ancien et le nouveau jour |
| S11 | Journal qui se remplit ; bloc de commande répétitif qui relance la météo à chaque tick | **corrigé** : erreurs écrites une fois par type ; `fixer` ne fait rien si le jour ne change pas (vu en jeu : « Le calendrier est déjà au jour 80. ») |
| S12 | Coûts que les joueurs peuvent faire monter (bêtes, caches vidés en entier) | **en partie** : période des bêtes testée d'abord ; `FOURRAGE` retire les entrées périmées avant de tout vider ; cache de climat porté à 100 000 colonnes et rempli de nouveau autour des joueurs. L'éviction LRU et le budget de bêtes par tick sont reportés |
| S13 | Capacité `registries` déclarée sans usage | **écarté** : `cargo horizon-mod build` refuse le paquet sans elle (« a content mod has capabilities = ["registries"] ») ; elle servira aussi au contenu du catalogue §11 |

## Reste à faire, par ordre d'utilité

1. Partie d'essai longue : cultures en serre et en cave, bêtes en hiver, minage, déconnexion.
2. Envoi de l'état au seul propriétaire (S2, R14).
3. Étable et litière (F10, R12), régénération (F11, R15).
4. Lot de contenu : types de dégâts, culture morte, conservation (F16, F18, E5).
5. Tests manquants de F20.
6. Dépôt Git du mod, pour passer à un commit par constat.
