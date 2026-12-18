# 0005 — Simuler la chaleur bloc par bloc autour du joueur

| | |
|---|---|
| **État** | acceptée (Kolann, 13/12/2026 : « OK fait le plan d'architecture et le code ») |
| **Date** | 2026-12-13 |
| **Remplace** | le calcul de `abri::temperature_interieure` comme modèle par défaut ; l'ancien reste disponible par réglage |

## Contexte

Le modèle d'abri d'origine (§8.2 de la conception) cherche une pièce close par remplissage d'air,
puis calcule sa température d'un coup : `T_amb + sources × volume × isolation`. Il a quatre défauts,
relevés avec Kolann le 13/12/2026 :

- seule la première couche d'un mur compte : la laine posée derrière la pierre ne sert à rien ;
- l'isolation pèse peu (la laine retient 80 % de la chaleur d'un feu, la pierre 71 %) ;
- une maison sans feu a exactement la température du dehors, sans inertie ni effet du sol ;
- une pièce dans une pièce (une chambre dans une maison chauffée) prend la température de la rue ;
- la couleur des blocs n'a aucun effet au soleil.

Kolann veut pouvoir bâtir selon des stratégies réelles : isolation extérieure, verrière, maison
enterrée, igloo.

## Critères

1. Les stratégies réelles doivent ressortir d'elles-mêmes, sans règle écrite pour chacune.
2. Sobre : le coût principal est la lecture des blocs par l'API, pas le calcul.
3. Stable : aucun pas de calcul ne peut diverger, quels que soient les blocs.
4. Testable hors du jeu (ADR 0001) : le moteur est dans le noyau, le monde lui est passé.
5. Réversible : l'ancien modèle reste accessible par réglage.

## Options

| Option | Pour | Contre |
|---|---|---|
| A. Garder la formule, ajouter des correctifs (couches, sol, couleur, pièces emboîtées) | peu de code | une règle par cas ; les cas se combinent mal |
| B. **Simulation de la chaleur sur une grille de blocs autour de chaque joueur** | les stratégies ressortent de la physique ; un seul modèle | lecture d'environ 12 000 blocs à l'arrivée ; réglage des valeurs |
| C. Simulation sur tout le monde chargé | exact partout | coût hors de portée |

## Décision

**Option B.**

### La zone

- Chaque joueur a une zone de 25 × 19 × 25 blocs : 12 de chaque côté, 6 sous les pieds, 12 au-dessus.
- Elle est lue une fois à l'arrivée, puis relue par tranches : une tranche verticale par seconde,
  soit toute la zone en 25 s.
- Si le joueur s'éloigne de plus de 4 blocs du centre, la zone se recentre : elle garde les
  températures communes et ne lit que les nouvelles tranches.

### Les propriétés des blocs

Chaque bloc appartient à une famille thermique. La famille fixe :
- sa **résistance** (m²·K/W pour un bloc) ;
- sa **capacité** (J/K) ;
- son **absorption** du soleil, selon sa couleur ;
- sa **transparence** au soleil.

Les blocs posés et les blocs naturels ne se distinguent pas. Valeurs dans `domaine::thermique`.

### L'air

- Les cases d'air se regroupent par volumes connexes.
- Un volume qui touche le bord de la zone est **le dehors**. Sa température est imposée : celle de
  l'air du lieu, ou celle de la grotte sous terre.
- Un volume clos est **une pièce**. Elle est traitée comme un seul nœud, bien mélangé, avec sa propre
  capacité.
- Une pièce dans une pièce est un nœud séparé par ses murs.

### Les échanges

Chaque seconde de jeu, chaque case échange avec ses six voisines au travers de leurs résistances. La
résistance de contact vaut 0,125 vers l'air d'une pièce, et 1/(8 + 0,6 × vent en km/h) vers le dehors.
- **Fond de la zone** : une résistance de 1 vers la température du sol profond (moyenne annuelle du lieu).
- **Côtés de la zone** : aucun échange.
- **Soleil** : il tombe à la verticale, colonne par colonne. Les feuilles laissent passer 40 %, le verre
  80 %. Le premier bloc opaque absorbe selon sa couleur.
- **Ciel** : une face de dessus à découvert voit le ciel, plus froid que l'air de 4 °C par ciel clair et
  de 1 °C par ciel couvert.
- **Sources** : les feux, fours, bougies, torches, lanternes, le magma et le joueur lui-même (100 W)
  injectent une puissance dans l'air qui les touche. La lave et les glaces fixent la température de
  leur case.

### Le temps

- Une journée de jeu dure 20 minutes. Chaque seconde de jeu compte donc pour 72 secondes réelles.
- Les capacités sont ramenées à une couche de 25 cm environ, pour qu'un mur de pierre réagisse en une
  journée de jeu et un mur de laine en une demi-journée.
- Chaque pas est implicite et local : la nouvelle température d'une case est une moyenne pondérée de
  l'ancienne et de ses voisines. Le pas ne peut pas diverger, quel que soit le bloc (critère 3).

### Le départ

- À la création d'une zone, ses températures partent de l'état d'équilibre avec la moyenne du jour.
- Une maison enterrée est donc fraîche dès qu'on y entre, sans attendre une saison.

### Ce que voit le joueur

- Si la case de sa tête est dans une pièce : il est à l'abri, et la température de la pièce sert de
  point de départ au ressenti.
- **Le rayonnement direct des feux** à moins de 6 blocs (`climat::chaleur_sources`) reste compté :
  - à découvert, comme avant ;
  - dans une pièce, à 50 % (réglage), puisque l'air chaud de la pièce compte déjà le reste.

### Le réglage

`[habitat] modele = "thermique"` (défaut) ou `"simple"` (l'ancien calcul).

## Conséquences

- Isolation extérieure ou intérieure, maison enterrée, verrière, igloo, toit blanc, double mur,
  chambre dans une maison chauffée : tout ressort de la même règle.
- Le moteur vit dans `src/domaine/thermique.rs`, sans `mod_api`. La grille lui est passée par un trait
  de lecture, comme pour l'abri. L'adaptateur `jeu::thermique` tient une zone par joueur.
- **Mémoire** : environ 12 000 cases par joueur, de l'ordre de 100 Ko.
- **Calcul** : environ 12 000 cases × 6 voisines par seconde et par joueur ; la mise à l'équilibre au
  départ prend quelques millisecondes.
- **Lectures** : 475 par seconde et par joueur en régime établi ; environ 12 000 à l'arrivée et après
  un saut. À mesurer en jeu (scénario de qualité de `ARCHITECTURE.md`).
- **À confirmer** : un événement de l'API pour un bloc posé ou cassé. Sans lui, un mur change au plus
  25 s après le geste.
- **Non sauvegardé** : en revenant, on repart de l'équilibre et l'inertie de ce moment est perdue ;
  c'est accepté.
- **Simplifications** :
  - pas de soleil sur les murs ;
  - pas de courant d'air entre deux pièces ;
  - une pièce plus grande que la zone compte comme le dehors.
- **Réglage des valeurs** : les familles et les puissances sont des points de départ. Les tests du noyau
  fixent des maisons de référence ; les essais en jeu les ajustent.

## Ajustements après les trois revues (13/12/2026)

Compte rendu : `docs/revues/revue-thermique.md`. Ces points remplacent ce qui est écrit plus haut.

- **Le dehors** : un volume d'air est le dehors s'il monte jusqu'à la couche du haut de la zone
  (12 blocs au-dessus des pieds). Une salle ou une galerie coupée par un côté ou par le fond reste une
  pièce ; sa partie hors de la zone n'échange rien. Une pièce dont le plafond dépasse la zone compte
  comme le dehors.
- **La glace** ne fixe plus sa température : elle ne peut pas dépasser 0 °C (glace), -3 °C (glace
  compactée), -8 °C (glace bleue), mais plus froide elle suit le calcul. Elle rafraîchit l'été et ne
  chauffe plus l'hiver. La lave reste fixée à 90 °C.
- **Porte ouverte** : la pièce rejoint le dehors, mais son air ne s'y mêle qu'en une dizaine de
  secondes de jeu. Refermée vite, elle garde l'essentiel de sa chaleur.
- **Blocs changés** : un bloc cassé par un joueur et un clic droit sur un bloc (porte, trappe, bloc posé
  contre lui) font relire leurs tranches dans les 3 s. Un bloc changé autrement (commande, piston,
  explosion) attend son tour, 25 s au plus.
- **Petits objets** : bougies, chaînes, lanternes, pots de fleurs, clôtures et barreaux laissent passer
  l'air ; les lits comptent comme de la laine ; le verre teinté arrête le soleil.
- **Mémoire** : environ 0,5 Mo par joueur (11 875 cases), doublée pendant un recentrage.
- **Garde-fous** : une seule lecture complète par tick pour tout le serveur (un joueur trop rapide
  saute la seconde) ; une valeur non finie repart de l'air du dehors ; l'air rendu au ressenti est
  borné entre -60 et 120 °C ; une zone non mise à jour depuis une minute est oubliée.
- **Ce que voit le joueur** : `/survie chaleur` dit s'il est dans une pièce close, sa température et
  son évolution, ce qui la chauffe, et le délai de prise en compte d'un bloc. L'opérateur voit en plus
  le coût de la simulation. Le HUD montre « à l'abri, 17 °C ».
- **Reste simplifié** : le dehors a une seule température pour toute la zone ; le temps sauté en
  dormant n'est pas simulé (les murs gardent leur état du soir).
