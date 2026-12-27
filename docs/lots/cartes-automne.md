# Lot « cartes », l'automne

Les douze cartes de l'automne : effets, parades, défis `Action`, faveurs simples et doublées. Règles et valeurs dans
`domaine/cartes_automne.rs`, effets et gestes dans `jeu/cartes_automne.rs`, objet, textes et recette dans
`outils/contenu_automne.py`. Rien n'a tourné en jeu : la liste des essais est en bas.

## Ce qui est fait

| Carte | Effet | Parade codée | Défi |
|---|---|---|---|
| Les rhumatismes | Mouillé à plus de 40 % : 20 % de vitesse de minage en moins (30 puis 40 selon le rang), plus de course | Se sécher | A : 10 min d'affilée au Nether, un coup de chaleur remet à zéro. B : 3 min dans l'eau d'une grotte de soufre |
| Le mal du noir | Deux jours de suite à moins de 2 min de jour (3 puis 4) : fatigue de minage, ni cœur du bien nourri ni cœur de la nuit au chaud | 2 min dehors en plein jour le lèvent aussitôt | A : être à ciel ouvert à Y 200 ou plus pendant le lever. B : 8 lianes lumineuses à moins de 8 blocs du lit ; une baie plantée luit aussitôt |
| La brume | Vue à 32 blocs (21 puis 16) du soir au matin, et tout le jour sous 10 km/h de vent ; soleil, lune et étoiles voilés | Une lanterne à 8 blocs double la vue ; le vent la chasse de 18 à 25 km/h | A : le socle. B : un feu au-dessus de Y 100, en vue de la maison |
| La moisissure | Pain, grain et farine se gâtent 2 fois plus vite (2,5 puis 3) dans une pièce close sans grille, ou à l'air sous 90 % | Grille de cuivre, barreaux, pièce ouverte | A : 12 sels rangés dans les coffres et tonneaux de chez soi (`jeu/cartes_depots.rs`). B : 8 soufres brûlés chez soi, foyer ou feu de camp (`jeu/cartes_hiver.rs`) |
| Les grandes tempêtes | Trois tempêtes de 130 km/h ou plus ; 20 points de stress par bête d'élevage laissée dehors (30 puis 40) | Un toit ou un mur au vent | A : une bannière sur un sommet, au-dessus de Y 160, par 60 km/h. B : le socle |
| Les rats | À l'aube, 5 % du grain et du pain (7,5 puis 10) de chaque coffre posé sur la terre ou en lieu ouvert | Sol de pierre ou de bois et porte fermée, tonneau, chat apprivoisé à 16 blocs | A : un chat apprivoisé près d'un village, ramené vivant. B : un chat apprivoisé près d'une cabane de sorcière |
| Le mal du bois | Une bûche d'un arbre du pays (climats tempéré et froid, rives et îles) tombe en bois vermoulu | Planches d'avance, bois d'ailleurs | A : la souche sur un feu de camp de la mine, 3 min de garde. B : le remède sur 8 pousses |
| Les pillards | Le cor la veille, puis une patrouille au soir, tous les cinq jours : une bête et 8 vivres (12 puis 16) | Enclos fermé, chien, vivres à plus de 8 blocs sous le sol | A : le socle. B : un raid gagné dans un village |
| Les bêtes grasses | Une viande de plus par bête, une fourrure par bête à fourrure ; deux si doublée | | |
| La forêt généreuse | Pommes, baies et champignons fois 2 ; fois 3 si doublée | | |
| Le bon sel | Ce qui est salé, séché ou fumé pendant la faveur se garde 1,5 fois plus longtemps ; 2 si doublée ; le bonus reste sur l'objet | | |
| Le bon cap | La distance exacte (socle). Doublée : une construction qu'aucune carte ne montre, dite puis notée au carnet | | |

**Pièces jointes neuves**, en fin d'`etat.rs` : `cartes_automne` (souche au feu, pousses arrosées, dernière patrouille),
`cartes_poses` (bûches et champignons posés, par chunk), `cartes_noir` (lumière reçue, par joueur). Un monde sans elles
les lit vides.

**Commandes** (opérateurs) : `/survie automne` dit les jours des tempêtes, le soir de la prochaine patrouille, la lumière
reçue, la souche et les pousses ; `/survie automne essai cor|pillards|rats` joue l'évènement tout de suite.

## Mes choix

- **Arbre du pays** : la bûche touche, de bûche en bûche, quatre feuilles naturelles (`persistent=false`), ou une bûche
  malade coupée depuis moins de dix minutes : on peut commencer par le haut. Les bûches posées par un joueur sont retenues
  par chunk (4 096 au plus), que la carte soit en jeu ou non.
- **Bois vermoulu** : brûle comme un bâton au four, vaut une charge à la cheminée et au poêle (une bûche en vaut deux), et
  donne deux bâtons. Pas de charbon de bois.
- **Souche** : un feu de camp allumé dans la mine. Les secondes comptent si un joueur est à moins de 24 blocs. Feu éteint ou
  cassé : la souche tombe à côté, le temps déjà tenu reste acquis. Deux araignées des cavernes au plus toutes les 25 s,
  cinq à la fois.
- **Remède** : une seule fiole pour toutes les pousses, vidée à la dernière.
- **Pillards** : la carte commence un soir de cor, la première patrouille vient le lendemain. Ils sont 3 (4 ou 5, puis 6), à
  une quarantaine de blocs. Au bout de 90 s ils volent même s'ils n'ont pas trouvé la porte. Le voleur a 60 s, ou 56 blocs,
  pour s'enfuir : abattu avant, la bête et les vivres reviennent. Aucun joueur à moins de 96 blocs de chez lui : pas de
  patrouille ce soir-là.
- **Enclos fermé** : la bête, qui monte d'un bloc et descend de trois, ne peut pas s'éloigner de 14 blocs.
- **Tempêtes** : les dates tombent d'abord sur des jours de pluie. Elles se lèvent le matin et durent six heures. Une
  tempête de l'automne remplace celle que le mod tirait ce jour-là.
- **Mât** : une lecture par jour et par joueur ; au rang II il en faut deux.
- **Jour sans lumière** : une journée où le joueur a passé moins de 4 min en jeu ne compte pas. Un avis tombe en fin
  d'après-midi du premier jour sombre.
- **Phare** : la vue se juge du sol de la maison, à ciel ouvert, sinon son propre toit cacherait le feu. Il faut aussi
  10 blocs de plus que ce sol, pour une maison déjà haute, et 160 blocs au plus.
- **Rats** : arrondi à l'unité, au moins un grain dès huit. Les coffres du mod, du cuivre et piégés comptent ; pas le coffre
  de l'Ender, ni un coffre jamais ouvert.
- **Chat de la cabane** : tout chat apprivoisé à moins de 48 blocs de la cabane compte, sans lire sa robe.
- **Défi `Rapporter`** (tempêtes B) : laissé au socle, qui le gagne au retour. Le sel, le soufre et les baies demandent leur
  geste depuis la relecture de clarté (`docs/revues/revue-cartes-clarte.md`, C4).

## Écarts et manques

- Le bois redevient sain aussitôt la carte conjurée, et non en deux jours.
- Les arbres proches de la mine ne noircissent pas d'avance.
- Le tirage ne vérifie pas qu'un bois sain existe à portée avant « Le mal du bois » (garde-fou « Aucune partie bloquée »).
- « Enduit, serviette, chemins couverts » contre les rhumatismes : ce sont les objets déjà dans le mod.
- Les « repas d'expédition » n'existent pas dans cette branche. Leur code devra lire `cartes_automne::sans_bonus(uuid)`.
- Rats et pillards n'agissent que dans les chunks chargés, et ne visent que la maison d'un joueur dont le lit est à
  moins de 64 blocs de sa magnétite ; lui seul lit la position du coffre forcé par les pillards.
- Un champignon ou une bûche posés avant cette version ne sont pas retenus : une bûche d'une maison ancienne, collée au
  feuillage d'un arbre, tomberait vermoulue.
- Le bon sel ne compte pas dans le rattrapage d'une reconnexion après un arrêt brutal.
- À plusieurs, une patrouille vise une seule maison par soir : celle du premier joueur présent.
- Packs de textures 32, 64 et 128 px : le bois vermoulu y garde ses 16 px.

## À essayer en jeu

Mise en place : `/survie saison fixer 57` (premier jour de l'automne), puis `/survie cartes poser <carte>`, attendre
l'annonce, `/survie cartes commencer`. ★ : repose sur un crochet ou un appel jamais éprouvé.

`/time set` remet l'horloge au jour 0 et recule le calendrier du mod : le faire avant `/survie saison fixer` et avant de
poser les cartes. Ensuite, avancer seulement, par `/time add`.

| Essai | Résultat attendu |
|---|---|
| Démarrage | Aucun refus au journal (objet `worm_eaten_wood`, recette `stick_from_worm_eaten_wood`) |
| `poser rhumatismes`, nager jusqu'à 40 % de mouillure, miner de la pierre, courir | ★ message, minage 20 % plus lent, course coupée ; sec, « vos articulations se dénouent » |
| Le même, `/execute in minecraft:the_nether run tp @s 0 80 0`, attendre | le carnet compte les secondes par cinq ; revenu à la Surface, il retombe à 0 |
| Le même, `/survie cartes lieu rhumatismes`, `/tp` à la grotte de soufre, se baigner | la voie B avance d'une seconde par seconde |
| `poser noir`, rester sous terre 5 min, `/time add` jusqu'au tic 23500 du jour, recommencer un jour | avis au premier soir, puis fatigue de minage au second matin ; `/survie automne` dit le compte |
| Atteint, dormir au chaud ; puis 2 min au soleil à midi | pas de cœur doré ; puis « la lumière du jour vous remet d'aplomb » |
| `poser noir`, plateforme à Y 200, `/time add` jusqu'au tic 23900 du jour, attendre | la voie A se gagne dans les dix secondes du lever |
| `poser brume`, `/time add` jusqu'au tic 18000 du jour, puis `/time add` jusqu'au tic 6000 du jour par vent de plus de 14 km/h | ★ vue bouchée vers 32 blocs en cinq secondes, étoiles cachées ; de jour elle se lève. Boussole toujours juste |
| Dans la brume, poser une lanterne ; puis `/survie tempete 130` en plaine | la vue double près d'elle ; le vent chasse la brume |
| Le même avec un pack de shaders | ★ la brume se voit, ou non : à noter |
| `poser brume`, feu de camp sur une tour à Y 105, à 60 blocs de la maison | « trop bas » à Y 95, « caché » derrière une colline, sinon conjurée |
| `poser moisissure`, blé et pain dans un coffre de cave close, revenir un jour après | message de la grille ; deux jours d'âge pour un ; avec une grille de cuivre, un seul |
| `poser tempetes`, `/survie automne`, `/survie saison fixer` deux jours avant une date, puis la veille, puis le jour | trois annonces ; `/survie meteo` donne la tempête du matin |
| Ce jour-là, `/time add` jusqu'au tic 6000 du jour, une vache d'élevage dehors, une sous un toit | la première prend 20 points (accroupi, main vide), la seconde non |
| `/survie tempete 130`, sommet à Y 170, poser une bannière | ★ conjurée ; sans vent, « la bannière pend » ; à Y 130, « il faut un sommet » |
| `poser rats`, 200 blés dans un coffre sur l'herbe, `/survie automne essai rats` | ★ dix de moins, message avec la position ; sur la pierre et porte fermée, rien ; avec un chat à côté, « votre chat a fait sa ronde » |
| Un grand coffre sur la terre | visité une seule fois |
| `poser rats`, apprivoiser un chat au village, le ramener | ★ « ce chat vous suit », conjurée à moins de 32 blocs du lit |
| `poser rats`, apprivoiser le chat d'une cabane de sorcière | ★ conjurée aussitôt |
| `poser bois`, abattre un chêne et un sapin, par le bas puis par le haut | ★ du bois vermoulu à chaque bûche, un message par jour |
| Poser une bûche contre l'arbre et la reprendre ; casser le mur d'une cabane en bûches ; acacia de savane | des bûches saines |
| Bois vermoulu au four, à la cheminée, à l'établi | ★ 5 s de feu (gabarit du bâton), une charge, deux bâtons |
| `/give @s realistic_survival:mother_stump`, mine abandonnée, feu de camp, clic droit | ★ la souche brûle, araignées, « encore … s », conjurée à 3 min |
| Le même : éteindre le feu à mi-chemin ; clic hors de la mine ; quitter et revenir | la souche tombe à côté ; refus dit ; le feu reprend où il en était |
| `/give @s realistic_survival:wood_remedy`, huit pousses | ★ « pousse arrosée : n sur 8 », deux fois la même refusée, conjurée à la huitième |
| `poser pillards`, commencer, `/time add` jusqu'au tic 10500 du jour | ★ cor et message |
| Le lendemain, `/time add` jusqu'au tic 12000 du jour, ou `/survie automne essai pillards` près du lit | ★ trois pillards à 40 blocs, « arrivent au … », ils marchent vers la maison |
| Vache derrière une clôture fermée, puis portillon ouvert | ★ rien, puis elle part en laisse ; abattre le voleur la rend |
| Pain dans un coffre de surface, puis dans une cave à dix blocs | huit de moins ; puis « rien trouvé à prendre » |
| Un loup apprivoisé près de la maison | « votre chien a donné l'alerte » |
| `/difficulty peaceful`, `/survie automne essai pillards` | « Le monde est en Paisible », rien ne vient, le journal le dit ; `/survie cartes tirer` ne sort plus la carte |
| `poser pillards`, raid gagné dans un village (`/raid start` si le jeu l'a) | ★ conjurée |
| `poser betesgrasses`, tuer cochon, chèvre, renard ; le même en feu | ★ une viande et une fourrure de plus ; la viande ajoutée est cuite si l'autre l'est |
| `poser foret`, casser des feuilles de chêne, cueillir des baies, casser un champignon sauvage | ★ le double ; un champignon posé puis repris reste seul |
| `poser bonsel`, saler, sécher, fumer | « Bon sel : se garde 50 % plus longtemps », 45 jours pour une viande salée ; après la saison, toujours |
| Fumoir : prendre une première fournée, laisser la seconde | ★ la cuisson ne se bloque pas |
| `poser brume boncap`, `/survie cartes conjurer brume`, attendre une minute | ★ « le bon cap vous révèle… », ligne au carnet, vue Défi de la faveur |
| `[modules] cartes = false`, enregistrer | tout cesse : plus de raideur, de brume ni de patrouille |
