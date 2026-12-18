# Revue : la glace fond, et la glacière disparaît (14/12/2026)

Règle (cahier §8.5, décisions 12 du 14/12/2026) : chaque bloc de glace (glace, glace compactée, glace
bleue) a une réserve de froid ; la chaleur qu'il absorbe sans dépasser son plafond, quand ce qui
l'entoure est au-dessus de 0 °C, s'en retire ; vide, il devient de l'eau (de l'air dans le Nether).
Réserve : 50 MJ pour la glace, ×4 compactée, ×16 bleue ; réglage `[habitat] reserve_glace`. Kolann :
« Enlève la notion de glacière, ce sera au joueur de la construire avec des blocs et d'y mettre des
coffres dans la pièce froide. »

Code :
- `src/domaine/thermique.rs` : `Bloc::reserve`, `RESERVE_GLACE`, la fonte comptée dans `Zone::pas`, `prendre_fonte` ;
- `src/jeu/glace.rs` (nouveau), `src/jeu/file.rs` (nouveau, file par dimension partagée avec les cultures) ;
- `src/jeu/etat.rs` (pièce jointe de chunk `GLACE`), `src/jeu/thermique.rs`, `src/lib.rs` ;
- `src/domaine/reglages.rs`, `src/domaine/conservation.rs` (plus de paramètre `glaciere`).

Pas de dépôt Git : les constats corrigés sont décrits par le changement du code, pas par un commit.

## Durées mesurées (un bloc seul, `cargo test --lib durees_de_fonte -- --ignored --nocapture`)

| | Glace | Compactée | Bleue |
|---|---|---|---|
| Printemps 15 °C, maison de pierre | 3,1 j | 10,2 j | 32,0 j |
| Été 25 °C, maison de pierre | 1,9 j | 6,8 j | 22,9 j |
| Été 25 °C, avec un feu de camp | 1,5 j | 5,5 j | 19,1 j |

Une saison dure 28 jours.

## Trois revues adverses

Aucun bloquant.

| # | Revue | Gravité | Constat | Suite |
|---|---|---|---|---|
| F1 | fonctionnel | majeur | Un arrondi (`t = p + 1 ulp`) et le minimum d'un kilojoule par seconde faisaient fondre de l'intérieur un tas de glace sans source de chaleur | Corrigé : seuil `t > p + 0,001`, cumul en joules sans minimum ; test `un_tas_de_glace_a_son_plafond_ne_fond_pas` |
| F2 | fonctionnel | majeur | La glace compactée et la glace bleue fondaient dans un air sous 0 °C (leur plafond est sous 0) | Corrigé : la fonte ne compte que si la moyenne de ce qui entoure le bloc est au-dessus de 0 °C ; test `la_glace_bleue_ne_fond_pas_sous_zero` |
| F3 | fonctionnel, cyber | mineur | Une glace d'une autre sorte posée au même endroit héritait du total ; entrées orphelines après un piston ou une explosion | Corrigé : chaque entrée garde la réserve du bloc qui a absorbé, une autre sorte repart de zéro ; un chunk plein élague les entrées qui ne sont plus de la glace ou hors du chunk |
| F4 | fonctionnel | mineur | Une lecture et une écriture de la pièce jointe par bloc | Corrigé : regroupement par chunk dans `appliquer` |
| F5, C1 | fonctionnel, cyber | majeur (cyber) | `prendre_fonte` quadratique ; pendant le sommeil (trente pas), le verrou thermique serait tenu longtemps | Corrigé : cumul par position dans une table de hachage pendant `pas` |
| F6 | fonctionnel | mineur | Si l'état « eau » est introuvable, l'entrée était effacée sans fonte | Corrigé : l'entrée reste |
| F7, C3 | fonctionnel, cyber | mineur | Chunk non chargé pris pour « pas de glace » : le total était effacé | Corrigé : un bloc illisible garde son total |
| F8, C2 | fonctionnel, cyber | mineur | File pleine : notes perdues sans trace | Corrigé : compteur dans `/survie chaleur` (« notes de fonte perdues ») ; la file ne garde qu'une note par bloc et par seconde |
| F9 | fonctionnel | info | Deux joueurs dont les zones se recouvrent comptent deux fois ; la nuit n'avance que la zone du dormeur | Écarté : limite multijoueur (O9), écrite en tête de `glace.rs` |
| F10 | fonctionnel | mineur | File par dimension copiée de `cultures.rs` | Corrigé : `jeu/file.rs` (`FileParDimension`), utilisée par les cultures et la glace |
| F11 | fonctionnel | info | `conservation::vitesse` n'est appelée par aucun code de jeu | Écarté : la conservation des aliments n'est pas encore branchée ; la règle de la pièce froide (0 à 5 °C, ×0,25) l'attend |
| F12 | fonctionnel | mineur | Tests manquants (reprise après fermeture, Nether, `appliquer`) | En partie : test d'aller-retour du codec ; `appliquer` lit le jeu, couvert par l'essai en jeu |
| C4 | cyber | mineur | Une sauvegarde hostile peut remplir le chunk de positions étrangères | Corrigé par l'élagage (F3) |
| C5 | cyber | info | Casser et reposer la glace remet sa réserve à zéro | Écarté : voulu, la glace cassée et reposée est neuve |
| E1 | ergonomie | majeur | Aucun signe avant la fonte | **Question à Kolann** : une particule d'égouttement sur une glace presque fondue, ou une ligne dans `/survie chaleur` |
| E2 | ergonomie | majeur | La glace fondue laisse une source d'eau qui inonde | Écarté pour le code (c'est ce que fait la glace du jeu) ; écrit dans le cahier : la glace se pose dans la pièce, pas dans les murs. **Question à Kolann** si une eau qui s'étale moins est voulue |
| E3 | ergonomie | mineur | Le commentaire du réglage ne disait pas la durée de base | Corrigé : durées de base dans le commentaire |
| E4 | ergonomie | majeur | Le cahier ne disait pas comment bâtir une pièce froide | Corrigé : paragraphe « Bâtir une pièce froide », tableau des durées |
| E5 | ergonomie | mineur | « depuis l'ouverture du monde » faux après un redémarrage | Corrigé : « depuis le démarrage du serveur » |
| E6 | ergonomie | mineur | Au-delà de 4 096 blocs entamés par chunk, la glace ne fond plus, sans le dire | Corrigé dans le cahier (limite écrite) et par l'élagage |

## Essai en jeu (14/12/2026, instance `essai-realistic-survival`, mod seul)

Réserve réduite pour l'essai (`reserve_glace = 0.001`, remis ensuite). Cabane de briques de pierre
chauffée par un feu de camp, un bloc de glace et un bloc de glace bleue posés au sol dedans.

| Version | Résultat |
|---|---|
| Avant les correctifs des revues | La glace devient de l'eau en moins de dix secondes, la glace bleue ensuite ; `/survie chaleur` : « 2 blocs » fondus ; l'eau a envahi la pièce (72 puis 50 blocs d'air) |
| Après les correctifs | Même résultat : les deux blocs fondent, aucune note perdue |

`cargo test --lib` : 161 réussis, 3 ignorés. `cargo clippy --all-targets` : propre.

# Suite (14/12/2026) : l'eau gèle, la glace goutte

Kolann : « La glace se transforme en eau et inversement », puis oui aux gouttes avant la fonte.
Cahier §8.5 : « Une glace presque fondue goutte », « L'eau gèle, en miroir de la fonte », « Ce que
l'hiver arrête ».

Code :
- `domaine/thermique.rs` : `Bloc::plancher` (l'eau ne descend pas sous 0 °C), `RESERVE_GEL`, table `gel`, `prendre_gel` ;
- `jeu/glace.rs` : `noter_gel`, `en_surface`, `occupe`, redoux, gouttes ;
- `jeu/etat.rs` : codec `GLACE` version 3, avec la date de la dernière note ; la version 2 se relit ;
- `lib.rs` : hook `register`, qui demande la particule `minecraft:dripping_water`.

Durées du gel (`cargo test --lib durees_de_gel -- --ignored --nocapture`), mare de 3 × 3 sur deux de profondeur, nuit calme :

| Dehors | -2 °C | -5 °C | -10 °C | -20 °C |
|---|---|---|---|---|
| Gel de la surface | 10,1 j | 4,0 j | 2,0 j | 1,0 j |

Avec un vent de 20 km/h, ces durées baissent d'un quart.

## Trois revues adverses

| # | Revue | Gravité | Constat | Suite |
|---|---|---|---|---|
| G1, E3, S4 | fonctionnel, ergonomie, cyber | majeur | Le froid accumulé ne se perdait jamais : des nuits claires d'automne faisaient geler la mare d'un coup, et l'entrée restait d'une saison à l'autre | Corrigé : la date de la dernière note est gardée. Deux heures de jeu sans perte de froid remettent la source à zéro, et l'élagage retire ces entrées |
| G2, S5 | fonctionnel, cyber | majeur | L'eau gelait couche après couche (océans, lacs), et un joueur ou une bête dans l'eau pouvait se retrouver pris dans la glace | Corrigé : seule une source avec de l'air au-dessus gèle, sans rien accumuler ailleurs. Une source occupée par une entité attend qu'elle en sorte |
| S1 | cyber | majeur | Un chunk plein relançait l'élagage à chaque position nouvelle : des millions de lectures par seconde | Corrigé : un seul élagage par chunk et par tic |
| S2 | cyber | majeur | Gouttes sans dédoublonnage ni plafond : des milliers de paquets par seconde | Corrigé : positions dédoublonnées, 64 au plus par tic et par dimension |
| E2 | ergonomie | majeur | Les gouttes naissaient dans le sol, sous une glace posée au sol | Corrigé : gouttes sur le dessus quand le dessous n'est pas de l'air |
| E1 | ergonomie | bloquant (règle) | Dans le jeu de base, récolter la glace demande le Toucher de soie | **Question à Kolann**, écrite dans le cahier |
| G3 | fonctionnel | majeur (écart au cahier) | Le seuil de gel vaut le huitième de la réserve d'une glace, et le cahier parlait d'un miroir exact | Corrigé dans le cahier : ce huitième est voulu (la mare ne perd sa chaleur que par la surface) et donne les durées du tableau |
| E4, E5, E6, E9, E8, E13, G11 | ergonomie, fonctionnel | majeur à mineur | Le cahier ne disait pas où geler, ce que l'hiver arrête, le sens de « l'eau qui coule », la parade contre l'inondation et la perte de la glace compactée ; il se contredisait (« gèle sous -3 °C », « gel repoussé ») | Corrigé dans le cahier |
| S6 | cyber | mineur | Une écriture de bloc refusée comptait quand même | Corrigé : on compte et on retire l'entrée seulement sur `Ok(true)` |
| G8 | fonctionnel | info | Dans le Nether, le gel s'accumulait sans fin | Corrigé : rien n'y est noté |
| G6 | fonctionnel | mineur | `prendre_fonte` et `prendre_gel` en double | Corrigé : `avec_reserve`. La paire `noter` / `noter_gel` reste : deux appels d'une ligne |
| G7 | fonctionnel | mineur | Test du gel trop large, codec non testé avec une réserve négative | Corrigé : 1 à 2,5 jours ; aller-retour avec une réserve négative et relecture de la version 2. La décision de `appliquer` reste couverte par l'essai en jeu |
| E11, E12 | ergonomie | mineur | Texte du réglage, jargon « notes perdues » | Corrigé : « multiplie la durée … et le temps qu'une mare met à geler » ; « 0 échange non compté (file pleine) » |
| E7 | ergonomie | mineur | L'avertissement d'une glace ordinaire l'été ne dure qu'une dizaine de minutes | Écarté, écrit dans le cahier |
| G4 | fonctionnel | mineur | L'eau qui coule a aussi le plancher à 0 °C dans le modèle, et ses notes sont rejetées par l'adaptateur | Écarté pour l'instant : sans effet sur le jeu, coût borné par la surface. À reprendre si le lecteur apprend à distinguer la source |
| G5 | fonctionnel | mineur | Varech et herbes marines ne gèlent pas | Écarté : limite, le jeu ne les remplace pas |
| S3 | cyber | mineur | Au-dessus d'un océan, la file de 8 192 peut se remplir avec une dizaine de joueurs | Atténué par le gel limité à la surface (625 notes par joueur au plus) ; compteur visible ; limite |
| E14, G9, G10, S7, S8 | toutes | info | Pas de lecture de la réserve restante ; pas d'oscillation entre gel et fonte ; le plancher ne change ni le ressenti ni l'hydratation ; codec solide ; pas de duplication | Rien à corriger |

## Essai en jeu du gel (14/12/2026, instance `essai-realistic-survival`, mod seul)

Réserve réduite pour l'essai (`reserve_glace = 0.001`, remis ensuite). Cœur de l'hiver (jour 95), nuit claire, mare de 3 × 3 posée sur la pierre.

| Lieu | Dehors | Résultat |
|---|---|---|
| y = 120 | 0 à 2 °C | La mare ne gèle pas (attendu : il ne fait pas assez froid) |
| y = 280 | -9 à -10 °C | Les 9 sources gèlent en moins de 15 secondes ; `/survie chaleur` affiche « 9 sources gelées » |

Les gouttes ne se voient pas dans un essai piloté à distance ; leur envoi est couvert par la compilation, pas par l'œil.

`cargo test --lib` : 164 réussis, 4 ignorés. `cargo clippy --all-targets` : propre.

# Suite (14/12/2026) : la glace se récolte à la pioche

Kolann : « une pioche normal suffit ». Code : `recolter` dans `jeu/glace.rs` ; hook `break_block`, écouté en dernier, et `bloc_retire` dans `lib.rs`. Le mod annule la casse du jeu, casse lui-même le bloc sans butin ni eau, fait tomber la glace, use la pioche d'un point, compte la statistique et la fatigue.

| # | Revue | Gravité | Constat | Suite |
|---|---|---|---|---|
| S1, R1 | cyber, fonctionnel | élevée | Le mod cassait le bloc avant qu'un mod de protection de zone, appelé après lui, ait pu refuser | Corrigé : `#[listener(priority = i32::MIN)]`. Un refus d'un autre mod saute cet écouteur |
| R3, E6 | fonctionnel, ergonomie | moyen | Statistique « blocs minés » et fatigue non comptées | Corrigé : `award_stat` (minés, outil utilisé) et `add_exhaustion(0,005)` |
| R6 | fonctionnel | mineur | Un écouteur passé avant pouvait changer le bloc : le mod cassait autre chose et faisait tomber de la glace | Corrigé : le bloc est relu, et rien n'est fait si ce n'est plus la même glace |
| R8 | fonctionnel | mineur | L'objet était préparé avant de vérifier la pioche | Corrigé : la pioche d'abord |
| E1 | ergonomie | moyen | Le cahier disait qu'à la main toute glace redevient de l'eau ; or la glace compactée et la bleue sont perdues | Corrigé dans le cahier |
| E4, E5 | ergonomie | faible | Le Toucher de soie devient inutile pour la glace ; la vitesse de minage n'était pas dite | Corrigé dans le cahier |
| S2, R2, S3 | cyber, fonctionnel | moyen | Les autres mods voient une casse « par le niveau » (pas de `player_destroyed_block` ni de `block_drops` avec le joueur) ; un mineur de filon voit la casse refusée et la glace tombe au sol | Écarté : pas de voie propre avec l'API (`player_destroy_block` relancerait la casse du jeu, qui pose l'eau). Écrit en limite dans le code et le cahier |
| E3 | ergonomie | moyen | Recasser une glace entamée et la reposer lui rend toute sa réserve | **Question à Kolann** : garder l'usure dans l'objet, ou l'admettre |
| E2 | ergonomie | moyen | Rien n'apprend au joueur qu'il faut une pioche | **Question à Kolann** (un message la première fois) |
| R4, R5, R7, S4, S5, E7 | toutes | faible, à vérifier | Pioche à 1 point, Solidité, usure d'une pioche d'un autre mod, son de casse en double, bloc fantôme côté client | À voir en jeu ; l'usure suit `hurt_and_break` du jeu |

Essai en jeu (14/12/2026, mod seul) : glace à la pioche de fer → air, une glace tombée, usure 1 ; glace bleue → une glace bleue tombée, usure 1 ; glace à main nue → source d'eau (règle du jeu). Au premier essai, de l'eau qui coule est apparue à la place de la glace bleue ; au second, avec la correction des revues et la glace bleue posée loin de toute eau, la case reste de l'air : l'eau venait d'une source voisine. Un essai intermédiaire a été perdu (joueur déconnecté à l'arrivée dans le monde, « Fin du flux », sans erreur du mod) ; il ne s'est pas reproduit.

# Suite (14/12/2026) : le froid restant suit la glace, et le conseil de la pioche

Kolann : E3 → « capacité d'absorption thermique » gardée dans l'objet ; E2 → oui, un message la première fois. Code : `jeu/glace.rs` (section « le froid restant suit la glace », `recolter`, `conseiller_la_pioche`), `jeu/etat.rs` (`conseil_pioche`), `lib.rs` (partie `GlaceEntameeObjet` attachée aux trois glaces). Trois relecteurs indépendants : fonctionnel (F), ergonomie (E), cybersécurité (S). Pas de dépôt Git, donc pas de commit par constat : chaque correction est nommée ici et vérifiable dans le code.

| # | Revue | Gravité | Constat | Suite |
|---|---|---|---|---|
| F1, E1, S5 | toutes | bloquant | Main vide : `main.stack` rend `None`, `recolter` sortait avant le conseil ; le cas visé ne le déclenchait jamais | Corrigé : la main vide compte comme « sans pioche » (`outil.as_ref().is_some_and(…)`) |
| F2, E2, S1 | toutes | important | Un outil Toucher de soie autre qu'une pioche rendait une glace entamée entière, avec un conseil faux | Corrigé : `toucher_de_soie` (lu dans `minecraft:enchantments`) fait passer par la récolte du mod, qui pose la marque ; pas de conseil |
| S3 | cyber | faible | Le plancher de 10 % redonnait du froid à chaque casse d'une glace presque vide | Corrigé : sous 10 %, `froid_restant` rend 0 et rien ne tombe |
| E3, F10 | ergonomie, fonctionnel | majeur | Reprendre une glace aussitôt posée lui faisait perdre une dizaine et couper la pile | Corrigé : sous 2 % absorbés (`REPRISE`), la glace reste entière ; gain possible par cycle borné à 2 % pour un coup de pioche |
| E4 | ergonomie | majeur | Deux piles « Glace » identiques à l'écran | Corrigé : hook client `item_bar`, barre sous l'icône (bleue, orange à 20 % ou moins) |
| E9 | ergonomie | mineur | L'infobulle ne signale pas la glace presque vide | Corrigé : « (goutte une fois posée) » à 20 % ou moins. Couleur : gris `0xAAAAAAAA`, lisible pareil en RGBA et ARGB (le SDK ne dit pas l'ordre) ; l'orange de la ligne est écarté pour cette raison |
| E7 | ergonomie | moyen | Texte du conseil vague (« à la main », « se brise ») | Corrigé : texte de la revue repris, cahier aligné |
| F7, S5 | fonctionnel, cyber | mineur | Le drapeau était écrit même si la ligne du chat ne partait pas | Corrigé : drapeau écrit seulement si `tell` rend `Ok(true)` |
| F5, S4 | fonctionnel, cyber | mineur | Chunk plein : la glace posée repartait entière sans élaguer | Corrigé : `poser` élague une fois (niveau du joueur qui pose) avant de renoncer |
| F8 | fonctionnel | mineur | Liste des glaces, seuil et chunk écrits plusieurs fois | Corrigé : `GLACES`, `seuil_de`, `chunk_de` |
| F9 | fonctionnel | mineur | Tests manquants | Ajoutés : reprise, sous 10 %, barre, Toucher de soie, conseil gardé à la réapparition. `poser` et `froid_du_bloc` touchent l'hôte : couverts par l'essai en jeu |
| S4 (entrée périmée après récolte) | cyber | faible | La récolte ne retirait pas l'entrée du chunk | Écarté : `break_block` appelle `bloc_retire` → `glace::oublier` après une récolte réussie (vérifié par F) |
| S2, E10, F3 | toutes | moyen | Recette de la glace compactée et piston remettent la glace à neuf | Écrit en limite au cahier ; la recette est **à trancher par Kolann** (le hook `item_crafted` permettrait de faire suivre la moyenne) |
| F4, F6 | fonctionnel | mineur | Réglage changé : joules pour une glace posée, pour cent pour une glace portée ; module éteint : la marque se perd | Écrit au cahier |
| E5 | ergonomie | majeur | Une glace posée entamée ne se voit pas tant qu'elle ne goutte pas | Reporté : proposition d'une ligne dans `/survie chaleur`, à soumettre à Kolann |
| E6 | ergonomie | moyen | Conseil une seule fois, après la perte | Écarté : Kolann a demandé « la première fois » ; la variante (redire tant qu'aucune récolte à la pioche) lui est signalée |
| E8 | ergonomie | mineur | Chat au lieu de la barre d'action | Gardé et justifié dans le code et le cahier |
| F, S (dimension) | fonctionnel, cyber | à vérifier | `Holder::Chunk` vise la dimension courante de l'hôte pendant la pose et la casse | À essayer en jeu dans le Nether |

`cargo test --lib` : 170 réussis, 4 ignorés. `cargo clippy --all-targets` : propre. Essai en jeu : à faire (la partie surveillée de Kolann occupe l'instance).
