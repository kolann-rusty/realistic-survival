# Le froid des vivres : réfrigérateur, congélation, dégel, température du conteneur (17/12/2026)

Règles validées par Kolann (« ok pour les règles »), tirées de ses demandes en jeu.

## Règles

1. **Réfrigérateur, de 0 à 8 °C** : vieillissement ×0,2, la conservation la plus longue d'un aliment
   non congelé. La cave (8 à 14 °C : ×0,5, racines ×0,25) et ce qui est au-dessus de 14 °C ne
   changent pas.
2. **Congélation sous 0 °C, dans un conteneur** : après 6 heures de jeu cumulées sous 0 °C,
   l'aliment est congelé et ne vieillit plus (âge figé), même sous −20 °C. Avant, il vieillit comme
   au réfrigérateur. Rien ne gèle dans l'inventaire.
3. **Un aliment congelé ne se mange pas** : refus avec un message, reflet d'objet enchanté, ligne
   « Congelé » dans l'infobulle.
4. **Dégel** : 2 heures de jeu au-dessus de 0 °C, dans l'inventaire ou un conteneur ; deux fois plus
   vite avec un feu à moins de 3 blocs du joueur. Une viande crue congelée se cuit directement.
5. **Le titre d'un conteneur ouvert dit sa température** : « Coffre · 3 °C · réfrigéré ».

Points tranchés par défaut : la pomme de terre congelée reste perdue ; on ne congèle que dans un
conteneur ; 6 heures pour congeler, 2 pour dégeler.

Points tranchés pendant le chantier, à confirmer par Kolann :
- **Inventaire sous 0 °C** : un aliment congelé n'y dégèle pas (il fait froid), mais son dégel
  commencé y est seulement suspendu. Dans un conteneur sous 0 °C, le dégel commencé repart de zéro.
- **Feu** : seul l'inventaire du joueur en profite (le mod sait déjà si un feu est à moins de 3
  blocs du joueur). Un conteneur près d'un feu dégèle au rythme de sa propre température.

## Fichiers

- `src/domaine/conservation.rs` : `Regime` et `regime` (seule définition des seuils), `vitesse`,
  `froid`, `meme_regime`, `HEURES_POUR_DEGELER`, `DEGEL_PRES_DU_FEU`, `heures_lues`, `degel_lu`,
  `Vieilli` (avec `degel`), `Lieu`, `vieillir` réécrit ; tests.
- `src/domaine/reserves.rs` : les tonneaux du mod appellent `vieillir` sous sa nouvelle forme (ils
  ne congèlent pas, comme avant).
- `src/jeu/fraicheur.rs` : marque version 2 (`v`, `degel`), lecture des anciennes marques, reflet
  `minecraft:enchantment_glint_override`, réécriture du dégel, mains, refus de manger
  (`congele`, `refuse_de_manger`), ligne « Congelé », température du conteneur
  (`montrer_temperature`, `titre_du_conteneur`) ; tests.
- `src/jeu/etat.rs` : pièce jointe synchronisée `CONTENEUR` (température du conteneur ouvert) ; test.
- `src/lib.rs` : hook `living_entity_use_item_start` (refus), `container_opened` écouté en dernier,
  titre dans `screen_render_foreground`, infobulle, tic client, départ du joueur.
- `src/jeu/hud/mod.rs` : la température reçue s'oublie quand le client quitte le monde.
- `outils/contenu.py` (puis les deux fichiers de langue) : `aliment_congele`, `conteneur_*`,
  `fraicheur_congele*`.

La température d'un conteneur est lue par `serveur::temperature_de_stockage` : depuis la fusion
avec le lot du frigo (`1d6233a` et `75fa762`), un coffre ou un tonneau lit `rangement_suivi` (la
pièce close la plus froide qu'il touche), avec repli sur le climat du lieu hors pièce suivie.

## Ce que le moteur permet ou non

- **Reflet** : le moteur connaît le composant `minecraft:enchantment_glint_override`
  (`ItemResource::foil`). Le mod le pose sur la pile congelée et l'ôte au dégel. À voir en jeu.
- **Refus de manger** : hook `living_entity_use_item_start`, des deux côtés, décidé sur l'objet
  seul (marque congelée et reflet, que seul le serveur pose). Le message passe par la barre
  d'action.
- **Titre du conteneur** : le moteur ne change le titre d'un menu du jeu qu'en ouvrant un menu du
  mod à sa place (`open_menu`), ce qui couperait le coffre de son bloc. Le mod écrit donc la
  température **par-dessus l'écran**, juste après le titre du jeu, de sa couleur. Seuls les menus
  au titre à gauche sont couverts (coffres, tonneaux, grands coffres, boîtes de Shulker,
  entonnoirs) ; le four et le distributeur centrent leur titre et ne montrent rien.

## Revues adverses

Trois relecteurs indépendants, qui ont reçu le code et les règles, pas les conclusions de l'auteur
(F : fonctionnel et factorisation, E : ergonomie, R : robustesse). Dans le commit `75fa762` :
600 tests passent (587 avant ce commit, 13 nouveaux) ; clippy ne signale que l'avertissement connu de
`src/jeu/ecran_titre.rs:295`.

| Constat | Traitement |
|---|---|
| F1, F2, R7, E1 : le dégel d'un aliment du sac n'était pas noté (perdu à la reconnexion), et le feu du moment valait pour tout l'intervalle | Corrigé : `a_reecrire` réécrit le sac à chaque pas du dégel ; l'écart dû au feu tient donc à une passe. Les mains ne le suivent pas (l'objet tenu ne saute pas) : leur dégel est noté au départ du joueur. |
| F3 : un aliment congelé ne dégèle pas dans l'inventaire sous 0 °C | En partie : il n'y dégèle pas (il fait froid), mais son dégel n'y est plus remis à zéro, seulement suspendu. Laissé à Kolann (voir plus haut). |
| F4 : l'harmonisation des âges changeait l'âge d'un congelé | Corrigé : les congelés ne sont plus harmonisés. |
| F5, R9 : deux piles congelées ne s'empilaient pas | Corrigé : une fois congelé, `gel` s'arrête à 6. |
| F6, R4 : un aliment congelé tenu, réécrit à chaque seuil de 8, 14 ou 26 °C | Corrigé : congelé, seul le passage de 0 °C compte (`meme_regime`). |
| R4 : oscillation autour de 0 °C, dégel jamais fini | En partie : dans l'inventaire, le dégel n'est plus effacé par une minute au froid ; une main peut encore être réécrite à chaque passage de 0 °C, cas rare. |
| F7 : règle de réécriture écrite deux fois (mains) | Corrigé : les mains passent par `a_reecrire`. |
| F8 : seuils recopiés pour le titre ; trois bornes du dégel | Corrigé : `Regime` et `regime` dans `conservation`, `degel_lu`. |
| F9, E6 : l'arrondi contredisait le régime (« 0 °C · congélation ») | Corrigé : une décimale quand l'arrondi tomberait sur un autre régime. |
| E7 : signe moins typographique différent du reste du mod | Corrigé : le nombre passe par `Langue::nombre`, comme le HUD. |
| F10, R8, E12 : titre effacé par la fermeture d'un menu précédent ; température restée après une ouverture refusée ; menu sans bloc montrant la température d'un autre | Corrigé : `container_opened` écouté en dernier ; un menu sans bloc efface la température ; la fermeture n'efface que si c'est le conteneur noté. |
| F11, R6, E10 : reflet gardé quand le module est coupé | Corrigé : module coupé, le reflet est ôté (sac et mains). |
| R1 : une ancienne marque avec `gel` ≥ 6 revenue au chaud devenait immangeable | Corrigé : marques en version 2 ; une marque d'avant dont la température notée n'est pas sous 0 °C n'est pas congelée. |
| R2 : réponse au refus différente entre client et serveur dédié (réglages lus chacun chez soi) | Corrigé : le refus ne lit que l'objet (marque congelée et reflet posé par le serveur). |
| R3 : `CONTENEUR` écrit pendant l'attente d'arrivée | Corrigé : rien n'est écrit pendant l'attente ; l'effacement de la connexion est retiré ; on n'écrit `None` que s'il y a une valeur à effacer. |
| R5 c : un retrait `!enchantment_glint_override` laissé ailleurs l'emportait sur le reflet | Corrigé : ôté quand le mod pose le reflet. |
| R5 a et b, E11 : un reflet posé par un autre mod sur un aliment périssable est ôté | Écarté : aucun aliment périssable ne porte de reflet en jeu de base ni dans le mod ; retenir l'origine du reflet ajouterait un champ pour un cas qu'on ne rencontre pas. |
| R10 : marque écrite à la main en entiers mal lue | Corrigé : `Int`, `Long`, `Short` et `Byte` se lisent. |
| E2 : « faites cuire la viande crue » sur du pain ou du poisson | Corrigé : « ou faites-le cuire s'il est cru ». |
| E1 (texte) : « 2 heures » alors que les passes d'une minute réelle font attendre un peu plus | Corrigé dans le texte : « au moins 2 heures », « 1 heure sur vous près d'un feu ». |
| E3 : « Congelé : se garde sans fin » faux hors du froid, absurde pour le grain ou un aliment avarié | Corrigé : trois lignes (`fraicheur_congele`, `_garde`, `_avarie`). |
| E4, E5 : le régime disparaissait sur un grand coffre, un titre long débordait, l'anglais était trop long | Corrigé : mots anglais courts (freezer, fridge, cellar, mild, warm) ; si la forme longue ne tient pas, le régime (ou tout le texte) va au bout de la ligne « Inventaire » ; rien ne s'écrit s'il ne tient nulle part. |
| E8 : rien ne montre la progression du dégel | Écarté pour ce lot : la ligne « Congelé » reste jusqu'au dégel ; un temps restant serait faux d'une passe. À reprendre si Kolann le demande. |
| E9 : rien ne montre qu'un aliment est en train de geler | Écarté : `gel` est cumulé à vie (règle existante), une ligne « se congèle » s'afficherait aussi au chaud. |
| E13 : ligne « Congelé » en gris comme la fraîcheur | Écarté : même style que les autres lignes du mod ; le reflet suffit au premier coup d'œil. |
| F12 : tests manquants | En partie : ajoutés pour le codec de `CONTENEUR`, l'ancienne marque, les entiers, le dégel suivi dans le sac et pas en main, les régimes, le reflet. `mettre_a_jour` et `passer_les_mains` demandent un hôte : à vérifier en jeu. |

Points vérifiés sans écart par les relecteurs : la cuisson d'une viande congelée n'est pas bloquée,
les tonneaux ne congèlent pas, la pomme de terre congelée reste perdue, l'horloge qui recule ne
rajeunit rien, aucune panique nouvelle.

## À voir en jeu

- Un steak dans un coffre sous 0 °C : après 6 heures de jeu, reflet et ligne « Congelé » ; refus
  de le manger avec le message ; âge figé.
- Sorti dans l'inventaire au chaud : dégelé en 2 à 3 heures de jeu (une passe par minute réelle),
  plus vite près d'un feu ; le reflet part et il se mange.
- Un steak congelé au four : il cuit.
- Titre d'un coffre, d'un grand coffre et d'une boîte de Shulker à 3 °C, à −6 °C, à 20 °C ; un
  coffre renommé avec un long nom.
- Un vieux monde : aucun aliment ne devient congelé hors d'un coffre froid.

## Essai en jeu (17/12/2026, avec le lot du frigo)

Essai hors écran et sans son, sur une instance d'essai en Horizon du 13/12 (`7ec3f5b`), dans un monde d'hiver.
Le paquet essayé a le md5 `88bdf18b…`.

- **Frigo de glace bleue** : 8 blocs d'air et 10 glaces bleues. La pièce tient à −5 °C, et le titre affiche « Coffre · −5 °C · congélation ». Une torche ne change rien de visible.
- **Salle de 30 blocs** avec 10 glaces bleues au sol : −2 °C, contre −5,2 °C dans le modèle de la revue du frigo. La salle reste sous 0 °C.
- **Glace simple** : 2 °C, et le titre affiche « réfrigéré ».
- **Congélation** : trois steaks crus, plus de 6 heures à −5 °C. Ils ressortent congelés, avec le reflet et la ligne « Congelé ». Le jeu refuse de les manger.
- **Dégel** : il est fini en moins de 2,3 heures de jeu à 10 °C, et plus vite près d'un four allumé. Le reflet disparaît, les piles se regroupent et l'aliment se mange de nouveau.
- **Cuisson** : un steak congelé cuit au four donne un steak cuit normal.
- **Titres** : sur un grand coffre, une boîte de Shulker ou un coffre renommé avec un long nom, la fin du titre passe sur la ligne « Inventaire » et rien ne déborde.

**Constats de l'essai**
- **Message de refus** : il débordait de la barre d'action en 1920 × 1080. Il a été raccourci, puis
  précisé lors de la contre-revue (`e428036`, `FROID-M1`) pour garder « s'il est cru » et « > 0 °C »
  sans déborder : « Congelé : dégelez-le (2 h > 0 °C, 1 h près d'un feu) ou cuisez-le s'il est cru. »
- **Coffre posé dans un mur, sous un bloc plein** : il ne s'ouvre pas. C'est la règle du jeu de base, il faut de l'air au-dessus d'un coffre. Un tonneau s'ouvre dans ce cas. Pas de correction.
- **Tendance de `/survie chaleur`** : elle reste entre +0,2 et +0,9 °C par minute dans une pièce dont la température affichée, arrondie au degré, ne bouge pas. Le corps du joueur (100 W) réchauffe lentement une petite pièce, et ce sont les dixièmes de degré qui bougent. Pas de correction, mais c'est à revoir si Kolann trouve que ça trompe.
- **Étape intermédiaire du dégel** : non observée. Les vivres ne sont relus qu'une fois par minute réelle, soit environ 1,7 heure de jeu.

## Contre-revue Q143 et correctifs (17/12/2026)

Relecture croisée indépendante sur `75fa762` ; un commit par constat corrigé (627 tests passent, 0 échec) :

| Constat | Gravité | Sort | Commit |
|---|---|---|---|
| FROID-M1 Message `aliment_congele` : régression E2 (« ou faites-le cuire » sans « s'il est cru ») ; compte rendu à recaler (600 tests, paragraphe frigo) | majeure | Corrigé : texte ajusté dans `outils/contenu.py` et fichiers de langue régénérés ; compte rendu mis à jour. | `e428036`, `5cf72ce` |
| FROID-M2 Deux piles congelées entrées à des instants différents ne s'empilaient pas (`(vu, t)` distincts sur `is_stackable_with`) | majeure | Corrigé : `congeles_a_aligner` aligne `(vu, t, gel)` quand plusieurs piles congelées de même sorte et même âge divergent ; test ajouté. | `d2f3bb3` |
| FROID-M3 Contournement du dégel en 0 tic via tonneau ou séchoir du mod | majeure | Corrigé : `reserves::tonneau` et `reserves::sechoir` refusent un aliment congelé avec `aliment_congele`. | `22a247e` |
| FROID-M4 `titre_du_conteneur` filtrait sur `module_actif()` lu en local (ADR 0002 en serveur dédié) | majeure | Corrigé : le client suit `TEMPERATURE_RECUE` envoyée par le serveur sans relire `module_actif()` (`29eb7ac`) ; si le module est coupé coffre ouvert, `nettoyer_conteneur` efface aussitôt `OUVERTS` et `CONTENEUR` côté serveur (`f839094`). | `29eb7ac`, `f839094` |
| FROID-m1 Affichage contradictoire (« 0,0 °C · congélation », « 8,0 °C · cave ») dans les 0,05 °C d'un seuil ouvert | mineure | Corrigé : `affichage_temperature_titre` garantit que la valeur affichée reste du bon côté du seuil ; test ajouté. | `882863d` |
| FROID-m2 Heures de gel partielles (< 1,2 h) perdues à la fermeture / transfert car l'âge avait bougé de moins de 0,01 jour | mineure | Corrigé : `a_reecrire` se déclenche dès 0,05 h d'écart de `gel` ; test ajouté. | `79091e2` |
| FROID-m3 Reflet conservé module coupé quand `m.vu == maintenant` | mineure | Corrigé : `(false, Some(m))` réécrit aussi quand `a_le_reflet(&v.2)` est vrai. | `656b580` |
| FROID-m4 `CONTENEUR` persisté et `OUVERTS` / `TEMPERATURE_RECUE` non purgés après mort, clonage ou déconnexion menu ouvert | mineure | Corrigé : `fraicheur::oublier` dans `player_clone`, `fraicheur::oublier_client` dans `client_disconnecting`, et `fraicheur::nettoyer_conteneur` au tic serveur après `en_arrivee`. | `832d38f` |
| FROID-m5 Soustraction non saturante `fin - m.vu` dans `rattraper` sur une marque hostile `vu = i64::MIN` | mineure | Corrigé : `fin.saturating_sub(m.vu)` ; test ajouté. | `ba62b3d` |
