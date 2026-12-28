# Lot « partir et revenir »

Branche `lot-cartes-retour`. Référence : `docs/conception-cartes/hiver.md` (le retour garanti, la nuit
compte, le couchage, le départ en fin d'été). Aucun essai en jeu n'a été fait pour ce lot : tout ce qui
dépend d'un crochet du jeu est à vérifier (liste en bas).

## Ce qui est fait

**Boussole** (`domaine/retour.rs`, `jeu/boussole.rs`)
- `garantir(h, joueur, donner)` et `maison(h, joueur)` selon le contrat. `garantir` lit le sac et le coffre
  de l'Ender et l'existence de la magnétite, où que soit le dernier lit ; il donne ce qui manque. Sans
  `donner`, il ne charge rien et ne dit rien : on peut l'appeler souvent. Il rend `Pret` si
  `[retour] garanti = false`, pour que les cartes ne bloquent personne.
- Magnétite et boussole marquées du présage (`custom_data`), numérotées : en donner une neuve périme
  l'ancienne, retirée du sac ou du coffre de l'Ender dès que le mod la voit (5 s).
- La magnétite du présage garde sa marque une fois cassée et n'est pas détruite par une explosion.
- La boussole reliée quitte le butin de la mort et revient à la réapparition. Perdue (ni dans le sac, ni
  dans le coffre de l'Ender), une autre, déjà reliée, est donnée au lever du jour, une seule fois par saison ;
  ensuite, un message dit de la retrouver ou de la fabriquer, et le présage suivant redonne ce qui manque.
- Boussole en main : « Maison : sud-ouest, un jour et demi de marche ». Nether : le portail d'arrivée.
- Demi-tour : prévenu une fois par jour, au moment où il ne reste plus que le temps de rentrer (la
  ligne droite comptée double, comme partout : `retour::jours_de_marche`). Rien si l'on campe déjà trop loin.
- `/survie boussole` (état) et `/survie boussole donner` (comme un présage), opérateurs.

**Nuit** (`domaine/nuit.rs`, `jeu/nuit.rs`)
- La formule du corps, minute par minute, sur la durée réelle sautée. Pièce close : sa température, sur une
  copie de la zone thermique, foyers qui s'éteignent compris. Belle étoile : l'air de l'heure, le vent et le
  feu de camp proche.
- Vêtements, couchage et doublure, 25 points au plus ; la mouillure réduit chaque matière à sa part.
- Soif −2, faim −1, nutrition −3, au prorata de la nuit dormie.
- Réveil anticipé réel : `sleep_finished_time` permet de choisir l'heure du saut. Le mod joue la nuit
  d'avance et l'horloge ne saute que jusqu'à l'heure où le corps passe à 34 °C.
- Effets de la chambre au matin, et annonce au soir près du lit si la nuit sera froide.
- `dernier_reveil(uuid) -> Option<Reveil>` : corps, chambre, pièce close ou non, couchage, dimension, lieu,
  jour, tic, secondes dormies, réveil anticipé.

**Couchage** (`domaine/couchage.rs`, `jeu/couchage.rs`, `outils/contenu_retour.py`)
- Paillasse et sac de couchage, copies du lit du jeu (deux moitiés, sommeil). Le sac exige un sol plat, ne
  déplace pas le point de réapparition, se range d'un clic le jour et accroupi la nuit.
- Doublures laine, fourrure, duvet et enduit : au clic sur un lit posé, une paillasse ou un sac déroulé ; à
  l'établi pour un sac rangé. La cisaille reprend une couche à la fois. Rendus à la casse.
- Accroupi, mains nues, sur un lit : son état et le froid supporté. Infobulles sur lits, paillasse et sac.

**Départ** : `[saisons] depart`, `"fin_ete"` par défaut (jour 50). Monde neuf = calendrier jamais écrit,
temps de jeu sous 200 tics et premier jour du monde. Un monde commencé garde sa date.

**Réglages** : `[nuit] compte`, `[retour] garanti`, `ligne`, `demi_tour`, `[saisons] depart`.

## Écarts avec le document

| Document | Ce qui est codé | Pourquoi |
|---|---|---|
| Textes à « tu » | « vous » | Tous les messages du mod disent « vous » |
| `[cartes] retour_garanti` | `[retour] garanti` | Section propre au lot |
| Boussole perdue : attend près du lit | Toujours donnée au joueur | Un objet au sol disparaît en 5 minutes |
| Le paquet au sol attend | Il tombe, et revient toutes les 5 minutes s'il a disparu | L'interface ne prolonge pas la vie d'un objet donné |
| Demi-tour vers la dernière halte | Vers la maison seulement | Les haltes n'existent pas encore |
| 8 plumes dans le sac | 1 doublure de duvet (8 plumes et 1 toile) | 3 toiles, 8 plumes et 1 ficelle dépassent les 9 cases |
| « Le carnet annonce la nuit » | Un message au soir, près du lit | Le carnet est refait par le lot des cartes |
| « Réveillé gelé » sous 0 °C | Seulement si le corps frissonne ; sinon « votre couchage vous a gardé au chaud » | Vrai pour un joueur bien couvert |
| Sac trempé à −30 °C : 34,0 °C | 34,2 °C, réveil anticipé un peu plus froid | La formule du jour, mouillure comprise |

Choix faits seul : à plusieurs, le premier dormeur gelé écourte la nuit de tous (l'horloge est commune) ; les
vêtements ne sèchent la nuit qu'au-dessus de 8 °C ; le lit de paille du jeu vaut une paillasse, sans doublure
possible ; un joueur à moins de 34,3 °C qui se réveillerait dans la minute ne peut pas se coucher ; un feu dans
la pièce compte par l'air de la pièce, pas par son rayonnement direct.

## Dépend du lot « animaux »

`realistic_survival:down_lining` et `realistic_survival:linen_cloth` sont reconnus sans être déclarés
(étiquettes facultatives, clés cherchées au premier tic). Tant que la doublure de duvet n'existe pas, la recette
`sleeping_bag_duvet` a une étiquette vide : le jeu peut la refuser au journal ; la recette laine et fourrure
n'en dépend pas.

## À essayer en jeu

`/time set` remet l'horloge au jour 0 et recule le calendrier du mod : le faire avant `/survie saison fixer` et avant de
poser les cartes. Ensuite, avancer seulement, par `/time add`.

| Essai | Résultat attendu |
|---|---|
| Créer un monde ; `/survie saison` | Jour 50, fin d'été. Rouvrir : la date suit. Monde de l'alpha.4 : date inchangée |
| `/survie boussole donner`, sac vide | Une magnétite et une boussole, la consigne en deux messages |
| Poser la magnétite, cliquer avec la boussole, attendre 5 s | « Votre boussole montre la maison. » |
| `/survie boussole donner` de nouveau | Le même message, rien de donné |
| Boussole en main, `/tp` à 1 600 blocs | « Maison : … marche » au-dessus de la barre, stable |
| Inventaire plein, `/survie boussole donner` sur un autre monde | Le paquet tombe aux pieds |
| `/summon tnt` contre la magnétite du présage | Elle reste |
| Casser la magnétite du présage à la pioche | L'objet garde la ligne « Donnée par le présage » ; message de la maison perdue |
| `/kill` loin de la maison | La boussole n'est pas au sol ; elle revient en 5 s après la réapparition |
| Jeter la boussole dans la lave, `/time add` jusqu'au lendemain matin | Une boussole reliée et son message |
| Entrer dans le Nether par un portail, s'éloigner, boussole en main | « Portail : … » |
| Lit dans une pièce, `/time add` jusqu'au tic 13000 du jour, dormir | Durée de sommeil, message selon la chambre, soif −2, faim −1 |
| Pièce chauffée à plus de 16 °C, dormir | Un cœur doré, parti après 10 min |
| `/survie corps 34.6`, lit nu dehors par grand froid (`/survie saison fixer 98`), dormir | Réveil en pleine nuit à 34,0 °C, message du froid, météo inchangée |
| `/survie corps 34.1`, même lieu, se coucher | Refusé : « Vous avez trop froid pour dormir » |
| Chambre fermée avec un feu sans conduit, dormir | Le réveil en air vicié d'avant, toujours là |
| Sac : dérouler, dormir, `/kill` | Réapparition à l'ancien lit |
| Sac : clic de jour ; clic accroupi la nuit | Il revient en main avec ses couches |
| Sac : dérouler au bord d'un trou | Refusé, message du sol plat |
| Doublure de laine sur un lit, puis le casser (tête, puis pied, puis au TNT) | La doublure tombe avec le lit à chaque fois |
| Cisaille sur un lit doublé | La doublure revient, la cisaille s'use |
| Établi : sac et doublure, puis sac et cisaille | Sac doublé (infobulle), puis doublure rendue |
| Regarder la paillasse et le sac posés dans les quatre directions | Oreiller à la tête, textures raccordées, dormeur bien orienté |
| `[nuit] compte = false`, `[retour]` tout à `false` | La nuit et la mort d'avant |

Crochets jamais éprouvés par le mod avant ce lot : `player_bed_enter`, `player_set_spawn`, `living_drops`,
`player_changed_dimension`, `block_drops`, `explosion_detonate`, l'heure choisie dans `sleep_finished_time`, et
un bloc du mod qui copie un lit.
