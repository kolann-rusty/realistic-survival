# Revue de l'eau et de la dysenterie (13/12/2026)

Trois relecteurs indépendants ont lu le code. Ils n'avaient pas la conclusion de l'auteur. Leurs angles :
- factorisation et fonctionnel ;
- ergonomie logicielle ;
- cybersécurité et robustesse.

Ce compte rendu reprend chaque constat. Pour chacun, il dit s'il est corrigé, reporté ou écarté, et pourquoi.

**Dossier** : le dossier du mod n'est pas un dépôt Git, donc il n'y a pas un commit par constat. Chaque correction cite
le fichier et la fonction où on peut la lire.

**Contrôle par l'autre orchestrateur** : Kolann l'a demandé le 13/12 à 17 h 40. Antigravity fera une revue générale
de tout le mod. La consigne est dans `orchestration\PROMPT-ANTIGRAVITY-revue-realistic-survival-2026-12-13.md` et la
demande est inscrite dans `COORDINATION.md`. Ce contrôle n'est pas encore rendu.

**Vérification après corrections** :
- `cargo test --lib` : 110 tests passent, 2 sont ignorés ;
- `cargo clippy --all-targets` : il reste 2 avertissements anciens, hors de ce lot ;
- un essai en jeu dans l'instance d'essai, avec le mod seul, a vérifié tout ce qui suit, et le journal ne montre
  aucune erreur.
  - Une bouteille remplie en mer porte « Eau de mer » en rouge.
  - Le feu de camp refuse l'eau de mer.
  - Une bouteille sans provenance prend « origine inconnue » en main et garde le nom donné à l'enclume.
  - Un feu éteint refuse, un feu allumé fait bouillir.
  - L'eau bouillie rend 5 points, l'eau de mer en retire 2, le lait en rend 4.
  - Les effets des stades 2, 3 et 4 tombent bien.
  - Le lait les retire.
  - La régénération reste coupée pendant la gastro.

**Défaut ancien trouvé pendant l'essai** : boire et manger n'avaient jamais d'effet sur la soif ni sur la nutrition.
Le hook de fin de consommation ne donne pas de numéro d'entité pour un joueur. Le mod attendait ce numéro.
`objet_consomme` lit désormais le joueur qui agit.

## Factorisation et fonctionnel

| # | Constat | Suite |
|---|---|---|
| F1 | Toute potion bue comptait comme de l'eau de lac (+4 et 30 % de risque) | **Corrigé**. `minecraft:potion` est retiré de `hydratation::boisson` : seule `eau::eau_bue` reconnaît une bouteille d'eau. Test `seule_l_eau_desaltere_et_sa_provenance_dit_le_risque`. |
| F2 | L'eau de mer bouillie devenait saine | **Corrigé**. `Provenance::se_fait_bouillir` exclut la mer, et `eau::sur_le_feu` refuse avec « L'eau de mer reste salée, même bouillie. ». |
| F3 | Se coucher et se relever en boucle guérissait | **Corrigé**. Un seul soin par jour de jeu (`EtatJoueur.jour_soin_lit`, sauvegardé), dans `serveur::nuit_au_lit`. |
| F4 | La Régénération d'une potion ou d'une pomme dorée était refusée | **Corrigé**. Un joueur sous l'effet Régénération n'entre pas dans la table des soins coupés (`tick_joueur`), et le commentaire de `soin_refuse` est rectifié. |
| F5 | Il manque des points de §9.2 et §9.4 | Le **son des crises est fait** (`tick_joueur`). **Reportés** : la nourriture qui rassasie à moitié en gastro, l'effet nommé « Dysenterie » et boire à la main accroupi. Ces trois points sont notés dans le cahier (§9.4, « Pas encore dans le jeu »). La gravité reste montrée aux opérateurs dans `/survie` : le mode debug de l'ADR 0004 n'est pas tranché. |
| F6 | La fièvre ne donne jamais de frissons | **Corrigé après l'accord de Kolann (13/12)**. `maladie::frissons_de_fievre` : tant que le corps monte vers la température de la fièvre (à plus de 0,3 °C sous elle), il frissonne. Le jeu applique alors l'effort et le givre des frissons du froid (`appliquer_effets`). Test `la_fievre_fait_frissonner_tant_que_le_corps_monte`. En jeu, la fièvre fait bien monter le corps (37,0 puis 37,1 °C en 12 s). La commande du jeu ne montre l'effort monter ni pour le froid ni pour la fièvre : ce point reste à vérifier autrement. |
| F7 | Le stade de la maladie était caché derrière « Vous avez soif » | **Corrigé**. `dire_le_stade` annonce chaque changement de stade une fois, hors de la file des avertissements. |
| F8 | Une crise prenait sur la saturation plutôt que sur la faim | **Corrigé**. La crise retire maintenant le point de faim par `set_food_level`. |
| F9 | La chair putréfiée prend le risque du marais (60 %) | **Gardé, décision de Kolann du 13/12/2026** (« Ok 60% »). La conception dit qu'un aliment avarié « ajoute 25 » sans dire le risque. |
| F10 | Un joueur en créatif était contaminé | **Corrigé** (`objet_consomme`). |
| F11 | `depart` ne retirait rien | **Corrigé**. La table des soins coupés garde l'UUID : `depart(uuid)` retire le joueur sans le chercher parmi les joueurs en ligne. |
| F12 | La régénération restait coupée si l'on coupait les trois modules | **Corrigé**. La remise à zéro se fait avant ce retour, dans `tick_joueur`. |
| F13 | Les provenances s'écartaient de la table §9.2 | **Corrigé**. `mushroom_fields` n'est plus « mer », et les rivages (`shore`) le sont. `eau_visee` ne retient que l'eau de source. L'eau du chaudron reçoit « origine inconnue ». |
| F14 | Le seuil 6 était écrit quatre fois, et la valeur de retour de `avancer` n'était jamais lue | **Corrigé**. Constante `maladie::SEUIL_MANQUE`, et retour supprimé. La fusion des effets de la soif et de la maladie dans `appliquer_effets` est **gardée** : chaque module y pose ses propres effets, comme pour la température. |
| F15 | `/survie maladie` dépassait le plafond de 74 en Accessible | **Corrigé**. La commande applique `Maladie::plafond`. |
| F16 | Il manquait des tests | **Corrigé en partie** : tests de provenance, des boissons et de la sauvegarde, avec la reprise de l'ancienne `contamination` et les valeurs hors bornes. `jeu/eau.rs` et `objet_consomme` demandent un hôte Horizon : ils sont vérifiés par l'essai en jeu. |

## Ergonomie

| # | Constat | Suite |
|---|---|---|
| E1 | Le message du lit révélait l'incubation | **Corrigé**. Pendant l'incubation, le lit soigne en silence. |
| E2 | Aller mieux redonnait « Vous avez mal au ventre » | **Corrigé**. Le recul a ses propres messages (`Stade::message_mieux`, et « Vous êtes guéri. »). Après le lit, le message du lit prend la place de celui du stade. |
| E3 | La bouteille ne disait pas comment faire bouillir | **Corrigé**. Une seconde ligne dit « Clic droit sur un feu de camp allumé pour la faire bouillir ». Sur un feu éteint, le jeu répond « Allumez le feu de camp pour faire bouillir l'eau. ». |
| E4 | Une bouteille sans provenance ne disait rien | **Corrigé**. Prise en main, elle reçoit « Eau d'origine inconnue : à faire bouillir » (`eau::etiqueter_en_main`). |
| E5, E6, E7 | Les messages de stade accusaient toujours l'eau, étaient inexacts sur le lait et trop longs | **Corrigé** avec les textes proposés (`Stade::message`). |
| E8 | La largeur de la ligne d'eau du HUD n'était pas comptée | **Corrigé** (`client.rs`). |
| E9 | « Malade : malaise » ; l'ordre des stades n'était pas visible | **Corrigé** : « Malade : mal au ventre (1/4) », et ainsi de suite jusqu'à 4/4. L'effet « Dysenterie » est reporté (F5). |
| E10 | Aucun son pendant les crises | **Corrigé** (rot grave à chaque perte d'eau). |
| E11 | Le message de maladie passait après celui de la soif | **Corrigé** avec F7. |
| E12 | « Soif 20 sur 20 » se lisait comme « très soif » | **Corrigé**. Le HUD et `/survie` disent « Eau ». La commande `/survie soif` garde son nom. |
| E13 | L'eau de mer devenait « saine » | **Corrigé** avec F2. |
| E14 | « incubation 0 s » s'affichait hors incubation | **Corrigé**. |
| E15 | `/survie maladie` ne disait pas que le module était coupé | **Corrigé**. |
| E16 | Le texte du réglage `chance_contamination` était incomplet | **Corrigé** avec le texte proposé. |
| E17 | La description sortait en violet et en italique | **Corrigé**. Elle est grise et droite, en rouge pour le marais et la mer. Elle est écrite en NBT, car l'API ne publie pas le style des textes. |

## Cybersécurité et robustesse

| # | Constat | Suite |
|---|---|---|
| C1 | Un client pouvait prévoir le tirage de la contamination | **Corrigé**. La graine mêle un secret tiré au démarrage du serveur (`serveur::SECRET`), qui n'est jamais envoyé. |
| C2 | Le lit pouvait soigner sans limite | **Corrigé** avec F3. |
| C3 | Toutes les bouteilles arrivées pendant 40 ticks étaient « blanchies » | **Corrigé**. Une seule bouteille est marquée, et seulement si une bouteille vide a servi (`apres_remplissage`). |
| C4 | Le marquage effaçait le nom donné à l'enclume et la description des autres mods | **Corrigé**. Seules les lignes du mod sont remplacées, et les autres lignes sont gardées (64 au plus). |
| C5 | La table des soins coupés grossissait à chaque déconnexion | **Corrigé** avec F11. |
| C6 | Le filtre au montant refusait la Régénération | **Corrigé** avec F4. |
| C7 | Des clics en rafale faisaient lire le monde | **Corrigé**. Un clic à moins de 4 ticks du précédent est ignoré, et les composants sont lus sans copie. |
| C8 | La marque « bouillie » n'est pas signée | **Accepté et écrit** dans l'en-tête de `jeu/eau.rs`. Seul un créatif, une commande ou un autre mod peut la poser. Une signature ne protégerait que contre ces cas, qui ont déjà tous les droits. |
| C9 | Les commandes d'opérateur n'écrivaient rien au journal | **Corrigé**. `/survie maladie`, `/survie corps` et `/survie soif` écrivent l'auteur et la valeur. |
| C10 | Un verrou empoisonné éteignait la fonction sans bruit | **Corrigé**. `ATTENTES` et `REGENERATION_COUPEE` reprennent le verrou avec `PoisonError::into_inner`. |
