# Revue du portage sur la Nightly du 28/12 (a397cae, Minecraft 26.4.1)

Branche `lot-nightly-a397cae`, partie de `lot-cartes` (`59dbb89`). Ni publié, ni versionné : les numéros restent
0.1.0-alpha.4.

Portage : `fe340d6` (épinglage). Aucun changement de code : sur les 2697 éléments de l'API que le mod utilise,
`cargo horizon-mod update` n'en signale qu'un (`text::Text`), et le mod ne le construit pas champ par champ.

## Relecture

Une relecture indépendante : les 931 commits d'Horizon entre `0342a42` et `a397cae`, triés par titre, une cinquantaine de
diffs lus.

| Constat | Suite |
|---|---|
| M1, moyen : l'appui d'un bloc suit maintenant sa forme (Horizon `e2b1c2e`) ; torches et lanternes ne tiennent plus sur certains blocs du mod | Accepté, c'est la règle du jeu d'origine ; vu en jeu, détail plus bas ; à dire dans les notes de version |
| M2, moyen : `outils/essai-seul.ps1` visait encore la Nightly du 25/12 | Corrigé, `e2cf4a2` |
| m1 : les infobulles passent à la ligne à 170 px | Vu en jeu ; celle des graines d'orge tient tout juste en 1280 × 720 |
| m2 : proposer de l'orge ou du seigle à un cheval, un âne ou un lama arrête le clic | Ouvert ; essayé sur un cheval apprivoisé : on monte dessus, l'orge reste en main |
| m3 : une bouteille vide se remplit à un bloc gorgé d'eau | Vu en jeu ; accepté |
| m4 : les vagabonds n'ont plus besoin du ciel dans les grottes de glace | Accepté ; non essayé en jeu |
| m5 : voile vert de la nausée quand les distorsions sont réglées sous 100 % | Ouvert, non essayé en jeu |
| m6 : le jeu renvoie l'inventaire après une pose refusée, comme `renvoi.rs` | Ouvert, sans effet connu |
| m7 : ARCHITECTURE nommait `0342a42` | Corrigé, `a870491` |

## Essai en jeu (a397cae, hors écran, son à 0, instance d'essai)

Copie d'un monde d'essai, préparée sur la version du 25/12 avec torches et lanternes, puis ouverte sur celle du 28/12.

- À l'ouverture, et quand un bloc voisin change, rien ne tombe. La torche tombe quand son support change d'état : vu pour
  le tonneau, le râtelier et le réchaud, et pour la torche accrochée au flanc du tonneau et du poêle.
- Pose à la main, torche ou lanterne sur le dessus : refusée sur le tonneau, la meule, le râtelier et le réchaud ;
  acceptée sur la cheminée, la bouilloire, le poêle, la pompe à air et le séchoir.
- La bouilloire se pose sur un feu de camp allumé.
- Glace à la pioche en survie : un bloc de glace, un point d'usure.
- `/survie` et neuf de ses commandes répondent.
- Aucun message de réglage de l'horloge, l'horloge avance ; ni erreur ni panic au journal, aucun avertissement qui vise
  le mod.

926 tests réussis, 5 ignorés ; `cargo horizon-mod check` passe. Non essayés : lanterne sous le faîte de la tente, deux
joueurs, un serveur, le pack de textures et un shader, une nuit dans un lit.
