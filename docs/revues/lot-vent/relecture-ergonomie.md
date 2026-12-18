# Revue adverse « ergonomie logicielle » — lot « vent » (commit 75e1c05)

Relecteur : ergonomie (ce que le joueur voit, lit, sent ; ce que l'administrateur règle).
Lecture seule du commit ; ni cargo ni jeu. Les constats marqués « à vérifier en jeu » portent sur un
comportement du moteur Horizon que le code seul ne prouve pas.

Repères chiffrés utilisés (vérifiés dans `src/domaine/vent.rs` et `src/domaine/reglages.rs`) :
difficulté par défaut `moderee` (×1,2) ; collines venteuses un jour calme : 0,6 × 1,2 = 0,72, soit
**Modéré** ; un jour à 30 km/h : 1,2, **Fort** ; plaine en tempête : 0,5 × 1,2 = 0,6, **Modéré**.
Au sol (frottement du jeu ≈ 0,546 par tic), la poussée plafonne vers 0,02 bloc/tic à force 1
(≈ 0,4 bloc/s), à peine 10 % de la marche ; en l'air (traînée 0,91), elle monte vite à la limite
`VITESSE_DU_VENT × f` (0,065 à 0,12 bloc/tic, soit 1,3 à 2,4 blocs/s). L'effet se sent donc surtout
**pendant les sauts, les chutes et sur la glace**.

---

## E1 — haute — le cas le plus courant n'est jamais expliqué au joueur

`src/jeu/vent.rs:79-98` (`annoncer`), `src/domaine/vent.rs:310-316` (`Niveau::de`).

L'annonce au-dessus de la barre d'objets ne part qu'au passage à **Fort** ou **Violent**. Or, à la
difficulté par défaut, les collines venteuses par temps calme (0,72) et toute plaine en tempête (0,6)
restent en **Modéré** : la poussée est réelle (dérive de 0,8 à 1,2 bloc/s en l'air avec les rafales
×1,6), la poussière et le souffle passent (`sentie >= SENSIBLE`), mais **aucune phrase** ne dit ce qui
se passe ni qu'accroupi on tient mieux. Seul `/survie meteo` le dit, si le joueur pense à le taper.

Scénario : nouveau joueur sur une falaise de collines venteuses, par beau temps ; il entend un
froissement d'élytres, voit des cendres, glisse vers le bord pendant un saut, tombe. Il ne sait ni
pourquoi ni quoi faire.

Correction : annoncer dès que la poussée **se sent** (`Niveau::Modere` et plus, c.-à-d.
`force >= SENSIBLE`), pas seulement au passage à Fort. Garder l'écart de 5 min. Option conseillée :
la toute première annonce d'un joueur (une fois par connexion) passe dans la discussion
(`eau::ecrire`) pour qu'il puisse la relire, les suivantes au-dessus de la barre d'objets.

## E2 — moyenne — sortir de chez soi dans le vent fort ne déclenche jamais l'annonce

`src/jeu/vent.rs:88-92`.

Le « niveau d'avant » (`avant`) est mis à jour **chaque seconde, même sous abri**. Un joueur rentré
dans sa maison des collines venteuses pendant que le vent passe à Fort a `avant = Fort` ; quand il
sort, `forcit` est faux : pas d'annonce, ni maintenant ni plus tard tant que le vent reste fort. Même
chose après une déconnexion : la table `ANNONCES` garde `avant = Fort` (elle n'est purgée qu'au-delà
de 1000 joueurs), et le joueur qui revient deux heures plus tard dans le vent fort n'est pas prévenu.

Correction : ne mettre `avant` à jour que si le joueur est à découvert (`!v.abri`), ou le remettre à
`Nul` sous abri ; oublier l'entrée d'un joueur à sa déconnexion (ou au premier passage après plus
d'une heure). Note de fréquence : sur une longue marche en montagne, l'annonce peut revenir toutes les
5 minutes ; c'est acceptable au-dessus de la barre d'objets, mais un écart « une fois par jour du jeu
après la première » serait plus discret.

## E3 — moyenne — sauts, piliers et glace : la poussée est surtout aérienne, sans le dire

`src/domaine/vent.rs:283-297` (`poussee`), `src/jeu/vent.rs:177`.

La poussée s'applique de la même façon au sol et en l'air. Au sol, le frottement la réduit à ~10 % de
la marche (jouable) ; en l'air, elle atteint vite sa limite : **0,6 bloc de dérive par saut à force 1,
jusqu'à 1,2 bloc à force 2 avec rafale**. Sur la glace (frottement 0,98), elle est 4 à 6 fois plus
forte qu'au sol ordinaire — et la glace est justement dans les biomes venteux (pentes enneigées, pics
gelés, pics de glace en tempête).

Scénarios :
- monter en pilier (sauter et poser un bloc dessous), réflexe de construction et de fuite, à Y > 140
  ou sur un sommet : le joueur retombe à côté de son pilier ;
- traverser un pont d'un bloc de large en sautant par-dessus un trou, ou un parcours sur un sommet :
  chute sans autre signe que la poussière ;
- traverser une étendue de glace compactée aux pics gelés : le joueur glisse en continu.

Correction (au choix, à petit coût) : appliquer en l'air une part réduite (par exemple 0,5) via
`entity.on_ground(host)` (disponible dans l'API), ou plafonner la vitesse « dans le vent » plus bas
en l'air ; et dire le danger dans le texte d'annonce (voir E8 : « gare aux sauts près du vide »).
À vérifier en jeu : qu'accroupi le joueur reste bien retenu au bord d'un bloc malgré la vitesse posée
par `set_local_player_velocity` (le jeu de base retient un joueur accroupi au bord, mais seulement si
Horizon passe aussi cette vitesse par la même retenue) ; si oui, le dire au joueur, c'est la parade
la plus utile.

## E4 — moyenne — échelles, lianes et vol en élytres ne sont pas exclus

`src/jeu/vent.rs:194-200` (`peut_etre_pousse`).

Sont exclus : spectateur, vol créatif, monture, eau. Pas exclus :
- **échelle, lianes, échafaudage** : un vent de travers déporte le joueur hors de la largeur de
  l'échelle ; sur l'échelle extérieure d'une tour, il tombe. La colonne d'une échelle n'arrête pas le
  mouvement (`MOTION_BLOCKING`), donc `a_decouvert` la voit à découvert ;
- **vol en élytres** : chaque tic ajoute jusqu'à 0,016 × f de dérive de travers ; sur un vol de
  plusieurs secondes, la trajectoire part de côté sans annonce (la condition « déjà plus vite que le
  vent » ne protège que dans le sens du vent).

Correction : ajouter `!entite.is_climbing(host).unwrap_or(false)` et
`!entite.is_gliding(host).unwrap_or(false)` (les deux existent dans l'API générée). Si l'on veut
garder le vent en élytres, le réduire et le documenter.

## E5 — moyenne — le souffle est le son des élytres : trompeur, et peut-être en couches

`src/jeu/vent.rs:133` (`SOUFFLE`), `:185`, `:217-222`.

`minecraft:item.elytra.flying` est le son que les joueurs associent au **vol** : à pied, il fait
croire qu'on porte des élytres ou qu'un autre joueur vole à côté. De plus, c'est dans le jeu de base
un son long, fait pour boucler (le jeu le module selon la vitesse) ; joué en coup unique, à hauteur
0,6 (donc ~1,7 fois plus long), il peut durer bien plus que l'intervalle entre deux rafales annoncées
(une toutes les ~20 s en moyenne d'après `valeur_rafale` : 30 % de pas forts, pas de 4 s) et les
souffles s'empilent. À vérifier en jeu : la durée réelle à hauteur 0,6 et l'effet de deux souffles
superposés.

Correction : préférer un son sans sens déjà appris (par exemple un son d'ambiance de vent si le pack
en a un, sinon garder celui-ci mais en coupant le souffle des rafales à une fois toutes les 30 s et
en baissant la hauteur à 0,8 pour raccourcir). Le son de montée (0,6 de volume) reste utile.

## E6 — moyenne — la poussière ne dit peut-être pas le sens du vent

`src/jeu/vent.rs:225-240` (`poussiere`).

Le code donne aux grains une vitesse dans le sens du vent (`[dx * v, 0, dz * v]`), et c'est ce qui
devrait montrer **d'où vient le vent**. Dans le jeu de base, `white_ash` (cendre des deltas de
basalte) **ignore la vitesse fournie** : son fournisseur tire sa propre petite vitesse au hasard, et
les grains tombent doucement en tous sens. À vérifier en jeu dans Horizon ; si c'est le cas, le signe
dit « il y a du vent » mais pas « il vient de là ».

Correction : vérifier en jeu ; si la vitesse est ignorée, prendre une particule qui la respecte
(`minecraft:cloud` en petit nombre, ou `minecraft:white_smoke`), ou garder `white_ash` pour la
couleur et ajouter quelques grains d'une particule qui file. Le nombre (jusqu'à ~40 grains/s à force 2
avec rafale, rayon 8 blocs) est raisonnable.

## E7 — moyenne — `/survie meteo` dit une direction là où il n'y a pas de vent, et « faible » pousse

`src/jeu/vent.rs:26`, `:107-120` (`ligne_meteo`) ; `outils/contenu.py:1609-1611`.

- Dans le Nether, l'End, ou en spectateur, `du_joueur` rend `None`, remplacé par
  `VentJoueur::default()` (force 0, **cap 0**) : `/survie meteo` affiche **« Vent ici : du nord ; pas
  assez fort pour pousser. »** Dans une grotte (`sous_terre`), le cap du jour est calculé et la ligne
  dit « Vent ici : d'ouest ; … » sous 40 blocs de roche.
- Le cas `Nul` passe la **direction** au `%s` de `vent_sans_poussee`, si bien que la phrase
  « Vent ici : d'ouest ; pas assez fort pour pousser » n'a pas d'adjectif ; le texte
  `vent_niveau_nul` (« calme ») n'est jamais employé (texte mort).
- Le niveau `Faible` (0,02 à 0,4) passe par `vent_ici` : « Vent ici : faible, d'ouest, en rafales ;
  il pousse à découvert, … » alors qu'à ce niveau ni poussière ni souffle, et que la poussée est
  imperceptible.
- Dans une forêt dense un jour de tempête, la première ligne dit « vent moyen 40 km/h » et la
  ligne du vent « pas assez fort pour pousser » : le joueur ne comprend pas pourquoi.

Correction :
- ne pas rendre de ligne (ou une ligne « pas de vent ici ») hors de la surface : faire rendre à
  `ligne_meteo` `None` quand le joueur n'est pas dans l'Overworld ou est sous terre (le serveur le
  sait déjà dans `du_joueur`) — par exemple un champ `surface: bool` dans `VentJoueur`, ou rendre
  `None` si `v == VentJoueur::default()` ;
- textes proposés :
  - `vent_sans_poussee` → `("Vent ici : calme ; rien ne vous pousse.", "Wind here: calm; nothing pushes you.")` (sans `%s`) ;
  - nouveau `vent_couvert` pour un biome abrité → `("Vent ici : le couvert des arbres l'arrête ; rien ne vous pousse.", "Wind here: the trees break it; nothing pushes you.")` ;
  - `Faible` → `vent_faible` : `("Vent ici : faible, %s ; il ne vous déporte guère.", "Wind here: light, %s; it barely moves you.")` ;
  - supprimer `vent_niveau_nul` s'il reste inutilisé.

## E8 — basse — « Le vent forcit, d'ouest » : tournure maladroite ; l'anglais aussi

`outils/contenu.py:1603-1604` ; `assets/realistic_survival/lang/fr_fr.json:388`, `en_us.json` (même clé).

Avec substitution : « Le vent forcit, d'ouest : à découvert, il vous pousse. Accroupi, vous tenez
mieux. » La direction en apposition sonne faux ; le français dit « le vent d'ouest forcit ». Le texte
ne dit pas non plus qu'un abri l'arrête, ni le danger près du vide. En anglais, « The wind is rising,
from the west: out in the open it pushes you. » est lourd.

Textes proposés (les `%s` sont les mêmes : `du nord`, `d'ouest`… / `from the north`…) :
- fr : `"Le vent %s forcit : à découvert, il vous pousse, surtout dans les sauts. Accroupi ou derrière un mur, vous tenez."`
  → « Le vent d'ouest forcit : … », « Le vent du nord-est forcit : … » (accord correct pour les huit) ;
- en : `"Wind picking up %s: in the open it pushes you, most of all mid-jump. Crouch or get behind a wall."`
  → « Wind picking up from the west: … ».

## E9 — basse — lignes de `/survie meteo` : redite et sens de la poussée

`outils/contenu.py:1605-1608`.

- `vent_ici_abri` : « … ; vous êtes à l'abri là où vous êtes. » — « êtes » deux fois.
- `vent_ici` ne dit pas **vers où** pousse le vent ; « d'ouest » demande au joueur de faire la
  conversion (et de connaître son orientation, que le jeu ne montre qu'à F3).

Textes proposés :
- `vent_ici_abri` : `("Vent ici : %s, %s, en rafales ; à l'abri, il ne vous pousse pas.", "Wind here: %s, %s, gusty; you are sheltered from it here.")` ;
- `vent_ici` : `("Vent ici : %s, %s, en rafales. À découvert, il vous pousse ; accroupi ou derrière un mur, beaucoup moins.", "Wind here: %s, %s, gusty. In the open it pushes you; crouch or get behind a wall.")` ;
- option : un troisième `%s` « vers l'est » / « towards the east » (huit textes `vent_vers_*`).
- anglais : `from the north-east` → `from the northeast` (orthographe des fichiers `en_us`).

## E10 — basse — l'abri d'un mur n'est que d'un bloc, ce que personne ne sait

`src/jeu/vent.rs:204-213` (`a_decouvert`) ; `src/domaine/reglages.rs:740` (« Un toit ou un mur au
vent l'arrête »).

Le mur protège seulement s'il est **dans le bloc juste au vent** et haut d'au moins deux blocs au-dessus
des pieds. Un joueur qui monte un brise-vent et se tient à deux blocs derrière reste poussé, et
`/survie meteo` (qui juge l'abri par le ciel visible, `env.ciel_visible`) dit « il pousse à
découvert » sans dire que le mur est trop loin.

Correction : soit étendre l'ombre du mur à 2 ou 3 blocs au vent (trois colonnes lues au lieu d'une,
coût faible), soit dire la règle : dans la documentation du réglage et dans l'annonce
(« un mur de deux blocs, juste au vent, vous abrite »).

## E11 — basse — le réglage `[vent]` : documentation à compléter

`src/domaine/reglages.rs:735-743`.

- Les noms de biomes ne sont pas ceux que voit le joueur francophone : le jeu dit « collines
  venteuses », « forêt venteuse », « savane venteuse » (le mod lui-même écrit « collines venteuses »
  dans les infobulles de l'orge et du seigle, `fr_fr.json:166-167`) ; la savane venteuse manque à la
  liste.
- Les altitudes des biomes d'altitude (Y 100 à 130) et la rampe générale (Y 140 à 170, puis +30 %
  jusqu'à Y 200) ne sont pas dites ; un administrateur qui veut savoir si sa ville à Y 150 sera
  ventée ne peut pas le deviner.
- `force = 0` et `actif = false` font la même chose pour le joueur ; dire lequel préférer (par
  exemple « `actif = false` coupe aussi la ligne de `/survie meteo` »).
- « Il suit la difficulté (x1, x1,2, x1,4) » : nommer les difficultés comme ailleurs dans le fichier
  (« accessible x1, moderee x1,2, exigeante x1,4 »).
- « demande le module météo » : écrire la clé (`[modules] meteo = true`).

Texte proposé :

```
[vent]
# Un vent fort pousse le joueur à découvert, là où c'est vraisemblable : collines, forêt et savane
# venteuses, sommets, pentes enneigées, côtes rocheuses ; prairie d'altitude, bosquet et cerisaie
# au-dessus de Y 100 ; tout biome de surface au-dessus de Y 140 ; et en tempête la mer, les plages
# et les plaines enneigées (vent modéré partout ailleurs en surface). Jamais en jungle, en forêt
# dense, dans les marais, au désert, en savane ni sous terre. Un toit, ou un mur de deux blocs
# juste au vent, l'arrête ; accroupi, on n'en prend qu'un tiers. Il suit la difficulté
# ([general] difficulte : accessible x1, moderee x1,2, exigeante x1,4) et demande
# [modules] meteo = true.
actif = true                  # false : plus de poussée ni de ligne du vent dans /survie meteo
force = 1.0                   # multiplie la poussée, de 0 (aucune) à 2
```

Le message d'erreur hors bornes (« vent.force = 3 est hors bornes (attendu : de 0 à 2) ») est clair ;
rien à changer.

## E12 — basse — deux « vents » qui ne se parlent pas, et ce qui manque au HUD et au carnet

`src/jeu/commandes.rs:84-88`, `src/jeu/hud/textes.rs:209-229`.

- Le médaillon et l'onglet « Saison et météo » du carnet montrent déjà « Vent 40 km/h » (le vent qui
  refroidit). Ce vent-là ignore le biome : aux collines venteuses par temps calme, le médaillon ne dit
  rien (ou « Vent 8 km/h ») pendant que le joueur est poussé ; dans une forêt dense, il peut dire
  « Vent 40 km/h » sans aucune poussée.
- `/survie meteo` écrit ses premières lignes en français en dur (`commandes.rs:548-592`) et la ligne
  du vent est traduite : un joueur anglophone lit un mélange de deux langues (défaut antérieur au
  lot, que le lot rend visible).

Correction à petit coût : quand la poussée se sent (`force >= SENSIBLE` et à découvert), ajouter au
médaillon le niveau et la direction (« Vent fort, d'ouest ») à la place ou à la suite des km/h ; une
ligne dans l'onglet « Saison et météo » du carnet : « Vent qui pousse : fort, d'ouest — accroupi ou à
l'abri, il ne vous emporte pas. » Pas besoin de nouvel élément graphique.

## E13 — basse — le bâtisseur en créatif, au sol, est poussé

`src/jeu/vent.rs:194-200`.

Seul le **vol** créatif est exclu. Un administrateur qui construit en créatif, debout sur son
chantier à Y 150 ou sur un sommet, est déporté à chaque saut. Correction : exclure aussi
`player.is_creative(host)` (disponible dans l'API), comme le mod le fait déjà pour les
avertissements (`serveur.rs`, `avertir`, paramètre `creatif`).

---

## Ce qui va bien

- Montée lissée sur 4 s, annonce sonore 1,5 s avant chaque rafale : le joueur n'est jamais poussé
  d'un coup.
- Plafonds bornés (0,12 bloc/tic, force 2) : la poussée déporte, elle ne projette pas ; au sol, la
  marche à contre-vent reste aisée.
- Le couvert des arbres, les feuilles et les vitres comptent comme toit : vraisemblable et lisible.
- Le réglage `[vent]` est simple (deux clés) et l'erreur hors bornes dit les bornes.

## Résumé (5 lignes)

1. Haute : l'annonce n'existe qu'au passage à Fort ; le cas par défaut (collines venteuses calmes, plaine en tempête = Modéré) pousse sans jamais rien expliquer (E1), et sortir d'un abri dans le vent fort n'annonce rien (E2).
2. Moyenne : la poussée est surtout aérienne (0,6 à 1,2 bloc de dérive par saut) et forte sur la glace ; échelles et élytres ne sont pas exclus (E3, E4) — `on_ground`, `is_climbing`, `is_gliding` existent dans l'API.
3. Moyenne : signes à vérifier en jeu — son des élytres trompeur et peut-être superposé, cendre `white_ash` qui ignore probablement la vitesse donnée (E5, E6).
4. Textes : `/survie meteo` dit « du nord » dans le Nether et une direction sous terre, « calme » est mort, « faible » prétend pousser ; « Le vent forcit, d'ouest » à refaire en « Le vent d'ouest forcit » ; textes fr/en proposés (E7 à E9).
5. Basse : abri d'un mur limité au bloc voisin, doc `[vent]` à compléter (noms de biomes du jeu, altitudes, clés), médaillon « Vent km/h » sans lien avec la poussée, créatif au sol poussé (E10 à E13).
