# Revue : la pièce froide à glace (17/12/2026)

Constat de Kolann : « il faut que se soit plus efficace, j'ai utiliser beaucoup de glace bleu et la
température a du mal a se maintenir ». Mesures de son monde (`/survie chaleur`, printemps, dehors
5 à 8 °C, frigo sous terre) : une salle de 27 blocs d'air et une quinzaine de glaces bleues à 0 °C et
« +2,6 °C par minute » avec lui dedans ; un réduit de 8 blocs d'air entouré d'environ 40 glaces bleues
à -4 °C en entrant, « +12,4 °C par minute ». Or les vivres ne se conservent vraiment que sous 0 °C.

## Cause

Trois causes, dans l'ordre de leur poids.

1. **La glace échangeait avec l'air comme un mur ordinaire.** Une face de glace passait par un
   demi-bloc de glace (0,25 m²·K/W) puis le contact avec l'air (0,125) : 2,7 W/K, à peine plus
   qu'une face de terre (2,35 W/K). L'air d'une pièce close est la moyenne de ses faces, pondérée par
   ces conductances ; les murs de terre tiennent la température de la cave (12 °C), la glace bleue
   -8 °C. Pour descendre sous -4 °C, il fallait donc que presque toutes les faces de la pièce soient
   de la glace : d'où les 40 glaces bleues du réduit. Or une glace qui fond est à son plafond dans
   toute sa masse : sa face est à -8 °C (glace bleue), sans demi-bloc à traverser.
2. **Le coffre ne prenait pas la température de la pièce.** Un coffre est un bloc plein pour la
   simulation ; la température de ce qu'il garde se lisait à sa position (`piece_suivie`), qui ne
   rend que l'air. Elle retombait donc sur la température du lieu (la cave, 12 °C) : même dans un
   frigo à -5 °C, les vivres vieillissaient comme dans la cave.
3. **L'affichage de la tendance grossissait un saut d'une seconde.** `/survie chaleur` montrait une
   moyenne glissante de l'écart d'une seconde multiplié par 60. L'air d'un réduit rejoint son nouvel
   équilibre en deux secondes de jeu : quand le joueur entre, la pièce prend 2 °C d'un coup puis
   s'arrête, et l'affichage disait « +12 °C par minute » (un saut ΔT se lit 6 × ΔT). Les chiffres de
   l'auteur collent : +12,4 pour un saut de 2 °C, +2,6 pour 0,4 °C, +4,3 pour 0,7 °C.

Réponses aux questions posées :
- **La glace échange-t-elle trop peu avec l'air ?** Oui, c'est la cause principale (point 1).
- **Le sol et les murs de terre la réchauffent-ils ?** Ce sont eux qui chauffent la pièce, par la
  cave à 12 °C ; c'est juste et ce n'est pas changé. La glace bleue ne s'y vide pas : sous 0 °C
  autour d'elle, elle ne fond pas du tout (voir « Reste incertain »).
- **Le joueur pèse-t-il trop sur une petite pièce ?** Non : la capacité de l'air (1 200 J/K par bloc)
  est la vraie. Ce que le joueur ajoute à la longue vaut 100 W divisés par la conductance totale de
  la pièce : 1,7 °C dans le réduit avant, 0,7 °C après, puisque la glace échange mieux.
- **Le pas ×72 rend-il le réchauffement trop rapide ?** Il ne change pas le palier, seulement la
  vitesse pour l'atteindre (deux secondes de jeu) ; c'est l'affichage qui en faisait une pente
  (point 3).
- **Le coffre compte-t-il ?** Comme bloc de bois, il ne pèse rien sur l'air ; mais il ne lisait pas
  l'air de la pièce (point 2).

## Ce qui change

- `src/domaine/thermique.rs` :
  - `demi_resistance` : une glace qui a une réserve et se tient à son plafond n'a plus de demi-bloc
    à traverser vers l'air ou vers un autre matériau **plus chaud que son plafond** (`FR-M1`) ; sa
    face est à son plafond. Contre une autre glace (ou face à un voisin plus froid que son plafond),
    elle garde son demi-bloc, et aucune face entre deux blocs pleins ne descend sous `R_FACE_MIN`
    (0,02 m²·K/W après `FR-m2`) : voir B1 plus bas. Plus froide que son plafond (l'hiver), elle
    conduit comme avant. Seules la glace, la glace compactée et la glace bleue sont touchées (la
    glace givrée n'a pas de réserve).
  - `RESERVE_GLACE` passe de 50 à 115 MJ, pour garder les durées du cahier (tableau plus bas).
    L'ancienne valeur est nommée `RESERVE_GLACE_AVANT_FRIGO` ; `RESERVE_GEL` en reste le huitième
    (6,25 MJ) : le gel de l'eau ne change pas.
  - `FONTE_SOUS_ZERO` (0 aujourd'hui) : part de la chaleur absorbée qui fait fondre une glace quand
    ce qui l'entoure est sous 0 °C, reliée au calcul de la fonte dans `Zone::pas`. À 0, la règle
    du 14/12/2026 ne change pas ; Kolann la réglera.
  - `Zone::air_contre` : la pièce close la plus froide contre un rangement plein, les faces vers le
    dehors ignorées ; `None` s'il ne touche aucune pièce close.
- `src/jeu/thermique.rs` :
  - `lire_zones` : une seule règle pour lire une température dans les zones suivies ; quand
    plusieurs zones voient la position, celle dont le centre est le plus proche répond (puis la plus
    petite origine). `piece_suivie` et `rangement_suivi` passent par elle.
  - la tendance de `/survie chaleur` (`noter_tendance`) : l'écart sur la dernière minute de jeu
    (rejoint continûment la fenêtre complète à 60 s, sans saut à 30 s après `FR-m1`) ; l'historique
    se vide hors d'une pièce close, quand la pièce change (autre volume) et après une nuit de
    sommeil.
- `src/jeu/serveur.rs` : `temperature_de_stockage` (coffres, tonneaux) lit `rangement_suivi`, sinon
  le climat du lieu (`stockage_suivi_ou_lieu`).
- `src/jeu/etat.rs` : la pièce jointe de la glace passe en version 4 ; une glace entamée des
  versions 2 et 3 prend la nouvelle réserve en gardant sa part fondue (`migrer_glace_v3`).
- Tests (en plus de ceux de la première passe, toujours là) : `deux_glaces_voisines_fondent_dans_une_piece_chaude`,
  `un_cube_de_glace_fond_dans_un_air_doux`, `un_rangement_prend_la_piece_close_la_plus_froide`,
  `la_tendance_repart_dans_une_autre_piece`,
  `les_temperatures_suivies_viennent_de_la_zone_la_plus_proche`,
  `un_rangement_non_suivi_prend_le_climat_du_lieu`,
  `une_glace_entamee_d_avant_le_frigo_garde_sa_part_fondue`. Tableau de réglage :
  `cargo test --lib tableau_des_frigos -- --ignored --nocapture`.

## Chiffres avant et après

Modèle des essais : zone du jeu (25 × 19 × 25), terre jusqu'à quatre blocs au-dessus de la pièce,
dehors 6,5 °C, cave 12 °C, pas de vent. « Arrivée » : l'équilibre de la pièce quand le joueur arrive ;
« 30 s » : après 30 secondes de jeu avec lui dedans.

| Pièce | Avant : arrivée / 30 s | Après : arrivée / 30 s |
|---|---|---|
| Cas 3 : 25 blocs d'air, 15 glaces bleues au sol, coffre | -2,7 / -2,2 °C | -5,7 / -5,4 °C |
| Cas 4 : réduit de 8 blocs, 36 glaces bleues (murs et plafond) | -6,8 / -5,1 °C | -7,7 / -7,0 °C |
| Cas 4 en entrant (porte ouverte 2 s) : équilibre, porte refermée, 30 s dedans | -6,7 ; -1,4 ; -4,8 °C | -7,6 ; -4,8 ; -6,9 °C |
| Petit frigo : 8 blocs d'air, 10 glaces bleues, coffre au mur | -3,8 / -2,1 °C | -6,4 / -5,4 °C |
| Salle de 30 blocs, 10 glaces bleues, sans torche | -1,9 / -1,3 °C | -5,2 / -4,8 °C |
| Même salle, une torche | -1,3 °C | -4,9 °C |
| Même salle, trois torches | -0,1 °C | -4,3 °C |
| Salle, 15 glaces bleues | -3,0 °C | -5,9 °C |
| Salle, 10 glaces compactées | 1,2 °C | -1,1 °C |
| Salle, 10 glaces | 3,1 °C | 1,4 °C |
| Petit frigo, glace compactée / glace | -0,2 / 2,1 °C | -1,9 / 0,8 °C |
| Salle sans glace | 8,3 °C | 8,3 °C |

La hiérarchie glace < glace compactée < glace bleue tient partout. Un coffre dans le mur du frigo
lit maintenant l'air du frigo ; avant, la température de la cave.

Après la correction de B1, le tableau des frigos est identique au dixième de degré : entre deux
glaces à leur plafond, à la même température, rien ne passe, quelle que soit la conductance. Dix
glaces bleues tiennent toujours sous 0 °C (salle de 30 blocs : -5,2 °C ; petit frigo : -6,4 °C).
B1 ne changeait que la fonte, qui est maintenant comptée.

Durées de fonte d'un bloc seul dans une maison de pierre (`durees_de_fonte`), inchangées à quelques
pour cent près :

| | Glace | Compactée | Bleue |
|---|---|---|---|
| Printemps 15 °C, avant | 3,1 j | 10,2 j | 32,0 j |
| Printemps 15 °C, après | 3,0 j | 10,1 j | 31,5 j |
| Été 25 °C, avant | 1,9 j | 6,8 j | 22,9 j |
| Été 25 °C, après | 1,9 j | 6,7 j | 22,5 j |

## Ce qui ne change pas

Rien ne bouge pour les blocs sans glace : chauffage des maisons, cheminées, poêle, igloo de neige,
corps du joueur (100 W), capacité de l'air, pas de temps, mélange par une porte ouverte, gel des
mares et de la mer (`RESERVE_GEL` gardé). L'empreinte de la zone de jeu (28,749187 °C) est la même.
La glace plus froide que son plafond (l'hiver) conduit comme avant. Aucun texte montré au joueur
n'est changé.

## Reste incertain

- **Une glace bleue sous 0 °C ne fond jamais.** La règle d'avant (elle ne fond que si ce qui
  l'entoure est en moyenne au-dessus de 0 °C) fait qu'un frigo de glace bleue qui tient l'air sous
  0 °C ne consomme plus sa glace : c'était déjà vrai avant pour les pièces de glace bleue sous 0 °C,
  et la correction rend ces frigos plus nombreux. Le cahier dit pourtant qu'il faut regarnir la
  pièce froide. À trancher par Kolann : compter la chaleur que la glace absorbe même sous 0 °C
  quand le dehors est au-dessus de 0 °C, par exemple.
- **Le monde de Kolann n'est pas reproduit au bloc près** : le modèle des essais donne des pièces de
  1 à 3 °C plus froides que ses mesures d'avant (cas 3 : -2,7 contre 0 °C). L'écart vient sans doute
  de la forme exacte de ses pièces, de la pierre autour, de la porte qu'il venait d'ouvrir (en
  entrant, le réduit remonte de -6,7 à -1,4 °C avant la correction) ; à vérifier en jeu.
- **Le cahier** (§8.5 et le tableau « Pièce froide … vers 0 à 5 °C ») n'est pas mis à jour par cette
  revue : la pièce froide de glace bleue descend maintenant vers -5 °C, et un coffre en lit l'air.
- La tendance des 30 premières secondes dans une pièce est l'écart depuis l'entrée : elle sous-estime
  une pente qui commence. Une pièce reconnue à son volume : deux pièces de même volume visitées
  à la suite ne vident pas l'historique.

## Revues adverses (factorisation et fonctionnel, ergonomie, cybersécurité)

Lot commité dans `1d6233a` (puis fusionné avec les règles du froid dans `75fa762`). Chaque constat
ci-dessous correspond au code intégré dans `1d6233a`, complété par la contre-revue Q143 ci-après.

**Bloquant**

- **B1, la glace contre la glace ne fondait plus** : corrigé. Deux glaces voisines à leur plafond
  avaient une face de résistance nulle (0 + 0) ; `pas` rendait NaN, ramené au plafond par la borne,
  et le test de fonte était faux : une glace seule absorbait 184 MJ dans une pièce à 20 °C, deux
  glaces côte à côte 0 J. `demi_resistance` prend maintenant le bloc d'en face et garde le
  demi-bloc d'une glace contre une glace ; `faces` borne toute face entre deux blocs pleins à
  `R_FACE_MIN` (0,05 m²·K/W). Mesures après : une glace seule 49 MJ en une journée dans la maison
  de pierre à 20 °C, deux glaces 74 MJ ; un cube de 3 × 3 × 3 dans l'air à 15 °C absorbe en deux
  jours 0,96 GJ (glace), 1,15 GJ (compactée), 1,47 GJ (bleue). Les deux tests échouent si l'on
  retire la correction.

**Majeurs**

- **Coffre** : corrigé (`Zone::air_contre`). Les faces vers le dehors ne comptent pas ; contre
  plusieurs pièces closes, la plus froide. Tests : coffre entre deux pièces, coffre dans un mur côté
  dehors, coffre au bord de la zone, tonneau fermé et ouvert. **Double coffre : non fait.** Le jeu
  ne transmet pas la propriété `type` du coffre à la lecture des blocs (`InfoBloc`) ; trouver l'autre
  moitié demanderait de l'y ajouter. Chaque moitié lit déjà la plus froide des pièces qu'elle
  touche, et les deux moitiés d'un coffre posé dans un frigo touchent la même pièce.
- **Tendance** : corrigé, avec un écart à la demande. L'historique se vide quand le volume de la
  pièce change et après une nuit (`nuit`). L'écart est ramené à la minute, mais seulement à partir
  de 30 s de fenêtre (`FENETRE_RAMENEE`) : ramené dès la première seconde, le saut de 2 °C du réduit
  où l'on entre se relirait « +120 °C par minute », puis « +12 °C par minute » après dix secondes,
  le défaut même que Kolann a relevé. Avant 30 s, l'écart depuis l'entrée est montré tel quel.
  Test : `la_tendance_repart_dans_une_autre_piece`.
- **Sauvegardes** : corrigé (`migrer_glace_v3`, version 4 de la pièce jointe). Une glace entamée
  notée avec 50, 200 ou 800 MJ prend 115, 460 ou 1 840 MJ, sa part fondue gardée
  (`total × nouvelle / ancienne`) ; sans cela, sa réserve n'était plus reconnue et elle repartait
  pleine. L'eau qui gèle et une réserve inconnue ne bougent pas ; une version 4 relue n'est pas
  convertie deux fois.

**Mineurs**

- Doc de `arrete_le_rayonnement` : corrigé, `demi_resistance` est remontée au-dessus.
- `rangement_suivi` et `piece_suivie` : corrigé, une seule règle (`lire_zones`). `air_suivi`,
  `conduit` et `piece_chauffee` gardent leur propre recherche : hors du sujet du frigo.
- Choix de zone déterministe : corrigé (centre le plus proche, puis la plus petite origine). Test
  `les_temperatures_suivies_viennent_de_la_zone_la_plus_proche`.
- `RESERVE_GEL` : corrigé, écrit d'après `RESERVE_GLACE_AVANT_FRIGO` avec sa raison.
- Tests de `rangement_suivi` et du repli de `temperature_de_stockage` : ajoutés. Le repli se teste
  par `stockage_suivi_ou_lieu`, la règle sans le jeu : le crate n'a pas d'hôte factice pour
  `ServerHost`.

**Laissés de côté, à la demande**

- Fonte de la glace sous 0 °C : règle inchangée, réglable par `FONTE_SOUS_ZERO` (0).
- Conservation (réfrigérateur, congélation) : `conservation.rs` non touché dans `1d6233a` (traité
  dans le lot froid `75fa762`).

## Contre-revue Q143 et correctifs (17/12/2026)

Relecture croisée indépendante sur `1d6233a` ; un commit par constat corrigé :

| Constat | Gravité | Sort | Commit |
|---|---|---|---|
| FR-M1 Oscillation numérique d'un mur de glace en hiver (`demi_resistance` tombait à 0 contre un voisin plus froid que le plafond) | majeure | Corrigé : `demi_resistance` ne tombe à 0 que si `t_voisin > plafond` ; test `glace_en_mur_d_hiver_converge_sans_osciller`. | `659bca2` |
| FR-M2 Un tonneau ouvert (`minecraft:barrel[open=true]`) était lu comme passable et perçait le mur du frigo | majeure | Corrigé : `barrel` exclu de `ouvert` et `passable_dans` (`src/jeu/lecture.rs`, `66ee438`) ; factorisation `est_ouvert`/`est_passable`/`info_de_texte` et test `un_tonneau_ouvert_reste_plein_dans_info_et_passable` dans `src/jeu/lecture.rs` (`8a7728f`). | `66ee438`, `8a7728f` |
| FR-m1 Saut discontinu ×2 de la tendance à 30 s (`FENETRE_RAMENEE`) | mineure | Corrigé : écart brut continu sur les 60 premières secondes, rejoint continûment la minute complète ; test mis à jour. | `bf2c914` |
| FR-m2 `R_FACE_MIN` (0,05) divisait par ~2,5 la conduction métal-métal ; FR-m3 renvoi doc `jeu::glace` périmé | mineure | Corrigé : `R_FACE_MIN` abaissé à `0,02` m²·K/W et renvoi mis à jour vers `jeu::etat`. | `3376236` |
| FR-o1 Bris d'égalité sur zones d'origine identique dépendant de l'ordre `HashMap` | observation | Corrigé : `uuid` ajouté comme troisième clé déterministe dans `lire_zones`. | `81f9864` |
| FR-m4 Traçabilité des commits dans ce compte rendu | mineure | Corrigé : commits `1d6233a`, `75fa762` et tableau ci-dessus ajoutés (`53396e0`, identifiant distingué de `FR-m3` dans le présent commit). | `53396e0` |
