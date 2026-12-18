# 0006 — Le jour des saisons par la vitesse de l'horloge du jeu

| | |
|---|---|
| **État** | proposée (choix de Claude, à valider par Kolann) ; demande de Kolann du 15/12/2026 |
| **Date** | 2026-12-16 |
| **Remplace** | la durée apparente du jour (`ambiance::heure_apparente`, `client::ciel`), qui ne changeait que l'image |

## Contexte

Kolann, 15/12/2026 : « La prochaine mecanique majeur est la modification de la durée du jour en
fonction de la saison. De manière fluide. » puis « Inclinaison et vrai changement dans la durée du
jour. Une nuit en lit doit durée le temps de la nuit ».

Avant ce lot, le jeu gardait 12 h de jour ; le client décalait l'heure dessinée (`sky_environment`),
si bien que l'image montrait un jour de 16 h l'été pendant que la lumière des blocs, les monstres, les
lits et les fermiers suivaient encore le jour de 12 h (risque R6).

Le jeu 26.3 pilote tout ce qui dépend de l'heure par des timelines attachées à l'horloge de
l'Overworld (`data/minecraft/timeline/day.json`, `villager_schedule.json`, `moon.json`) : lumière du
ciel, monstres qui brûlent, abeilles, fermiers, fleurs-œil, grinceur, lit (`bed_rule` « when_dark »),
marqueur de réveil `wake_up_from_sleep` à 0. Le lever du jeu est à 0, le coucher à 12 000.

## Options

1. **Réécrire les timelines** (pack de données généré, ou crochet de chargement). Une timeline a des
   images clés fixes : il faudrait un jeu de timelines par jour de l'année et les changer chaque
   jour ; l'API n'a pas de crochet pour remplacer une timeline à chaud ; `/time set noon`, le réveil
   et les fermiers garderaient des heures fixes.
2. **Reposer l'heure à chaque tic** (`LevelRef::set_clock_time`). Chaque appel déclenche
   `time_skip`, remet à zéro la fraction de tic et n'arrive aux clients qu'à la prochaine
   synchronisation : le soleil sauterait.
3. **Changer la vitesse de l'horloge** (`/time rate`, commande du jeu 26.3, lancée par
   `Commands::run_command`, qui n'a pas de sortie : rien n'est annoncé aux opérateurs, vérifié en
   jeu pendant une minute le 16/12/2026 ; aucune règle de jeu n'est touchée). La vitesse fait partie de l'état de l'horloge,
   gardée dans la sauvegarde et envoyée aux clients, qui avancent l'horloge à cette vitesse entre
   deux synchronisations.

## Décision

Option 3. Le domaine (`domaine::jour`) donne la vitesse, lisse :
`1 / (1 + k cos φ)`, φ l'angle du jour du jeu compté depuis midi, `k = (durée − 12) π / 24`. Elle vaut 1
au lever et au coucher ; le jour du jeu (12 000 tics) dure exactement la vraie durée du jour, la nuit
le reste, la journée 24 000 tics. Le ciel du jour (déclinaison, date au milieu du jour) est figé du
lever au lever suivant (`ContexteMonde::caler_ciel`) : il ne change qu'au lever, où la vitesse vaut 1,
donc la vitesse ne saute jamais. `jeu::jour` examine la vitesse chaque seconde et la repose toutes les
10 s sans condition, ou dès qu'elle s'écarte de 0,3 % de la dernière posée (`a_poser`). Une marque
dans les données du monde (`etat::HORLOGE`) dit que le mod y a posé une vitesse : module coupé, ou à
l'arrêt du serveur, il ne remet 1 que si elle existe. Après un refus, la vitesse n'est pas tenue pour
posée et l'essai suivant attend 2, 4, 8… s (256 au plus).

## Conséquences

- Tout ce que le jeu fait selon l'heure suit le vrai jour sans rien réécrire : lumière du ciel et
  apparition des monstres, brûlure, abeilles, fermiers, fleurs-œil, grinceur, lits (on ne dort que
  la nuit réelle ; on se réveille au lever réel, qui est le 0 du jeu).
- `day_time`, `/time set <nombre>` et les marqueurs gardent leur sens, mais en **heure solaire** :
  `/time set noon` est le midi réel, `/time set 1000` une heure solaire après le lever, pas 7 h.
- Le mod lit deux heures : l'heure solaire (`ambiance::ticks_vers_heure`, 6 h au lever) pour toutes
  ses règles (climat, soleil, cultures, chauffage, neige) et l'heure d'horloge (`jour::heure_horloge`)
  pour ce qu'il montre (`/survie saison`, `/survie jour`) et pour placer le soleil dessiné.
  Exception venue du lot « amplitudes » (revue E1) : les créneaux de la pluie des tropiques
  (`meteo::temps_ici`, par `climat::horloge`) lisent l'heure d'horloge, pour que l'averse de 18 h
  tombe à 18 h affichées (note de la contre-revue passe 5, JOUR-o1).
- Les tics du calendrier (fraîcheur, tonneau, séchoir, râtelier) comptent le temps réel
  (`jour::tics_reels`) : une nuit d'hiver dormie compte ses 15 h.
- Vérifié en jeu le 16/12/2026 : `time rate 1.167` répond « L'horloge minecraft:overworld avancera
  maintenant à 1.167 fois la vitesse normale » ; en hiver, le jour de l'horloge avance 1,74 fois plus
  vite que le temps de jeu vers midi.
- Le mod prend la main sur `/time rate` : une vitesse posée par un opérateur est reposée au plus tard
  10 s après. Le mod mesure la vitesse réelle par l'avance de `day_time` ; si elle ne suit pas la
  sienne deux mesures de suite (un autre la change sans cesse), il l'écrit une fois au journal et
  `/survie jour` le dit aux opérateurs. Module `jour_saisons` coupé, la vitesse 1 est reposée au lever
  suivant (vérifié en jeu : × 1 à midi, puis × 1,78 au rallumage).
- Un monde ouvert sans le mod garde la vitesse 1 (reposée à l'arrêt) ; si le jeu s'arrête brutalement,
  la dernière vitesse reste dans la sauvegarde jusqu'à un `/time rate 1` (procédure de
  désinstallation, au cahier §7.4 a).
- La première pose dans un monde et la remise à 1 s'écrivent au journal du serveur.
- L'inclinaison (soleil bas l'hiver) n'est pas du ressort de l'horloge : le mod dessine lui-même le
  soleil, la lune et les étoiles (`jeu::ciel`), et masque ceux du jeu par le pack de ressources
  « Realistic Survival : astres » (`add_pack_finders`), visible, actif par défaut, que le joueur peut
  placer sous un pack à lui ; il n'est pas déclaré si `astres_du_mod = "non"` ou si le jour des
  saisons est coupé au lancement du jeu.
