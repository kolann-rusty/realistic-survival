# Revue du correctif « calendrier envoyé au spectateur » (15/12/2026)

## Le défaut

Kolann a demandé que le mod teinte la végétation selon la saison. La teinte était déjà codée (`client::couleurs_biome`, `ambiance::vegetation`, cahier §7.3), mais les captures des saisons, faites en mode spectateur, montraient quatre fois la même herbe.

Cause, trouvée avec une trace temporaire, retirée depuis : `serveur::tick_joueur` sort tôt pour un spectateur, ou quand les trois modules du corps sont coupés. Or c'est ce calcul qui envoie le jour au client. Le client gardait donc son dernier jour, et ne repeignait jamais le terrain.

Correctif : `serveur::envoyer_calendrier`, appelé dans ces deux sorties, et `serveur::caler_calendrier`, qui écrit le jour, le ciel, le vent et la vague. Le chemin normal passe par la même fonction.

Pas de dépôt Git : pas de commit à citer, chaque correctif est nommé par sa fonction.

## Factorisation et fonctionnel

| Constat | Suite |
|---|---|
| F1 (majeur) : seuls le jour et le ciel étaient envoyés ; le vent, la vague, la famille de climat et « sous terre » restaient figés | Corrigé en partie : `caler_calendrier` envoie aussi le vent et la vague. La famille et « sous terre » gardent leur dernière valeur, ce que dit la doc de `envoyer_calendrier` : il faudrait relire l'environnement, que ce chemin évite exprès. Effet restant : un spectateur qui passe au Nether garde le brouillard de l'Overworld. |
| F2 : la mise à jour du calendrier était écrite deux fois | Corrigé : `caler_calendrier`, appelée par les deux chemins. |
| F3 : `monde()` et `date_et_meteo` sont lus sur les deux chemins | Écarté : les chemins s'excluent, la lecture est faite une fois par seconde. |
| F4 : les sorties « pas de niveau, pas de position » n'envoient pas le calendrier | Écarté : ces sorties durent un tic de chargement ou de changement de dimension. |
| F5 : pas de test des sorties anticipées | Corrigé en partie : le test `le_calendrier_ne_change_l_etat_que_s_il_change` couvre `caler_calendrier`. Les sorties elles-mêmes demandent un `ServerHost` : elles sont vérifiées en jeu (plus bas). |

## Ergonomie

| Constat | Suite |
|---|---|
| E1 : famille, « sous terre », vent figés en spectateur | Voir F1. |
| E2 : le HUD n'est pas dessiné en spectateur, donc pas de date à l'écran | Écarté : c'est voulu, le spectateur n'a ni corps ni jauges. |
| E3 : le terrain est repeint à chaque nouveau jour, pour un écart de teinte de 1 à 2 % | Déjà le cas pour un joueur normal, pas introduit ici. Une teinte par paliers éviterait ces repeints inutiles : à proposer à Kolann. |
| E4 : `/survie saison fixer` annonce « La météo change » même module météo coupé | Écarté pour ce correctif : message existant. Noté pour une prochaine passe sur la commande. |
| E5 : la teinte est timide (38 % de roux au plus en automne, rien au printemps) | Question de réglage, posée à Kolann. |

## Cybersécurité

| Constat | Suite |
|---|---|
| C1 (moyen) : un état d'une version plus récente du mod aurait été écrasé par un état vide | Corrigé : `envoyer_calendrier` n'écrit pas si la forme enregistrée est d'un format inconnu. Le jeu ne rend la forme enregistrée que tant qu'elle n'est pas décodée : un premier garde, qui exigeait cette forme, bloquait tout envoi (vu à l'essai) ; il est corrigé. Le chemin normal écrase toujours un tel état : défaut antérieur, signalé. |
| C2 : un joueur sans état recevait un état inventé | Corrigé : `JOUEUR.get_existing`, rien n'est écrit sans état. |
| C3 : lecture puis écriture non atomiques | Écarté : tous les écrivains de l'état passent par le fil du serveur. |
| C4 : fréquence des écritures | Écarté : au plus une écriture par seconde quand le vent change, comme le chemin normal. |

Vérifiés sans défaut : pas de panique ni de débordement, aucune écriture de l'état d'un autre joueur, la commande `fixer` est réservée aux opérateurs.

## Essai en jeu (mod seul, mode spectateur)

Calendrier fixé au jour 43, puis 75, puis 103, capture vingt-cinq secondes après chaque changement (`communication/textures/gamme/captures-jeu/teinte-saisons-spectateur.png`). Rapport rouge sur vert de l'herbe : 0,79 en été, 1,00 en automne, 0,82 en hiver ; avant le correctif, 0,79 dans les trois cas. 238 tests passent, clippy sans avertissement.

Au passage, le jeu s'est déconnecté une fois en rejoignant le monde (« Fin du flux » après « attachment sync … Backpressure ») ; c'était déjà arrivé le 14/12 avant ce correctif.

## Contre-contrôle

À faire par Antigravity avant publication (règle Q143) : relire ce compte rendu contre le code, puis noter le contrôle dans `COORDINATION.md`.
