# Contre-revue de l'alpha.4 : corrections (25/12/2026)

Antigravity a relu l'alpha.3 et l'alpha.4 (`b90787f..f287698`) : aucun constat bloquant, 4 majeurs, 9 moyens, 12
mineurs. Chaque constat repris ici a été vérifié dans le code. Branche `lot-alpha5`, ni publiée ni installée.

## Constats corrigés

| Constat | Commit |
|---|---|
| A4-M1. Un œuf lâché par une machine sur une poule comptait comme pondu | `71b86e3`, `31f0553` |
| A4-M2. Au chargement, le distributeur tondait un mouton trop stressé et toute la laine disparaissait ; bêtes jamais oubliées | `49cd650` |
| A4-M3. Un aliment réchauffé rejoignait la pile restée au froid | `3d3bf0e`, `3751c5b` |
| A4-M4. La raison d'une mauvaise nuit était effacée aussitôt : elle va dans la discussion | `2ffcba2`, `24772aa` |
| A4-m1. Un plat laissé dans la sortie d'un four ne vieillissait jamais | `48c3108`, `3751c5b`, `c78273f`, `ace63fe` |
| A4-m3. Air des pièces arrêté quand les trois modules du corps sont coupés | `6a9603e` |
| A4-m4. Bulles bleues du jeu visibles sous la rangée d'air | `41dc987`, `4d22c32` |
| A4-m5. Délai du souffle gardé d'un monde à l'autre | `f44acfd` |
| A4-m6. Laine du mouton voisin comptée | `49cd650` |
| A4-m7. Lumière lue dans le sol pour une poule sur de la terre labourée | `71b86e3` |
| A4-m8, en partie. Grottes de glace cherchées dans le Nether et l'End | `f25ca2b` |
| A4-m9. `ARCHITECTURE.md` sans le module des produits | commit de ce compte rendu |
| A4-n5 (commentaire), A4-n9 (glyphes), A4-n10 (texte de la fumée) | `3d3bf0e`, `41dc987`, `24772aa` |

## Relecture des corrections

Trois relecteurs indépendants, en lecture seule (fonctionnel, ergonomie, cybersécurité) : aucun bloquant. La première
version des fours datait les plats à la fermeture ; elle vieillissait une fournée neuve, se contournait en gardant le
menu ouvert et mêlait deux joueurs. Elle a été refaite (`3751c5b`). La date de ponte passe sur la poule, la
raison d'une mauvaise nuit passe dans la discussion, où une annonce d'air ne l'efface pas.

Écarté : un bref passage au chaud, plus d'une minute, sépare pour de bon une pile prise dans un coffre froid. C'est la
règle voulue par l'auteur le 21/12/2026 et ce que fait déjà un frigo dans une pièce chauffée.

Une seconde relecture a porté sur ces reprises : aucune perte ni duplication d'objet. Corrigés (`ace63fe`) : l'âge était
recalculé à chaque ouverture du four, un plat pouvait être daté d'avant sa cuisson, de vieux plats redevenaient frais
s'il restait un cru sans combustible, la ponte suivait un calendrier qu'on peut arrêter. Accepté : des crus posés à côté de
vieux plats ne cuisent qu'une fois ceux-ci pris, ou le four fermé. Les corrections de `ace63fe` n'ont pas été relues.

## Essai en jeu

Horizon 26.4.1 (`ee172b7`), hors écran, son à 0, instance d'essai :

- four (refait sur `ace63fe`) : trois steaks vus cuits, puis laissés deux jours à 10 °C, prennent un jour d'âge ; trois
  ouvertures de suite n'y changent rien ; à la fermeture ils perdent leur marque et la cuisson suivante s'y empile. Sur la
  version d'avant, des plats pris gardaient leur âge. L'essai a montré que l'écriture ordinaire d'un emplacement envoyait le plat dans
  l'entrée du four : corrigé (`c78273f`) ;
- nuit dans une chambre à deux feux : la raison reste dans la discussion alors qu'une annonce d'air occupe la barre ;
- distributeur : stress 80 pas encore vu, 1 laine à chaque essai (3 sur 3) ; vu, tonte refusée ; stress 50, 9 laines en 8
  tontes, contre 17 pour un mouton calme ;
- œufs l'hiver : 8 pour 40 poules ; les mêmes poules forcées de pondre aussitôt après : 40, non comptés comme des pontes ;
- les trois modules du corps coupés : l'air d'une pièce à cinq feux tombe à 28 % et le joueur étouffe ;
- rangée d'air à l'asphyxie : lisible. Les bulles bleues dessous n'ont pas été reproduites.

Tests unitaires seulement : A4-M3 et A4-m5. Non essayés : deux joueurs, une longue partie.

## Laissés ouverts

- L'âge d'un plat compte depuis la première ouverture du four qui l'a vu cuit, pas depuis la cuisson. Un four cassé, ou
  servi par un entonnoir, rend des plats frais.
- Grottes de glace : 0 °C ressentis dans l'eau, marches de 21 à 25 °C sur une frontière en biais.
- A4-m2 (solde du sac pour tout menu posé sur un bloc) et A4-n1 à n4, n6 à n8, n11, n12, et le reste de n10.
