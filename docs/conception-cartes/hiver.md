## Ce que contient l'hiver

C'est la première étape à coder, jouable seule. Elle tient en trois lots, dans cet ordre.

| Lot | Contenu | Jouable à la fin |
|---|---|---|
| 1. Partir et revenir | La nuit qui compte, le couchage et ses doublures, la magnétite et la boussole | On peut voyager plusieurs jours et rentrer |
| 2. Les animaux | Le rééquilibrage de tout l'élevage | Chaque bête a sa raison d'être |
| 3. Les cartes d'hiver | Le tirage, le carnet, six maux et trois faveurs | La boucle complète, sur une saison |

## Le retour garanti

Personne ne part à 2 000 blocs sans être sûr de rentrer. **Quand une carte tombe, le jeu s'assure que le joueur a une magnétite chez lui et une boussole reliée à elle.** S'il lui manque quelque chose, le jeu le lui donne.

### Au moment du présage

1. Le jeu cherche une boussole reliée dans l'inventaire du joueur et dans son coffre de l'Ender.
2. Il vérifie que la magnétite visée existe encore, dans la Surface. Où est le dernier lit ne compte pas : on dort aussi en route.
3. **Tout est là** : le message dit « Ta boussole montre la maison ».
4. **Il manque quelque chose** : le joueur reçoit ce qui manque, magnétite, boussole ou les deux, avec la consigne « Pose la magnétite chez toi, puis clique dessus avec la boussole ». Inventaire plein : le paquet tombe à ses pieds et l'attend.
5. **Le lieu du défi reste caché tant que la boussole n'est pas reliée.** La carte montre l'épreuve et le défi, avec la ligne « Relie ta boussole pour connaître la direction ».

Le joueur ne peut donc pas partir sans pouvoir revenir, même s'il n'a ni fer ni redstone.

### En route

- **Boussole en main**, une ligne s'affiche sous le viseur : « Maison : sud-ouest, un jour et demi de marche ». L'aiguille montre le chemin.
- **Pour l'aller**, le carnet part de la magnétite : « grotte de glace, au nord-est de la maison, un jour de marche ». Il suffit de garder la maison dans son dos. À moins de 300 blocs du lieu : « Tu approches ».
- **Le demi-tour** : un message prévient une fois par jour quand il reste juste assez de lumière pour rentrer ou rejoindre la dernière halte.
- **Aucune carte ni mini-carte** : le mod n'en ajoute pas. On s'oriente avec la boussole, le soleil et ses repères.

### Quand ça tourne mal

| Situation | Ce que fait le jeu |
|---|---|
| Le joueur meurt au loin | Il réapparaît à son lit, et la boussole reliée reste avec lui |
| La boussole est perdue, jetée ou brûlée | Une autre, déjà reliée, attend près du lit au lever du jour suivant. Si le joueur est loin, il la reçoit sur lui |
| La magnétite est détruite | Celle du présage résiste aux explosions. Si le joueur la casse lui-même, il la récupère et un message l'avertit |
| Il part dans le Nether | La ligne indique le portail par lequel il est entré. De retour à la Surface, elle remontre la maison |
| Il déménage | Il pose la magnétite dans la nouvelle maison et y relie sa boussole |
| Ils sont plusieurs | Une magnétite par maison suffit, chacun a sa boussole |

Les objets donnés portent la marque du présage : une magnétite et une boussole actives par joueur, sans moyen d'en accumuler. Le joueur prévoyant peut aussi les fabriquer avec les recettes du jeu : 8 pierres taillées sculptées et 1 fer pour la magnétite, 4 fers et 1 redstone pour la boussole.

## La nuit compte

Au réveil d'une nuit sautée, le mod calcule ce que le corps a vécu.

| Règle | Valeur |
|---|---|
| Durée comptée | Le vrai temps de nuit sauté : 770 s en plein hiver |
| Température | Celle de la pièce, qui refroidit pendant la nuit comme aujourd'hui |
| Isolation | Vêtements + couchage + doublure, plafonnée à 25 points |
| Corps | La formule du jour, appliquée à toute la nuit |
| Soif et faim | −2 et −1 |
| Nutrition | −3 points par groupe |

| Chambre au réveil | Effet | Message |
|---|---|---|
| 16 °C et plus | Un cœur doré, 10 min | « Tu as bien dormi, au chaud. » |
| 8 à 16 °C | Aucun | Aucun |
| 0 à 8 °C | Lenteur I, 1 min | « La chambre est froide : 5 °C au réveil. » |
| Sous 0 °C | La température calculée, avec ses effets | « Tu t'es réveillé gelé : 34,8 °C. » |

- **On ne meurt pas en dormant.** Si le corps doit passer sous 34 °C, le joueur se réveille à cette heure-là, dans la nuit, avec le temps d'allumer un feu.
- L'infobulle du lit dit d'avance le froid supporté, et le carnet annonce la nuit : « Cette nuit, chambre à 6 °C : prends une couverture ».

## Le couchage

| Objet | Fabrication | Isolation nue | Laine | Fourrure | Duvet |
|---|---|---|---|---|---|
| Lit | Celle du jeu | 4 | 6 | 7 | 7 |
| Paillasse | 3 pailles, 3 planches | 2 | 4 | 5 | 5 |
| Sac de couchage | 3 laines ou 3 toiles de lin, 2 fourrures ou 8 plumes, 1 ficelle | 10 | 12 | 13 | 13 |

- **Poser une doublure** : clic avec la doublure sur le lit, ou à l'établi pour le sac. Une cisaille la reprend. Un seul ajout par couchage.
- **Le sac** se déroule sur un sol plat, se dort une fois la nuit venue, puis se range d'un clic. Il ne déplace pas le point de réapparition.
- **Mouillé**, il suit la règle de sa doublure (voir « Les animaux »). Un enduit le protège de la pluie.
- **En été**, une doublure au-dessus de 26 °C coûte 1 point de soif de plus par nuit.

## Le départ en fin d'été

À la création du monde, un réglage propose printemps, fin d'été ou veille de l'hiver. Le calendrier commence au jour 50 pour la fin d'été : il reste 35 jours avant l'hiver, dont l'automne entier et son premier tirage.

## Le tirage d'hiver

| Règle | Valeur |
|---|---|
| Présage | 3 jours avant l'hiver, 7 jours avec un fléau |
| Main | 1 mal du corps, 1 mal du domaine ou un fléau, 1 faveur |
| Chance du fléau | 1 sur 3, et un seul par an |
| Début | Corps et faveur au jour 1, domaine et fléau au jour 8 |
| Fin | Dernier soir de l'hiver |
| Difficulté accessible | 1 mal et 1 faveur, pas de fléau |

Dans cette étape, les maux du corps sont **la grippe** et **le scorbut** ; ceux du domaine, **la toux des étables**, **les loups affamés** et **la disette** ; le fléau est **le grand hiver**. Les faveurs sont le bois sec, la neige douce et le ciel de cristal.

### Règles de chaque mal

| Carte | Comment le jeu la déclenche | Valeurs | Comment elle se lève |
|---|---|---|---|
| La grippe | Compteur du froid : 5 min sous 36,5 °C dans la journée, ou un réveil sous 36,5 °C après une nuit sous 8 °C. Contagion : 5 min à moins de 4 blocs | Incubation 1 jour, durée 3 jours, 2 avec tisane et lit chaud. Fièvre +1 °C, Faiblesse I, soif × 1,5. Une seule fois tous les 8 jours | Réveil à 36 °C ou plus, dans un sac de couchage, en grotte de glace ou au-dessus de Y 140, sans feu à 8 blocs |
| Le scorbut | 5 jours sans végétal avalé | Guérison naturelle ÷ 3, jusqu'à 3 repas de végétaux | Tonneau de baies d'un village de la taïga, ou 16 baies cueillies en taïga |
| La toux des étables | Air de l'étable sous 80 %, ou plus de 12 bêtes suivies dans la pièce | +6 de stress par jour, plus de produit, une contagion par jour | 8 soufres ou 4 poudres de Blaze brûlés dans un foyer de l'étable |
| Les loups affamés | Une nuit sur trois, si une bête d'élevage dort dehors ou sans lumière | 3 à 5 loups. Ils repartent avec une bête, jamais plus d'une par nuit | Louve grise apprivoisée ou vaincue, ou 16 viandes déposées trois nuits de suite |
| La disette | Toute la saison dès le jour 8 | Apparition du gibier ÷ 4, pêche ÷ 2, vivres retirés des échanges | Trois échanges dans un village à plus de 800 blocs, avec une bête de bât, ou deux bêtes ramenées de plus de 1 000 blocs |
| Le grand hiver | Toute la saison dès le jour 8 | −15 °C sur l'air de la Surface, atteints en deux jours | 64 bûches brûlées toute une nuit en forêt noire, ou une braise du Nether posée chez soi |

Quand un mal est conjuré, son effet s'éteint : aussitôt pour le corps, en deux jours pour le grand hiver.

## Le carnet

Un onglet « Cartes » s'ajoute au carnet. En haut, les trois cartes de la saison ; en dessous, celle qu'on choisit, avec son effet, sa parade, son défi et le progrès (« soufre 5 sur 8 »). La direction s'affiche quand la boussole est reliée.

## Réglages du serveur

| Clé | Défaut | Rôle |
|---|---|---|
| `[modules] cartes` | `true` | Coupe tout le système |
| `[cartes] epreuves` | `"auto"` | 0 à 2, suit la difficulté |
| `[cartes] fleaux` | `true` | Autorise les fléaux |
| `[cartes] retour_garanti` | `true` | Donne magnétite et boussole |
| `[cartes] distance_max` | 1600 | Distance d'un défi en hiver |
| `[nuit] compte` | `true` | La nuit agit sur le corps |
| `[saisons] depart` | `"fin_ete"` | Nouveau monde seulement |

Un monde déjà commencé garde sa date. Son premier tirage a lieu au prochain changement de saison.

## Comment savoir que c'est réussi

| Essai | Résultat attendu |
|---|---|
| Présage sans boussole, inventaire plein | Le paquet tombe aux pieds et attend |
| Boussole reliée à 1 600 blocs, de nuit, dans la brume | La ligne « Maison » reste juste |
| Mort en expédition | Réapparition au lit, boussole gardée |
| Boussole jetée dans la lave | Une autre au lever du jour |
| Nuit en grotte de glace, sac nu, vêtements secs | 36,4 °C : défi réussi |
| La même, sac trempé | Réveil dans la nuit, défi manqué |
| Lit nu, chambre à 0 °C, corps à 37 °C | 36,7 °C et le message de chambre froide |
| Monde de l'alpha.4 rouvert | Aucune perte, premier tirage à la saison suivante |

