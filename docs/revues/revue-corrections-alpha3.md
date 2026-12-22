# Revue de l'alpha.3 et de ses corrections (22/12/2026)

Branche `lot-peremption`, de `f5d719e` (0.1.0-alpha.3) à la suite. Fichiers : `src/jeu/fraicheur.rs`,
`src/domaine/conservation.rs`, textes de l'infobulle.

## Règle réalisée

- Les aliments pris le même jour s'empilent, à la durée de conservation la plus courte.
- La filiation d'une pile retient les régimes traversés dans l'ordre (une signature), plus leur nombre.
- Deux piles de même filiation restent à part au-delà de 1,5 jour d'écart, et toujours si une seule est avariée.
- Ranger dans un conteneur à 8 °C ou moins ouvre toujours une branche, même joueur dans la chambre froide.
- Un reste reposé au même froid dans la minute retrouve sa pile.
- Un coffre tiède, à la température du joueur, ne sépare rien.

## Revue de l'alpha.3

| Constat | Suite |
|---|---|
| 1, grave : frigo et cave se valaient, une viande bonne prenait l'âge d'une avariée | Corrigé, `7cab43b`, puis `825350a` |
| 2, moyen : rangé dans la minute d'un retour du froid, l'aliment était mis à part pour de bon | Corrigé, `d09b211` |
| 3, mineur : la sortie du frigo d'un aliment tenu se perdait à la déconnexion | Corrigé, `6dbaa09` |

Le compte rendu `revue-peremption-empilement.md` classait le passage direct d'un conteneur à un autre « sans perte
d'aliment » : c'était faux (constat 1).

## Trois revues adverses des corrections (F fonctionnel, E ergonomie, S sécurité)

| Constat | Suite |
|---|---|
| F1 : le ramassage comparait les âges notés, pas ceux du moment | Corrigé, `7dadba1` |
| F2 : frigo et cave se réunissaient encore après un court séjour | Corrigé, `825350a` |
| F3 : une journée à plus de 26 °C séparait deux prises du même jour | Corrigé, `27d46b1` |
| F4, E : deux aliments bons d'âges voisins prennent le plus vieux | Gardé : règle de l'auteur ; la perte est bornée à 1,5 jour |
| F5 : seuils sans tolérance (13,9 et 14,1 °C) | Corrigé, `5ce9e2b` : un degré, sauf autour de 0 °C |
| F6, F7 : règle écrite plusieurs fois, commentaires faux | Corrigés, `2bf5475` (`revoir`) |
| F8 : regroupement de `mettre_a_jour` non extrait en fonction pure | Non fait ; couvert par l'essai en jeu |
| E-M1 : un aller-retour de quelques secondes au frigo séparait | Corrigé, `2bf5475` |
| E-M2 : piles d'âges différents sans explication, même texte | Non corrigé : rare depuis `825350a` et `27d46b1` |
| E-M3 : chambre froide où l'on entre, plus de séparation | Corrigé, `7e46352` et `e826b1e` |
| E-m1 : deux piles avariées ne se réunissaient plus | Corrigé, `27d46b1` |
| E-m2 : objet tenu réécrit à la fermeture | Gardé : une fois, nécessaire à S-M2 |
| E-m3 : texte « Gardé à part » trompeur | Corrigé, `1d5e479` |
| S-M1 : se reconnecter effaçait le temps d'un aliment sorti de la main | Corrigé, `fa68082` |
| S-M2 : la main gardait le froid du frigo | Corrigé, `2bf5475`, puis `d0559ea` |
| S-m1 : la température d'un joueur vaut pour ce qu'un autre a posé | Gardé : n'agit que sur l'empilement |
| S-m2 : changement de dimension menu ouvert | Non corrigé, antérieur |
| S-m3 : fermetures en rafale sans limite | Non corrigé, antérieur ; coût borné |
| S-m4 : date `vu` dans le futur | Non corrigé, antérieur ; demande une commande ou le créatif |

## Contre-revue des corrections

| Constat | Suite |
|---|---|
| 1 : le froid durait encore en main si le conteneur était fermé dans la chambre froide | Corrigé, `d0559ea` |
| 2 : tenu au chaud puis rangé au frigo, le temps passé comptait au froid | Corrigé, `d0559ea` : l'écart est borné à 0,25 jour |
| 3 : la passe de la minute effaçait la sortie du frigo | Corrigé, `aacef50` |
| Mineur : commentaires périmés | Corrigés |

Les corrections `d0559ea` et `aacef50` n'ont pas été relues par un tiers.

## Conséquence à connaître

L'hiver, un coffre dehors à 8 °C ou moins compte comme un frigo : ce qu'on y range ne rejoint plus ce qui est resté
dans le sac.
