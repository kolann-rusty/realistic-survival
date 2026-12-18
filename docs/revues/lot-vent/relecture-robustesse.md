# Revue adverse « robustesse et sécurité » — lot « vent » (commit 75e1c05)

Relecture seule, sans cargo ni jeu. Fichiers lus : `src/jeu/vent.rs`, `src/domaine/vent.rs`, le diff de
`src/jeu/etat.rs`, `src/lib.rs`, `src/domaine/reglages.rs`, `src/jeu/commandes.rs`, et pour comparaison
`src/jeu/lecture.rs` (climat, environnement), `src/jeu/serveur.rs` (`air_du_lieu`, `ecrire_si_change`),
`src/jeu/etat.rs` (`oublier_le_monde`, `lire_f32`), `ARCHITECTURE.md` §5. SDK :
`horizon-mod-vocab/src/host/players.rs` (`set_local_player_velocity`), `host/client_view.rs`
(`client_surface_heights`), `hooks/entity_join_level.rs` et `hooks/notes.rs` (`player_tick_pre`),
`horizon-mod-runtime/src/attachments.rs` (codec, sync, `get_existing`).

## Constats

**S1 — moyenne — `src/jeu/vent.rs:174-189` : souffle et poussière à chaque tic quand l'horloge du monde
ne bouge pas.**
`tic` vient de `level.game_time` (ou 0 si illisible). `rafale_a_annoncer(graine, tic)` n'est vrai que
sur un tic précis ; si le même tic revient, l'annonce revient. D'après la doc du SDK, les joueurs
tiquent encore sous `/tick freeze` (« Players still tick under `/tick freeze` », hook
`player_tick_pre`). Avec le gel du jeu, le temps du monde s'arrête en vanilla.
Scénario : un opérateur fait `/tick freeze` (ou `/tick step`) pendant un coup de vent, sur un tic
d'annonce. Le client joue alors `item.elytra.flying` 20 fois par seconde et ajoute 12 particules par
tic, jusqu'au dégel. Même chose si `game_time` est illisible : `unwrap_or(0)` fixe le tic, et la
graine du monde suffit à rendre `rafale_a_annoncer(graine, 0)` vrai. Une correction du temps par le
serveur qui fait reculer l'horloge d'un tic donne au plus une annonce en double (bénin).
Correction : garder dans `Senti` le dernier tic annoncé (`derniere_rafale: i64`) et n'annoncer que si
`tic > derniere_rafale`. Pour `game_time` illisible, sortir sans poussière ni son au lieu de
`unwrap_or(0)`.

**S2 — moyenne — `src/jeu/vent.rs:75`, `src/lib.rs:364-378` : `ANNONCES` survit au changement de monde
(règle G-F3).**
Tous les modules qui gardent un état statique ont un `oublier_le_monde()` appelé à la fermeture du
monde. `jeu::vent` n'en a pas. `etat::oublier_le_monde` remet `GAME_TIME` à 0, mais `ANNONCES` garde
la `derniere` annonce (tic de l'ancien monde) de chaque UUID.
Scénario en solo : un joueur reçoit l'annonce au tic 5 000 000 d'un vieux monde, puis ouvre un monde
neuf dans le même processus. `maintenant.saturating_sub(derniere)` est négatif : plus aucune annonce
« le vent forcit » pendant environ 69 heures de jeu. Même effet en multijoueur après un `/save` puis
une restauration d'une sauvegarde plus ancienne sans redémarrage, ce qui est moins probable.
Correction : `pub fn oublier_le_monde() { *verrou(&ANNONCES) = None; }`, appelé dans `lib.rs` avec les
autres, et `if maintenant < derniere { derniere = i64::MIN }` par prudence.

**S3 — moyenne — `src/jeu/vent.rs:48` et `:53` : le serveur relit tout le climat du joueur chaque
seconde, en plus de `tick_joueur`.**
`du_joueur` appelle `lecture::climat` sans le cache `climat_retenu`. Coût par appel : 5 `biome_at`,
jusqu'à 5 `biome_properties`, 3 `Vec` et des `String` clonées. Il appelle aussi
`lecture::environnement` : `can_see_sky`, `biome_properties`, `is_raining`, `is_thundering` et, quand
le ciel est caché, jusqu'à 24 `bloc_a` (`terrain_au_dessus`). Or `serveur::tick_joueur`, appelé juste
avant dans le même tic (`lib.rs:156-158`), fait déjà ce travail par `air_du_lieu`, avec le climat en
cache (`serveur.rs:580`).
Scénario : 10 joueurs dans une base couverte, soit environ 50 lectures de biome et 240 lectures de
bloc de plus par seconde. C'est contraire au principe « Calculer peu souvent » et au budget de
0,5 ms par tic de l'ARCHITECTURE §1.3.
L'environnement est aussi lu aux pieds ici, à la tête dans `air_du_lieu` : deux mesures de « ciel
visible » pour le même joueur.
Correction : passer par `climat_retenu` puis `lecture::climat` (comme `air_du_lieu`), ou mieux, faire
rendre à `tick_joueur` (ou garder dans `etat::memoire`) l'`Environnement` et `temps` qu'il vient de
calculer, et les donner à `vent::seconde`.

**S4 — basse — `src/jeu/vent.rs:29` et `src/jeu/etat.rs` (`VENT`, `sync: true`) : un paquet par joueur
et par seconde vers chaque client qui le voit.**
`ecrire_si_change` compare la forme encodée. `cap` tourne un peu à chaque seconde (`fraction_jour`,
jusqu'à 180° en 1 200 s, soit environ 0,15° par seconde), donc la valeur change presque toujours et
repart. Le runtime l'envoie à tous les clients qui voient le joueur : « Send the value to the clients
that see the holder », `attachments.rs:370`.
Scénario : 20 joueurs regroupés font environ 400 petites mises à jour par seconde pour une donnée dont
seul le client du joueur se sert. Le codec rend aussi la pièce persistante dans la sauvegarde du joueur,
pour une valeur qui se recalcule en une seconde (sans danger : le décodage borne tout).
Correction : arrondir avant écriture (cap à 1°, force à 0,01). On n'écrit alors plus qu'environ toutes
les 7 s quand rien ne change vraiment. Le SDK n'offre pas de synchronisation au seul propriétaire ;
à noter comme dette si un jour il le permet.

**S5 — basse — `src/jeu/vent.rs:194-200` : le vent pousse un joueur qui dort, mort, en élytres, dans la
lave ou sur une échelle.**
`peut_etre_pousse` n'écarte que spectateur, vol créatif, monture et eau. Le hook tique aussi « including
death-screen ticks » (doc du hook). Le SDK expose `LivingRef::is_sleeping`, `is_gliding`, `health` et
`EntityRef::is_in_lava`.
Scénarios :
- un joueur dort dans un lit à découvert en collines venteuses ; le client le déplace, et en vanilla
  le serveur le replace au-delà d'un bloc d'écart pour un dormeur (saccades) ;
- un cadavre glisse sur l'écran de mort ;
- en élytres, une dérive latérale de 0,032 bloc par tic s'ajoute (traînée faible, donc sensible) ;
- dans la lave, le joueur nage encore poussé (le commentaire dit « ni nage ») ;
- sur une échelle, la poussée peut le décrocher.

Correction : ajouter `!is_sleeping`, `health > 0`, `!is_gliding`, `!is_in_lava` (et, au choix,
l'échelle) à `peut_etre_pousse`.

**S6 — basse — `src/jeu/vent.rs:144`, `src/lib.rs:381-390` : `SENTI` n'est pas remis à zéro quand le
client quitte un monde, et la pièce reçue n'est pas filtrée par dimension.**
`client_disconnecting` oublie la vue, les couleurs, le HUD et le ciel, mais pas `SENTI`. Le client ne
vérifie pas non plus la dimension : il se fie à `VENT`, que le serveur ne remet à 0 qu'à la seconde
suivante.
Scénario : un joueur poussé (force sentie 1,5) passe le portail de l'End. Pendant jusqu'à 1 s, la
pièce reçue garde l'ancienne force, et le ciel est ouvert en ce point. Il est donc encore poussé sur la
plateforme d'obsidienne, au-dessus du vide. La dérive est faible (moins d'un bloc) mais inutile.
Correction : `jeu::vent::oublier_client()` (Senti par défaut) dans `client_disconnecting`, et dans
`tic_client` rien ne pousse hors de l'Overworld (`player.dimension`).

**S7 — basse — `src/jeu/vent.rs:165-167` et `:204-214` : l'annonce de montée se répète en marchant
entre des abris.**
`cible` passe de 0 à `force` chaque fois que `a_decouvert` change : une seule colonne au vent de deux
blocs de haut, un tronc, une branche au-dessus. La force sentie retombe de 0,05 par tic et remonte de
0,0125 par tic. Après 6 tics à l'abri, l'écart dépasse 0,3 et une nouvelle « montée » est annoncée :
souffle à 0,6 et 12 grains.
Scénario : marcher dans une forêt battue des vents (`windswept_forest`, biome `Courant`) fait jouer
le souffle toutes les quelques secondes.
Correction : un délai minimal entre deux annonces de montée (par exemple 5 s, tic gardé dans
`Senti`), ou n'annoncer qu'une montée de la force reçue du serveur, pas de l'abri.

**S8 — basse (information) — `src/jeu/vent.rs:147-180` : la poussée est décidée par le client seul.**
Rien ne refuse le mouvement côté serveur. En vanilla, « moved too quickly » vaut 100 (blocs² par tic)
et « moved wrongly » ne compare que la collision. Avec un plafond de 0,12 bloc par tic, la poussée en
est très loin. Je n'ai pas trouvé le code anti-triche d'Horizon dans le SDK : c'est un raisonnement
sur le vanilla, pas une vérification.
En contrepartie, un client sans le mod, ou un client modifié, n'est jamais poussé, et le serveur ne
peut pas l'imposer. Pas d'exploitation dans l'autre sens : `poussee` n'accélère que sous `limite`
(0,12), en dessous du sprint (environ 0,28), donc pas de gain de vitesse sous le vent.
Le serveur annonce quand même « le vent forcit » et `/survie meteo` dit « il pousse » à un client sans
le mod. Ce client voit en outre la clé de traduction brute, comme pour les autres messages du mod.
Correction : aucune pour la triche (choix de conception, comme le tapis roulant du SDK). Il suffit de
l'écrire dans l'ARCHITECTURE (risques).

**S9 — basse — `ARCHITECTURE.md` §5 : le lot n'apparaît pas dans la carte.**
Aucune ligne `vent` dans la table des modules (`domaine::vent`, `jeu::vent`), ni dans le flux 6.1
(« une seconde de la vie d'un joueur »), ni dans les risques. Les règles de dépendance sont
respectées :
- 1 : `domaine/vent.rs` n'importe ni `mod_api` ni `crate::jeu` ;
- 2 : graine et tic sont passés en paramètre ;
- 3 : `VENT` est déclaré dans `etat.rs` ;
- 4 : `lib.rs` ne fait qu'appeler `jeu::vent` ;
- 5 : le client ne modifie aucune pièce jointe, seulement la vitesse de son joueur.

Correction : ajouter les deux lignes de module, l'étape dans 6.1 et le risque S8.

## Vérifié, sans constat

- **Pièce jointe venue d'ailleurs** (sauvegarde retouchée, serveur malveillant ou plus récent),
  `etat.rs` `VENT.decode` :
  - `v > 1` donne « pas de vent » ;
  - `lire_f32` remplace NaN et infini par la valeur par défaut ;
  - `force` est bornée à [0, 2] ;
  - `cap` est fini puis ramené dans [0, 360) ;
  - `graine` est tronquée en `u32`.

  Côté domaine, `lisser`, `poussee`, `rose`, `cap`, `force_du_lieu` et `tempete` rejettent encore
  NaN et infini, et `set_local_player_velocity` ignore toute valeur non finie (SDK). Le pire qu'un
  serveur malveillant obtienne est une poussée de 0,12 bloc par tic au plus.
- **Réglage** : `[vent] force` passe par `borne` (`(min..=max).contains`, qui refuse NaN), donc reste
  dans [0, 2]. Sa valeur la plus haute est encore plafonnée par `FORCE_MAX`.
- **Débordements** :
  - `rafale` : `div_euclid`, `rem_euclid`, `saturating_add`, `wrapping_mul` ;
  - `rafale_a_annoncer` : `saturating_add` / `saturating_sub` ;
  - `annoncer` : `saturating_sub` depuis `i64::MIN` ;
  - les conversions `f64` vers `i32` sont saturantes en Rust ;
  - `pieds + 2` (`a_decouvert`) reste loin du maximum d'un `i32`, puisque `/tp` borne Y à ±2·10⁷
    en vanilla.

  Aucun `unwrap` ni aucun index qui puisse paniquer : le seul motif est `[Some(ici), au_vent]`, et un
  `match` sur une tranche ne panique pas.
- **Verrous** : `SENTI` et `ANNONCES` ne sont jamais tenus pendant un appel à l'hôte (`eau::dire`
  après la portée du verrou, son et particules après), et l'empoisonnement est récupéré
  (`unwrap_or_else(into_inner)`).
- **Mémoire** : `ANNONCES` est purgée au-delà de 1 000 entrées (joueurs absents depuis plus d'une
  heure). La croissance est bornée par le nombre de joueurs distincts.
- **Particules** : au plus 4 grains un tic sur deux, et 12 à une annonce (`n.min(16)`). C'est
  raisonnable, en dehors de S1 et S7.
- **Hook client pour d'autres joueurs** : `tic_client` sort si `player.uuid() != local.uuid()`, et
  `lib.rs` ne l'appelle que pour `HostSide::Client` (le serveur intégré du solo passe par
  `HostSide::Server`).
- **Serveur sans le mod** : pas de pièce, donc `VentJoueur::default()` et aucune poussée.
- **Hauteurs** : `client_surface_heights` rend `None` pour une colonne absente. Le code ne pousse pas
  dans ce cas (`_ => false`), et ce sont 2 colonnes par tic, très loin de `MAX_COLUMNS`.

## Résumé

1. Deux défauts moyens de robustesse : le souffle et la poussière repartent à chaque tic si l'horloge
   du monde est figée (`/tick freeze`, temps illisible) (S1), et `ANNONCES` survit au changement de
   monde, ce qui coupe l'annonce pendant des heures en solo (S2).
2. Coût serveur (S3) : le climat (5 biomes) et l'environnement sont relus chaque seconde sans le cache,
   en double de `tick_joueur`. Il faut réutiliser son environnement ou `climat_retenu`.
3. Réseau (S4) : `VENT` repart chaque seconde vers tous les clients qui voient le joueur, parce que le
   cap bouge un peu. Il faut arrondir cap et force.
4. Les données reçues (pièce jointe, réglage) sont bien bornées, sans panique, débordement ni verrou
   tenu pendant un appel à l'hôte. L'anti-triche vanilla ne devrait pas refuser une poussée de
   0,12 bloc par tic au plus (S8, non vérifié dans Horizon).
5. Cas de jeu à écarter (S5 à S7) : dormeur, mort, élytres, lave, échelle, End juste après un portail,
   annonce de montée répétée entre les abris. L'ARCHITECTURE est à compléter (S9) ; ses règles 1 à 5
   sont respectées.
