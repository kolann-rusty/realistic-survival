# Revue de la simulation thermique (ADR 0005) — 13/12/2026

Trois relecteurs indépendants ont reçu le code, sans la conclusion de l'auteur :
- factorisation et fonctionnel ;
- ergonomie logicielle ;
- cybersécurité et robustesse.

Chaque constat est ci-dessous corrigé ou écarté avec sa raison.

**Dossier** : le dossier du mod n'est pas un dépôt Git. La règle « un commit par constat » ne peut pas
s'appliquer. Chaque correction cite donc le fichier et la fonction où elle se lit.

**Contrôle par l'autre orchestrateur** : pas encore fait. Ce chantier n'est pas suivi dans
`COORDINATION.md`.

**Vérification après corrections** :
- `cargo test --lib` : 98 tests passent, 2 ignorés (le tableau des maisons et la mesure de coût) ;
- `cargo clippy --all-targets` : 3 avertissements anciens, aucun dans le code relu ;
- essai en jeu dans l'instance d'essai, mod seul : boîte de pierre, feu de camp, coque de laine, toit
  retiré ; aucune erreur au journal.

## Factorisation et fonctionnel

| # | Constat | Suite |
|---|---|---|
| F1 | La glace tient sa case à 0, -3 ou -8 °C : en hiver elle chauffe (igloo de glace à -3 °C par -20 °C dehors) | **Corrigé**. `domaine/thermique.rs` : champ `Bloc::plafond` et `Bloc::borne`, appliqués dans `lire`, `relire_tranche`, `recentrer`, `pas`, `equilibre` et `equilibre_local`. Test `la_glace_ne_chauffe_pas_l_hiver`. |
| F2 | Une porte ouverte une seconde remet l'air de la pièce à la température du dehors (23,6 °C, puis -10 °C) | **Corrigé**. `recopier_air(melange)` : les cases d'un volume extérieur ne rejoignent le dehors qu'avec une constante de 10 s de jeu (`MELANGE_DEHORS`). Test `une_porte_ouverte_un_instant_ne_vide_pas_la_piece`. |
| F3 | Une salle plus petite que la zone compte comme le dehors selon l'endroit où se tient le joueur | **Corrigé autrement que proposé**. La recherche hors de la zone n'est pas reprise : elle coûterait une lecture par seconde. Un volume est maintenant le dehors s'il monte jusqu'à la couche du haut de la zone (`sous_le_ciel`, dans `reclasser`). Une salle ou un escalier de mine coupé par un côté ou par le fond reste une pièce. Test `une_salle_coupee_par_le_bord_reste_une_piece`. |
| F4 | Le dehors de toute la zone suit le « sous terre » de la tête du joueur | **Corrigé en partie**. Avec F3, une grotte fermée par le haut n'est plus le dehors : elle est une pièce, et ses murs suivent le sol. Il reste un cas : un joueur sous terre donne au dehors de surface la température de la grotte. Une température par volume extérieur est notée comme simplification dans l'ADR. |
| F5 | `la_pierre_amortit_une_chaleur_soudaine` passerait même si la laine amortissait autant | **Corrigé**. Le test compare maintenant la pierre au verre, sur 250 s de jeu, avec un écart d'au moins 3 °C. |
| F6 | Tests manquants : `conditions_du_lieu`, glace d'hiver, porte, pièce au bord | **Corrigé** : quatre tests ajoutés, dont `le_dehors_et_le_sol_suivent_le_lieu`. Les autres cas cités restent à faire : la glacière « 0 à 5 °C » en cave, le double mur avec de l'air entre les deux, les bornes avec des sources. |
| F7 | Sources et classement des blocs écrits deux fois (`lecture::source` et `bloc_du_nom` ; `abri::isolation_bloc` et `famille_du_nom`), avec des écarts | **Écarté pour ce lot**. Les deux modèles coexistent par réglage. Les fusionner touche le modèle simple déjà relu. C'est inscrit comme dette (R19 de `ARCHITECTURE.md`), à faire quand le modèle simple sera retiré ou au prochain lot. |
| F8 | Valeurs mortes : `ABSORPTION_VERRE` ; verre teinté laissant passer 80 % du soleil | **Corrigé**. La constante est retirée. Le verre teinté arrête le soleil et l'absorbe comme un bloc sombre. L'absorption de la neige reste écrasée par la couleur ; c'est voulu, car la même valeur (0,3) vient des deux côtés. |
| F9 | Petits objets comptés comme blocs pleins (bougie, chaîne, pot, clôture, barreaux, lit en pierre, nylium en bois, herbes aquatiques en pierre) | **Corrigé** dans `bloc_du_nom` et `famille_du_nom` : ces objets laissent passer l'air, le lit est de la laine, le nylium de la terre, les herbes aquatiques de l'eau. Le test `les_blocs_ont_leur_famille_et_leur_couleur` couvre la bougie, la clôture, les barreaux, le lit et le verre teinté ; le nylium et les herbes aquatiques ne sont pas testés. |
| F10 | L'ADR annonce 100 Ko par joueur, il en faut environ 0,5 Mo | **Corrigé** dans l'ADR (section « Ajustements après les trois revues »). |
| F11 | Le temps sauté en dormant n'est pas simulé | **Écarté**. En dormant, c'est l'heure du jour qui saute, pas le temps de jeu ; un pas de 10 h serait arbitraire. Les murs gardent leur état du soir, et l'air de la pièce suit en quelques secondes. La limite est écrite dans l'ADR et dans le cahier. |
| — | Pas de régression du modèle « simple » | Constat du relecteur, gardé tel quel. |

## Ergonomie logicielle

| # | Constat | Suite |
|---|---|---|
| E1 | Une porte fermée ou un mur posé compte au bout de 25 s, sans que le joueur le sache | **Corrigé**. Un bloc cassé (`player_destroyed_block`) ou un clic droit (`right_click_block`, nouveau dans `lib.rs`) marque les tranches touchées, relues dans les 3 s (`jeu::thermique::bloc_change`). `/survie chaleur` le dit en une ligne. |
| E2 | `/survie chaleur` ne dit pas pourquoi la pièce est froide ou chaude | **Corrigé**. La commande donne maintenant le sens et la vitesse d'évolution (« se réchauffe, +0,4 °C par minute ») et la chaleur reçue (feux et lumières en W, soleil par les vitres, corps). Le point faible de l'isolation n'est pas donné : il faudrait le calculer face par face. |
| E3 | « Vous êtes dehors » alors qu'on est sous un toit | **Corrigé**. Sous le ciel, la commande dit « dehors ». Ailleurs, elle dit « pas dans une pièce close : l'air passe vers le dehors », suivi des causes possibles. |
| E4 | Dans l'eau, « votre tête est dans un bloc plein » | **Corrigé**. Messages distincts pour l'eau et pour une dalle ou un escalier. |
| E5 | Deux températures du dehors selon la commande | **Corrigé en partie**. À l'abri, `/survie` écrit « dehors », comme `/survie chaleur`, et les deux arrondissent à l'unité. L'écart d'au plus 2 °C par nuit claire demeure : `/survie` lit l'air à la tête sous le toit, la simulation l'air sous le ciel. |
| E6 | Ligne technique (ms, pièces, joueurs suivis) ouverte à tous | **Corrigé** : cette ligne ne s'affiche qu'aux opérateurs. Voir aussi C2. |
| E7 | `0,5` ou un texte sans guillemets refusés sans dire quoi faire | **Corrigé** dans `Reglages::depuis_texte` : « écrivez le nombre avec un point (0.5) », « un texte s'écrit entre guillemets ». Le message nomme la section. Test `l_habitat_se_regle_et_les_erreurs_disent_quoi_faire`. |
| E8 | « Réessayez dans une seconde » peut rester vrai pour toujours (spectateur, modules coupés) | **Corrigé**. Il y a maintenant un message pour le spectateur, et un pour les modules habitat ou température coupés. |
| E9 | Les messages « module coupé » et « modèle simple » ne disent pas quoi faire | **Corrigé**. Ils nomment le réglage. En modèle simple, la commande dit si l'on est dans une pièce close et donne sa température. |
| E10 | Pieds dans l'eau dans une pièce : la ligne « pièce » montre la température de l'eau | **Corrigé**. `pourquoi_ce_ressenti` regarde d'abord l'eau, en comparant le départ à l'air de la pièce. |
| E11 | Écarts entre ADR, cahier et code | **Corrigé**. L'ADR a une section d'ajustements. Le cahier (§8.5) décrit le dehors, la glace, les petits objets et « ce que voit le joueur ». Le repli sur les pieds quand la tête est dans une dalle est voulu. |
| E12 | Le fichier de réglages ne dit pas que `rayonnement_interieur` ne vaut qu'en modèle thermique | **Corrigé** dans `TEXTE_PAR_DEFAUT`, avec le coût du modèle. |
| E13 | Pluriels « (s) », « 1 blocs », HUD sans la température | **Corrigé**. Une fonction `accorde` règle les pluriels. Le HUD montre « à l'abri, 17 °C ». |

## Cybersécurité et robustesse

| # | Constat | Suite |
|---|---|---|
| C1 | Déni de service : élytres, perles, portails forcent une lecture complète (11 875 blocs, environ 20 ms) à chaque seconde | **Corrigé**. Le serveur fait au plus une lecture complète tous les 50 ms, tous joueurs confondus (`ECART_LECTURES`). Un joueur trop rapide saute la seconde : son ressenti reste celui du dehors. Le compteur `sautees` est visible des opérateurs. |
| C2 | `/survie chaleur` sert de détecteur de cavités et dit combien de joueurs sont suivis | **Corrigé**. Le nombre de pièces de la zone et les mesures sont réservés aux opérateurs. Le joueur ne voit que le volume d'air où il se tient. |
| C3 | Un NaN empoisonne la zone jusqu'à la prochaine relecture | **Corrigé**. `seconde` refuse des conditions non finies, et `serveur` l'écrit une fois au journal. `pas` remplace toute valeur non finie par l'air du dehors. |
| C4 | Un verrou empoisonné coupe le modèle pour toujours | **Corrigé**. `jeu::thermique::etat()` reprend le verrou, oublie les zones et lève l'empoisonnement. |
| C5 | Verrou tenu pendant les appels à l'hôte | **Corrigé**. La zone est sortie de la table pendant la lecture et le calcul, puis remise. |
| C6 | Zones gardées en mémoire (modèle coupé, spectateur, déconnexion non vue) | **Corrigé**. La zone est oubliée quand le modèle n'est pas thermique ou que le joueur passe spectateur. Une zone non mise à jour depuis 60 s est purgée. |
| C7 | Le cache des blocs se vide en boucle au-delà de 20 000 états | **Corrigé**. Le plafond passe à 65 536, au-dessus du nombre d'états du jeu de base (`lecture::info`). |
| C8 | Aucune borne haute sur la température d'une pièce (cellule piège) | **Corrigé**. L'air rendu au ressenti est borné de -60 à 120 °C (`AIR_MIN`, `AIR_MAX`). Une cellule pleine de feux reste mortelle, comme un vrai four. C'est un choix de jeu, accepté. |
| — | Indices, débordements, stabilité, blocs posés en boucle, spam de commande, `candles=`, réglages | Vérifiés sans défaut par le relecteur. Les calculs de coordonnées de l'adaptateur passent en plus en arithmétique saturante. |
