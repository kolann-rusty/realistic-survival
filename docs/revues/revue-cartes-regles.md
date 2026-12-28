# Revue du lot « cartes » : fonctionnement, régression, factorisation

Relecture indépendante de l'assemblage du lot, avant corrections : 13 constats (1 bloquant, 2 majeurs, 5 moyens,
5 mineurs). Chacun a été vérifié dans le code. 878 essais passent après corrections ; **rien n'a été essayé en jeu**.

| Constat | Gravité | Décision | Commit |
|---|---|---|---|
| R1 le serveur se fige quand le colporteur s'en va (verrou repris dans le bloc d'un `if let`) | bloquant | **corrigé** : la visite est copiée avant le bloc. Même défaut cherché dans tout `src/jeu`, voir plus bas | `62cacc6` |
| R2 une mule bâtée disparaît avec son chargement | majeur | **corrigé** : une bête apprivoisée qui porte une selle, une couverture (armure, tapis) ou un nom, et toute bête chargée d'un coffre, ne sont jamais prises, ni par la meute ni par les pillards, même équipées pendant la chasse. Des autres, la meute n'emporte que la chair, le cuir et la laine ; selle, armure et longe tombent sur place (`jeu/betes.rs`, `elevage::epargnee`, `elevage::est_sa_chair`) | `826038a` |
| R3 dormir en route cache les lieux des défis | majeur | **pas traité ici** : corrigé à part, avec la boussole | — |
| R4 rouvrir le monde annule « La longue nuit » et « Le ciel de cristal » du jour | moyen | **corrigé** : les cartes se chargent avant le ciel et la météo ; chargées en pleine journée (module rallumé), elles font retirer la météo et recaler le ciel | `b6f29f5` |
| R5 quitter pendant la fuite des pillards perd les vivres | moyen | **corrigé** : à l'arrêt du serveur, les vivres tombent à la maison (sinon où est le voleur), la bête est lâchée, la patrouille part ; ses membres ne sont plus gardés dans la sauvegarde. La soirée reste comptée | `204310f` |
| R6 « Les mouches » vieillissent le temps d'avant la carte | moyen | **corrigé** : `conservation::age_au_debut`, lue par les mouches et par la moisissure | `5d70ada` |
| R7 les mares reviennent dans ce qui a été bâti | moyen | **corrigé** : une mare se juge entière ; un bloc bâti dedans, au bord ou au fond, ou un toit au-dessus (feuillage à part), et elle est abandonnée | `15a9145` |
| R8 les pillards ont leur propre définition d'une bête d'élevage | moyen | **corrigé** : `serveur::est_d_elevage`, et seulement ce qui mange au râtelier (`elevage::est_du_betail`). Une bête menée par un autre que le joueur (lama d'un marchand ambulant) est épargnée | `6bd22ea` |
| R9 des effets restent quand on coupe le module | mineur | **corrigé** : le mal du noir et le minage accéléré s'arrêtent dans la seconde | `a901579` |
| R10 un réveil par le froid se dit aussi « mauvais rêve » | mineur | **corrigé** : pas de rêve si le froid réveille avant minuit ; un joueur réveillé par le froid n'a que ce message | `d3ecd03` |
| R11 la fièvre a deux règles | mineur | **corrigé** : `serveur::symptomes_complets`, lue le jour et la nuit ; la plus forte fièvre compte seule | `3a4ab20` |
| R12 la mousson s'annonce plusieurs fois | mineur | **corrigé** : une fois par jour (une fois de plus si le monde est rouvert ce jour-là) | `35f1e12` |
| R13 règles et aides écrites plusieurs fois | mineur | **corrigé en partie**, voir plus bas | `99d2062` |

## R1 : les autres verrous

- Trois autres blocs tenaient un verrou pendant un appel au jeu, sans le reprendre : joueur libéré quand le module se coupe
  et état du monde écrit (`cartes_hiver.rs`), état de l'été écrit (`cartes_ete.rs`). Corrigés dans le même commit, avec la
  recherche des feux de pierre finis, qui lisait le monde sous verrou.
- L'essai `aucun_verrou_ne_vit_pendant_un_bloc_qui_appelle_le_jeu` (`jeu/etat.rs`) relit les sources de `src/jeu` et échoue
  si un `if let`, `match`, `while let` ou `for` prend un verrou dans sa condition et reprend un verrou ou passe l'hôte dans
  son bloc. Il cherche dans le texte : il ne voit ni un verrou caché derrière une fonction qu'il ne connaît pas, ni une garde
  tenue par un `let`.
- Gardes tenues par un `let` : relues à la main. Quelques-unes, d'avant ce lot, lisent le monde sous verrou (`bouilloire.rs`,
  `mer.rs`, `client.rs`, `vent.rs`), avec un hôte en lecture seule ; laissées telles quelles.

## R13 : ce qui est réuni, ce qui reste

Réuni : direction et distance (`domaine::retour`, que `domaine::lieux` reprend), `est_une_buche` (`domaine::chauffage`, lue par
le poêle, le mal du bois et le bûcher : le bûcher ne compte donc plus les bûches d'un autre mod), le rayon sans feu
(`voyage::RAYON_SANS_FEU`), le nom d'une bête (`jeu::betes::nom`, dans la langue du joueur : deux des anciennes versions
disaient l'espèce en anglais), et `cartes::poser_le_progres` à la place de `cartes_ete::compter`.

Reste : « retirer un de la main » (quatre versions), `ouverte` et `ouverte_pour` de chaque saison (leurs tests diffèrent :
les réunir changerait des règles), `demi_journees` à côté de `jours_de_marche` (elles n'arrondissent pas pareil), et le module
commun aux saisons, dont `jeu/betes.rs` n'est qu'un début.

## Limites connues

- R5 : un plantage du jeu, sans arrêt propre, perd encore les vivres en fuite.
- R5 : quitter le monde pendant l'approche des pillards les fait partir pour ce soir-là.

## Essai du 28/12

Premier essai en jeu (41 min, sur l'assemblage d'avant les trois relectures) : aucun défaut bloquant. 901 essais automatiques
passent après ces corrections ; **aucune n'a été revue en jeu**.

| Défaut | Commit ou raison |
|---|---|
| Le bûcher s'éteint sous la neige, la nuit est perdue sans un mot | `743cefc`. Dressé, il tient : le mod ranime ses flammes. L'eau, des bûches retirées, un allumage trop tardif ou une nuit sans témoin se disent. Ce feu entretenu ne gagne plus la forêt (rien ne brûle à 3 blocs du tas) |
| Même question pour les autres feux à tenir | Feu de veille : un feu nu s'éteignait sous la pluie, corrigé dans le même commit ; feu de camp, cheminée et poêle n'y sont pas sensibles ; le message distingue le feu éteint du feu quitté. Souche mère : un feu de camp, sous terre, qui dit déjà quand il meurt. Phare : jugé sur le moment, rien à tenir |
| La carte gagnée est illisible sous le reflet d'objet enchanté | `39f2edd`. Plus de reflet ; la tranche d'un fléau est dorée. Une carte déjà gagnée garde le sien |
| Le mal du bois épargne les arbres d'une île | `62554f2` |
| Le bois sec allonge le charbon du réchaud | `7cbb32f` |
| « Trop froid pour dormir » disparaît aussitôt | `513b2e3`. Les avertissements du corps attendent trois secondes |
| `/survie cartes commencer` répond à côté pendant la recherche | `0632179`. Rien ne commence tant que la nouvelle main n'est pas annoncée |
| Aux rangs II et III, l'effet donne les chiffres du rang I | `215bc15` `4698b39`. Une ligne de plus à l'annonce ; le carnet l'avait déjà. Vrai chiffre pour le grand hiver (22,5 et 30 °C) et la canicule (15 °C, sa borne) ; « Les ruches muettes », « La longue nuit » et « Le mal du bois » disent que leur effet ne change pas |
| Album : la seconde ligne est coupée | `6803942`. Textes plus courts, et repli (sans gras, puis « … »). Toutes les lignes des onglets Cartes et Route mesurées dans les deux langues, aux largeurs de la police du jeu recopiées de mémoire dans l'essai |
| Vu en passant : « Le bon cap » doublé montrait une clé brute au carnet | `c98abd1` |
| Pillards en Paisible | `6f3425b`. Ni patrouille ni meute ; les pillards, les loups et la longue nuit ne se tirent pas, ni, au rang III, les cartes dont une voie demande un monstre |
| Mare de la canicule toujours pleine | `21573c7`. 16 colonnes par seconde au lieu d'une : le tour des 48 blocs prend deux minutes et demie |
| `time rate` refusé quatre fois | `384f812`, **cause non trouvée** : le jeu répondait « échec » sans motif, au milieu d'autres commandes ou à la mort. Sans effet : l'ancienne vitesse reste deux secondes de plus. Le journal garde maintenant la réponse du jeu |
| `/time set` recule le calendrier | Comportement du jeu. Les tableaux d'essai de `docs/lots/` sont corrigés : `9b35c74` |
| Brume : une ligne nette à l'horizon | **Pas un défaut** : à sa hauteur sur l'image, le bord de la plateforme d'essai est à une quinzaine de blocs, avant que la brume ne soit pleine. À revoir sur un vrai terrain |

Reste : quitter le monde pendant un feu de veille ou une nuit en mer perd la nuit sans message (le suivi n'est pas gardé).

## Second essai du 28/12

Second essai en jeu (51 min, après les corrections J1 à J13) : aucun bloquant, un majeur, deux moyens, cinq mineurs. 909 essais
automatiques passent après ces corrections ; **aucune n'a été revue en jeu**.

| Défaut | Commit ou raison |
|---|---|
| La ruche refusée « en route » disparaît de l'écran | `6cdbe14`. Le jeu n'envoie qu'une case qui change, et l'interface n'a pas de renvoi d'inventaire : l'objet des deux mains porte une marque deux tics, puis la perd (`jeu/renvoi.rs`). Même traitement pour la litière, le sac de couchage, le voile, la poudre d'os, le seau tendu à la lave, le lait et la soupe refusés ; pour ces trois derniers, les cases vides repartent aussi, le plein ayant pu s'y ranger à l'écran |
| La boussole et le carnet comptent du simple au double | `720f2be`. Une règle, `retour::jours_de_marche`, le chemin compté double de la ligne droite ; boussole, demi-tour, carnet et page Route disent les mêmes mots. Le demi-tour prévient donc plus tôt (il comptait la moitié en plus) |
| La ligne de la boussole efface les messages du jeu | `99ff870`. Le serveur l'attend trois secondes après un clic sur un bloc ; le client la retient tant qu'un autre message est à l'écran (`client_chat_received`) |
| Le présage redonne une magnétite après une nuit loin de chez soi | `64daef5`. Une boussole reliée à une magnétite en place suffit. Le présage dit où est la maison et, si le dernier lit en est à plus de 64 blocs, quoi faire après un déménagement. Une boussole perdue est rendue seule, reliée |
| « 16 sur 20 » coupé, onglet Eau | `8e109f4`. « 16/20 » à côté des gouttes |
| `time rate` refusé neuf fois | `ff449e3`. L'horloge avait déjà la vitesse demandée : c'est un succès, sans ligne au journal |
| Les haltes disparaissent de la page Route | `4025882`. Les plus proches de la maison d'abord, puis « et N autres » ; la liste se raccourcit avant que le reste ne parte, et son compte reste toujours |
| Inspection d'une bête trop longue, « Stressée (0 sur 100) » | `0dccb9f`. « Encore calme : toux » ; moins de détails quand les causes sont nombreuses ; 420 px au plus, mesurés sur toutes les causes, dans les deux langues |
| Disette : un villageois neuf vend ses vivres une seconde | `1b6a817`. Ses offres se tirent au clic, avant l'ouverture, et ses vivres partent barrés |
| Le froid d'un lieu ignore le grand hiver et la canicule | `fd0ff11`. Il les compte quand ils courent ; une grotte garde son air |

Relus sans essai en jeu : plat chaud, contagion de la toux, mouches, troupeau, noir, moisissure, chien et chat, igloo. Un seul
défaut trouvé : « une meute approche, au est » (chien, louve, colporteur, `/survie boussole`), corrigé par `ac1e7b0`.

Douteux, laissé tel quel :

- La contagion de la toux attend un jour de calendrier : c'est pourquoi l'essai ne l'a pas vue.
- Le mal du noir n'arrête pas un plat chaud ou un minage accéléré déjà en cours (8 min au plus), et un groupe mangé pendant le mal
  ne compte pas pour les quatre groupes, même guéri le jour même.
- Igloo : le coffre jamais ouvert se reconnaît à sa table de butin (`LootTable`) lue dans ses données, jamais vérifié en jeu.
- Une trentaine de messages au-dessus de la barre dépassent 420 px dans une des langues (râtelier vide, ombrière refusée,
  « Cela ne sert que chez vous… ») : ils sont coupés sur un écran de 1280 × 720. À raccourcir ou à passer dans la discussion.

### À revoir en jeu

| Essai | Résultat attendu |
|---|---|
| `poser ruches`, ruche habitée prise au loin, posée en route | ★ Refus dit, la ruche reste en main à l'écran ; posée chez soi, elle compte ; elle s'empile comme avant |
| Un sac au bord d'un trou ; un seau sur la lave ; un seau, un de plusieurs, à une vache déjà traite | ★ L'objet revient, aucun seau plein fantôme dans le sac ; rien au journal sur « une case vide » |
| Boussole en main, clic la nuit sur un lit sous un bloc | « Ce lit est obstrué » se lit trois secondes, puis la ligne revient |
| Boussole en main, un message du jeu sans clic (à deux, « 1 joueur sur 2 dort ») | ★ Le message n'est pas couvert |
| Une même halte et une même mine à la boussole, au carnet et sur la page Route | La même durée |
| Dormir à plus de 1 000 blocs, `/survie boussole donner` | « Votre boussole montre la maison : … », puis la phrase du déménagement ; rien de donné |
| `poser disette`, un fermier neuf à moins de 800 blocs | ★ Ses vivres barrés dès l'ouverture, ses autres offres normales, aucune offre de trop |
| `poser gel`, commencer, lieu en surface et grotte au carnet | La nuit baisse avec la carte en surface, pas dans la grotte |
| Page Route au printemps, bilan neuf, trois haltes ou plus | La plus proche d'abord, « et N autres » |
| Inspecter une vache qui tousse, 1280 × 720 | La ligne tient |

## À vérifier en jeu

★ : repose sur un crochet ou une lecture jamais éprouvés.

| Essai | Résultat attendu |
|---|---|
| `/survie cartes poser colporteur`, commencer, attendre le marchand, puis `/time set 12600` ; recommencer en le tuant | Il s'en va, le monde continue |
| `poser loups`, commencer ; mule apprivoisée avec coffre et vache dehors, `/time set 14000`, trois nuits | ★ La vache est prise, jamais la mule (lecture de `ChestedHorse`) |
| Le même, un cochon sellé seul dehors, veiller puis dormir | ★ La selle reste au sol |
| `poser pillards`, `/survie automne essai pillards`, coffre de pains ; quitter pendant la fuite, rouvrir | ★ Les pains au sol à la maison, aucun pillard, la vache sans laisse |
| Le même, avec un chat apprivoisé plus près que la vache | La vache part, pas le chat |
| `poser nuit`, commencer, passer un lever, quitter et rouvrir à midi | Le journal ne montre pas de saut ; le soir tombe à l'heure de la longue nuit |
| `poser mouches` et un coffre de carottes fermé depuis plusieurs jours, ouvert le premier jour | L'âge ne double pas |
| `poser canicule`, une mare à sec, un toit au-dessus, `conjurer canicule`, `/time add 48000` | ★ Pas d'eau dans la pièce ; une autre mare, intacte, revient |
| S'endormir refroidi (corps vers 35 °C) dans une chambre gelée, avec `poser reves` en cours, deuxième nuit au même lit | Un seul message, celui du froid |
| Mal du noir, puis `[modules] cartes = false`, dormir au chaud | Le cœur doré revient |
