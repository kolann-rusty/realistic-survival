# Revue de l'hiver pâle et brumeux (15/12/2026)

Demande de Kolann : « L'hiver doit être plus pâle et un peu brumeux sans diminuer la profondeur de champ. »

Changements :
- `src/domaine/ambiance.rs` :
  - étalonnage d'hiver (`TABLE`) : saturation 0,80, contraste 0,88, exposition 1,00 (elle était à 0,85) ;
  - `ECLAT_HIVER` (+10 % de lumière à la végétation) ;
  - `palir`, qui mène le brouillard vers un blanc bleuté, en proportion de sa lumière ;
  - `debut_brume`, qui rapproche le début du brouillard de distance sans toucher à sa fin ;
  - `fin_voile`, qui épaissit un peu le brouillard de l'air ;
  - `approcher`, qui lisse la brume d'une image à l'autre.
- `src/jeu/client.rs` : `brouillard` (air libre seulement), `part_brume`, `brume_lissee`, `brume_courante`, `brume`.
- `src/lib.rs` : nouveau crochet `render_fog`.

Pas de dépôt Git : chaque correctif est nommé par sa fonction.

## Mesure en jeu des distances du brouillard

Le 15/12/2026, la distance de vue de l'instance d'essai était de 384 blocs. Le brouillard de distance commençait à 346 blocs et finissait à 384. Le brouillard de l'air allait de 0 à 1 024 blocs par beau temps, et de -160 à 768 sous la pluie.

Au cœur de l'hiver, avec l'intensité 0,7, la brume a la part 0,66. Le brouillard de distance commence alors à 270 blocs, le brouillard de l'air finit vers 820 blocs, et la fin à 384 blocs ne bouge pas. On voit aussi loin qu'avant : seul le lointain s'estompe.

## Factorisation et fonctionnel

| Constat | Suite |
|---|---|
| F1 : le brouillard environnemental pouvait masquer la brume | Mesuré (plus haut) : il finit à 1 024 blocs, loin derrière la distance de vue ; il ne masque rien. On l'épaissit aussi un peu (`fin_voile`). |
| F2 : la nuit, la pâleur éclaircissait un brouillard noir | Corrigé : `palir` est proportionnel à la lumière du brouillard ; testé (la nuit reste sous 0,07). |
| F3 : la couleur pâlissait aussi l'eau, la lave et la neige poudreuse | Corrigé : `brouillard` reçoit le type de brouillard et ne pâlit que l'air libre. |
| F4 : en entrant dans une grotte ou un désert, la brume sautait | Corrigé : `approcher` la lisse, environ une seconde. |
| F5 : pâleur cumulée (étalonnage, végétation, brouillard) | Vérifié sur la capture : pâle sans être laiteux. |
| F6 : la règle « part d'hiver × intensité × atténuation » est écrite deux fois avec des tables différentes | Écarté : voulu. L'océan n'a pas d'herbe à teinter, mais il a une brume. |
| F7 : tests faibles | Corrigé en partie : nuit, valeurs invalides, lissage, voile. `part_brume` et `brume` demandent l'état du client : vérifiés en jeu. |

## Ergonomie

| Constat | Suite |
|---|---|
| E1 : on voit aussi loin, mais le dernier tiers est estompé | C'est la brume demandée ; à régler avec Kolann sur la capture. |
| E2 et E3 : nuit et orage éclaircis par la pâleur | Corrigé par F2. |
| E4 : eau, lave, neige poudreuse | Corrigé par F3. |
| E5 : saut à l'entrée d'une grotte | Corrigé par F4. |
| E6 : l'océan reçoit la brume entière | Écarté : une brume d'hiver sur la mer est voulue. |
| E9 : pas de réglage propre à la brume | Écarté pour l'instant : le module ambiance ou l'intensité 0 la coupent. Un réglage est à proposer si un joueur le demande. |
| E10 : un commentaire disait l'hiver « plus assombri » | Corrigé. |

## Cybersécurité et robustesse

Aucune panique ni valeur de brouillard invalide envoyée au jeu : `debut_brume` et `fin_voile` rendent l'entrée si elle est invalide, et le début reste toujours avant la fin. Le coût par image (copie de l'état, calcul de la date) est écarté : faible, à revoir si un profil le montre.

## Essai en jeu

Mod seul, mode spectateur, midi, jours 15, 43, 75 et 103 : `communication/textures/gamme/captures-jeu/planche-quatre-saisons-v3.jpg`. 242 tests passent, clippy sans avertissement. Une trace temporaire a servi à la mesure ; elle est retirée.

## Contre-contrôle

À faire par Antigravity avant publication (règle Q143).
