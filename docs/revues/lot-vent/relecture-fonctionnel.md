# Revue adverse « fonctionnel et factorisation » — lot vent (commit 75e1c05)

Relecteur : sous-agent Claude, lecture seule du code, sans cargo ni jeu. Chaque constat a été vérifié dans le
code cité ; ceux qui touchent au comportement du moteur Minecraft (frottement, seuil de 0,003) reposent sur le
code vanilla 1.21+ tel que je le connais. Ils sont à confirmer en jeu.

## Constats

### F1 — haute — aucun signe sous `SENSIBLE`, alors que la poussée s'applique
- **Où** : `src/jeu/vent.rs:171-190` (la poussée s'applique dès que `sentie > 0`, mais les signes seulement si
  `sentie >= vent::SENSIBLE`) ; `src/domaine/vent.rs:265-270` (`montee_a_annoncer` exige `cible >= SENSIBLE`) ;
  `src/jeu/vent.rs:188` (`(sentie * rafale * 1.5) as u32` vaut 0 tant que `sentie * rafale < 0,67`).
- **Problème** : le cahier des charges demande qu'il n'y ait jamais de chute de falaise sans signe avant-coureur.
  Or une force cible entre 0,02 et 0,4 pousse sans souffle ni poussière, et les rafales la portent jusqu'à
  ×1,6, soit 0,64. Au-dessus de 0,4, la poussière continue arrondit aussi à 0 grain tant que
  `sentie * rafale < 0,67` : le cas d'un vent modéré pendant un creux de rafale.
- **Scénario** : `[vent] force = 0.7` et tempête en plaine : 0,5 × 0,7 = 0,35, donc aucun signe ni annonce,
  pour une poussée réelle qui monte à 0,56 pendant les rafales. Autre cas : une prairie à Y 105 (force
  ≈ 0,15–0,24). Un joueur immobile au bord d'une falaise dérive d'environ 0,2 à 0,45 bloc/s, sans un bruit, et
  tombe.
- **Correction** : ne pas pousser en dessous du seuil des signes (`if sentie < SENSIBLE { cible = 0 }`, ou
  `poussee` à 0 sous `SENSIBLE`). Sinon, annoncer toute montée depuis 0, quel que soit le niveau. La poussière
  continue doit compter au moins un grain : `.max(1)` quand on pousse. Ajouter un test de domaine qui
  garantit : « poussée non nulle ⇒ signe émis ».

### F2 — moyenne — un joueur sur un bloc de moins d'un bloc de haut est compté « sous un toit »
- **Où** : `src/jeu/vent.rs:206` et `:211` (`pieds = floor(y)`, puis `pieds >= ici`) ; côté serveur,
  `src/jeu/vent.rs:47` et `:68` (`abri: !env.ciel_visible`, `can_see_sky` lu au bloc `floor(y)`).
- **Problème** : debout sur un chemin de terre ou une terre labourée (15/16 de bloc), de la boue ou du sable
  des âmes, le joueur a ses pieds à y = 64,94, donc `floor = 64`. La carte `MOTION_BLOCKING` de la colonne vaut
  65, et 64 < 65 : le joueur passe pour abrité. Même chose sur tout bloc plein mais moins haut qu'un bloc, et à
  vérifier pour les dalles, marches et couches de neige. Le serveur lit le ciel au bloc du chemin lui-même et
  dit aussi « à l'abri » dans `/survie meteo`. L'annonce « le vent forcit » ne part pas non plus, puisqu'elle
  exige `!v.abri`.
- **Scénario** : sur les chemins d'un village de `windswept_hills`, aucun vent. Le joueur fait un pas sur
  l'herbe et le vent repart ; il remonte sur le chemin et le vent retombe.
- **Correction** : comparer en flottant, `position[1] >= ici as f64 - 0.5`, ou prendre
  `pieds = (position[1] + 0.5).floor()`. Côté serveur, lire `can_see_sky` à `pieds + 1` (au niveau du torse).

### F3 — moyenne — la force sentie continue de pousser quand le joueur ne doit plus l'être
- **Où** : `src/jeu/vent.rs:158-180`. `peut_etre_pousse` et `a_decouvert` ne font que ramener la *cible* à 0.
  `lisser` fait ensuite redescendre la force sentie de 0,05 par tic, et la poussée s'applique tant que
  `sentie > 0`.
- **Problème** : le cahier des charges dit « vol créatif et spectateur : rien ». Or un joueur qui décolle en
  créatif, entre dans l'eau, monte à cheval ou en bateau, ou passe derrière un abri reste poussé jusqu'à
  40 tics (2 s) à force 2.
- **Scénario** : en créatif, sur un sommet battu par le vent, le joueur double-saute : il dérive encore 2 s
  pendant son vol. Il entre dans une cabane : il est encore poussé contre le mur du fond.
- **Correction** : quand `peut_etre_pousse` est faux, remettre `s.force = 0` et ne pas pousser. Pour l'abri,
  descendre beaucoup plus vite (en 3 à 5 tics), ou ne pas pousser du tout quand `a_decouvert` est faux, en ne
  gardant la décroissance que pour les signes.

### F4 — moyenne — état client périmé : mauvaise direction après une sortie de surface, une déconnexion ou un changement de monde
- **Où** : `src/jeu/vent.rs:26`. `du_joueur(...).unwrap_or_default()` écrit `cap = 0` (vent du nord) dès que
  le serveur ne calcule plus de vent : Nether ou End, spectateur, vent coupé, module Météo éteint,
  `lecture::climat` absent. Le `SENTI` statique de `:144` n'est jamais remis à zéro : `client_disconnecting`,
  dans `src/lib.rs:381-390`, oublie la vue client, les couleurs, le HUD et le ciel, mais pas le vent.
- **Problème** : pendant la décroissance (F3), la poussée prend la direction du message reçu, `cap = 0`, donc
  vers le sud, au lieu de celle du vent réel. Un joueur qui rejoint un autre monde ou serveur garde la force
  sentie de l'ancien et se fait pousser vers le sud dès son arrivée.
- **Scénario** : un joueur pris dans un vent violent d'ouest prend un portail vers le Nether. Le serveur écrit
  `VentJoueur::default()`, et le joueur arrive poussé vers le sud pendant environ 2 s.
- **Correction** : quand le vent tombe à 0, garder la dernière direction (n'écrire que `force = 0`). Ajouter
  `jeu::vent::oublier_client()`, qui remet `SENTI` à zéro, dans `client_disconnecting`. Voir aussi F3.

### F5 — moyenne — la règle de la force du vent est écrite deux fois (à côté de `meteo::vent`)
- **Où** : `src/domaine/vent.rs:151` et `:165` (le facteur `jour` tiré de `vent_moyen`, et l'altitude ×1,3 de
  Y 100 à Y 200) ; à comparer avec `src/domaine/meteo.rs:214-218`, `meteo::vent(meteo, fraction, y)` : houle
  de la journée ±25 %, ×1,5 au-dessus de Y 120. Cette fonction est déjà la seule règle du vent ressenti
  (`jeu/serveur.rs:522`, `:669`, `:776`).
- **Problème** : deux lois d'altitude et deux variations dans la journée. Le vent qui refroidit
  (`Exposition::vent_kmh`) et le vent qui pousse se contredisent. À Y 121, le ressenti prend +50 % et la
  poussée +6 %. L'après-midi, le ressenti forcit et la poussée ne bouge pas.
- **Scénario** : `/survie meteo` sur un sommet par anticyclone dit « vent moyen 4 km/h », puis « Vent ici :
  violent ». Les deux lignes viennent de deux règles différentes.
- **Correction** : tirer le facteur `jour` et la part d'altitude de `meteo::vent(&meteo_jour,
  m.fraction_jour(), y)`, passé à `force_du_lieu` à la place de `vent_moyen`, puis seuiller la tempête sur cette
  même valeur. On peut garder la rampe propre aux biomes (`ALTITUDE_BIOMES_HAUTS`, `ALTITUDE_TOUS`), qui décide
  *où* le vent pousse, mais retirer le second ×1,3.

### F6 — moyenne — le serveur relit le climat et l'environnement chaque seconde, à côté de `tick_joueur`
- **Où** : `src/jeu/vent.rs:48-55` (`lecture::climat` : 5 biomes lus, leurs propriétés ; puis
  `lecture::environnement` : `can_see_sky`, `terrain_au_dessus`, `biome_properties`), appelé juste après
  `serveur::tick_joueur` (`src/lib.rs:155-158`), qui fait déjà le même calcul par `air_du_lieu`
  (`jeu/serveur.rs:567-591`) avec le cache `lecture::climat_retenu` et une relecture toutes les 5 s.
- **Problème** : toute la lecture est faite deux fois par seconde et par joueur, sans cache. Ce sont aussi deux
  « sous terre » différents : celui du HUD est lu à `tete`, celui du vent à `pieds` (`floor(y)`). Le HUD peut
  dire « sous terre » pendant que le vent pousse, et l'inverse.
- **Scénario** : un serveur à 20 joueurs paie 20 × 5 lectures de biome en plus par seconde. Un joueur sous un
  surplomb de 6 à 7 blocs a un HUD et un vent qui ne s'accordent pas.
- **Correction** : calculer `VentJoueur` à partir de l'`env` et de la date/météo de `tick_joueur` (en renvoyant
  `env` ou en passant une fermeture), ou au moins passer par `lecture::climat_retenu`, comme `air_du_lieu`,
  avec le même point `tete`.

### F7 — basse — les biomes « secs » sont écrits en double, et de façon incomplète, à côté de `Famille::seche`
- **Où** : `src/domaine/vent.rs:72-75` (`desert`, `savanna`, `savanna_plateau`, avec le commentaire « jamais de
  tempête ») ; à comparer avec `domaine/saisons.rs:191-201` et `:211` (`Famille::seche` : désert, badlands,
  savane), que `meteo::temps_ici` applique déjà.
- **Problème** : la raison donnée dans le code (« faute de tempête ») est déjà portée par `temps_ici`.
  L'écrire une seconde fois par nom laisse de côté `badlands`, `eroded_badlands` et `wooded_badlands`, qui
  restent « ordinaires » et prennent le vent fort au-dessus de Y 140. Les entrées Nether et End de `ABRITE`
  (lignes 80-90) sont du code mort, puisque `du_joueur` sort déjà hors de l'Overworld (ligne 39).
- **Scénario** : en haut d'une mesa de badlands à Y 150, vent fort. Sur un plateau de savane à Y 150, jamais.
  La règle annoncée par le code (« faute de tempête ») ne départage pas ces deux cas.
- **Correction** : décider explicitement, avec Kolann, si « jamais » vaut pour toutes les terres sèches
  (`famille.seche() && exposition != Courant`, en passant la famille) ou seulement pour le désert et la
  savane du cahier, et le dire dans le commentaire. Retirer les entrées Nether et End, ou les justifier.
  Le nom `vent::Exposition` entre aussi en collision avec `climat::Exposition` (`domaine/climat.rs:547`) :
  renommer, par exemple, en `Prise`.

### F8 — basse — `/survie meteo` invente un « vent du nord » hors de la surface
- **Où** : `src/jeu/vent.rs:107-120`, avec la valeur par défaut de `:26`.
- **Problème** : dans le Nether, dans l'End, en spectateur ou quand le climat est illisible, le message reçu est
  la valeur par défaut, `cap = 0`. La ligne affichée devient alors « Vent ici : du nord ; pas assez fort pour
  pousser ». Sous terre (`force = 0`), elle donne une vraie direction alors qu'aucun vent n'y souffle.
- **Correction** : ajouter un indicateur « hors surface » à `VentJoueur`, ou rendre `None` quand
  `du_joueur` est `None`, et n'écrire aucune ligne. Sous terre, une ligne « pas de vent ici ».

### F9 — basse — `ANNONCES` n'est pas oublié à la déconnexion, et l'annonce est perdue en sortant d'un abri
- **Où** : `src/jeu/vent.rs:75-98` ; `src/lib.rs:199-207` (les autres modules ont leur `oublier(uuid)`).
- **Problème** : (a) le module ne suit pas le modèle des autres, qui oublient le joueur dans
  `player_logged_out`, et la carte n'est purgée qu'au-delà de 1000 entrées. (b) Si le vent passe à « fort »
  pendant que le joueur est abrité, le niveau « fort » est quand même retenu, et l'annonce ne part plus quand
  il sort.
- **Correction** : ajouter `vent::oublier(uuid)` dans `player_logged_out`. Ne mettre à jour `avant` qu'à
  découvert, ou compter l'abri dans la transition.

### F10 — basse — `ecrire_si_change` ne filtre rien : le cap change à chaque seconde
- **Où** : `src/jeu/vent.rs:29` et `:63-68`.
- **Problème** : le cap est interpolé en continu, donc sa forme encodée change à chaque seconde. Résultat : un
  paquet de synchronisation par seconde et par joueur, même abrité ou sans aucune force.
- **Correction** : arrondir le cap au degré (il tourne d'au plus 0,23° par seconde), ou n'envoyer qu'à partir
  d'un écart d'au moins 1°.

### F11 — basse — la physique de la poussée ne correspond pas au moteur, et le test ne le prouve pas
- **Où** : `src/domaine/vent.rs:272-297`, test `:532-553`.
- **Problème** :
  - Au sol, Minecraft multiplie la vitesse horizontale par 0,546 (0,6 × 0,91) à chaque tic. Une poussée `a`
    se stabilise donc vers 1,2·a avant la poussée suivante, et le déplacement réel est d'environ 2,2·a par tic
    (≈ 0,035 bloc/tic à force 1, 0,7 bloc/s). `VITESSE_DU_VENT` et `PLAFOND` n'ont donc d'effet qu'en l'air
    (frottement 0,91), où la dérive monte jusqu'à 0,12 bloc/tic.
  - `LivingEntity.aiStep` met à 0 toute composante horizontale sous 0,003 : un joueur immobile n'est pas
    poussé sous une force ≈ 0,19 debout et ≈ 0,54 accroupi. L'effet de l'accroupissement n'est donc pas un
    facteur de 0,35 mais un seuil.
  - Au-delà d'une force sentie de 1,25, la rafale ×1,6 est écrêtée par `FORCE_MAX` : par vent violent, les
    rafales annoncées ne poussent pas plus fort.
  - Le test « jamais plus vite que le vent » itère sans frottement : il prouve l'arithmétique, pas l'effet en
    jeu.
- **Correction** : documenter les vitesses réelles au sol et en l'air. Ajouter un test qui simule la boucle
  vanilla (poussée, seuil de 0,003, frottement 0,546 au sol et 0,91 en l'air) et borne le déplacement par
  seconde. Appliquer la rafale avant le plafond, ou relever `FORCE_MAX` pour le produit force × rafale.

### F12 — basse — un abri ne se reconnaît qu'à une colonne, à un bloc au vent
- **Où** : `src/jeu/vent.rs:207-211`.
- **Problème** : un joueur à deux blocs sous le vent d'un mur de 5 blocs est « à découvert ». À l'inverse, une
  colonne au vent couverte très haut (feuillage à 15 blocs, surplomb) compte comme un mur, alors qu'elle est
  ouverte à hauteur d'homme.
- **Correction** : sonder 2 ou 3 colonnes au vent (à 1, 2 et 3 blocs) avec un seuil de hauteur
  `pieds + 2 + distance`. Pour un surplomb, `MOTION_BLOCKING` ne suffit pas : l'écrire comme limite connue.

### F13 — basse — le cap saute au réveil, après `/time set` et après `/survie saison fixer`
- **Où** : `src/jeu/vent.rs:63-67` ; `jeu/etat.rs:1411-1414` (`reglages_changes` force le recalcul de la
  météo).
- **Problème** : le cap suit `fraction_jour`. Une nuit dormie, un saut d'horloge ou un décalage du calendrier
  le font tourner d'un coup, jusqu'à ±120°, sans transition. Ce n'est pas dangereux (la force reste lissée),
  mais c'est contraire à « tourne lentement ».
- **Correction** : côté client, lisser aussi le cap (au plus quelques degrés par tic), ou l'accepter et
  l'écrire dans les limites.

### F14 — basse — tests manquants
- Adaptateur : aucun test sur `a_decouvert` (cas de F2), ni sur `peut_etre_pousse` et la décroissance (F3,
  F4). On peut sortir les comparaisons en fonctions pures du domaine.
- Codec `VENT` : pas de test d'aller-retour ni de format futur (`v > 1`), alors que `etat.rs:1470-1660` en a
  pour les autres pièces.
- Cap au changement de jour : aucun test ne vérifie, avec le vrai `meteo::du_jour`, que
  `cap(aujourd_hui, demain, 1.0)` du jour N vaut `cap_du_jour` du jour N+1, en passage de saison et avec le
  module Saisons coupé. Le test actuel n'utilise que des `MeteoJour` fabriquées.
- Aucun test ne relie le domaine à « poussée non nulle ⇒ signe » (F1), ni les biomes « jamais » aux familles
  (F7).

### F15 — basse — ARCHITECTURE.md n'est pas à jour
- **Où** : `ARCHITECTURE.md` §5 (tableau des modules) et §7 (données).
- **Problème** : `domaine::vent` et `jeu::vent` n'apparaissent pas dans le tableau des modules, ni la pièce
  `realistic_survival:vent` dans celui des données. Elle est pourtant synchronisée et *gardée* dans la
  sauvegarde, car elle a un codec. Le hook `player_tick_pre` (côté client) ne figure pas non plus dans le flux.
- **Correction** : ajouter les deux lignes de modules et la ligne de données, avec la source (le serveur
  chaque seconde) et la copie (au client du joueur).

## Points vérifiés et sans écart

- Les listes de biomes suivent le cahier des charges (mangrove et pale_garden comprises). Les grottes sont
  écartées par `env.sous_terre`.
- `temps_du_lieu` et `temps_ici` servent bien à la pluie, et la famille vient de `lecture::climat`.
- La difficulté passe par `Difficulte::amplitude_climat`, sans règle recopiée. La force est bornée par
  `FORCE_MAX`.
- Le réglage `[vent]` se lit et refuse ce qui sort des bornes (test).
- Le cap du jour N à `fraction = 1` rejoint celui du jour N+1 : `m.meteo_demain` et `du_jour` du lendemain
  sont tirés avec la même graine et la même date.
- Les textes en français et en anglais sont générés par `contenu.py` et présents dans les deux fichiers de
  langue.
- Le client ne pousse que le joueur local, et les autres joueurs ne sont pas touchés.
- Les valeurs non finies (NaN) sont filtrées partout dans le domaine. Le décodage borne `force` et rend un cap
  fini.
