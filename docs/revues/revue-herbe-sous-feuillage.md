# Revue : l'herbe gardée sous la neige des feuillus (17/12/2026)

Commit : `a587778`.

Défaut vu en jeu (mod 64bf489, forêt, monde d'essai) : après un hiver enneigé, des plaques d'herbe
étaient devenues de la terre près des arbres (exemple : x de -6 à 2, z de 18 à 19, y 63), alors que
`/survie sol` comptait 8 460 herbes gardées sous la neige.

## Cause

Le mod pose sa neige à deux endroits : à découvert, et au sol sous la cime des feuillus caducs
(chêne, bouleau, chêne noir, chêne pâle, érable ; revue E2 du lot « sol », `passer_la_neige`). Il ne
gardait l'herbe que si la lumière du ciel valait 15 juste au-dessus de la neige. Sous une cime, le
feuillage atténue cette lumière : elle y est sous 15, le jeu reprenait la main et changeait l'herbe
en terre à son tic aléatoire (`SpreadingSnowyDirtBlock.canBeGrass`, faux sous 2 couches et plus).

Deux autres pistes, écartées d'après le code :
- une neige du mod au-delà de `COUCHES_MAX` (4) : impossible. `couches_voulues` plafonne à 4,
  `neige_apres` ne fait que garder une neige plus épaisse, et le temps écoulé (`ecoule_rangee`, saut
  de jours) ne sert qu'à la fonte ;
- une herbe changée en terre par autre chose que le tic aléatoire : le mod n'écrit jamais de terre
  (`poser` n'écrit que neige, air, litière et paillage) ; côté jeu, seule la pousse d'un arbre met de
  la terre sous son tronc (un à quatre blocs, pas des plaques).

## Correction

- `src/domaine/sol.rs` :
  - `couches_du_mod` : une neige de 2 à `COUCHES_MAX` couches. Elle sert à `herbe_gardee_sous` et à `apparition_sur_la_neige`.
  - `ciel_par_le_feuillage` : en montant au-dessus de la neige, on ne traverse que l'air, le feuillage de la nature, le bois d'un arbre, la liane, la mousse pendante et la neige posée sur une branche. Il faut atteindre un air qui voit le ciel après avoir traversé au moins un feuillage caduc. Un toit, un feuillage posé par un joueur, une charpente sans feuillu, un bloc illisible, ou plus de `HAUTEUR_VERS_LE_CIEL` (32) blocs : le jeu décide.
  - `traverse_vers_le_sol` traverse aussi `minecraft:pale_hanging_moss`.
  - Deux tests : `sous_un_feuillage_l_herbe_est_gardee` et `sous_un_toit_le_jeu_decide_comme_avant`.
- `src/jeu/sol.rs` :
  - `herbe_sous_la_neige` remplace `herbe_gardee`. Le cas sans neige du mod sort sans autre lecture. À découvert (ciel à 15 juste au-dessus de la neige), une seule lecture de lumière, comme avant. Sinon, la montée.
  - L'enum `Herbe` dit ce que devient l'herbe.
  - Trois mesures nouvelles, affichées par `/survie sol` : herbe gardée sous un feuillu, herbe laissée au jeu sous 2 à 4 couches, et pire temps du crochet.

Le texte de `/survie sol` (`sol_bilan`) passe de 20 à 23 valeurs. Les fichiers de langue sont
générés par `outils/contenu.py`, que ce lot ne touche pas : l'entrée nouvelle est remise à la session
qui régénère les langues. D'ici là, le test `les_textes_du_sol_sont_dans_les_deux_langues` échoue
(20 trous au lieu de 23) ; avec l'entrée remise, il passe (vérifié sur une copie).

Les constats sont corrigés dans la copie de travail ; la session de publication fait les commits.

## Trois revues adverses

Aucun bloquant.

| # | Revue | Gravité | Constat | Suite |
|---|---|---|---|---|
| F1 | fonctionnel | majeur | Sous un chêne pâle, la mousse pendante arrêtait la montée : même défaut pour cette essence | Corrigé : `pale_hanging_moss` dans `traverse_vers_le_sol` (vaut aussi pour la neige et la litière sous les branches) ; cas `chene_pale` dans le test |
| F2, E1 | fonctionnel, ergonomie | majeur | La première version gardait l'herbe sous tout feuillage, alors que le mod ne neige au sol que sous les feuillus caducs : une neige posée par un joueur sous un sapin gardait l'herbe, et le compteur mêlait les deux | Corrigé : un feuillage caduc de la nature doit être traversé (`feuillage_caduc`) ; cas `sapin` du test : le jeu décide |
| F3, C1 | fonctionnel, cyber | mineur | Coût : trois appels à l'hôte par bloc monté, plus la lumière pour chaque air (jusqu'à environ 130 par tic) | Corrigé : `persistent` n'est lu que pour un feuillage ; la lumière du ciel n'est lue qu'au premier air au-dessus d'un bloc (une lumière de 15 descend dans l'air sans perte), jamais dans l'air juste au-dessus de la neige ; test des lectures (`lus`). Au pire (puits de 32 blocs d'air sous une cime), environ 70 appels, seulement pour une herbe sous 2 à 4 couches. L'arrêt après N airs de suite proposé en C1 est écarté : la borne de 32 blocs suffit, et un puits sous une cime reste un endroit où le mod neige |
| F4, C3 | fonctionnel, cyber | mineur | Le cas du toit de verre ne prouvait rien : le verre n'atténue pas le ciel, la serre passe par la voie à découvert (comportement d'avant, inchangé) ; l'adaptateur n'a pas de test | En partie : cas du verre retiré. La règle de lecture de la lumière est passée dans le domaine (fermeture `voit_le_ciel`) et testée. L'adaptateur, faute de faux `LevelHost` dans le dépôt, est laissé à l'essai en jeu |
| F5 | fonctionnel | mineur | `VersLeCiel` répétait `AuDessus` ; règle « 2 à 4 couches » écrite deux fois | Corrigé : `AuDessus` réutilisé, `VersLeCiel` retiré ; `couches_du_mod`. Fondre `ciel_par_le_feuillage` et `sous_un_arbre_caduc` en une règle est écarté : la litière juge le premier bloc au-dessus du sol, la neige le chemin jusqu'au ciel |
| F6 | fonctionnel | info | `Option<bool>` peu lisible | Corrigé : enum `Herbe` |
| F7, E7, C6 | tous | info | 32 blocs ne couvrent pas un grand arbre de jungle ; une cime au ras du haut du monde | Corrigé dans la doc de `HAUTEUR_VERS_LE_CIEL` : la règle ne vaut plus que pour les feuillus, dont la cime est bien plus basse ; au-delà, le jeu décide |
| F8 | fonctionnel | info | Les deux autres pistes ne tiennent pas (voir « Cause »). Hors du lot : une colonne dont le bit `neige_sous_feuillus` reste levé après l'abattage de l'arbre est passée deux fois par tic, et sa neige fond deux fois plus vite | Écarté de ce lot : signalé à l'auteur |
| E2 | ergonomie | majeur | Le défaut lui-même (une herbe sous la neige du mod rendue au jeu) ne se voyait pas | Corrigé : mesure `HerbeLaissee`, « laissée au jeu sous 2 à 4 couches » dans `/survie sol` |
| E3 | ergonomie | mineur | « sous la cime d'un arbre » se lit « près du sommet » | Corrigé : « sous un feuillu » / « under a broadleaf tree » |
| E4 | ergonomie | mineur | Le « dont » pouvait dépasser le total entre deux lectures | Corrigé : compté avant le total, lu borné par le total |
| E5 | ergonomie | info | `sol_bilan` est une seule phrase de 600 caractères | Écarté de ce lot : la forme existait avant ; à proposer à l'auteur (une ligne par sujet) |
| E6 | ergonomie | info | Le compte rendu du lot « sol » dit « à ciel ouvert » | Ce compte rendu-ci dit l'extension ; l'ancien reste tel quel |
| C2 | cyber | mineur | Le pire temps du crochet de l'herbe ne se voyait pas | Corrigé : mesure `PireHerbeNanos`, « µs au pire » dans `/survie sol` |
| C4 | cyber | mineur | Des bûches ou une neige empilée par un joueur, sous une cime naturelle, se traversent comme un arbre : l'herbe y est gardée | Écarté : effet seulement cosmétique (le mod garde de l'herbe, il n'en retire à personne), et il faut une cime caduque de la nature au-dessus |
| C5 | cyber | info | Un feuillage d'un autre mod sans propriété `persistent` passe pour naturel | Écarté : seul l'érable d'un autre mod compte comme feuillu caduc ; aucun autre mod n'est prévu |

## Essai en jeu (à faire, pas fait : le jeu était pris par d'autres sessions)

- Sous des chênes, bouleaux, chênes noirs et chênes pâles enneigés (2 à 4 couches au sol), laisser
  passer plusieurs jours de jeu : l'herbe reste de l'herbe ; dans `/survie sol`, « dont … sous un
  feuillu » augmente.
- Sous un toit de planches, une neige de 3 couches posée à la main : l'herbe devient de la terre,
  « laissée au jeu » augmente.
- Sous un sapin, une neige de 3 couches posée à la main : le jeu décide (terre).
- Le pire temps de « herbe sous la neige » reste de l'ordre de quelques dizaines de µs.
- La serre (toit de verre) garde l'herbe comme avant.

## Les plaques de terre déjà là

Le correctif ne change pas la terre en herbe. D'après la règle du jeu (`SpreadingSnowyDirtBlock`),
une herbe éclairée (lumière au moins 9 au-dessus d'elle) étend l'herbe, à son tic aléatoire, à une
terre voisine (un bloc autour, de 3 plus bas à 1 plus haut) qui n'est pas sous 2 couches de neige ou
plus. Les plaques étroites bordées d'herbe repoussent donc d'elles-mêmes, du bord vers le centre,
hors de l'hiver ; une plaque sans herbe voisine reste de la terre. Le mod ne bloque pas cette pousse
hors de sa neige.
