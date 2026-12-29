# Correctifs du lot « cartes » et relecture du français

Branche `lot-correctifs-cartes`, partie de `lot-nightly-a397cae` (`22e6cd7`). Publié le 29/12/2026 dans la
0.1.0-alpha.5. Les constats viennent de la contre-revue d'Antigravity du 28/12/2026 sur le lot « cartes » (NO-GO :
5 majeurs, 7 mineurs).

## Constats de la contre-revue

| Constat | Suite | Commit |
|---|---|---|
| M1 : une tente pliée, remontée au même endroit et cassée dans la seconde était perdue | Corrigé : les tentes défaites se relèvent à chaque tic, et la note qui fait taire un départ ne vaut qu'un tic, pour une tente d'un sens donné | `26ed26c`, `e534805` |
| M2 : la marque de renvoi restait sur un objet lâché, rangé ou gardé au départ | Corrigé : ôtée au sol, à l'ouverture et à la fermeture d'un conteneur, au départ et à l'arrivée ; elle attend un joueur mort et un objet tenu au curseur ou dans la grille. Un objet déjà marqué se nettoie à l'ouverture de son coffre | `4ff3b16`, `9c3d29b`, `c953efa` |
| M3 : les pièces d'un joueur héritées de l'alpha.4 restaient envoyées à tous | Corrigé : rendues privées à la connexion, avant que les envois soient retenus | `a916e9e` |
| M4 : carte et relique perdues si le joueur est mort au moment de la victoire | Corrigé : elles attendent son retour et se gardent avec le monde. Au bûcher, un vivant passe avant un mort | `3ff9cf6`, `c953efa` |
| M5 : le client suivait ses réglages et non ceux du serveur pour les cartes et le voyage | Corrigé : le serveur dit ses modules dans l'état du joueur ; onglets, tente et réchaud les suivent | `459578e` |
| m1 : le garde-fou des verrous a des angles morts | Ouvert | |
| m2 : butin des pillards perdu quand leur chunk se décharge | Corrigé en partie : la fuite attend le retour du chunk, 60 s au plus ; au-delà, les vivres sont perdus et le message ne parle que d'eux | `f257d58`, `27c7c77` |
| m3 : sac voisin effacé | Corrigé ; la main de la ruche, le présage donné à un autre et le coffre marqué vide restent ouverts | `df1abb3` |
| m4 : un autre joueur fermait le coffre pour le résident | Corrigé | `0fb92f5` |
| m5 : `/survie saison fixer` sur un monde de l'alpha.4 | Ouvert (commande d'opérateur) | |
| m6 : glaces qui fondent sans borne en mémoire | Corrigé, avec un test | `c09ea2c`, `c3d0162` |
| m7 : nettoyages, fièvre dans `/survie etat` | Corrigé | `de89e04`, `5c17fc8` |

## Relecture indépendante des correctifs

Une relecture, code et contrats du SDK : 1 majeur, 5 mineurs.

| Constat | Suite |
|---|---|
| A, majeur : une tente pliée puis remontée tournée autrement dans le même tic en donnait deux (introduit par M1) | Corrigé, `e534805` |
| B : deux chemins laissaient encore la marque (mort puis départ, objet au curseur) | Corrigé, `9c3d29b` |
| C : le réchaud lit encore le module hydratation du client | Ouvert : comme tous les gestes de l'eau, d'avant ce lot |
| D : message faux des pillards partis avec leur chunk | Corrigé, `27c7c77` |
| E : commentaire inexact sur l'envoi à la connexion | Corrigé, `9c3d29b` |
| F : tests trop étroits | Ajoutés pour les tentes et les glaces ; m2, m3 et m4 n'en ont pas |

## Contre-revue d'Antigravity du 29/12/2026 (`22e6cd7..b998a61`)

GO pour publication : 0 bloquant, 0 majeur, 3 mineurs. Les corrections ci-dessous sont venues après et n'ont pas été relues.

| Constat | Suite |
|---|---|
| N1 : `/survie etat` cachait la fièvre des cartes quand le module hydratation est coupé | Corrigé, avec un test, `5c17fc8` |
| N2 : « le voleur est tombé » s'affichait aussi pour un voleur disparu avec son chunk | Message changé, vrai dans les deux cas, `f25a858` |
| N3 : lunettes et neige aveuglante nommées de deux façons, « 2 h » sans espace insécable | Corrigé, `ac633fa` |

## Publication de l'alpha.5, 29/12/2026

Version exacte essayée en jeu avant la mise en ligne : monde de l'alpha.4 ouvert (le jeu prévient d'abord que le mod a
changé), `/survie etat`, `/survie cartes`, carnet et objets, sans erreur. Après la mise en ligne : installée depuis le lien de
la release dans une instance neuve et compilée. Non essayés : N1 et N2 en jeu, le multijoueur.

## Essai en jeu (a397cae, hors écran, son à 0, instance d'essai, un joueur)

- Tente pliée, remontée et cassée dans la seconde, neuf fois : une tente rendue à chaque fois. Remontée tournée autrement,
  trois fois : une seule tente. Deux tentes cassées de suite au même endroit : deux rendues. En créatif : rien ne tombe.
- Seau refusé sur la lave, puis lâché, rangé dans un coffre, ou gardé à la mort : aucune marque ne reste. Un seau marqué
  posé d'avance dans un coffre se nettoie à l'ouverture.
- Carte gagnée sur l'écran de mort : reçue après la réapparition, et aussi après avoir quitté le jeu depuis cet écran et
  rouvert le monde. Le premier essai a échoué : le jeu refuse un joueur mort par `Stale`, et non `Dead` ; corrigé
  (`c953efa`).
- Carnet : onglets Cartes et Route présents, textes dans la page.

Non essayés : M3 et M5 (il faut deux joueurs ou un serveur), la fuite des pillards, le sac voisin.

## Français (`3c398c8`)

Relecture d'Antigravity du 29/12/2026 sur les 1832 textes : 509 propositions, comparées à la traduction du jeu.

- Pas suivies : « monument sous-marin » (le jeu dit « monument océanique »), « village enneigé » (« village des neiges »),
  « taïga primaire » (« taïga ancienne »), « tronçon » pour la limite de chunk de l'ombrière.
- Raccourcies ou gardées comme avant : une vingtaine de phrases que l'allongement envoyait au chat, au lieu de la ligne
  au-dessus de la barre d'objets, ou qui sortaient de la page du carnet ; et les pluriels « (s) ».
- Mêmes marqueurs `%s` partout, anglais inchangé.
- Le bloc du mod qui portait le même nom que le tonneau du jeu s'appelle « Fût » en français (choix de Kolann,
  29/12/2026, `7523619`) ; la carte « Les mouches » dit que le tonneau et le fût comptent tous les deux, et la carte des
  rats dit « barrels » en anglais, car le fût n'accepte pas de grain. L'objet « Tonneau de baies confites » garde son nom.

928 tests réussis, 5 ignorés ; `cargo horizon-mod check` passe.
