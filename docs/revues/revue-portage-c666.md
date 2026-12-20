# Revue du portage sur la Nightly du 20/12 (c666da0), 0.1.0-alpha.2

Trois relectures indépendantes de `main..lot-nightly-c666`, puis un essai en jeu.

## Constats

| Constat | Suite |
|---|---|
| Ergonomie 1 (majeur) : le README laissait croire que le registre propose la version portée | Corrigé, commit « Ergonomie 1 » |
| Ergonomie 2 (majeur) : le lecteur ne savait pas quelle version prendre, ni protéger son monde | Corrigé, commit « Ergonomie 2 » |
| Ergonomie 3 : date de portage et instance d'essai fausses dans ARCHITECTURE.md | Corrigé, commit « Ergonomie 3 » |
| Ergonomie 4 (mineur) : double espace dans le README | Corrigé, commit « Ergonomie 1 » |
| Fonctionnel 1 : la bouilloire n'était plus « solide » ; un seau d'eau l'aurait détruite | Corrigé, commit « Fonctionnel 1 », avec un test |
| En jeu 1 (bloquant) : le monde plantait à l'ouverture sur la condition de butin `block_state_property` | Corrigé, commit « En jeu 1 », avec un test |
| Cybersécurité | Conforme |
| Six éléments du SDK signalés par le lanceur | Sans effet sur le code (relecture fonctionnelle) |

## Essai en jeu (c666da0, hors écran, son coupé, copie d'un monde d'essai)

- Le jeu signale le changement de version du mod et propose une sauvegarde ; le monde s'ouvre.
- `/survie saison` et `/survie` répondent ; le HUD s'affiche en survie.
- Seau d'eau visé sur la case : l'eau est posée si la case est vide, la bouilloire reste intacte.
- La bouilloire salée rend la bouilloire et le sel.

## Non essayé

Carnet, écran titre à l'écran, multijoueur, et les autres mécaniques en jeu.
