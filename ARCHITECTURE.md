# Architecture — Realistic Survival

| | |
|---|---|
| **Projet** | Realistic Survival, mod natif pour Horizon |
| **Dépôt** | `realistic-survival` (GitHub : `kolann-rusty/realistic-survival`) |
| **Version décrite** | 0.1.0-alpha.4, construite contre la build Horizon `a397cae` (Nightly du 28/12/2026, Minecraft 26.4.1, API de mod 0.2 ; portage sur a397cae le 28/12, le reste du document date du 13/12) |
| **Date** | 2026-12-13 |
| **Auteur** | Claude (Opus 5.5) pour Kolann |
| **État du document** | écrit avant le premier essai en jeu, mis à jour par endroits depuis |

> Ce document est la carte du mod. Les règles de jeu et leurs chiffres sont dans le vault :
> `vault/08 - Mécaniques et interactions.md` (la conception) et `vault/10 - API Horizon - hooks utiles.md`
> (l'API). Les raisons des choix sont dans `docs/decisions/`.

## 1. En bref

Realistic Survival rend la survie de Minecraft dépendante du climat. Le joueur a une température
corporelle, une soif, quatre jauges de nutrition et des vêtements plus ou moins mouillés. Le monde a
des saisons de 28 jours, une météo avec du vent, des abris qui gardent la chaleur, des cultures et
des bêtes qui souffrent du froid, du chaud et des caves, des vivres qui se gâtent. L'ambiance
(lumière, couleurs, ciel, sons) dit la saison au premier regard.

Il s'adresse à un joueur de survie, en solo ou sur un serveur Horizon dont tous les clients ont le mod.

**Ce qu'il ne fait pas** : il ne pose pas de neige et ne gèle pas l'eau (repoussé après la V1) ; il ne
filtre pas le son (l'API n'en a pas) ; il ne fusionne pas son pack de shaders avec celui du joueur ; il
ne reprend aucun code de Cold Sweat, Serene Seasons, Homeostatic ou Tough As Nails.

**Objectifs de qualité, par ordre de priorité** :

1. **Lisible** : chaque grandeur se lit (HUD, commande `/survie`) et chaque cause se nomme.
2. **Juste et rejouable** : à entrée égale, les règles donnent le même résultat ; elles sont testées
   hors du jeu par `cargo test`.
3. **Sobre** : cible, moins de 0,5 ms par tick serveur pour 10 joueurs et 200 animaux suivis (à mesurer,
   `docs/modding/.../15-measuring-mod-calls.md` d'Horizon).
4. **Réglable sans recompiler** : tous les chiffres de départ viennent d'un fichier de configuration
   rechargé à chaud.

## 2. Contraintes

- **Techniques** : Rust 2024, API `horizon-mod-api` du SDK épinglé dans `horizon-mod.toml`
  (`horizon = a397cae…`). Le lanceur compile le mod lui-même (`native-build`) et refuse un script de
  build, des fonctionnalités Cargo et toute dépendance de registre non verrouillée : le mod n'a **aucune
  dépendance** hors du SDK. Les hooks prennent `&self` et doivent être `Send + Sync`.
- **Organisation** : un développeur (Claude), un décideur (Kolann). Pas de code sans son accord
  (mémoire du projet) ; chaque étape passe les trois revues adverses de `CLAUDE.md`.
- **Règles** : sons générés (ElevenLabs, crédits de Kolann) produits seulement sur sa demande ; mécaniques
  reprises des mods de référence, jamais leur code ni leurs fichiers (licences ARR ou propres).

## 3. Contexte

Le schéma montre avec quoi le mod parle.

```mermaid
flowchart LR
    joueur(["Joueur"])
    admin(["Opérateur du serveur"])
    mod["Realistic Survival<br/>(bibliothèque native)"]
    jeu["Horizon : serveur et client<br/>(build a397cae)"]
    lanceur["horizon-launcher<br/>(compile, installe)"]
    config[("config/realistic_survival.toml")]
    monde[("Sauvegarde du monde<br/>pièces jointes horizon:attachments")]
    pack["Pack de shaders<br/>native-realistic_survival"]

    joueur -->|"joue, lit le HUD, tape /survie"| jeu
    admin -->|"règle les chiffres"| config
    lanceur -->|"compile et charge"| mod
    jeu -->|"appelle les hooks"| mod
    mod -->|"lit le monde, écrit effets et blocs, par l'API"| jeu
    jeu -->|"lit et relit à chaud"| config
    mod -->|"garde son état, par AttachmentType"| monde
    mod -->|"passe 8 vec4 par shader_params"| pack
```

| Voisin | Sens | Ce qui s'échange | Moyen | Qui est maître |
|--------|------|------------------|-------|----------------|
| Horizon (serveur) | les deux | ticks, biome, ciel, pluie, lumière, entités ; effets, dégâts, blocs | hooks de `mod_api::Hooks`, `ServerHost` | le jeu pour le monde, le mod pour ses grandeurs |
| Horizon (client) | les deux | état synchronisé ; dessin du HUD, ciel, brouillard, couleurs, musique | hooks client, `ClientHost` | le serveur (le client affiche) |
| Fichier de réglages | lecture | chiffres de départ | `register_configs`, `config_loading`, `config_reloading` | l'opérateur |
| Sauvegarde | écriture et lecture | état du joueur, du calendrier, des bêtes, des cultures | `AttachmentType` avec codec | le mod |
| Pack de shaders du mod | écriture | balance des blancs, exposition, saturation | `shader_params` | le mod |
| horizon-launcher | appelle | compilation, installation, MCP de test | `native-build`, `horizon-launcher mcp` | le lanceur |

## 4. Stratégie

- **Noyau pur, adaptateurs minces** (ports et adaptateurs). Toutes les règles du document de conception
  vivent dans `src/domaine/`, en Rust simple, sans importer `mod_api`. Le jeu n'est vu qu'à travers des
  structures d'entrée (`Environnement`, `Equipement`…) et un trait de lecture du monde (`LecteurBlocs`)
  pour la détection d'abri. Raison : tester les règles par `cargo test` sans lancer le jeu, et survivre
  aux changements de l'API d'Horizon, qui bouge chaque semaine ([ADR 0001](docs/decisions/0001-noyau-pur-et-adaptateurs.md)).
- **Le serveur décide, le client affiche.** L'état vit dans des pièces jointes ; le client ne calcule que
  l'ambiance, à partir de ce qu'il reçoit. Celles d'un joueur ne partent qu'à son propre client
  (`OwnerAttachmentType`) ; elles attendent en mémoire qu'il ait chargé le monde, une minute au plus, pendant que le
  corps vit déjà (`etat::retenir_les_envois`). Un état des cartes écrit par une version plus récente du mod est gardé
  tel quel et ne sert pas (`etat::Garde`)
  ([ADR 0002](docs/decisions/0002-etat-en-pieces-jointes-synchronisees.md)).
- **Calculer peu souvent.** Environnement du joueur chaque seconde, abri toutes les 5 s, bêtes toutes
  les 10 s, fraîcheur des vivres seulement quand on les regarde ou les mange.
- **Chaque module se coupe seul** par un interrupteur du fichier de réglages ; un module coupé rend une
  valeur neutre (saison « fin de printemps », soif pleine…).
- **Le hasard est déterministe** : la météo du jour se tire d'une graine dérivée du numéro de jour,
  donc tous les joueurs et le client voient la même chose sans échange.
- **L'ambiance est au mod seul** : son pack de shaders marche seul (décision de Kolann,
  [ADR 0003](docs/decisions/0003-pack-de-shaders-seul.md)).

## 5. Carte des modules

Le schéma montre les modules du mod et le sens des dépendances.

```mermaid
flowchart TB
    subgraph adaptateurs["src/jeu : adaptateurs vers Horizon"]
        crochets["crochets<br/>(lib.rs : impl Hooks)"]
        etat["etat<br/>(pièces jointes, codecs)"]
        lecture["lecture<br/>(monde → entrées du noyau)"]
        serveur["serveur<br/>(tick joueur, monde, bêtes, cultures)"]
        jthermique["thermique<br/>(une zone de blocs par joueur)"]
        commandes["commandes<br/>(/survie)"]
        client["client<br/>(HUD, ciel, brouillard, couleurs, musique, shaders)"]
    end
    subgraph noyau["src/domaine : règles pures"]
        reglages["reglages"]
        climat["climat"]
        corps["corps"]
        vetements["vetements"]
        saisons["saisons"]
        meteo["meteo"]
        abri["abri"]
        thermique["thermique"]
        survie["hydratation, nutrition"]
        agri["cultures, elevage, conservation"]
        ambiance["ambiance"]
    end
    crochets --> serveur & commandes & client
    serveur --> etat & lecture & jthermique
    jthermique --> lecture & thermique
    client --> etat
    serveur --> climat & corps & abri & survie & agri & meteo
    thermique --> climat
    client --> ambiance
    climat --> saisons & meteo
    corps --> vetements
    agri --> climat
    ambiance --> saisons & meteo
    climat & corps & survie & agri & ambiance & meteo & saisons --> reglages
```

| Module | Responsabilité | Dépend de | Dossier |
|--------|----------------|-----------|---------|
| reglages | Chiffres de départ, lecture du TOML simple, valeurs par défaut | rien | `src/domaine/reglages.rs` |
| saisons | Calendrier (jour → saison, phase, avancée), décalages par famille de climat | reglages | `src/domaine/saisons.rs` |
| meteo | État du jour tiré d'une graine, vent lissé, vagues de chaleur et de froid | saisons | `src/domaine/meteo.rs` |
| climat | `T_amb` (biome, saison, heure, altitude, sous-sol, météo) et `T_res` (vent, humidité, soleil, mouillure, eau, sources) | saisons, meteo | `src/domaine/climat.rs` |
| vetements | Isolation froide et ventilation des pièces portées, effet de la mouillure ; liste des vêtements du mod, doublures et enduit, ce que chaque pièce accepte, plafond d'isolation (lot A2) | reglages | `src/domaine/vetements.rs` |
| corps | `T_corps`, homéostasie, acclimatation, seuils et effets, mouillure | vetements | `src/domaine/corps.rs` |
| abri | Remplissage d'air borné, isolation des parois, température intérieure (modèle « simple ») | reglages | `src/domaine/abri.rs` |
| thermique | Chaleur bloc par bloc : familles de blocs, pièces d'air, soleil, sol, sources ; pas implicite et mise à l'équilibre (ADR 0005) | climat, saisons, meteo | `src/domaine/thermique.rs` |
| hydratation, nutrition | Jauges, consommation, boissons, aliments | reglages, maladie | `src/domaine/hydratation.rs`, `nutrition.rs` |
| maladie | Provenance de l'eau (risque, gravité), dysenterie : incubation, quatre stades, crises, évolution, remèdes, plafond de difficulté (§9.2 à §9.4) | — | `src/domaine/maladie.rs` |
| cultures, elevage, conservation | Pousse et mort selon la température, règle des caves, stress, saisons d'élevage, rôle de chaque bête (ration, chaleur, repos entre deux tontes, mues ou brossages), fraîcheur | climat | `src/domaine/cultures.rs`, `elevage.rs`, `conservation.rs` |
| fumier | Couche chaude : âge d'un fumier d'après la marque de son jour, gardée dans l'état du bloc, dix jours de chaleur, neuf cases servies (lot « animaux ») | — | `src/domaine/fumier.rs` |
| eau (règles) | Gourdes (gorgées, mélange, eau versée sur soi), tisane et boisson fraîche qui refroidissent, filtre, bouilloire, chaudron sur le feu (§9.2, §9.3, §11.1) | maladie | `src/domaine/eau.rs` |
| reserves (règles) | Meule, tonneau (salaison, fromage, reprise), séchoir (temps sec, Nether, End), râtelier (foin, grain, légumes ; portée, vue), litière ; quota par chunk ; états bornés, sans `mod_api` (§10 B, §10 C ; lot E). La table des viandes et fruits (`sources.rs`) est écrite par `outils/contenu.py` | conservation | `src/domaine/reserves.rs` |
| air (règles) | Qualité de l'air (§8.4) : air du lieu, souffle des blocs (feux, foyers, plantes, grilles), bilan d'une pièce close, stades et effets, masque, scaphandre, bouteille, pompe, réveil, stress des bêtes | saisons | `src/domaine/air.rs` |
| chauffage | Cheminée et poêle (§8.2) : combustible, charges, durée de combustion | — | `src/domaine/chauffage.rs` |
| ambiance | Heure solaire (`ticks_vers_heure`), kelvins → gains RVB, exposition, couleurs de végétation, couches sonores | saisons, meteo | `src/domaine/ambiance.rs` |
| couchage (règles) | Lit, paillasse, sac : isolation nue et doublée (laine, fourrure, duvet), enduit, part gardée trempée, froid supporté, heure de dormir (lot « partir et revenir ») | corps, reglages | `src/domaine/couchage.rs` |
| nuit (règles) | La nuit sautée vécue par le corps, étape d'une minute par étape : isolation des vêtements et du couchage (25 au plus), réveil à 34 °C, effet de la chambre au matin, coûts en eau, faim et nutrition | corps, couchage, climat, vetements | `src/domaine/nuit.rs` |
| retour (règles) | Cap en huit directions, durée de marche en jours clairs et en mots, marge du demi-tour, ce qui manque à un joueur pour rentrer | — | `src/domaine/retour.rs` |
| jour | Jour des saisons (lot « jour ») : seule règle du lever et du coucher (latitude 46°, déclinaison du jour), vitesse de l'horloge du jeu, heure d'horloge, tics réels du calendrier, hauteur et direction du soleil, de la lune (phase du jeu) et des étoiles | saisons | `src/domaine/jour.rs` |
| sol (règles) | Sol des saisons : couches de neige voulues selon la durée de la chute sur le chunk (2 près d'une clôture), fonte au cumul de degrés et au temps écoulé (soleil, feu), ce qui porte la neige et ce qu'elle remplace, support naturel, herbe gardée sous elle, bêtes d'herbage sur la neige ; feuilles mortes d'automne sous les feuillus, décomposition en hiver et au printemps, litière nettoyée jusqu'à l'automne suivant (lot « sol ») | saisons, cultures | `src/domaine/sol.rs` |
| vent (règles) | Vent qui pousse (lot « vent ») : pousse seulement en tempête de vent, à partir de 90 km/h et en proportion du vent (tempête du jour tirée de la graine, 90 à 200 km/h, les jours de dépression ou d’orage), part du vent selon le biome (exposé, altitude, ordinaire, abrité) et l’altitude, coefficient de la difficulté et réglage, cap qui tourne d'un jour au suivant, rafales déterministes, seuil des signes, poussée bornée (accroupi, en l'air) | meteo, saisons, reglages | `src/domaine/vent.rs` |
| cartes, lieux (règles) | Cartes des saisons (lot « cartes ») : les 50 cartes et leurs 68 défis en données (genre, saison, climats exclus, jours, lieux, objets, objectifs par rang), tirage d'une main par graine, calendrier d'une carte (présage, début, fin), progrès, rangs, faveur doublée, collection, bilan de l'année ; `lieux` : ce qu'un défi vise, distances par saison, ordre de balayage, direction et jours de marche | saisons, meteo (hasard), reglages | `src/domaine/cartes.rs`, `src/domaine/lieux.rs` |
| voyage (règles) | Partie « voyage » des cartes : air sous la tente, réchaud, haltes (huit au plus), refuge le plus proche, repas d'expédition, autonomie de la maison en jours, nuit d'un biome lointain, bilan montré au carnet, fin de l'almanach | abri, climat, cartes, reglages | `src/domaine/voyage.rs` |
| cartes_ete (règles) | Cartes de l'été (lot « cartes ») : chaleur de la canicule (montée et descente en deux jours), tempêtes du midi, nuits de pierres, cratère et feu borné, insolation, fièvre des marais, mauvais rêves, irrigation et ciel de la sécheresse, mouches et glacière, mal du troupeau, faveurs ; états gardés du joueur, du monde et d'une bête | cartes, conservation, maladie, meteo, vent | `src/domaine/cartes_ete.rs` |
| musique (règles) | Musique d'ambiance par situation (lot « musique ») : 16 situations par ordre strict de priorité, catalogue des 26 morceaux, rotation aléatoire sans répétition du dernier morceau, silences 1–3 min entre ambiances (immédiat pour mort, températures extrêmes, combat et après le combat), fondus croisés de 3 s, grâce anti-rebond de 5 s, réglages `[musique]`, grotte seule sous terre et silence par défaut dans le Nether/End, classement pur des bûches/cultures/semis/labourage | corps, meteo, saisons, climat, cultures, reglages | `src/domaine/musique.rs` |
| etat | Types gardés dans la sauvegarde et leurs codecs (`AttachmentType`) | domaine | `src/jeu/etat.rs` |
| lecture | Traduit le monde (biome, ciel, pluie, lumière, armure, blocs) en entrées du noyau | domaine, `mod_api` | `src/jeu/lecture.rs` |
| serveur | Boucles : joueur chaque seconde, monde chaque jour, bêtes, cultures ; applique effets et dégâts | etat, lecture, domaine | `src/jeu/serveur.rs` |
| eau | Provenance notée sur la bouteille au remplissage, eau d'origine inconnue, ébullition au feu de camp (même réponse au client et au serveur) | lecture, domaine | `src/jeu/eau.rs` |
| gourde | Gourdes, tisane et boisson fraîche, filtre à charbon : gestes, gorgée bue, recettes du feu de camp | eau, etat, domaine | `src/jeu/gourde.rs` |
| bouilloire | Bouilloire (état du bloc) et chaudron sur le feu (suivi par dimension, `etat::EAUX`) | eau, gourde, lecture, domaine | `src/jeu/bouilloire.rs` |
| thermique (adaptateur) | Une zone de 25 × 19 × 25 blocs par joueur : lecture, relecture d'une tranche par seconde, recentrage, mesures ; l'air des pièces closes y est tenu (lot C) | lecture, domaine | `src/jeu/thermique.rs` |
| air | Respiration du joueur chaque seconde (air du lieu, pièce, masque, scaphandre, bulles), feux étouffés, bouteille ouverte, pompe, réveil enfumé | thermique, foyer, eau, serveur | `src/jeu/air.rs` |
| foyer | Cheminée et poêle : chargement au clic, combustion chaque seconde (suivi plafonné par niveau) | bouilloire, eau, thermique | `src/jeu/foyer.rs` |
| reserves | Meule, tonneau, séchoir, râtelier et litière : gestes au clic de la main droite (mêmes des deux côtés), suivi par niveau et par chunk gardé dans `etat::RESERVES` (lu et écrit au tic du niveau), état visible des blocs, contenu lâché si le bloc disparaît, râtelier qui nourrit les bêtes qui le voient, étable (lot E) | foyer (modèle), bouilloire, serveur, domaine | `src/jeu/reserves.rs` |
| fraicheur | Âge des aliments dans `minecraft:custom_data` : vieillit en jours du calendrier dans l'inventaire chaque minute, à la ramasse, dans un conteneur à son ouverture et à sa fermeture, selon la température du lieu ; gel des conteneurs ; infobulle ; aliment avarié ou gâté (lot E) | eau, serveur, domaine | `src/jeu/fraicheur.rs` |
| fours | Plats laissés dans la sortie d'un four : âge gardé sur le four (`etat::PLATS`), marque de fraîcheur posée à son ouverture et ôtée à sa fermeture pour ne pas bloquer la cuisson | fraicheur, lecture, serveur, domaine | `src/jeu/fours.rs` |
| produits | Lait, œufs et laine selon la saison et le stress des bêtes : seau refusé, œuf retenu ou doublé à la ponte, tonte à la main et au distributeur (part d'entité `Mouton`) ; lot « animaux » : tonte tous les quatre jours, mue, brossage, soupe d'un bol par jour, couverture du cheval, chaleur des bêtes donnée à la zone thermique toutes les 10 s | serveur, reserves, thermique, domaine | `src/jeu/produits.rs` |
| fumier (adaptateur) | Fumier laissé par une vache ou un cheval sur sa litière, tic aléatoire du bloc (marque du jour, puis terre par une file), chaleur lue sous les cultures (lot « animaux ») | etat, file, reserves, domaine | `src/jeu/fumier.rs` |
| vetements | Couture des pièces portées dans `minecraft:custom_data` (sorte de doublure, enduit ; valeurs tirées du domaine), patron d'artisanat `realistic_survival:couture` (coudre, découdre à la cisaille), réparation (grille refusée pour une pièce cousue, enclume qui garde la plus riche couture), ligne de `/survie`, infobulle et nom d'une pièce cousue (lot A2) | eau, lecture, domaine | `src/jeu/vetements.rs` |
| sol | Balayage borné autour des joueurs dans l'Overworld : 3 rangées de 16 colonnes par tic (48 colonnes), `max(1, 3 / n)` par joueur avec un départ qui tourne, chunks proches d'abord, chunk et voisins chargés ; temps écoulé depuis la dernière visite et colonnes posées par le mod gardés par chunk (pièce jointe `sol`, taille fixe), sans file ; neige du jeu et glace du jeu refusées là où l'air du mod ne les veut pas (`block_form`), herbe gardée sous la neige du mod (part `random_tick` sur `grass_block`), bêtes d'herbage sur l'herbe enneigée, houe sur une litière ; part de neige autour du joueur pour l'exposition ; `/survie sol` (lot « sol ») | lecture, serveur, thermique, domaine | `src/jeu/sol.rs` |
| vent | Chaque seconde, le vent chez chaque joueur (tempête du jour, biome, abri, km/h) envoyé au client par la pièce jointe synchronisée `vent` ; annonce quand il se lève. Côté client, à chaque tic (`player_tick_pre`), poussée du joueur local par `set_local_player_velocity` (sans paquet), abri lu sur la carte `MOTION_BLOCKING`, souffle et poussière avant la montée et les rafales ; lignes du vent et de la tempête de `/survie meteo` (lot « vent ») | lecture, serveur, etat, domaine | `src/jeu/vent.rs` |
| musique | Côté serveur, suit les coups reçus/donnés sur adversaires, monstres hostiles visant le joueur à portée, jardinage (houe, semis valides, récoltes), bûcheronnage, météo et feu de camp allumé proche (avec cache), et synchronise la pièce jointe `musique` (génération de session + débit borné). Côté client, pilote `domaine::musique::LecteurMusique` sur `SoundSource::Music` via `play_local_sound` avec fondus, coupe la musique vanilla uniquement pendant que celle du mod joue (`Hooks::music`), reste muette hors écran (`--offscreen`), journalise chaque changement/fin/silence dans `logs/realistic_survival-musique.txt` et alimente `/survie` et `/survie musique` ; OGG et `sounds.json` produits par `outils/musiques.py` (lot « musique ») | lecture, serveur, etat, client, vent, ecran_titre, domaine | `src/jeu/musique.rs` |
| nuit | Joue la nuit de chaque dormeur sur une copie de sa zone thermique : d'avance à `sleep_finished_time` (le froid raccourcit le saut de l'horloge, `ClockAdjustment::Absolute`), puis à `time_skip`, avant que les pièces ne passent la nuit ; résultat appliqué après elles ; cœur doré de dix minutes, chambre froide annoncée au soir ; `dernier_reveil` pour les cartes | thermique, couchage, serveur, domaine | `src/jeu/nuit.rs` |
| couchage | Doublure et enduit d'un lit posé (`etat::COUCHAGES`, par chunk, à la tête du lit) ou d'un sac en objet (patron `realistic_survival:couchage`), sac déroulé et rangé d'un clic, point de réapparition refusé au sac, infobulles du froid supporté | bouilloire, vetements, domaine | `src/jeu/couchage.rs` |
| boussole | `garantir` et `maison` pour les cartes : magnétite et boussole marquées du présage, un seul jeu actif par joueur ; ligne d'action boussole en main, portail du Nether, demi-tour, boussole gardée à la mort et, perdue, remplacée au lever du jour (une fois par saison, `retour::perte`), magnétite du présage épargnée par les explosions ; `/survie boussole` | nuit, serveur, domaine | `src/jeu/boussole.rs` |
| renvoi | Rend au client ce que le mod vient de lui refuser (bloc posé, seau, bol) : le jeu n'envoie qu'une case qui change, l'objet des mains porte donc une marque pendant deux tics. Tout nouveau refus de pose passe par `lib.rs::entity_place`, qui l'appelle | eau, etat, serveur | `src/jeu/renvoi.rs` |
| cartes | Tirage, présage, début et fin des cartes au tic de l'Overworld, défis simples suivis chaque seconde par joueur, conjuration et récompenses, évènements dits aux modules des saisons (`ABONNES`), commandes d'essai ; état en mémoire lisible sans hôte (`active`, `force`, `faveur`…), copié dans les pièces jointes | lieux, etat, lecture, domaine | `src/jeu/cartes.rs` |
| betes | Ce que plusieurs saisons demandent à une bête : son nom ou celui d'un lot (« 3 vaches et 1 mouton »), si les cartes l'épargnent (équipée, chargée, nommée), son départ sans perdre ce qu'elle portait. Une carte ne frappe que du bétail (`elevage::est_du_betail`), jamais une espèce de la seule table (`elevage::espece` compte aussi le chat, le loup, le perroquet) : un essai relit les sources | elevage, `mod_api` | `src/jeu/betes.rs` |
| debut | Ne parler à un joueur que de ce qui le concerne : le premier message d'un monde neuf, l'avis de l'élevage à sa première bête, ses champs (semés par lui, ou à 64 blocs de sa maison) ; règles dans `domaine/debut.rs` | cartes, cultures, reserves, serveur, etat | `src/jeu/debut.rs` |
| cartes_depots | Le sel rangé chez soi pour « Les mouches » et « La moisissure » : compté de l'ouverture à la fermeture d'un coffre ou d'un tonneau, seulement quand l'un des deux défis est ouvert | cartes, lieux, voyage, domaine | `src/jeu/cartes_depots.rs` |
| cartes_hiver | Effets, parades et défis des 13 cartes de l'hiver (règles dans `domaine/cartes_hiver.rs`) : maux du corps chaque seconde, étables, meute, gibier, bûcher et colporteur à budget fixe ; donne à `serveur::tick_niveau` l'écart de l'air du grand hiver (`MeteoJour::carte`, lu par `climat::ambiante` seul) et à `ContexteMonde::caler_ciel` la longue nuit (`docs/lots/cartes-hiver.md`) | cartes, lieux, nuit, foyer, thermique, etat, domaine | `src/jeu/cartes_hiver.rs` |
| cartes_printemps | Effets et défis des cartes du printemps (`docs/lots/cartes-printemps.md`) : les effets du moment et le ciel voulu, recalculés chaque seconde au tic de l'Overworld et lus sans hôte par les cultures, la météo et le vent | cartes, serveur, cultures, gourde, reserves, `domaine/cartes_printemps.rs` | `src/jeu/cartes_printemps.rs` |
| cartes_ete | Effets et défis des cartes de l'été : relevés une fois par seconde au tic de l'Overworld (écart de l'air donné à `MeteoJour::cartes`, ciel sec, tempêtes, feux de pierre), lus ensuite sans hôte ; seconde du joueur ; accroches de `lib.rs` (feu, écorçage, clics, poses, sommeil, butin) ; pièces jointes `ETE_*` | cartes, lieux, serveur, domaine | `src/jeu/cartes_ete.rs` |
| lieux | Recherche étalée d'un biome ou d'une construction (un appel au jeu à la fois, budget par tic, une construction toutes les cinq tics, une pause plus longue après un appel de plus de 10 ms : `domaine::lieux::pause_apres` ; le journal dit l'appel le plus long de chaque tirage), distance d'un joueur à son but, reliques glissées dans le premier coffre rempli près du lieu (`container_loot_filled`), une fois pour le monde, ou une fois par joueur pour une épreuve du corps, ou dans un coffre marqué | cartes, domaine | `src/jeu/lieux.rs` |
| hud::cartes | Onglet « Cartes » du carnet : vignettes de la saison, effet et parade, défi et direction, album des 50 cartes ; textes par `ClientHost::translate`, gardés en page tant que rien ne change | cartes, langue, domaine | `src/jeu/hud/cartes.rs` |
| voyage | Tente montée et pliée au clic (deux blocs un bloc au-dessus du sol), eau sur le réchaud (`etat::RECHAUDS`), haltes et relevé de la maison à la seconde des joueurs, repas, bilan, almanach ; `sous_tente` lu par la chaleur, le vent et la nuit ; `feu_proche` pour les défis « sans feu » | foyer, reserves, cartes, lieux, etat, domaine | `src/jeu/voyage.rs` |
| hud::voyage | Onglet « Route » du carnet | voyage, langue, domaine | `src/jeu/hud/voyage.rs` |
| jour (adaptateur) | Vitesse de l'horloge de l'Overworld posée par `/time rate` toutes les 20 tics, remise à 1 à l'arrêt (ADR 0006) | etat, domaine | `src/jeu/jour.rs` |
| ciel | Soleil, lune et étoiles dessinés par le mod (`render_level_stage`, stade `AfterSky`), étoiles du jeu annulées (`render_stars`) ; images du soleil et de la lune du jeu masquées par le pack de ressources « astres » du mod, visible (`add_pack_finders`) ; rien hors de l'Overworld, dans la lave, la neige poudreuse, sous Cécité ou Obscurité | etat, client, domaine | `src/jeu/ciel.rs` |
| commandes | `/survie` : état, saison (lever et coucher compris), jour, météo, musique, chaleur, réglages | etat, domaine | `src/jeu/commandes.rs` |
| client | HUD, ciel, brouillard, couleurs, musique, valeurs du pack de shaders | etat, domaine | `src/jeu/client.rs` |
| ecran_titre | Écran titre du mod (fond animé, logo, menu, musique) à la place de la page du titre ; images et musique tirées par `outils/ecran_titre.py` | serveur (journal) | `src/jeu/ecran_titre.rs` |
| crochets | Implémente `mod_api::Hooks` et ne fait que router | jeu | `src/lib.rs` |

**Règles de dépendance** (invariants) :

1. `src/domaine/` n'importe jamais `mod_api` ni `crate::jeu`. Vérifiable par recherche du texte
   `mod_api` dans le dossier.
2. Le noyau ne lit pas d'horloge, de hasard global ni de fichier : temps, graine et texte de réglages
   lui sont passés.
3. Seul `src/jeu/etat.rs` déclare des `AttachmentType` ; les autres modules passent par ses fonctions.
4. `src/lib.rs` ne contient aucune règle de jeu : chaque hook appelle une fonction de `src/jeu/`.
5. Le client ne modifie jamais l'état gardé ; il ne fait que le lire.

**Ports et adaptateurs** :

| Port (dans le noyau) | Rôle | Adaptateurs |
|------|------|-------------|
| `abri::LecteurBlocs` | dire si un bloc laisse passer l'air et son isolation | `jeu::lecture` (monde réel) ; grille en mémoire dans les tests |
| `thermique::LecteurThermique` | donner la famille thermique, la couleur et la puissance d'un bloc | `jeu::thermique` (monde réel) ; maisons écrites à la main dans les tests |
| `climat::Environnement` (structure) | tout ce que le climat doit savoir d'une position | `jeu::lecture` ; valeurs écrites à la main dans les tests |
| `reglages::Reglages::depuis_texte` | lire les chiffres | `config_loading` du jeu ; texte fixe dans les tests |

## 6. Flux principaux

### 6.1 Une seconde de la vie d'un joueur

```mermaid
sequenceDiagram
    participant J as Horizon (serveur)
    participant C as crochets
    participant S as jeu::serveur
    participant L as jeu::lecture
    participant D as domaine
    participant E as jeu::etat
    J->>C: player_tick_post(joueur)
    C->>S: tick_joueur (1 fois sur 20)
    S->>E: lire EtatJoueur, Calendrier
    S->>L: environnement à la position, équipement
    L-->>S: Environnement, Equipement
    S->>D: climat → T_res ; corps → T_corps, effets ; hydratation, nutrition
    D-->>S: nouvel état + effets à appliquer
    S->>E: écrire EtatJoueur (synchronisé en fin de tick)
    S->>J: effets, dégâts, ticks_frozen
```

Si une lecture échoue (joueur déconnecté, chunk absent), la seconde est sautée et l'état reste celui
d'avant ; rien n'est inventé.

L'abri dépend du modèle choisi (`[habitat] modele`) :
- **thermique** (par défaut, ADR 0005) : chaque seconde, `jeu::thermique::seconde` relit une tranche de
  la zone du joueur, la recentre s'il s'est éloigné de plus de 4 blocs, avance la simulation d'un pas
  et rend l'air à sa tête ; une pièce close donne le point de départ du ressenti, et la moitié du
  rayonnement des feux proches s'y ajoute ;
- **simple** : l'abri n'est recalculé qu'une fois sur cinq ; entre deux, la dernière valeur sert.

### 6.2 Un jour du monde

```mermaid
sequenceDiagram
    participant J as Horizon (serveur)
    participant S as jeu::serveur
    participant D as domaine
    participant E as jeu::etat
    J->>S: level_tick_post (dimension principale)
    S->>J: day_time, game_time, graine
    S->>E: Calendrier.decalage_jours (toutes les 100 ticks)
    alt nouveau jour
        S->>D: saisons::date(jour) ; meteo::du_jour(graine, jour, saison)
        S->>E: garder la météo dans le contexte du monde (mémoire)
        S->>J: régler pluie et orage selon la météo
    end
    S->>J: appliquer la file des cultures qui reculent ou meurent
```

La météo n'est pas gardée : elle se recalcule à l'identique depuis la graine du monde et le jour. Seul
le décalage fixé par `/survie saison fixer` est dans la pièce jointe `Calendrier`. Le calendrier et la
météo du jour vont au client dans `EtatJoueur` (champs `jour`, `ciel`, `vent`, `vague`), ce qui couvre
aussi un joueur dans le Nether.

### 6.3 Une pousse de culture

Le jeu appelle `crop_grow_pre` à chaque tentative de pousse d'une culture vanilla. Ce hook peut refuser
la pousse, pas écrire de bloc. `jeu::cultures::pousse` refuse donc quand il fait trop froid ou trop chaud
(tirage selon `cultures::vitesse_situee`, qui lit la terre paillée, le voile et l'ombrière), et met en
file la culture qui recule d'un stade ou meurt (culture morte, qui donne de la paille ; lot D).
`level_tick_post` applique la file, si le bloc n'a pas changé entre-temps, et annonce la mort d'un
champ aux joueurs proches (une fois par champ et par jour). Une culture mûre ne tique plus : chaque
seconde, `cultures::sonder_les_mures` en sonde autour des joueurs, et la met en file si le gel ou la
chaleur la tuent. `bonemeal` refuse la poudre d'os là où la culture ne pousserait pas, et
`moisture_change` garde l'humidité de la terre paillée. Le climat de la colonne vient d'un cache
rempli autour des joueurs ; sans entrée, la plaine sert de repli.

### 6.4 Une image côté client

Les hooks de dessin n'ont qu'un hôte en lecture et ne peuvent pas lire les pièces jointes.
`client_tick_post` (hôte mutable) copie donc l'`EtatJoueur` reçu, la famille de climat et « sous terre »
dans un cache (`etat::VueClient`), que les hooks de dessin lisent. `sky_environment` atténue la pluie
dessinée et retient son niveau ; `render_level_stage` (stade `AfterSky`) dessine le soleil, la lune et
les étoiles à leur place de la saison (§6.5) ; `compute_fog_color` et `biome_colors`
teintent ; `shader_params` remplit les 8 `vec4` (gains RVB, exposition, saturation, contraste,
intensité) ; `music_layers` choisit les couches sonores ; `gui_layer_draw` dessine les jauges.

### 6.5 Le jour des saisons

Décision : [ADR 0006](docs/decisions/0006-jour-des-saisons-par-la-vitesse-de-l-horloge.md). Le jeu
pilote lumière du ciel, monstres, abeilles, fermiers, lits, fleurs-œil et grinceur par l'horloge de
l'Overworld (timelines). Le mod ne réécrit aucune timeline : il change la **vitesse** de l'horloge.

```mermaid
sequenceDiagram
    participant J as Horizon (serveur)
    participant S as jeu::jour
    participant D as domaine::jour
    participant C as client (jeu::ciel)
    J->>S: level_tick_post (Overworld), chaque seconde
    S->>D: ciel du jour (figé au lever) ; vitesse(day_time)
    D-->>S: 1 / (1 + k cos φ)
    S->>J: run_command_with_output("time rate 0.665")
    J-->>C: horloge et vitesse synchronisées
    C->>D: heure d'horloge, direction du soleil, de la lune, des étoiles
    C->>J: carrés du ciel (render_level_stage, AfterSky)
```

- **Une seule règle** du lever et du coucher : `domaine::jour::CielDuJour` (latitude 46°, déclinaison du
  soleil sinusoïdale, solstices aux cœurs de l'été et de l'hiver). Été : lever 4 h 07, coucher 19 h 53 (15 h 45 de jour),
  67° à midi ; hiver : 7 h 41, 16 h 19 (8 h 38), 21° à midi.
- **Heure solaire** (6 h au lever réel, 18 h au coucher réel) : ce que lisent `climat::de_jour`, le
  soleil, les cultures, le chauffage et la neige. **Heure d'horloge** : ce que montre `/survie`.
- **Ciel du jour figé** : `ContexteMonde::caler_ciel` le calcule au lever (date au milieu du jour,
  réglages du moment) ; il ne change pas avant le lever suivant. Le client reçoit les réglages du
  serveur (`jour_actif`, `amplitude_jour`, `jours_par_saison`, décalage) dans `EtatJoueur` et dessine
  le même jour ; la nuit, le dessin glisse vers le ciel du lendemain (`CielDuJour::dessine`).
- **Une force du soleil** : `jour::force_soleil` (sinus de la hauteur réelle) pour le ressenti, la
  chaleur des pièces et la fonte de la neige ; la moyenne de l'air d'un jour reste la normale de la
  saison en temps réel (`climat::ecarts_reels`, gardé par fil : le ciel change une fois par jour).
- **Calendrier** : `etat::calendrier()` compte le temps réel (`jour::tics_reels`) ; la nuit dormie se
  compte en secondes réelles sur le saut que `time_skip` entend (`serveur::temps_saute`, annoncé par
  `sleep_finished_time`), dans l'Overworld seulement.
- **Ciel dessiné** : le jeu met toujours le soleil au zénith à midi. Un mod n'écrit pas dans l'espace
  `minecraft`, et les atlas du jeu ne se changent pas (essayé : refusé à l'empaquetage, puis sans
  effet). Le mod déclare donc, par `add_pack_finders`, un pack de ressources rangé dans le sien
  (`assets/realistic_survival/resourcepacks/astres`, écrit par `outils/contenu.py`), visible, actif
  par défaut, en tête : il remplace les images du soleil et de la lune du jeu par des images
  transparentes. Le joueur peut le placer sous un pack à lui ; en `astres_du_mod = "auto"`, le mod
  compare alors le soleil gagnant (`ResourcesHost::resource`) au sien et ne dessine pas s'il diffère. Le mod annule les étoiles du jeu et dessine les siens (carrés unis à 100 blocs,
  testés contre la profondeur ; soleil et lune gardent un bord parallèle à l'horizon).
- **Sans bruit** : `/time rate` passe par `Commands::run_command_with_output`, dont la réponse ne revient qu'au mod : rien
  n'est annoncé aux opérateurs (vérifié en jeu une minute durant). Reposée toutes les 10 s et au-delà
  de 0,3 % d'écart ; marque `realistic_survival:horloge` dans les données du monde (ADR 0006).
- Module `jour_saisons` (coupé aussi quand les saisons le sont) : vitesse 1 au lever suivant ; au
  client, le ciel du jeu (latitude 0) dessiné par le mod, ou celui du jeu lui-même si le pack n'a
  pas été déclaré au lancement.

## 7. Données

| Entité | Stockage | Source de vérité | Copies et sens de la copie |
|--------|----------|------------------|----------------------------|
| `EtatJoueur` (T_corps, mouillure, soif et réserve, 4 jauges, acclimatation, maladie de l'eau et jour du dernier soin au lit, minuteries d'effets, dernier abri) | pièce jointe `realistic_survival:joueur` sur `Holder::Player` | serveur | copie au seul client du joueur, en fin de tick ; gardée à la mort (`copy_on_death`) sauf T_corps et soif remises à neuf |
| `Calendrier` (décalage de jours : date de départ d'un monde neuf, ou fixé par un opérateur) | pièce jointe `realistic_survival:calendrier` sur `Holder::Level` | serveur | non synchronisée ; le jour, le décalage, la météo et les réglages du jour vont au client dans `EtatJoueur` |
| `Horloge` (le mod a posé une vitesse de l'horloge dans ce monde) | pièce jointe `realistic_survival:horloge` sur `Holder::Level` de l'Overworld ; lot « jour » | serveur | non synchronisée |
| `VentJoueur` (force, cap, abri, graine des rafales) | pièce jointe `realistic_survival:vent` du joueur, envoyée à lui seul | serveur (`jeu::vent`, chaque seconde) | arrondie (cap au degré, force au centième) pour ne repartir qu'au changement ; non copiée à la mort |
| `ActiviteMusique` (génération de session, compteurs combat/jardinage/bûcheronnage, drapeaux neige/orage/ciel/feu de camp) | pièce jointe `realistic_survival:musique` du joueur, envoyée à lui seul | serveur (`jeu::musique`) | débit limité à 4 envois/s ; changement de génération resynchronise silencieusement le client ; non copiée à la mort |
| `CartesMonde` (main et lieux, progrès communs, conjurations par carte, cartes passées, bilan) | pièce jointe `realistic_survival:cartes_monde` sur `Holder::Level` de l'Overworld ; lot « cartes » | serveur (`jeu::cartes`, en mémoire) | non synchronisée ; un monde d'avant les lit vides et tire sa première main au changement de saison ; une version plus récente est gardée telle quelle, cartes éteintes |
| `CartesJoueur` (progrès et lieux visités, épreuves du corps conjurées, collection, présage déjà dit) | pièce jointe `realistic_survival:cartes_joueur` du joueur, gardée à la mort | serveur | non synchronisée |
| `PrintempsJoueur` (miel, épis du nord, piqûre de tique, pays où il a dormi), `PrintempsMonde` (places du grain ancien) | pièces jointes `realistic_survival:cartes_printemps` du joueur, gardée à la mort, et `cartes_printemps_monde` sur l'Overworld | serveur (`jeu::cartes_printemps`, en mémoire) | non synchronisées |
| `VueCartes`, `Collection` (ce que le carnet montre) | pièces jointes `realistic_survival:cartes_vue` et `cartes_collection` du joueur, envoyées à lui seul | serveur, envoyées quand elles changent | les lieux n'y sont que quand la boussole montre la maison |
| `Reperes` (chunks où il a semé, 64 au plus ; avis de l'élevage déjà dit) | pièce jointe `realistic_survival:reperes` du joueur, gardée à la mort | serveur (`jeu::debut`) | non synchronisée |
| `Route` (maison choisie ou aucune, haltes, relevé de la maison, effets des repas, bilan, almanach dit) | pièce jointe `realistic_survival:route` du joueur, gardée à la mort, envoyée à lui seul | serveur (`jeu::voyage`, en mémoire), envoyée quand elle change | une version plus récente est gardée telle quelle |
| `Popotes` (bouteille ou gourde sur un réchaud, secondes de feu) | pièce jointe `realistic_survival:rechauds` sur `Holder::Level`, 256 au plus | serveur | non synchronisée ; l'état visible est celui du bloc |
| `CorpsHiver`, `MondeHiver`, `BeteHiver` (cartes de l'hiver) | pièces jointes `realistic_survival:hiver_joueur` (joueur, gardée à la mort), `hiver_monde` (Overworld), `hiver_bete` (entité) | serveur (`jeu::cartes_hiver`) | non synchronisées ; le voile de la neige aveugle va au client du joueur, à lui seul, par `hiver_voile` |
| Relique d'un défi | objet du mod, `minecraft:custom_data` clé `realistic_survival:relique` (saison absolue où elle sert) | serveur | voyage avec l'objet ; une relique d'une autre année ne vaut plus |
| Météo du jour et du lendemain | mémoire du serveur (`etat::ContexteMonde`) | graine du monde et jour | recalculée à l'identique à chaque démarrage |
| `Plats` (plats de la sortie d'un four : sorte, nombre, reste à cuire, état, dernier regard) | pièce jointe `realistic_survival:plats` sur `Holder::BlockEntity` | serveur | non synchronisée |
| `EtatBete` (stress, dernier passage, nourrie jusqu'à, causes, jour du dernier avertissement, dernière traite ou ponte ; version 2, la 1 se relit) | pièce jointe `realistic_survival:bete` sur `Holder::Entity` | serveur | non synchronisée |
| Bête d'élevage | étiquette d'entité `realistic_survival.elevage` (née d'un couple, nourrie à la main ou au râtelier) ; lot E | serveur | voyage avec la bête |
| Premier jour du stress des bêtes (grâce de 3 jours) | pièce jointe `realistic_survival:elevage` sur `Holder::Level` de l'Overworld ; lot E | serveur | non synchronisée |
| Début de la privation de ciel des cultures | pièce jointe `realistic_survival:cultures` sur `Holder::Chunk` (table position → game_time) | serveur | non synchronisée |
| Climat des colonnes, blocs lus | caches en mémoire (`lecture`, `serveur`), vidés au-delà d'une taille fixe | monde | jamais sauvegardés |
| Zone thermique d'un joueur (blocs, températures, pièces) | mémoire du serveur (`jeu::thermique`), une par joueur connecté | monde (blocs) et simulation (températures) | jamais sauvegardée ; recalculée à l'équilibre à la connexion, oubliée à la déconnexion |
| Provenance de l'eau d'une bouteille | composant `minecraft:custom_data` de l'objet (clé `realistic_survival:eau`) et deux lignes de description | serveur, au remplissage ou à l'ébullition | voyage avec l'objet ; non signée (revue eau, C8) |
| Remplissage attendu, soins coupés | mémoire du serveur (`jeu::eau`, `jeu::serveur`), une entrée par joueur | serveur | jamais sauvegardés ; oubliés à la déconnexion |
| Âge d'un aliment | `minecraft:custom_data`, clé `realistic_survival:frais` (`age` en jours, `vu` : tic du calendrier du dernier passage, `t` : température à la fermeture d'un conteneur, `gel` : heures cumulées sous 0 °C en conteneur ; `lot` : jour de marque, `br` : signature des régimes de conservation traversés, `av`, `tav` et `vav` : branche, température et date d'un conteneur quitté dans la minute, `cont` : en conteneur à la dernière passe, qui décident de l'empilement) ; lot E | serveur, à chaque regard (inventaire, ramasse, conteneur ouvert ou fermé) | voyage avec l'objet ; non signé |
| Tonneaux, séchoirs, râteliers garnis, litières | pièce jointe `realistic_survival:reserves` sur `Holder::Level`, version 2 (64 réserves garnies et 256 litières par chunk ; lecture bornée à 16 384 entrées, le reste et les entrées de la version 1 gardés tels quels ; une version plus récente gardée entière et figée) ; lot E | serveur | non synchronisée |
| Couchages posés (sorte, doublure, enduit) | pièce jointe `realistic_survival:couchages` sur `Holder::Chunk`, 128 au plus, à la position de la tête du lit | serveur | non synchronisée ; les couches d'un sac rangé vont dans `minecraft:custom_data` |
| Retour d'un joueur (suivi, magnétite connue, numéros des objets du présage, boussole gardée à la mort, portail, derniers jours vus) | pièce jointe `realistic_survival:retour` sur `Holder::Player`, gardée à la mort | serveur | non synchronisée |
| Magnétites du présage posées | pièce jointe `realistic_survival:magnetites` sur `Holder::Level` de chaque dimension | serveur | non synchronisée ; la marque de l'objet est dans `minecraft:custom_data` |
| Dernier réveil d'un joueur | mémoire du serveur (`jeu::nuit`) | serveur | jamais sauvegardé ; oublié à la déconnexion |
| Vitesse de l'horloge du jeu | état de l'horloge de l'Overworld (sauvegarde du jeu), posée par le mod (`/time rate`) | domaine (`jour::CielDuJour::vitesse`) | envoyée aux clients par le jeu ; remise à 1 à l'arrêt du serveur |
| Réglages | `config/realistic_survival.toml` | fichier de l'opérateur | lu au démarrage et à chaque modification ; le client lit sa propre copie pour l'ambiance |

Le format de chaque pièce jointe porte un numéro de version (`v`) ; un format inconnu redonne la valeur
par défaut plutôt que de casser la sauvegarde. Les sauvegardes du monde se font par le jeu.

## 8. Déploiement et exploitation

Le mod tourne dans le processus du jeu, chez le joueur (solo) ou sur le serveur et chez chaque client.

- **Livrer** : copier les sources (sans `target/`) dans `horizon-native-mods/realistic_survival/` du
  dossier de l'instance, puis `horizon-launcher native-build --instance horizon --trust-native-code`
  **sans dossier**. Le lanceur compile alors tous les mods natifs de l'instance (Farmer's Delight et les
  autres) avec celui-ci et sélectionne une version `native-a397cae-…`. Construire le seul dossier du mod
  produirait une version sans les autres mods natifs (R11).
- **Vérifier avant** : `cargo test` (règles), `cargo horizon-mod check` (manifeste, API).
- **Relancer** : relancer le jeu ; les réglages se relisent seuls à la modification du fichier.
- **Sauvegarder** : l'état est dans la sauvegarde du monde. Un monde ouvert sans le mod garde les
  entrées du mod sans les lire (comportement d'Horizon) ; le lanceur refuse une build qui laisserait
  le mod de côté sans proposer de copie des mondes.
- **Tester en jeu, mod seul** (règle de Kolann du 13/12/2026). Les essais se font **sans autre mod**,
  dans l'instance `essai-realistic-survival` (Horizon `nightly-2026-12-28-a397cae`, monde `essai-seul`),
  jamais dans l'instance principale.
  - `outils\essai-seul.ps1` empaquette le mod, ne laisse que lui dans l'instance et la construit.
  - Par `horizon-launcher mcp` : `play {instance: "essai-realistic-survival", offscreen: true}`, puis
    `game_open {world: "essai-seul"}`, puis les outils `game_*` (commandes, captures, état).
  - Journal : `%APPDATA%\horizon\instances\essai-realistic-survival\logs\latest.log` ; l'outil
    `game_logs` a rendu celui de l'instance principale.

## 9. Concepts transverses

- **Erreurs** : une erreur de l'API (`AttachmentError`, joueur absent) fait sauter le calcul de ce tick
  et s'écrit une fois dans le journal ; elle ne panique jamais (une panique dans un hook natif tue le jeu).
- **Journalisation** : sortie d'erreur du processus (`serveur::journal`), avec le préfixe
  `[realistic_survival]`, seulement pour les erreurs, les réglages refusés et les changements de jour.
  **À changer** (ADR 0004) : ces lignes n'arrivent pas dans `logs/latest.log`.
  Le diagnostic du bouleau écrit toujours au journal du mod ; son fichier séparé
  `<instance>/logs/realistic_survival-bouleau.txt` reste éteint chez le joueur et ne s'active qu'en
  essai via `REALISTIC_SURVIVAL_JOURNAL_BOULEAU` (`1`, `true` ou `oui`), remis à zéro au démarrage
  et plafonné à 64 Kio.
- **Observabilité** (direction du projet, ADR 0004 et `vault/11 - Direction - observabilité et boucle
  d'amélioration.md`). Le mod se laisse observer par trois canaux :
  - le journal du jeu, avec une ligne JSON par décision dans les thèmes activés ;
  - des commandes `/survie debug …` réservées aux opérateurs ;
  - le MCP du lanceur.

  Le lancement debug est coupé par défaut et s'active par thème, par la configuration ou par une
  commande. Son débit est plafonné. Il sert la boucle observer, analyser, proposer, valider par
  Kolann, corriger, mesurer de nouveau.
  **Pas encore codé.**
- **Sécurité** : `/survie` ne lit que l'état ; les sous-commandes qui changent la saison ou l'état
  exigent le niveau d'opérateur 2. Aucun fichier écrit hors de `config/` en partie normale (seul le
  diagnostic d'essai du bouleau peut écrire un fichier plafonné dans `<instance>/logs/` sur variable
  d'environnement explicite, sans suivre les liens symboliques). Aucune donnée réseau autre que les
  pièces jointes synchronisées du jeu.
- **Configuration** : un seul fichier `realistic_survival.toml`, de type `Common`. Une clé absente prend
  sa valeur par défaut, une valeur illisible aussi, avec une ligne de journal.
- **Tests** : tests unitaires dans chaque module du noyau (`cargo test`) ; les exemples chiffrés du
  document de conception servent de référence (forêt française au fil des mois, -21 °C ressentis à
  -10 °C et 40 km/h…).
  Essai en jeu par le MCP du lanceur.

## 10. Décisions

| # | Décision | État | Date |
|---|----------|------|------|
| [0001](docs/decisions/0001-noyau-pur-et-adaptateurs.md) | Séparer les règles pures des adaptateurs Horizon | acceptée | 2026-12-13 |
| [0002](docs/decisions/0002-etat-en-pieces-jointes-synchronisees.md) | Garder l'état dans des pièces jointes synchronisées, calculées par le serveur | acceptée | 2026-12-13 |
| [0003](docs/decisions/0003-pack-de-shaders-seul.md) | Le pack de shaders du mod marche seul | acceptée (Kolann) | 2026-12-12 |
| [0004](docs/decisions/0004-observabilite-et-debug.md) | Le mod se laisse observer (journal, commandes debug, MCP) pour une boucle d'amélioration | acceptée (Kolann), à coder | 2026-12-13 |
| [0005](docs/decisions/0005-simulation-thermique-des-blocs.md) | Simuler la chaleur bloc par bloc autour du joueur ; l'ancien calcul reste en réglage | acceptée (Kolann) | 2026-12-13 |
| [0006](docs/decisions/0006-jour-des-saisons-par-la-vitesse-de-l-horloge.md) | Le jour des saisons par la vitesse de l'horloge du jeu (`/time rate`), le ciel dessiné par le mod | proposée (Claude) | 2026-12-16 |

Les décisions de jeu de Kolann sont au §15 du document de conception.

## 11. Qualité, risques et dette

**Scénarios de qualité** :

- Un joueur nu, sec, dans une plaine enneigée la nuit (≈ -11 °C ressentis) passe de 37 °C à moins de
  35 °C en 3 à 6 minutes de jeu, jamais en moins d'une minute (test `corps`).
- Avec 10 joueurs et 200 animaux, le mod coûte moins de 0,5 ms par tick serveur (cible, non mesurée).
- Simulation thermique, mesurée le 13/12/2026 :
  - hors jeu, en mode optimisé : mise à l'équilibre d'une zone en 20 ms, un pas en 0,14 ms, un
    recentrage de 5 blocs en 1,4 ms ;
  - en jeu, un joueur, instance d'essai : lecture complète en 15,6 ms, une seconde de calcul entre
    0,2 et 0,4 ms, soit 0,02 ms par tick.
- Un réglage changé dans le fichier agit au plus tard 2 s après l'enregistrement.

**Risques et dette** :

| # | Risque ou dette | Conséquence | Parade ou suite |
|---|-----------------|-------------|-----------------|
| R1 | Essais en jeu limités aux commandes, aux effets et au HUD (MCP du lanceur, 13/12/2026) | cultures, bêtes, abri et soif n'ont pas été éprouvés en partie réelle | partie d'essai longue avant publication |
| R2 | Pièces jointes sur les animaux non éprouvées | stress perdu au déchargement | vérifier en jeu ; repli : stress recalculé, non gardé |
| R3 | Coût de `entity_tick_post` sur de grands élevages | ticks lents | échantillonnage (une bête traitée toutes les 200 ticks) ; mesure à faire |
| R4 | Nouveaux objets et blocs (gourde, cheminée, fourrure…) demandent textures, modèles, recettes | une partie du catalogue §11 n'est pas encore dans le mod | contenu ajouté par lots ; la V1 de code s'appuie d'abord sur les objets vanilla |
| R5 | Sons à générer (crédits ElevenLabs) | les couches sonores pointent sur des sons vanilla en attendant | génération sur la demande de Kolann |
| R6 | La lumière des blocs suivait-elle l'heure apparente de `sky_environment` ? | jour visuel et lumière en désaccord | levé au lot « jour » : l'horloge du jeu elle-même suit le vrai jour (ADR 0006) |
| R22 | Ciel dessiné par le mod en carrés unis ; un pack de shaders qui dessine lui-même le ciel garde son soleil placé par l'horloge du jeu (au zénith à midi, lever plein est) ; Horizon ne dit pas si un pack de shaders est actif (`shader_params` est appelé même sans pack) ; la lueur du couchant reste celle du jeu, à l'est et à l'ouest | soleil du pack de shaders en double ; lueur du couchant décalée du soleil du mod | `astres_du_mod = auto` lit le pack choisi dans `horizon-graphics.txt` et ne dessine pas (message unique) ; pack « astres » visible, à placer par le joueur ; limites écrites au cahier §7.4 a |
| R23 | Le mod tient `/time rate` : la vitesse posée par un opérateur ou un autre mod est reposée au plus tard 10 s après ; un arrêt brutal du jeu laisse la dernière vitesse dans la sauvegarde | une horloge qui ne va pas à 1 si l'on ouvre le monde sans le mod ; deux mods qui se disputent l'horloge | `server_stopping` remet 1 si la marque du monde existe ; sinon `/time rate 1` (cahier §7.4 a) ; un tiers est mesuré, écrit au journal et dit par `/survie jour` |
| R7 | Fraîcheur calculée au regard seulement | approximation du lieu de stockage | accepté (décision de conception) |
| R8 | L'API ne dit pas si un bloc est plein : l'abri juge sur le nom du bloc (`lecture::laisse_passer_l_air`) | un bloc moddé mal classé ouvre ou ferme une pièce à tort | liste à compléter ; demander à Horizon une lecture « bloc plein » |
| R9 | `crop_grow_pre` ne peut pas écrire un bloc ; il ne voit une culture que quand elle tente de pousser | gel ou recul appliqué un tic plus tard, et seulement à une tentative de pousse | file appliquée au tic du niveau ; le bonus de biome passe par `TriState::True` |
| R10 | Le minage est compté au bloc cassé (`player_destroyed_block`), pas au geste | creuser sans rien casser ne compte pas | accepté |
| R11 | Une construction native compile tous les mods natifs de l'instance : construire le seul dossier du mod retire les autres | mods dépendants refusés au lancement | installer les sources dans `horizon-native-mods/realistic_survival/` et construire sans dossier (§8) |
| R12 | Étable détectée seulement si une zone de joueur la simule ; litière lue sous la bête (lot E) | une étable loin des joueurs compte comme dehors ; la litière y exige un toit au-dessus de la bête | réutiliser `abri::detecter` autour des bêtes, échantillonné par zone |
| R14 | `entity_tick_post` n'est dit qu'aux mods qui répondent oui à `entity_tick_listened` : jusqu'au lot E, le stress des bêtes ne tournait pas en jeu | corrigé au lot E (15/12/2026) | vérifier qu'un nouveau hook n'a pas, lui aussi, sa porte d'entrée (`*_listened`) |
| R15 | Hooks du lot E après revue : `entity_interact` (état d'une bête, nourriture à la main), `mob_spawn_placement_check` (apparition naturelle refusée hors de la plage de survie ; hôte en lecture seule), `entity_place` (litière), `item_picked_up`, `player_logged_in`, `player_container_close` (fraîcheur). Le refus d'apparition n'a pas été vu en jeu (aucune bête tentée hors de sa plage pendant l'essai) | règle couverte par les tests seulement | `survie elevage` compte les apparitions permises et refusées ; à regarder en partie réelle |
| R13 | Le climat des cultures vient d'un cache en mémoire, relevé autour des joueurs (3 × 3 chunks) | après un redémarrage, ou loin de tout joueur, une culture pousse comme en vanilla | accepté : une culture loin de tout joueur ne reçoit presque pas de tic aléatoire |
| R14 | `JOUEUR` partait à tous les clients qui voient le joueur, comme `ROUTE` (maison et haltes) au lot « cartes » : un client modifié lisait sa température, sa soif et l'emplacement de sa base | corrigé au lot « cartes » (27/12/2026) : toutes les pièces d'un joueur envoyées au client sont des `OwnerAttachmentType` (`etat::Piece`), et un état gardé par une version d'avant le devient à la première lecture | vérifier à deux joueurs que chacun lit toujours les siennes ; un opérateur les lit encore par `/data get entity` |
| R15 | Régénération coupée par la soif et la maladie (hook `living_heal`), pas encore par le froid ni la nutrition (§5.3) ; le hook ne dit pas la cause d'un soin, le mod coupe les soins d'un point au plus hors effet Régénération | un soin d'un autre mod d'un point est coupé aussi | brancher le froid et la nutrition ; demander à Horizon la cause dans `living_heal` |
| R20 | Le remplissage d'une bouteille n'a pas d'événement : le mod vise l'eau lui-même (pas de lancer de rayon dans l'API) et marque la bouteille au tick suivant | une visée qui diffère de celle du jeu laisse la bouteille « d'origine inconnue » (comptée comme de l'eau de lac) | accepté ; demander à Horizon un événement de remplissage |
| R21 | Maladie : nourriture à moitié en gastro, effet nommé « Dysenterie », boire à la main pas encore faits (§9.4) | le joueur voit Faim et Faiblesse sans le nom de la maladie dans l'inventaire | HUD et `/survie` disent le stade ; lot suivant |
| R17 | Simulation thermique : pas d'événement « bloc posé » dans l'API ; le bloc cassé et le clic droit font relire leurs tranches dans les 3 s | un bloc changé par commande, piston ou explosion compte jusqu'à 25 s plus tard | accepté, dit au joueur par `/survie chaleur` |
| R19 | Sources de chaleur et classement des blocs écrits deux fois (`lecture::source` / `thermique::bloc_du_nom`, `abri::isolation_bloc` / `thermique::famille_du_nom`) | les deux modèles divergent sur un bloc | sources : une seule table depuis le lot C (`lecture::source` lit `thermique::bloc_du_nom`) ; reste le classement des parois (revue F7) |
| R18 | Simulation thermique : valeurs des familles et des puissances réglées sur des maisons de référence, pas sur des parties | maisons trop chaudes ou trop froides en partie réelle | `/survie chaleur`, essais en jeu, test `tableau_des_maisons` |
| R16 | Pas de type de dégâts du mod : chaleur en `generic`, soif en `dry_out`, froid en `freeze` | message de mort approximatif pour le coup de chaleur | déclarer des types de dégâts quand le contenu du mod en aura |
| R22 | Vent : la poussée est décidée par le client seul (`set_local_player_velocity`) | un client sans le mod, ou modifié, n'est pas poussé ; le serveur ne l'impose pas | accepté : aucun gain (la poussée reste sous la marche), au plus 0,12 bloc par tic |

## 12. Glossaire

| Terme | Sens |
|-------|------|
| `T_amb` | température ambiante d'une position, celle du thermomètre (`climat::ambiante`) |
| `T_res` | température ressentie par le joueur (`climat::ressentie`) |
| `T_corps` | température corporelle, 37 °C de référence (`EtatJoueur::t_corps`) |
| Mouillure | 0 à 1, vêtements trempés (`EtatJoueur::mouillure`) |
| Acclimatation | -1 (froid) à +1 (chaud), décale le confort de ±4 °C |
| Abri | pièce fermée : volume d'air clos de la zone thermique (`thermique::Air::piece`), ou trouvé par remplissage d'air avec le modèle simple (`abri::Abri`) |
| Zone thermique | les 25 × 19 × 25 blocs suivis autour d'un joueur (`thermique::Zone`) |
| Famille thermique | classe de bloc qui fixe résistance, capacité et absorption (`thermique::Famille`) |
| Famille de climat | tempérée, froide, aride, tropicale, océan, Nether, End (`saisons::Famille`) |
| Provenance | d'où vient l'eau d'une bouteille : souterraine, rivière, lac, marais, mer, bouillie, inconnue (`maladie::Provenance`) |
| Gravité | 0 à 100, avancement de la dysenterie ; fixe le stade (`maladie::Maladie`) |
| Pièce jointe | donnée du mod gardée sur un joueur, une entité, un chunk ou un niveau (`AttachmentType`) |
| Noyau | `src/domaine/`, les règles sans dépendance au jeu |
| Adaptateur | `src/jeu/`, le code qui parle à Horizon |

---

**À confirmer** :

- R2 : les pièces jointes sur `Holder::Entity` se gardent-elles pour les animaux déchargés puis rechargés ?
- Comment un mod natif livre son pack `native-<id>` (emplacement des fichiers WGSL dans le paquet) : à lire dans `docs/api/shaders.md` avant de livrer le pack.

**Hypothèses prises** : public solo ou serveur où chaque client a le mod ; aucune dépendance Cargo
(lecture TOML écrite à la main, sous-ensemble `clé = valeur` et sections) ; la météo du mod pilote la
pluie vanilla de la dimension principale seulement.
