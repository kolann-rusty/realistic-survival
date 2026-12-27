# Lot « cartes », partie Animaux (27/12/2026)

Règles : `docs/conception-cartes/animaux.md`. Rien de ce lot n'a été essayé en jeu : la liste des essais est en bas.

## Ce qui est fait

| Sujet | Règle | Où |
|---|---|---|
| Viandes | Apports du document, cuites ; crues à 60 % des protéines et deux tiers des graisses | `domaine/nutrition.rs` |
| Réserves | Salée, fumée ou séchée, une viande nourrit comme la pièce cuite dont elle vient (donnée `realistic_survival:viande`) ; sans origine connue, 22 et 11 pour la viande, 19 et 8 pour le poisson | `domaine/nutrition.rs`, `jeu/reserves.rs`, recettes du fumoir |
| Butin | Vache et champimeuh 2 à 4 bœufs et 1 à 3 cuirs, poule 1 à 3 plumes, cochon 1 à 2 saindoux, chèvre 1 à 2 viandes, ours 3 à 4 fourrures | `jeu/contenu.rs` |
| Nutrition | 120 s par point ; sous 20 % de végétaux, un soin naturel sur deux | `domaine/reglages.rs`, `jeu/serveur.rs`, `jeu/air.rs` |
| Rations | Vache 1,5, cheval 2, âne 0,5, autres 1 | `domaine/elevage.rs`, `domaine/reserves.rs` |
| Confort | Table du document, survie inchangée ; couverture : 10 °C de mieux pour le cheval | `domaine/elevage.rs`, `jeu/produits.rs` |
| Cochon | Mange les aliments avariés, au râtelier et à la main ; il les prend avant les légumes | `domaine/reserves.rs`, `jeu/reserves.rs` |
| Doublures | Laine, duvet, fourrure ; trempées, elles gardent 60, 0 et 30 % | `domaine/vetements.rs` |
| Laine libérée | Serviette, masque, voile, gourde isotherme, enduit au saindoux, deux peaux de lapin pour une fourrure | `outils/contenu.py` |
| Soins | Tonte tous les 4 jours, mue des poules en automne, brossage hebdomadaire, un bol de soupe par jour | `jeu/produits.rs` |
| Étable | Fumier et couche chaude, chaleur des bêtes dans leur pièce, meule à cheval | `jeu/fumier.rs`, `domaine/fumier.rs`, `domaine/thermique.rs` |
| Réglage | `[elevage] roles = true` | `domaine/reglages.rs` |

Pour les autres parties du lot : `realistic_survival:down_lining`, `realistic_survival:linen_cloth`,
`vetements::Doublure::Duvet` et `Doublure::part_gardee_trempee()` existent sous ces noms.

## Choix faits là où le document laissait le choix

- **Cuir de vache** : le document dit « plus de cuir » sans chiffre ; un de plus.
- **Couche chaude** : un fumier sert à neuf cases, celle au-dessus de lui et ses huit voisines. Il se pose sous la terre
  labourée. Après dix jours, il devient de la terre. Entamé, il ne se reprend plus.
- **Fumier et plumes au sol** : ils restent un jour et demi de jeu au lieu de cinq minutes.
- **Brosse** : chèvre une fourrure au printemps, lama une laine de la couleur de sa robe, cheval deux crins ; une fois par
  semaine. Un crin donne une ficelle. Une brosse sert seize fois. Un cheval ou un lama sauvage refuse.
- **Couverture** : quatre laines et deux ficelles. Elle prend la place de l'armure du cheval.
- **Meule** : elle moud sans attendre. « Deux fois plus vite » veut donc dire deux grains par clic au lieu d'un. Cheval,
  âne ou mule attaché à un piquet, à trois blocs de la meule.
- **Chaleur** : 300 W aussi pour l'âne, la mule, le lama et le dromadaire, 100 W pour la chèvre et le cochon, 10 W pour le
  lapin. Les petits ne chauffent pas. Leur souffle se comptait déjà.
- **Mue** : la poule prend un grain au râtelier, ou de la main, quand sa plume est due.
- **Lapin** : il garde sa fourrure directe (0 ou 1), en plus de la recette des deux peaux.
- **Ragoût de lapin** : il garde son apport d'avant.

## Écarts et manques

- **Garde du chien et chat contre les rats** : non codés, ils dépendent des cartes d'hiver et d'automne.
- **Sac de couchage, lit et paillasse** : dans la partie « Retour, nuit, couchage ».
- **Un réglage déjà écrit garde sa valeur** : le fichier créé par une version d'avant contient
  `secondes_par_point = 300`. Ces joueurs restent à 300 tant qu'ils ne le changent pas.
- **Rôles coupés** : reviennent les apports, rations, plages, tontes, soupe et doublures d'avant. Le butin suit au prochain
  chargement des tables (`/reload`). La recette d'une viande de chèvre, le fumier déjà posé, les 120 s et l'effet des
  végétaux restent.
- **Distributeur** : dans les dix secondes qui suivent un chargement, il peut encore tondre un mouton tondu depuis peu.
- **Plumes et fumier** : une bête dont le chunk n'est pas chargé n'en donne pas. Les 140 plumes de dix poules supposent
  donc que le joueur reste dans les parages.
- **Packs de textures 32, 64 et 128 px** : ils n'ont pas les nouveaux objets, qui gardent leurs 16 px.

## Corrigé en passant

L'air lourd devait refuser un soin sur deux. L'alternance repartait de zéro chaque seconde, et d'après la lecture du code
tous les soins étaient refusés. Elle continue maintenant ; un test le vérifie, l'effet en jeu reste à voir.

## À essayer en jeu

Partir d'un monde d'essai, `/gamemode survival`, réglages par défaut. `/survie saison fixer` choisit la date.

1. **Démarrage** : le journal n'annonce ni table de butin refusée, ni recette refusée, ni bloc `manure` refusé.
2. **Butin** : `/summon minecraft:cow`, tuer dix vaches sans Butin → 2 à 4 bœufs et 1 à 3 cuirs chacune. Même essai avec la
   poule (1 poulet, 1 à 3 plumes), le cochon (saindoux), la chèvre (viande), l'ours blanc (3 à 4 fourrures). Une chèvre
   tuée en feu → viande rôtie.
3. **Infobulles** : steak +30 et +22, porc +20 et +25, chèvre rôtie +20 et +6. Bœuf et porc salés au tonneau → deux piles, la
   ligne « Viande d'origine », et les apports du steak et du porc. Même essai au fumoir et au séchoir. **Au fumoir, une
   seconde fournée doit s'empiler sur la première.**
4. **Végétaux** : jauge sous 20 % → « ! » au HUD, conseil dans le carnet, vie qui remonte deux fois moins vite. Air lourd
   dans une pièce close → soins ralentis, non coupés.
5. **Doublures** : coudre le duvet sur une chemise de lin → « doublure de duvet », « Trempée, la doublure garde 0 % ». Sous
   l'eau, `/survie` → isolation proche de 0 ; avec la laine, elle garde 60 %. La cisaille rend la doublure de duvet.
6. **Recettes** : chacune dans la grille (toile, serviette au lin, masque et voile en toile, gourde aux plumes et à la
   fourrure, enduit au saindoux, fourrure de deux peaux, ficelle de crin, couverture). Quatre peaux font toujours un cuir.
7. **Tonte** : tondre, laisser repousser, retondre → « Laine trop courte », même chose au distributeur. Quatre jours plus
   tard → tonte permise.
8. **Mue** : en automne, une poule près d'un râtelier garni de graines → une plume au sol, puis une tous les deux jours.
9. **Brosse** : chèvre au printemps → une fourrure ; en été → refus dit. Lama apprivoisé → une laine. Cheval apprivoisé →
   deux crins, sans monter en selle. Second essai le même jour → refus et nombre de jours. La brosse s'use.
10. **Soupe** : un bol sur une champimeuh → soupe ; second bol → « Plus de soupe aujourd'hui ».
11. **Couverture** : clic droit sur un cheval apprivoisé → elle se voit sur lui (raccord du dos et des flancs), elle est
    dans son inventaire et s'enlève. Accroupi, main vide → « à l'aise de -15 ». Sur un cheval en armure → rien ne se perd.
12. **Cochon** : en hiver, un aliment avarié au râtelier → « restes pour les cochons », puis le cochon est nourri. À la main
    → « Nourrie pour la journée ». Un aliment frais est refusé.
13. **Rations** : l'hiver, une vache et un mouton à deux râteliers garnis d'une balle → la vache en prend une fois et demie.
14. **Fumier** : vache sur une litière → un fumier au sol en deux jours, encore là après cinq minutes. Le poser sous la terre
    labourée ; accroupi sur la culture, le seuil de gel baisse de 5 °C, aussi une case à côté. Onze jours plus tard → de la
    terre. Un fumier cassé aussitôt posé se reprend ; un vieux rend de la terre.
15. **Chaleur** : deux vaches dans une petite pièce close, l'hiver ; après 10 s, `/survie chaleur` → « bêtes 600 W » et la
    température monte. Dehors → rien. L'air de la pièce baisse.
16. **Meule** : cheval attaché à une barrière à trois blocs → deux grains par clic ; détaché → un.
17. **Monde de l'alpha.4** : râteliers, tonneaux, bêtes et vêtements doublés s'y retrouvent.
18. **`roles = false`** puis `/reload` : steak +25 et +15, tonte sans attente, plus de saindoux.
