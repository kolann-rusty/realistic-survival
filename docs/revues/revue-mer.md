# Revue de l'eau de mer (14/12/2026)

Kolann : « fait un vrai fluide salé ». Code : `jeu/mer.rs` (fluide déclaré, océans convertis au chargement des chunks), `data/`, `assets/`, et les ajouts dans `domaine/thermique.rs`, `jeu/eau.rs`, `jeu/etat.rs`, `jeu/glace.rs`, `jeu/lecture.rs`, `lib.rs`. Compte rendu de l'auteur : `atelier/rs-sel/COMPTE-RENDU.md`. Trois relecteurs indépendants : fonctionnel (F), ergonomie (E), cybersécurité (S).

**État : aucun constat n'est encore corrigé.** La revue fonctionnelle met en doute la voie elle-même : la vérification en jeu passe avant les corrections.

| # | Revue | Gravité | Constat | Suite |
|---|---|---|---|---|
| F3 | fonctionnel | bloquant si confirmé | Dans le jeu Java, les poissons, calmars et dauphins ne naissent que dans le bloc d'eau du jeu, pas dans un fluide du tag `water` | **Essai en jeu d'abord** |
| F4 | fonctionnel | important, à vérifier | Blocs immergés non remplis, varech qui ne pousse plus, colonnes de bulles, poudre d'os, semelles givrantes, pêche, lave contre eau de mer | Essai en jeu |
| S1 | cyber | haute tant que non vérifié | Monde ouvert sans le mod : les océans convertis pourraient devenir de l'air | Essai sur une copie du monde ; commande de retour à écrire |
| F1, S5 | fonctionnel, cyber | important | `OceanFloor` s'arrête sur la glace : l'eau sous un océan gelé reste douce, et le chunk est marqué quand même | À corriger |
| F2, E3 | fonctionnel, ergonomie | important | La glace de mer fond en eau douce (règle de l'auteur, pas de Kolann) ; la bouteille la dit salée | Proposé à Kolann : elle redevient eau de mer |
| F5, E4 | fonctionnel, ergonomie | important | « Mer » défini par le tag pour la conversion, par le nom du biome pour la soif : la plage reste douce mais se boit salée | À corriger : un seul prédicat ; plages à trancher par Kolann |
| S2 | cyber | moyen | `MER.get` pose une pièce jointe dans chaque chunk examiné | À corriger : `get_existing` |
| S3, S4 | cyber | moyen | File en retard en élytre (chunks déchargés comptés, pas de dédoublonnage) ; 16 courses par colonne | À corriger |
| E1, F11 | ergonomie | haute | Teinte fixe : pas plus sombre partout, perd la couleur des océans chauds et froids | Essai en jeu (remplace ou multiplie ?) |
| E5 | ergonomie | haute | Seau d'eau de mer à la même icône que le seau d'eau | À corriger |
| E6 | ergonomie | moyen | L'océan ne gèle plus de lui-même, rien ne l'explique | Leçon unique dans le chat proposée |
| E7, E8, E9, E11, E12 | ergonomie | moyen à bas | Chaudron, seau de poisson, chaudron qui dessale, arrosage, seau d'eau douce puisé dans une ruine | À trancher ou à écrire en limites |
| F6, F7, F8, F10, F12, S6, S7, E10, E13, E14 | toutes | mineur | Liseré de bord de chunk, file dupliquée de `file.rs`, tests manquants, compteurs non affichés, palette recalculée, eau des joueurs convertie, petits défauts de journal, noms anglais, texte du cahier | À corriger avec le lot |
| F9 | fonctionnel | mineur | Les durées de gel mesurées sur une mare posée sur un sol à +2 °C, pas sur une mer profonde | Banc d'essai « mer profonde » avant le cahier |

## Essai en jeu et retour à l'eau du jeu (14/12/2026, 19 h 06 à 19 h 12)

- **Constat en jeu, plus grave que F3** : le joueur traverse l'eau de mer du mod comme de l'air. Il ne nage pas, ne se noie pas, chute jusqu'au fond et prend des dégâts de chute. La doc d'Horizon (content mods) le dit : « The fluid is in no vanilla fluid tag, so entities don't swim in it ». L'entrée dans le tag `minecraft:water` ne suffit pas : les entités ne suivent que `minecraft:water` et `minecraft:lava`. Aucune propriété de `WorldFluid` ne règle la nage. Les poissons et le varech, eux, étaient présents.
- **Correction** : `jeu/mer.rs`, la conversion est arrêtée. Chaque chunk marqué converti rend son eau de mer à l'eau du jeu, à chaque niveau et sur toute la hauteur, puis il est marqué « rendu » (version 0, lue par `get_existing`). Le fluide reste déclaré pour que ses blocs ne deviennent pas inconnus. Le code de la conversion est gardé dans `atelier/mer-conversion-v1.rs`. 229 tests, clippy propre.
- **Vérifié en jeu après relance** : dans la zone de l'essai, 0 bloc `sea_water` (5 443 blocs d'eau du jeu), 0 dans un rayon de 256 blocs, varech intact, aucune erreur au journal. Nage revérifiée à 19 h 12 : le joueur nage, sans chute ni dégâts. Noyade revérifiée en survie à 19 h 13 : l'air baisse sous l'eau et remonte à la surface.
- **Limites restantes** : un seau d'eau de mer déjà rempli reste un seau d'eau de mer, et un chunk converti mais jamais rechargé ne sera rendu qu'à son prochain chargement.
- **Les constats F1 à F12, E et S ci-dessus visaient la conversion** : ils sont sans objet tant qu'elle reste arrêtée.
- **À trancher par Kolann** : comment l'eau de mer gèle à -10 °C sans bloc distinct.
