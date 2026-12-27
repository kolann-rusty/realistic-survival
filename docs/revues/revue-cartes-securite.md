# Revue de sécurité du lot « cartes » : les corrections (27/12/2026)

La relecture portait sur la sécurité et la robustesse du serveur, du dernier commit de l'alpha.4 à `fa3088e` : 17 constats,
faits par lecture du code. Ce tableau dit, pour chacun, le commit qui le corrige ou la raison de l'écarter.

| Constat | Suite |
|---|---|
| S1 (bloquant) : interblocage du serveur au départ du colporteur | Pas traité ici : corrigé à part, avec les constats de fonctionnement. Les deux verrous tenus pendant un appel au jeu que ce constat signale au passage (`JOUEURS` pendant `liberer` dans `cartes_hiver.rs`, `FEUX` pendant `is_loaded` dans `cartes_ete.rs`) ne sont pas corrigés ici non plus |
| S2 (majeur) : la maison et les haltes envoyées aux autres joueurs | `756f237`. Les huit pièces d'un joueur envoyées au client ne partent plus qu'à lui : `ROUTE`, `VUE_CARTES`, `COLLECTION`, `HIVER_VOILE`, et d'avant le lot `JOUEUR`, `VENT`, `CONTENEUR`, `MUSIQUE`. Mêmes identifiants, mêmes formats : un état de l'alpha.4 se relit et devient privé à sa première lecture (essai `l_etat_d_un_joueur_ne_part_qu_a_lui`) |
| S3 : magnétite et boussole gratuites, sans fin | `41b601a`. Entre deux présages, un seul remplacement par saison, et seulement si la boussole n'est ni dans le sac ni dans le coffre de l'Ender (`retour::perte`). Ensuite un message, une fois par saison ; le présage suivant redonne ce qui manque. La commande d'opérateur n'est pas limitée |
| S4 : pillards et rats envoyés chez un autre joueur | `2eb77d2`. Ils ne visent que la maison d'un joueur dont le lit est à moins de 64 blocs de sa magnétite (`retour::y_habite`). La position du coffre forcé par les pillards ne va qu'à ce joueur ; celle du coffre visité par les rats, aux joueurs qui dorment là. Reste possible : dormir à moins de 64 blocs de chez sa victime |
| S5 : la file des écorces se bouche pour tous | `8013398`. Un coup de hache attend deux secondes, seize par joueur au plus (`cartes_ete::Ecorces`) |
| S6 : une minute d'immunité décidée par le client | `bfc93b5`. Le corps vit au bout de cinq secondes. Ce qui s'écrit pour le client est retenu en mémoire jusqu'à son signal, une minute au plus, puis part une fois ; écrit aussi au départ du joueur et à l'arrêt du serveur. La neige attend de même |
| S7 : une nuit simulée à chaque clic sur un lit | `330220b`. La réponse vaut une seconde et demie par joueur |
| S8 : le bûcher efface les bûches d'un autre | `740e32d`. Le tas ne compte que les bûches posées par celui qui l'allume, notées avec leur joueur dans `POSES`. La liste n'est pas figée au dressage : il peut ajouter les siennes, jamais celles d'un voisin ou d'un arbre |
| S9 : la patrouille ne vit qu'en mémoire | Pas traité ici : corrigé à part, avec les constats de fonctionnement |
| S10 : limites quotidiennes effacées par une reconnexion | `b7e76af`. Le jour de la dernière aube et du dernier mât est gardé avec le joueur (`Noir`) |
| S11 : feux de météorite illimités en mémoire | `46d0826`. Soixante-quatre feux suivis au plus, autant que la sauvegarde en relit ; au-delà, la pierre tombe sans flammes. Pas de purge à la fin de la carte : un feu oublié dans un chunk déchargé redeviendrait un feu ordinaire, ce que ce constat reproche |
| S12 : une louve toutes les cinq secondes | `47c56c4`. Une louve par joueur : la précédente s'en va quand une autre naît, sauf apprivoisée ou devant un autre joueur. Pas une seule pour le monde : deux joueurs dans deux taïgas se la prendraient |
| S13 : des araignées sans fin au rang III | `577094d`. La souche brûlée, le brasier s'oublie |
| S14 : la note d'un sac dont la pose est refusée | `1db8859`. Au tic du niveau, une note sans sac en place se retire |
| S15 : état d'une version plus récente perdu | `6e82d1e`. `RETOUR`, `HIVER_JOUEUR`, `HIVER_BETE`, `PRINTEMPS_JOUEUR`, `PRINTEMPS_MONDE`, `ETE_JOUEUR`, `ETE_MONDE`, `ETE_BETE`, `POSES` et `NOIR` le gardent tel quel (`etat::Garde`, essai `un_etat_plus_recent_se_garde_tel_quel`). Les vues envoyées au client, que le serveur recalcule, n'en ont pas besoin ; les états d'avant le lot n'ont pas changé |
| S16 : dates d'une sauvegarde non bornées | `f64ae01`. Les dates et les tics des pièces du lot se bornent à la lecture ; les deux soustractions citées sont protégées. Les pièces d'avant le lot (bêtes, plats, sol) ne sont pas touchées |
| S17 : une seule relique par monde pour une épreuve du corps | `a1d4e8b`. Elle sort une fois par joueur (`SuiviJoueur::reliques`) ; un coffre rempli sans joueur n'en donne pas |

## Vérifié et pas vérifié

`cargo test` (877 essais réussis, 5 ignorés) et `cargo horizon-mod check` passent. Rien n'a été essayé en jeu. À vérifier :

| Geste | Résultat attendu |
|---|---|
| Ouvrir un monde de l'alpha.4, puis un monde neuf | HUD, carnet, vent, musique et température des coffres s'affichent : le client reçoit toujours ses propres pièces |
| Deux joueurs côte à côte | Chacun lit son HUD et ses cartes ; ni l'un ni l'autre ne reçoit ceux de l'autre |
| Se connecter à un monde lourd | Pas de coupure « Backpressure » ; le HUD paraît peu après la fin du chargement, avec un corps qui a déjà vécu |
| Quitter pendant le chargement, revenir | L'état du corps est celui du départ |
| Recevoir le paquet d'un présage, le mettre dans un coffre, attendre six minutes, recommencer | Un seul nouveau paquet, puis le message |
| 64 bûches posées à la main contre une cabane d'un autre joueur, briquet | Le tas ne compte que les siennes ; au matin, la cabane est entière |
| Poser un sac de couchage, le reprendre | Un seul sac : le tic du niveau voit bien le sac posé |
| Deux joueurs dans la même épave pour « Les mauvais rêves » | Chacun trouve son cœur de la mer, le second dans un autre coffre ou un coffre marqué |
