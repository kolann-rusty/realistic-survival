# Correction de la contre-revue d'Antigravity, passe 5 (lots B à E, suivi P3 et P4, vêtements)

Commit : `d7aea12` (« Lot des saisons des feuillus et contre-revue passe 5 », 16/12/2026). Un seul commit, avec l'accord de l'auteur : les constats touchent les mêmes fichiers et ne se séparent pas en commits qui compilent ; son message nomme chaque constat.

Date : 16/12/2026. Rapports corrigés (dossier des comptes rendus de l'orchestration) :
`contre-revue-realistic-survival-passe5-lots-bcde-antigravity-2026-12-16.md` et, pour A2-m1, A2-m2 et A2-o1,
`contre-revue-realistic-survival-passe5-lots-a2-sol-jour-antigravity-2026-12-16.md`.

Périmètre de cette correction : les fichiers `src/jeu/gourde.rs`, `bouilloire.rs`, `eau.rs`, `foyer.rs`, `air.rs`,
`thermique.rs`, `cultures.rs`, `fraicheur.rs`, `reserves.rs`, `glace.rs`, `lave.rs`, `contenu.rs`, `hud/dessin.rs`,
`vetements.rs` et `src/domaine/eau.rs`. Un autre agent écrivait en même temps dans `etat.rs`, `lib.rs`, `serveur.rs`,
`client.rs`, le reste du domaine et `outils/contenu.py` : ce qui demande ces fichiers est décrit plus bas, sous
« Branchements à faire après », et n'est pas fait.

Chaque constat a été relu dans le code avant d'être corrigé (les numéros de ligne du rapport avaient bougé).

## 1. Constats d'Antigravity

### Lot B (l'eau)

- **P5-B-M1** (gourde au chaudron : droits, spectateur, désynchronisation) : vérifié. Corrigé dans `jeu/gourde.rs`.
  `GourdeObjet::use_on` passe des deux côtés par `vise_le_chaudron`. Cette fonction regarde le niveau du chaudron,
  le spectateur et `crate::peut_construire` sur la position du chaudron. Elle demande aussi à `puiserait` si l'ordre
  des gestes y puiserait, en supposant que le chaudron contient l'eau de la gourde. Le client répond `Success`, et le
  serveur exécute `puiser_au_chaudron`, qui lit l'eau notée du chaudron (`bouilloire::provenance_du_chaudron`) et
  remplit ou dit pourquoi il ne le fait pas. Les deux côtés prennent la même décision : le client ne connaît pas l'eau
  du chaudron, donc le tri n'en dépend pas. Test : `la_gourde_ne_prend_le_chaudron_que_pour_y_puiser`.
- **P5-B-M2** (bouilloire, `EAUX` perdu) : vérifié. Corrigé dans `jeu/bouilloire.rs`, `appliquer`. Une lecture de
  `EAUX` en erreur est journalisée une fois (`journal_une_fois`) et retentée à la seconde suivante. `chargee` n'est
  posé qu'après une lecture réussie, et rien n'est écrit avant. Sans test : il faudrait la pièce jointe du jeu.
- **P5-B-m1** (bouteille versée dans la bouilloire, pile perdue) : vérifié. Corrigé dans `jeu/bouilloire.rs`,
  `clic_bouilloire` : la pile perd une bouteille (`shrink(1)`) et une bouteille vide est donnée. En créatif, rien
  n'est retiré.
- **P5-B-m2** :
  - (a) accroupi sur un chaudron : vérifié, corrigé dans `jeu/bouilloire.rs`, `clic_chaudron`. Accroupi, le clic suit
    son cours comme dans le jeu (versement de la bouteille dans le chaudron).
  - (b) créatif : vérifié, corrigé.
    - `jeu/gourde.rs`, `transvaser` : la bouteille reste en main, sans bouteille vide donnée.
    - `jeu/gourde.rs`, `asperger` : la gorgée est gardée.
    - `jeu/gourde.rs`, `FiltreObjet::use_item` : le filtre ne s'use pas.
    - `jeu/bouilloire.rs` : la bouteille d'eau versée et la bouteille de verre qui puise ne sont pas retirées.
    - `jeu/bouilloire.rs`, `gourde_a_la_bouilloire` (constat des revues) : la gourde garde ses gorgées.
- **P5-B-m3** (feu de camp éteint) : vérifié et **écarté**. Dans le jeu, `CampfireBlock.useItemOn` ne teste pas
  `LIT` : un feu de camp éteint prend l'objet, qui n'y cuit pas. `Feu::Pose("feu_eteint")` est donc juste : la
  bouteille est posée et le joueur ne la boit pas. La relecture fonctionnelle confirme. À vérifier une fois en jeu
  sous Horizon.
- **P5-B-m4** :
  - spectateur : vérifié, corrigé dans `jeu/gourde.rs`. `GourdeObjet::use_item` rend `Fail` aux deux côtés, et
    `FiltreObjet::use_item` aussi.
  - anti-rebond du filtre : corrigé dans `FiltreObjet::use_item`, par `contenu::accepte` sur `DERNIERS_GESTES`.
  - horloge de la pluie : corrigé.
    - `domaine/eau.rs`, `Chaudron::a_jour` : une date de pluie dans le futur compte comme croupie.
    - `jeu/bouilloire.rs` : `date_de_pluie` et `chaudron_note` comptent la pluie en tics du calendrier
      (`etat::calendrier`), nuits dormies comprises, et le temps du jeu tant que le calendrier n'est pas lu.
    - Test : `Chaudron::a_jour` dans `domaine/eau.rs` (date future et `i64::MIN` : croupie).
    - Conséquence : les dates de pluie déjà sauvegardées l'étaient en temps du jeu. À la mise à jour, l'eau de pluie
      d'un chaudron peut se dire « à faire bouillir » plus tôt. Le défaut va dans le sens prudent (jamais d'eau
      faussement potable).
- **P3-m2** (« l'eau chauffe » annoncé sur un feu de camp plein) : vérifié. Corrigé dans `jeu/eau.rs`, `clic_bloc` :
  rien n'est annoncé quand le feu a déjà quatre objets (`feu_de_camp_plein`, `places_prises`). Test :
  `un_feu_de_camp_se_dit_plein_a_quatre_objets`. Le message propre au feu plein demande une clé de texte
  (branchement 1).

### Lot C (chauffage et air)

- **P5-C-M1** :
  - point 1 (`FOYERS`) : vérifié. Corrigé dans `jeu/foyer.rs`.
    - `charger` ne pose `charge` qu'après une lecture réussie ; en erreur, il journalise une fois et réessaie.
    - `appliquer` : `a_ecrire` ne réécrit pas une table vide et inchangée. Test :
      `une_table_de_foyers_vide_et_inchangee_n_est_pas_reecrite`.
    - Après la revue robustesse, tant que la table n'est pas lue, les foyers suivis brûlent quand même leur charge en
      mémoire, sans réécrire la table.
  - point 2 (`AIR_DES_PIECES`) : vérifié. Corrigé dans `jeu/thermique.rs`, `garder_les_airs` : `AIRS_RELUS` n'est
    noté qu'après une lecture réussie. Une erreur est journalisée une fois, et la lecture est retentée.
  - point 3 (version future effacée) : vérifié, **non corrigé ici**. Le défaut est dans `etat.rs`, qui n'est pas
    dans le périmètre : branchement 2.
- **P5-C-M2** :
  - `FOURS` : vérifié. Corrigé dans `jeu/air.rs` : chaque entrée garde son `LevelRef` (`FoursEtouffes`), et
    `fours_a_garder` ne rend que les fours du niveau présent. Test : `les_fours_etouffes_ne_valent_que_dans_leur_niveau`.
  - `reveil` : vérifié. Corrigé dans `jeu/air.rs`, `reveil` : retour immédiat en créatif et en spectateur.
- **P5-C-m1** (main gauche) : vérifié.
  - Pompe : corrigé dans `jeu/air.rs`, `clic_pompe`. Une main droite vide ne retient le clic que si la main gauche est
    vide (`bouilloire::main_nue`) ; le côté client ne retenait déjà que la bouteille.
  - Foyer : corrigé à moitié.
    - Côté serveur, `jeu/foyer.rs`, `clic`, fait le même tri que la pompe.
    - Côté client, `clic_client_des_mains` est écrite mais doit remplacer `clic_client` dans `lib.rs` (branchement 3).
    - **Tant que ce branchement n'est pas fait**, une main droite vide avec un objet en main gauche ne donne plus rien
      sur un foyer, alors qu'avant le foyer se décrivait (le serveur ne retient plus le clic, le client le retient
      encore).
- **P5-C-m2** (pile de bouteilles d'air) : vérifié. Corrigé dans `jeu/air.rs`, `clic_objet` : si la pile compte plus
  d'une bouteille, le joueur lit `bouteille_une_a_la_fois` et rien ne se vide.
- **P5-C-m3** :
  - (a) spectateur : vérifié. Corrigé dans `jeu/air.rs`, `regarder_la_zone` : un joueur spectateur n'est plus compté
    comme occupant qui respire.
  - (b) deux dormeurs dans une même pièce : vérifié. Corrigé dans `jeu/thermique.rs`, `nuit`.
    - Une pièce qu'un autre dormeur a déjà fait passer la nuit garde l'air qu'il lui a laissé (`pieces_deja_passees`,
      `fixer_air_piece`). Elle ne passe pas la nuit deux fois.
    - La première version reconnaissait ces pièces au seul tic de la note. Une note de la respiration au même tic les
      faisait passer pour « déjà passées » (constat des revues).
    - La note porte maintenant un champ `nuit` (`AirGarde`), que seul `nuit` écrit.
    - Test : `seules_les_pieces_deja_passees_a_ce_tic_gardent_leur_air`.
- **P3-m4** (verrou tenu pendant la nuit) : vérifié. Corrigé dans `jeu/thermique.rs`, `nuit` : la zone sort de
  l'état sous le verrou, la nuit se calcule sans verrou, puis la zone est remise (`or_insert`). `glace::noter` et
  `noter_gel` sont appelés hors du verrou.

### Lot D (cultures)

- **P5-D-M1** (ombrière prolongée dans une zone protégée) : vérifié. Corrigé autrement que ne le proposait le rapport,
  dans `jeu/cultures.rs`, `tendre`.
  - `peut_construire` sur la case visée ne protège rien : l'API répond pour le joueur, pas pour le lieu. La doc de
    `may_use_item_at` dit qu'un joueur qui peut construire peut toujours s'en servir. Les deux revues l'ont relevé.
  - L'API ne permet pas de savoir si un lieu est protégé (pas d'équivalent de `mayInteract`). La toile prolongée par
    le dessus reste donc dans le chunk du bloc cliqué (`meme_chunk`), que le jeu a laissé toucher. Au-delà, elle se
    pose par une face de côté, où le jeu applique ses propres protections.
  - `peut_construire` reste appelé (mode aventure, objet).
  - Limite : la protection du point d'apparition n'est pas alignée sur les chunks. Une toile peut encore y entrer d'un
    bloc depuis un bloc touchable du même chunk.
  - Le refus est muet : le message demande une clé (branchement 4).
  - Test : `la_toile_ne_se_prolonge_que_dans_son_chunk`.
- **P5-D-m1** (`ANNONCES` sans `verrou`) : vérifié. Corrigé dans `jeu/cultures.rs`, `annoncer_une_fois` et
  `oublier_le_monde`, par `etat::verrou`.
- **P5-D-m2** :
  - tiges : vérifié. Corrigé dans `jeu/cultures.rs`. `age_mur` compte les tiges de citrouille et de melon, et
    `sonder_les_mures` voit les tiges mûres et attachées (`TIGES_ATTACHEES`, `mure_sans_tic`).
  - alerte : vérifié. Corrigé dans `juger_la_mure` : `alerte_de_gel` se tait quand le gel est déjà là.
  - Tests : `les_tiges_mures_et_attachees_sont_sondees`, `l_alerte_de_gel_se_tait_quand_le_gel_est_la`.
- **P5-D-m3** : vérifié. Corrigé dans `jeu/cultures.rs`.
  - (a) `appliquer` prend le jour du calendrier (`etat::monde().jour()`).
  - (b) `clic` ne dit l'état de la culture que si la main gauche est vide (`main_nue`).
  - (c) `pousse`, `oublier` et `poudre_d_os` lisent `CULTURES` par `get_existing` : pas de table vide posée sur
    chaque chunk.

### Lot E (réserves, fraîcheur)

- **P5-E-M1** :
  - point 1 (température de la glacière gardée jusqu'au désert) : vérifié. Corrigé dans `jeu/fraicheur.rs`,
    `mettre_a_jour`. `a_reecrire` réécrit la marque quand l'âge a bougé, quand le gel change, ou quand la vitesse de
    conservation change (`meme_vitesse`).
    - Test : `une_temperature_de_glaciere_ne_suit_pas_l_aliment_au_desert`.
    - L'autre partie du constat (gel perdu) est **écartée** : sans réécriture, `vu` reste ancien, et la passe
      suivante compte tout le temps écoulé. Le gel n'est pas perdu.
  - point 2 (mains remises à zéro à la reconnexion) : vérifié. Corrigé dans `jeu/fraicheur.rs`, en deux temps.
    - `connexion` fait vieillir les aliments des deux mains jusqu'au départ du joueur avant de les remettre à
      l'heure. Ce départ est lu dans la dernière passe du sac (`depart_du_sac`, `rattraper`). Test :
      `un_aliment_tenu_vieillit_jusqu_au_depart_avant_la_reconnexion`.
    - Les revues ont montré qu'un joueur dont les aliments sont tous en main n'a pas de départ connu. D'où la
      nouvelle fonction `deconnexion`, qui fait vieillir les deux mains à la déconnexion, à la température du joueur.
    - Elle doit être appelée depuis `lib.rs` (branchement 5). Sans elle, ou après un arrêt brutal, `connexion` garde
      le départ du sac.
- **P5-E-M2** (lait du tonneau rajeuni, ordre S7) : vérifié. Corrigé dans `jeu/reserves.rs`, `tonneau`.
  - Le quota est vérifié d'abord (`peut_ecrire`), puis le seau est échangé contre du lait marqué de son âge
    (`echanger`, `fraicheur::avec_age`), puis le tonneau est écrit.
  - Sur l'ordre : le commentaire du code (« retirer d'abord, S7 ») suit la règle S7 du lot E. Le vrai manque était le
    quota non vérifié avant l'échange, et l'âge perdu.
  - Après les revues, le lait repris en créatif est donné sans retirer le seau, au lieu de disparaître.
  - Reste hors périmètre : le lait et la viande crue ne vieillissent pas pendant leur séjour au tonneau
    (`domaine/reserves.rs`, branchement 6).
- **P5-E-m2** :
  - (a) spectateur : vérifié. Corrigé dans `jeu/fraicheur.rs`, `conteneur`, qui rend la main tout de suite pour un
    spectateur ; `conteneur_ferme` passe par elle.
  - (b) litières : vérifié. Corrigé dans `jeu/reserves.rs` : les litières sont revues par une fenêtre tournante
    (`fenetre`, `LITIERES_REVUES`, remise à zéro dans `oublier_le_monde`). Test :
    `la_fenetre_des_litieres_tourne_et_les_voit_toutes`.

### Glace, lave, divers

- **P3-m1** : vérifié. Corrigé dans `jeu/glace.rs` (pose du gel et test de l'air au-dessus de l'eau) par
  `lecture::est_air` (air des cavernes et du vide compris).
- **P3-m3** : vérifié. Corrigé dans `jeu/glace.rs` : `froid_suivi()` demande les modules température et habitat.
  Il sert à `recolter` et à `poser`.
- **P3-m5** : vérifié. Corrigé dans `jeu/lave.rs`, `concerne` : le spectateur est exclu.
- **P4-m1** : vérifié. Corrigé dans `jeu/contenu.rs`, `clic_objet` (serviette) : rien pour un spectateur ; en
  créatif, la serviette ne s'use pas.
- **P4-m2** : vérifié. Corrigé dans `jeu/glace.rs` : `froid_du_bloc`, `poser`, `oublier` et `appliquer` lisent par
  `get_existing`. `poser` ne crée la table que s'il y a quelque chose à y noter. `appliquer` (ajouté après la revue
  robustesse) ne l'écrit que si elle change. La part de `cultures.rs` est traitée sous P5-D-m3.
- **P4-m3** : vérifié. Corrigé dans `jeu/hud/dessin.rs`, `bandes_retenues`.
  - La clé du cache est l'adresse du glyphe (statique).
  - Le remplacement de couleurs est comparé par son contenu (`retenue`) : une tranche temporaire qui reprendrait
    l'adresse d'une autre ne peut plus rendre de mauvaises bandes.
  - Test : `une_variante_se_retrouve_par_son_contenu`.
- **P4-m6** : vérifié. Corrigé dans `jeu/glace.rs`, `poser`. L'ancienne entrée de la place est toujours effacée,
  froid suivi ou non, et la nouvelle n'est notée que si le froid est suivi.

### Vêtements

- **A2-m1** : vérifié. Corrigé dans `jeu/vetements.rs`.
  - `couture_portee` retire une doublure que la pièce n'accepte pas.
  - `nom_cousu` et `lignes` passent par elle, sans filtre écrit à la main.
  - La ligne « décousez avant de réparer » regarde la couture brute, parce que `PieceCousable` refuse la réparation
    sur la couture brute : l'infobulle dit ce que fait la grille.
  - Test : `une_doublure_refusee_ne_s_affiche_pas_dans_le_nom`.
- **A2-m2** : vérifié. Corrigé dans `jeu/vetements.rs`, `cisaille_apres`, avec la lecture partagée `coupes_notees` :
  le compte des coupes n'est écrit que s'il change. Une cisaille incassable n'en reçoit pas.
- **A2-o1** (couche perdue à l'enclume) : **écarté**. La règle « la plus riche des deux coutures » est l'arbitrage B2
  de Kolann, écrit dans `domaine/vetements.rs` (hors périmètre). À rouvrir seulement si l'auteur change l'arbitrage.

### Observations

- **P5-o1** (gourde disparue sans désaltérer) : la lecture du code ne donne pas de cause sûre.
  - L'incident date d'avant le filet F6 (`use_remainder`). Avec ce filet, si `apres_gorgee` ne reconnaît pas la
    gourde, le joueur garde une gourde vide et le journal écrit « gourde bue non reconnue ».
  - Chemins encore possibles :
    - le hook de fin d'usage qui ne part pas côté serveur ;
    - un remplacement de l'emplacement par `inventory_tick` pendant l'usage (la correspondance des emplacements,
      -106 pour la main gauche, a été relue et semble juste).
  - À essayer en jeu : boire une gourde jusqu'au bout, puis en main gauche, et lire le journal.
- **P5-o2** : rien à corriger dans le code. La liste des essais en jeu est plus bas.

## 2. Constats des trois revues adverses

Trois relecteurs indépendants ont reçu les constats d'Antigravity et le code, pas ces conclusions. Axes : fonctionnel
et factorisation, ergonomie du joueur, robustesse et sécurité.

### Corrigés

| Constat (revue) | Correction |
|---|---|
| Nuit : une note de respiration au même tic passait pour une nuit déjà faite (fonctionnel 1, robustesse 6) | `jeu/thermique.rs` : champ `nuit` dans `AirGarde`, écrit par `nuit` seulement ; test étendu |
| P5-D-M1 sans effet (fonctionnel 2, robustesse 1) | `jeu/cultures.rs`, `tendre` : prolongation limitée au chunk cliqué (voir P5-D-M1) |
| P5-E-M1 : aliments seulement en main, sans départ connu (fonctionnel 5, robustesse 4) | `jeu/fraicheur.rs`, `deconnexion` (appel à brancher, branchement 5) |
| A2-m1 : filtre écrit deux fois dans `lignes` (fonctionnel 7, ergonomie 16) | `jeu/vetements.rs`, `lignes` passe par `couture_portee` ; test étendu |
| P4-m2 : `GLACE.get` restant dans `appliquer` (fonctionnel 8, robustesse 8) | `jeu/glace.rs`, `appliquer` : `get_existing` |
| Gourde pleine visée sur un chaudron qui ne se boit plus (ergonomie 3) | `jeu/gourde.rs`, `puiserait` : la gourde pleine se boit |
| Ordre des gestes perdu au chaudron (ergonomie 4) | `jeu/gourde.rs` : `posture` partagée, `puiserait` suit `domaine::eau::geste` ; test |
| Créatif inégal (ergonomie 8, robustesse 9) | `bouilloire.rs` (gourde versée), `reserves.rs` (`echanger` : lait donné en créatif), `air.rs` (bouteille d'air ouverte) ; la gorgée bue reste à brancher (branchement 7) |
| Foyer : table illisible, aucune combustion (robustesse 11) | `jeu/foyer.rs`, `appliquer` : combustion en mémoire, écriture bloquée |
| Seau vide sur un fromage en affinage (ergonomie 15) | `jeu/reserves.rs`, `tonneau` : `tonneau_occupe` |

### Écartés, avec leur raison

- **Feu de camp éteint** (fonctionnel, ergonomie 9) : les deux revues concluent comme ce compte rendu (P5-B-m3).
- **Pompe, client et serveur** (robustesse 5, seconde moitié) : à main nue, le serveur retient le clic de la main
  droite et le client non. Les deux mains sont alors vides, et le clic de la main gauche n'a rien à faire : aucun
  effet pour le joueur.
- **Pluie notée avant la lecture du calendrier** (fonctionnel 9) : la fenêtre ne dure que le temps du chargement.
  Une date trop ancienne rend l'eau croupie, du côté prudent.
- **Bouilloire bloquée tant que `EAUX` est illisible** (robustesse 11) : rien ne bout. C'est le sens prudent, sans
  ressource gagnée, et le journal le dit.
- **Retrait puis réinsertion de la zone dans `nuit`** (fonctionnel 1, observation) : tout passe sur le fil du
  serveur, aucune autre insertion n'a lieu entre-temps.
- **Seuils de vitesse qui oscillent** (fonctionnel 5, observation) : `vitesse` va par paliers. Une réécriture par
  minute au pire, autour d'un palier, sur les piles du sac.
- **Fenêtre tournante des litières et emplacements de la fraîcheur** (fonctionnel, factorisation possible) : deux
  usages de forme différente (positions de blocs et emplacements d'un conteneur). Pas de partage pour l'instant.
- **Refus sur une pièce à doublure forgée, sans nommer la couche** (ergonomie 16) : cas de données retouchées à la
  main. La ligne « décousez avant de réparer » reste juste.
- **Temps passé en spectateur compté aux aliments** (ergonomie 17) : choix de règle, à trancher par l'auteur. Rien
  n'est changé.

### Hors périmètre, renvoyés aux branchements

- version future effacée (fonctionnel 4, robustesse 2) ;
- lait et viande qui ne vieillissent pas au tonneau (ergonomie 13, robustesse 3, fonctionnel 6) ;
- `peut_construire` qui laisse passer quand le jeu ne répond pas (robustesse 7) ;
- messages muets ou à reprendre (ergonomie 2, 5, 6, 7, 10, 11, 14) ;
- appel client du foyer (fonctionnel 3, ergonomie 1, robustesse 5).

## 3. Branchements (demandés à la première passe, faits à la seconde)

La liste ci-dessous est la demande telle qu'écrite à la première passe. Ce qui a été fait, et les écarts, sont au §3 bis.

1. **Feu de camp plein** (P3-m2, ergonomie 7).
   - `outils/contenu.py` : clé `feu_plein`.
     - FR : « Le feu de camp est plein : quatre objets au plus. Attendez qu'une place se libère. »
     - EN : "The campfire is full: four items at most. Wait for a spot to free up."
   - `jeu/eau.rs`, `clic_bloc`, branche `Feu::Pose` : remplacer le silence par
     `dire(host, player, "feu_plein", vec![])` quand `feu_de_camp_plein` est vrai.
2. **Version future de `AIR_DES_PIECES` et `FOYERS`** (P5-C-M1 point 3).
   - `etat.rs` : ajouter `inconnu: Option<Compound>` à `AirDesPieces` et `FoyersSuivis`, comme dans
     `EauxSurLeFeu`. Dans `decode`, `if version > 1 { c.inconnu = Some(m.clone()); return Ok(c); }`. Dans `encode`,
     `if let Some(brut) = &c.inconnu { return Ok(brut.clone()); }`.
   - Ensuite :
     - `jeu/foyer.rs`, `charger` : ne rien suivre ni écrire dans le niveau si `gardes.inconnu.is_some()`.
     - `jeu/thermique.rs`, `garder_les_airs` : ne pas réécrire la dimension.
   - Même défaut, déjà ancien : `GLACE` (`version != 2 && version != 3`) et `CULTURES` (`v > 1`).
3. **Foyer, côté client** (P5-C-m1).
   - Dans `lib.rs`, `right_click_block`, côté client, remplacer
     `foyer::clic_client(h, level, c.pos, c.stack)` par
     `foyer::clic_client_des_mains(h, joueur, level, c.hand, c.pos, c.stack)`.
   - À faire en premier : tant que ce n'est pas fait, le foyer ne répond plus à une main droite vide quand la main
     gauche tient un objet.
4. **Ombrière refusée hors du chunk, et lieu protégé** (P5-D-M1, ergonomie 5 et 6).
   - Clé `ombriere_autre_chunk`.
     - FR : « La toile ne se prolonge pas au-delà de ce chunk : posez-la par le côté. »
     - EN : "The shade cloth doesn't extend past this chunk: place it from the side."
     - À dire dans `jeu/cultures.rs`, `tendre`, quand `!meme_chunk(pos, cible)`.
   - Clé `lieu_protege`.
     - FR : « Cet endroit est protégé : vous ne pouvez pas vous en servir ici. »
     - EN : "This spot is protected: you can't use it here."
     - À dire quand `peut_construire` refuse, dans `tendre`.
5. **Fraîcheur des mains à la déconnexion** (P5-E-M1). Dans `lib.rs`, `player_logged_out`, avant `etat::oublier` :
   prendre `host` (au lieu de `_host`) et appeler `fraicheur::deconnexion(host, event.player);`.
6. **Lait et viande crue au tonneau** (constat des revues). Dans `domaine/reserves.rs`, `Tonneau::Lait` et
   `Tonneau::Cru` :
   - noter la date du calendrier du versement ;
   - à la reprise et à la casse, faire vieillir par `conservation::vieillir` jusqu'à maintenant ;
   - monter `VERSION_RESERVES`, avec une migration des entrées sans date.
7. **Gorgée bue en créatif** (constat des revues). Dans `lib.rs`, `living_entity_use_item_finish`, ne pas appeler
   `gourde::apres_gorgee` (laisser la gourde telle quelle) quand le joueur est en créatif.
8. **`peut_construire` en cas de doute** (robustesse 7). Dans `lib.rs`, côté serveur, refuser quand le jeu ne répond
   pas (`unwrap_or(false)` pour `may_build` et `may_use_item_at`), avec une ligne de journal unique.
9. **Textes** (`outils/contenu.py`).
   - `gourde_autre_eau_chaudron`, dit par `jeu/gourde.rs`, `puiser_au_chaudron`, à la place de `gourde_autre_eau`.
     - FR : « Ce chaudron contient une autre eau que la gourde : buvez-la ou videz-la dans une bouilloire avant d'y
       puiser. »
     - EN : "This cauldron holds another water than the canteen: drink it or pour it into a kettle before drawing
       from it."
   - `bouteille_une_a_la_fois` : « Une bouteille à la fois : séparez la pile. » / "One tank at a time: split the
     stack."
   - `gel_menace` (le texte touche aussi les tiges) : « Gel en vue : vos plants (%s) sont à %s °C et meurent sous
     %s °C. Récoltez ce qui est mûr, voilez ou paillez. » / "Frost ahead: your crops (%s) are at %s °C and die below
     %s °C. Harvest what is ripe, cover or mulch them."
   - Textes en dur en français, déjà anciens, à passer en clés :
     - `jeu/lave.rs`, `MESSAGE` → `lave_seau`, EN "The bucket would melt on contact with lava." ;
     - serviette (`jeu/contenu.rs`) → `serviette_rien`, `serviette_sec`, `serviette_essuie`.
10. **Eaux de pluie des anciennes sauvegardes** (P5-B-m4, observation). Facultatif : dans `etat.rs`, passer
    `VERSION_EAUX` à 3 et effacer `pluie` en lisant une v2. Sinon, le dire dans les notes de version : l'eau de pluie
    déjà en chaudron peut se dire « à faire bouillir » après la mise à jour.

## 3 bis. Branchements faits (seconde passe, fichiers libérés)

1. Foyer côté client : `lib.rs`, `right_click_block`, appelle `foyer::clic_client_des_mains`.
2. Version future :
   - `etat.rs` : champ `inconnu` dans `AirDesPieces`, `FoyersSuivis`, `GlaceEntamee` et `CulturesSansCiel`
     (`encode` rend le brut, `decode` le garde au-delà de la version connue).
   - `jeu/foyer.rs` : `Niveau::fige`, la table n'est plus écrite.
   - `jeu/thermique.rs` : `AIRS_FIGES`.
   - `jeu/glace.rs` (`appliquer`, `poser`) et `jeu/cultures.rs` sautent un chunk d'une version future (revue rapide,
     F5 et R8).
   - Écart : les foyers d'une version future brûlent encore en mémoire, sans écriture de la table, pour ne pas
     s'éteindre (`retrouver`) ; le §3 demandait de ne rien suivre.
3. Fraîcheur des mains : `fraicheur::deconnexion` est appelée dans `lib.rs::player_leaving`, et non dans
   `player_logged_out` (revue rapide, R1 : à ce moment-là, le joueur n'est déjà plus listé).
4. Gorgée en créatif : `lib.rs`, `living_entity_use_item_finish`, rend la gourde telle quelle.
5. `peut_construire` (`lib.rs`) : `may_build` sans réponse → refus. `may_use_item_at` sans réponse → accepté, comme
   avant. Le client ne le connaît jamais, et `false` casserait l'accord entre client et serveur
   (`gourde::vise_le_chaudron`). Écart au §3 point 8 : pas de ligne de journal.
6. Date de versement au tonneau :
   - `domaine/reserves.rs` : `Tonneau::Lait` et `Cru` prennent un champ `depuis`. S'y ajoutent `vieilli`,
     `DEPUIS_INCONNU`, `depuis_nombres_v2`, `Reserve::datee` et `VERSION_RESERVES = 3`.
   - `etat.rs::reserve_lue` migre les entrées v2. `jeu/reserves.rs::charger` date au chargement les entrées sans date
     (revue rapide, F2).
   - Le tonneau vieillit à la température de son lieu, la même que celle des coffres (`temperature_du_tonneau`, qui
     passe par `serveur::temperature_de_stockage`), qu'on le visite ou qu'on le casse (revue rapide, F1).
7. Textes (`outils/contenu.py`, fichiers de langue régénérés) :
   - `feu_plein` (`eau.rs`), `gourde_autre_eau_chaudron` (`gourde.rs`), `lieu_protege` (`gourde.rs`,
     `cultures.rs`), `ombriere_autre_chunk` (`cultures.rs`) ;
   - `lave_seau` (`lave.rs`) ; `serviette_rien`, `serviette_sec` et `serviette_essuie` (`contenu.rs`) ;
   - textes restés en dur, passés en clés par un sous-agent : 136 clés dans `MESSAGES_TEXTES_RESTANTS`. Elles
     couvrent les conseils (`Avertissement`), les stades de la maladie (dernière ligne de la carte Soif), le corps
     des pages du carnet, `lignes_apport` et les branches de `/survie`. Fichiers touchés : `serveur.rs`,
     `hud/textes.rs`, `hud/carnet.rs`, `commandes.rs`, `langue.rs` et `domaine/maladie.rs` (`Stade::message` et
     `message_mieux` retirés).
   - Restent en français, dans `/survie` : `thermique::resume`, `air::ligne_survie`, `vetements::ligne_survie` et
     `serveur::bilan_elevage`. Le journal du serveur reste en français.
8. `VERSION_EAUX = 3` (`etat.rs`). Une v2 dont un chaudron a une date de pluie devient « croupie » (`migrer_pluie_v2`) :
   effacer la date aurait laissé l'eau de pluie pure pour toujours.

### Revue rapide des branchements (trois angles)

Trois relecteurs indépendants ont reçu le §3 et le code, pas ce compte rendu.

**Fonctionnel et factorisation**
- F1, température du tonneau écrite deux fois (joueur, 20 °C) : corrigé, `jeu/reserves.rs::temperature_du_tonneau`.
- F2, la date inconnue d'une v2 ne se remplaçait qu'au premier geste : corrigé, `Reserve::datee` au chargement
  (`jeu/reserves.rs::charger`). Test : `le_lait_et_la_viande_vieillissent_au_tonneau`.
- F3, `may_use_item_at` à `unwrap_or(true)` : écarté, raison au §3 bis point 5.
- F4, `lieu_protege` dans `cultures::tendre` presque jamais dit : gardé comme garde-fou.
- F5, glace et cultures d'une version future encore calculées : corrigé (§3 bis point 2).
- F6, foyers figés encore suivis en mémoire : écart voulu, noté au §3 bis point 2.
- F7 à F9, factorisations (foyer client et serveur, gorgée, `deconnexion` contre `mettre_a_jour`) : non faites.
  Elles ne changent pas le comportement ; à reprendre avec le prochain lot de ces fichiers.
- F10, une salaison cassée avant la fin rajeunit la viande : défaut ancien, hors branchements, non corrigé.
- F11, tests manquants :
  - ajoutés : relecture d'une table de réserves v2 (`les_reserves_ne_perdent_rien_a_la_relecture`) et vieillissement
    en deux fois égal au vieillissement en une fois ;
  - non ajoutés : `peut_construire`, gorgée en créatif et foyer figé. Il faudrait une fausse API des joueurs et des
    pièces jointes ; les deux premiers ont été vérifiés en jeu.

**Ergonomie**
- E1, gourde vide sur un chaudron interdit, le joueur lisait « la gourde est vide » : corrigé. `gourde.rs` :
  `chaudron_interdit` dans `use_on`, et `chaudron_plein_interdit` dans `use_item`, car en mode aventure le jeu ne
  passe pas par `use_on`. Le refus a été vu en jeu.
- E2, `gourde_autre_eau_chaudron` renvoyait au chaudron et oubliait « accroupi » : texte repris.
- E3, `lieu_protege` affirmait une protection : le texte devient « Vous ne pouvez pas construire ici. »
- E4, lait vieilli sans le dire : les textes `tonneau_lait` et `tonneau_lait_1` ajoutent « Sans sel, le lait vieillit
  comme à l'air. »
- E5 (lait gâté renvoyé au compost) et E6 (serviette muette quand le module température est coupé) : non faits,
  textes déjà anciens, à reprendre.
- E7, `ombriere_autre_chunk` vague : texte repris.
- E8, `regle_cultures_mort` en français contredisait la règle : corrigé.
- E9 et E10, espaces insécables manquantes dans les dictionnaires qui ne passent pas par `insecables`, et « % » collé
  ou non en anglais : non faits. C'est un changement du générateur pour environ 150 clés anciennes ; à faire seul.
- E11 (`gel_menace`), E12 (`regle_cultures_gel`), E13 (anglais des conseils, `apport_proteines`, `manque_graisses`,
  `cmd_etat_incubation`) et E14 (`lave_seau`) : textes repris. Non repris : `corps_effet_frissons` et
  `regle_nutri_alerte`.

**Robustesse et sécurité**
- R1, `player_logged_out` vient après le retrait du joueur, donc `deconnexion` ne faisait rien : corrigé, appel déplacé
  dans `player_leaving`. Vu en jeu : la viande tenue avait vieilli à la reconnexion.
- R2, les mods de protection ne sont pas vus par `peut_construire` : limite ancienne de l'API, non corrigée.
- R3, l'ombrière pose une case plus loin que le bloc autorisé : accepté. La case voisine reste dans le même chunk,
  mais l'API ne donne pas la protection du point d'apparition : au bord de cette zone, une toile peut y entrer d'une
  case.
- R4 et R5 : rien à corriger (pas de duplication en créatif).
- R6, réserves illisibles jamais relues : défaut ancien, non corrigé.
- R7, `date_de_pluie` sans calendrier : non corrigé ; l'erreur penche vers « croupie », le sens prudent.
- R8 : corrigé avec F5.

## 4. Tests

Commandes, avec le dossier de compilation dédié (`CARGO_TARGET_DIR` dans le dossier temporaire de la session) :

- Première passe : `cargo test --lib`, 526 réussis.
- Seconde passe, après les branchements, la revue rapide, les clés de texte et les feuillus : **533 réussis, 0 échec,
  4 ignorés**.
- `cargo clippy --all-targets` : une seule alerte, dans `src/jeu/ecran_titre.rs` (`if` à fusionner), hors périmètre.

Tests ajoutés à la seconde passe :
- `une_table_plus_recente_n_est_jamais_effacee` ;
- migration de la pluie v2 (`etat.rs`) ;
- `les_reserves_ne_perdent_rien_a_la_relecture` (table v2) ;
- `le_lait_et_la_viande_vieillissent_au_tonneau` (date au chargement, vieillissement en deux fois) ;
- tests des 136 clés (sous-agent : chaque conseil et chaque stade dans les deux langues, une page du carnet en anglais,
  les clés de `/survie`) ;
- couleurs du bouleau et de l'hiver (`domaine/ambiance.rs`).

Tests de la première passe :
- `un_feu_de_camp_se_dit_plein_a_quatre_objets` ;
- `Chaudron::a_jour` (date future) ;
- `une_table_de_foyers_vide_et_inchangee_n_est_pas_reecrite` ;
- `seules_les_pieces_deja_passees_a_ce_tic_gardent_leur_air` ;
- `les_fours_etouffes_ne_valent_que_dans_leur_niveau` ;
- `les_tiges_mures_et_attachees_sont_sondees` ;
- `l_alerte_de_gel_se_tait_quand_le_gel_est_la` ;
- `la_toile_ne_se_prolonge_que_dans_son_chunk` ;
- `une_temperature_de_glaciere_ne_suit_pas_l_aliment_au_desert` ;
- `un_aliment_tenu_vieillit_jusqu_au_depart_avant_la_reconnexion` ;
- `la_fenetre_des_litieres_tourne_et_les_voit_toutes` ;
- `une_variante_se_retrouve_par_son_contenu` ;
- `une_doublure_refusee_ne_s_affiche_pas_dans_le_nom` ;
- `la_gourde_ne_prend_le_chaudron_que_pour_y_puiser`.

## 5. Essai en jeu (16/12/2026, seconde passe)

Conditions :
- instance `essai-realistic-survival`, monde `essai-lot-a1`, hors écran, son à 0 ;
- une partie à la fois, et aucun autre `horizon-client` avant chaque lancement ;
- le `.hmod` est construit par `outils/essai-seul.ps1`, et son md5 est vérifié avant chaque partie (`9b4cbd8d…`, puis
  `727f378f…` après les feuillus, puis `65672778…` après les corrections nées de l'essai) ;
- réglages du mod de l'instance identiques avant et après ;
- dans le monde d'essai : une plateforme de pierre en 1880..1898 -2018..-2000, un lit et une étable de pierre. Les
  règles de jeu sont remises comme avant (`advance_time false`).

Captures : `docs/revues/captures/passe5/`.

| Essai | Résultat |
|---|---|
| P5-o1 : gourde puisée au chaudron, bue jusqu'au bout, main droite puis main gauche | 3 → 2 → 1 → vide, la gourde reste en main, vide, dans les deux mains. La disparition n'est pas reproduite. |
| Gourde au chaudron en mode aventure (`gourde-chaudron-aventure.png`) | Premier passage : « La gourde est vide… », message faux. Cause : en aventure, le jeu ne passe pas par `use_on`. Corrigé (`chaudron_plein_interdit`). Second passage : « Vous ne pouvez pas construire ici. », chaudron intact. |
| Feu de camp plein (quatre bœufs), clic avec une fiole d'eau | « Le feu de camp est plein : quatre objets au plus… » |
| Gorgée en créatif | Gourde à 3 gorgées après deux gorgées en créatif, puis à 2 après une gorgée en survie. |
| Houe sur la litière (SOL-o1) | Premier passage : rien ne se passe, car le viseur traverse la litière et vise l'herbe dessous. Corrigé dans `jeu/sol.rs::houe_sur_litiere` : un clic sur le sol couvert d'une litière vise la litière. Second passage : litière retirée, houe usée d'un point, herbe non labourée. Le son n'est pas vérifiable : jeu muet, et le relevé des sons du pilote est resté vide. |
| Houe sur l'herbe nue | Labour, usure d'un point par coup (jeu de base). |
| Réveil (nouvelle ligne) | « 13 h 29 de sommeil, réveil au lever (7 h 41) » en barre d'action. Journal : « nuit au lit : l'horloge saute de 13693 à 24000 ». |
| Aliment en main, partie quittée puis rouverte (P5-E-M1 et R1) | Bœuf cru avant : âge 0, `vu` 2353238. Après réouverture : âge 0,064, température notée 19,3 °C. Le temps tenu en main compte. |
| Arrivée d'un joueur en spectateur (P4-M1), partie fermée en spectateur puis rouverte (`arrivee-spectateur-hiver.png`) | Aucune erreur. Le client a son calendrier : cimes d'hiver, neige au sol. Seul cas essayé : un joueur qui a déjà un état ; un joueur neuf en spectateur n'est pas essayé. |
| Étoiles voilées par la brume (hiver, nuit, `etoiles-hiver-brume.png`) | Étoiles nettes en hauteur, éteintes vers l'horizon dans la brume. Pas de capture d'été pour comparer. |
| Rivière en forêt l'hiver, sans couler (`ruisseau-foret-hiver.png`) | Vue en spectateur au-dessus du ruisseau de la forêt en 1858 -2030. Ce n'est pas un biome rivière : la rivière la plus proche (1728 -2158) borde le désert. Une vraie rivière en forêt reste à voir. |
| Naissances en étable chauffée | Non conclu. Deux vaches dans une étable de pierre avec un four allumé : le blé donne « Nourrie pour la journée. », sans accouplement. La naissance du mod demande plusieurs jours de jeu. |

Remarque : à la réouverture en spectateur, la pluie tombait sur la forêt enneigée, au cœur de l'hiver. Le
`/survie meteo` d'une partie précédente disait « rien ne tombe » en savane : à regarder par l'agent du ciel.

Journal du jeu, au démarrage : « « time rate 1.061 » refusée ; nouvel essai dans 2 s ». C'est pour l'agent du jour
des saisons.

### Reste à essayer en jeu

- Gourde d'une autre eau au chaudron, et gourde accroupie avec une bouteille dans l'autre main.
- Bouteille versée dans la bouilloire depuis une pile.
- En créatif :
  - bouilloire ;
  - transvasement ;
  - filtre ;
  - bouteille d'air ;
  - serviette ;
  - lait repris au tonneau.
- Foyer et pompe, main droite vide et objet en main gauche.
- Deux joueurs qui dorment dans la même pièce enfumée (il faut deux clients).
- Ombrière prolongée en bordure de chunk.
- Aliment sorti d'une glacière vers le désert.
- Lait au tonneau : vieillissement après plusieurs jours, et lait repris.
- En spectateur :
  - coffre ouvert ;
  - lave ;
  - serviette ;
  - filtre.
- Joueur neuf qui arrive en spectateur.
- Naissances en étable chauffée, sur plusieurs jours.
- Une vraie rivière qui traverse une forêt en hiver.
- Son de la houe, avec le son remis, sur demande de Kolann.
- Déjà listés par Antigravity (P5-o2) :
  - fromage ;
  - effet de la litière ;
  - fumoir ;
  - conserve ;
  - gel en coffre ;
  - mort hors survie ;
  - refroidissement de la tisane ;
  - lanterne ;
  - fermiers.
