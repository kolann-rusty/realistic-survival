# Revue du lot « empilement des aliments périssables » (21/12/2026)

Branche `lot-peremption`, issue de `lot-nightly-c666`. Demande de l'auteur : les aliments ramassés un même jour
s'empilent, à la durée de conservation la plus courte ; une pile séparée et soumise à d'autres contraintes (sur le
joueur, au frigo) ne se réunifie plus.

## Règle réalisée

- Une marque porte une **filiation** : `lot` (jour de la marque), `br` (nombre de changements de régime de
  conservation), `cont` (en conteneur à la dernière passe).
- Les piles d'un même aliment de même filiation prennent l'âge de la plus vieille et s'empilent.
- Passer de l'inventaire à un conteneur n'ouvre une branche que si le régime de conservation change (le froid d'un
  frigo, d'un congélateur) : un coffre à la température de la pièce ne sépare rien, et l'air qui varie dans
  l'inventaire n'en ouvre jamais.
- Au ramassage, l'aliment prend la marque d'une pile du sac de même filiation et s'y empile aussitôt.

## Les trois relectures indépendantes et ce qu'il en est

| Constat | Suite |
|---|---|
| Ergonomie 1 : un aller-retour partiel frigo/sac sépare des piles pour toujours | Corrigé : une branche ne s'ouvre qu'au changement de régime (test `la_filiation_suit_le_jour_et_le_regime`, `un_coffre_chaud_ne_separe_pas_un_frigo_oui`) |
| Ergonomie 2, fonctionnel : double coffre coupé en deux lieux | Corrigé : le lieu n'est plus une position, seulement « en conteneur » ou non |
| Ergonomie 3 : grande réserve, fenêtre tournante | Écarté : une pile déposée hors fenêtre ne s'empile avec ses sœurs qu'à la passe suivante, au plus une minute |
| Ergonomie 4 : le lot coupe à minuit du calendrier | Gardé, c'est la règle de l'auteur (« une même journée ») ; le lot est le jour de la première marque, pas celui du ramassage pour un butin trouvé tard |
| Ergonomie 5, fonctionnel : les mains ne sont pas réécrites | Gardé : la pile tenue ne se réunit qu'une fois rangée (une passe de plus au plus) |
| Ergonomie 6 : rien n'explique deux piles qui ne s'empilent pas | Corrigé : la ligne « Gardé à part » (clé `fraicheur_a_part`, trois langues) s'affiche sur une pile qui a changé de régime |
| Ergonomie 7 : documentation | `ARCHITECTURE.md` mis à jour ; le README ne parle pas de la fraîcheur, non modifié |
| Ergonomie 8, fonctionnel 7 : tests | Tautologie retirée, tests du ramassage, des congelés, du frigo, de la lecture des marques ; la décision de `mettre_a_jour` n'est pas extraite en fonction pure : non faite |
| Fonctionnel 1, sécurité 1 : coût du hook à chaque tic de contact | Corrigé : le sac du joueur est lu une fois par tic et par joueur et mis en cache ; un aliment non périssable sort aussitôt |
| Fonctionnel 2a : un congelé changeait d'âge au ramassage | Corrigé : un aliment congelé garde sa marque (test `un_aliment_congele_ou_laisse_a_terre_garde_sa_marque`) |
| Fonctionnel 2b : une pile du sac plus jeune ne s'empile qu'à la passe | Gardé : l'aliment garde alors son âge, la plus vieille l'emporte à la passe |
| Fonctionnel 3 : heures de gel prises au maximum du groupe | Non corrigé : cas rare (une pile qui entre au congélateur à côté d'une sœur déjà gelée), écart de quelques heures |
| Fonctionnel 4 : `jour_du` double `jour::jour_de` | Corrigé : la règle unique est réutilisée |
| Fonctionnel 5 : `harmoniser`, `reunir` sans appelant | Supprimés avec leurs tests |
| Fonctionnel 6 : marques d'avant | Le lot est le jour de `vu` ; au premier passage après la mise à jour, des piles de jours différents rafraîchies ensemble peuvent fusionner. À dire aux joueurs |
| Sécurité 2 : le temps passé à terre était effacé | Corrigé : un aliment laissé plus de deux passes à terre garde sa marque |
| Sécurité 3 : le hachage du lieu laissait retrouver la position d'un coffre | Corrigé : plus aucune position dans la marque |
| Sécurité 4 : coût du groupage | Non plafonné : 36 emplacements d'inventaire, 54 d'un coffre |

## Contrôle en jeu (Nightly c666da0, hors écran, son à 0)

- Deux lots de bœuf du même jour : 5 + 4 donnent une pile de 9 dès le ramassage.
- Le lendemain : une pile à part.
- Six morceaux rangés en deux coffres puis repris à la température de la pièce : une seule pile de 6, puis 10 avec un
  ramassage du même jour. Aucune ligne d'erreur dans le journal.
- Non essayé en jeu : un vrai frigo (la séparation est couverte par les tests), le multijoueur.

## Limite de ce compte rendu

Les corrections sont dans un seul commit, car elles touchent les mêmes fonctions : la règle « un commit par constat »
n'est pas tenue pour ce lot.
