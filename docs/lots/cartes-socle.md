# Lot « cartes », le socle

Le tirage, le présage, les lieux, les défis simples, le carnet et les commandes d'essai du système de cartes
(`regles.md`, `hiver.md`). Aucun effet de carte n'est codé ici : chaque saison les branche.

## Ce qui est fait

- **`domaine/cartes.rs`** : les 50 cartes et leurs 68 défis en données ; tirage par graine (monde, saison) ; fléau une
  saison sur trois, un par an, aucun effet de fléau avant le 28e jour du monde ; première saison : une faveur seule ; rangs
  I à III, puis « maîtresse » ; faveur doublée ; collection ; bilan de l'année.
- **`domaine/lieux.rs`** : distances par saison, ordre de balayage, direction, demi-journées de marche.
- **`jeu/cartes.rs`** : les fonctions du contrat, le calendrier, les messages, le suivi des défis simples, les récompenses.
- **`jeu/lieux.rs`** : recherches étalées (une à la fois, un budget par tic), reliques dans les coffres, coffre marqué.
- **`jeu/hud/cartes.rs`** : l'onglet « Cartes » du carnet et l'album.
- **`jeu/etat.rs`** : quatre pièces jointes (monde, joueur, vue du client, collection).
- **Objets** : la carte gagnée (`season_card`, une image par carte) et 17 reliques, dessinées par `outils/cartes_dessins.py`.
- **Textes** : le français de `cartes.json`, l'anglais de `outils/cartes_en.py`.
- **Réglages** : `[modules] cartes`, `[cartes] epreuves`, `fleaux`, `retour_garanti`, `distance_max`.
- **Commandes** : `/survie cartes`, et pour les opérateurs `tirer`, `poser`, `commencer`, `conjurer`, `lieu`.

## Brancher une carte

Exemple complet : la toux des étables, dans `src/jeu/cartes_hiver.rs`.

```rust
use crate::domaine::cartes::{Evenement, Voie};
use crate::jeu::cartes;

/// L'effet : lu là où la règle s'applique (ici, le stress d'une bête). Lisible de partout, sans hôte.
pub fn stress_de_la_toux(malade: bool) -> f32 {
    if malade && cartes::active("toux") { 6.0 * cartes::force("toux") } else { 0.0 }
}

/// Le geste du défi : un soufre brûlé dans le foyer d'une étable.
pub fn soufre_brule(h: &mut dyn ServerHost, joueur: PlayerRef) {
    cartes::avancer(h, joueur, "toux", Voie::A, 1); // conjure tout seul au bout, à l'objectif du rang
}

/// Le début, la fin, la conjuration.
pub fn evenement(h: &mut dyn ServerHost, e: &Evenement) {
    match e {
        Evenement::Conjuree { id, .. } | Evenement::Finie { id, .. } if id == "toux" => guerir_les_betes(h),
        _ => {}
    }
}
```

Puis une ligne dans `jeu/cartes.rs` : `const ABONNES: … = &[crate::jeu::cartes_hiver::evenement];`.

- **Épreuve du corps** : `active_pour(uuid, id)`, pas `active` ; chaque joueur la conjure pour soi.
- **Faveur** : `faveur("boissec")` rend `None` (pas en cours), `Some(false)` ou `Some(true)` (doublée).
- **Client** : `active_client(id)`, à jour deux fois par seconde.
- **Lieu** : `lieux::pres_du_lieu(h, joueur, id, voie)` rend 0 quand le joueur y est, sinon la distance.
- **Changer un défi** : sa ligne de `CARTES` (`domaine/cartes.rs`). Une voie notée `Rapporter` se gagne au retour chez soi.
  Quand la saison code le geste final (garnir la réserve, semer), passer la voie en `Action` et appeler `avancer`.
- **Module nécessaire** : si l'effet, la parade ou une voie dépend d'un module, l'ajouter à `BESOINS` ; la carte ne se tire
  pas quand il est coupé.
- **Autre relique** : `lieux::relique("realistic_survival:…", id, voie)` à `Evenement::Exposee`. Elle n'est pas gardée
  dans la sauvegarde : la redemander au démarrage du monde, ou la mettre dans la table.
- Une étape longue (une nuit, trois minutes de feu) : compter dans le module de la saison, puis `avancer` d'une unité.

### Qui mène quel défi

| Sorte | Mené par | Cartes |
|---|---|---|
| `Rapporter` | le socle | crue B, canicule B, tempetes B, nuit B, engelures B, scorbut A |
| `Prendre` | le socle | tiques A, pillards A, neigeaveugle A |
| `Utiliser` (clic droit) | le socle | rouille A et B, crue A, tiques B, reves A, brume A |
| `Vaincre` | le socle | neigeaveugle B ; chaque vagabond vaincu au bon endroit laisse la relique de la voie |
| `Etre` | le socle | aucune pour l'instant |
| `Action` | la saison | toutes les autres : sans leur code, ces voies ne se gagnent que par la commande |

Cartes dont **aucune** voie n'avance sans code de saison : `foins`, `troubles`, `gelees`, `ruches`, `meteores`, `vents`,
`insolation`, `marais`, `bois`, `rhumatismes`, `rats`, `gel`, `grippe`, `toux`, `disette`, `loups`.

## Mes choix

- **Rang au niveau du monde.** Le contrat ne donne pas de joueur à `force(id)` : le rang suit les conjurations du monde.
  Une épreuve du corps compte à la première conjuration de la saison. Le rang d'une carte en jeu ne bouge pas en cours de
  saison. La collection garde aussi le compte de chaque joueur.
- **Faveur doublée** : une épreuve du corps compte dès qu'un joueur l'a conjurée.
- **Fléau** : chaque saison a sa chance sur trois tant que l'année n'en a pas eu. Les saisons du début d'année en voient donc
  plus que l'hiver.
- **Le tirage se fait sept jours avant la saison**, en silence, pour laisser le temps aux recherches ; la main se dit à
  trois jours, ou à sept avec un fléau.
- **Saison plus courte que 28 jours** : présages et huitième jour se rapprochent en proportion ; plus longue, rien ne change.
- **Biome ou construction du bon genre** : n'importe lequel fait l'affaire, pas seulement celui du carnet. La relique, elle,
  ne sort que près du lieu du carnet (160 blocs).
- **« Au plus proche »** est tenu à une maille près : 512 blocs pour un biome, 800 pour une construction.
- **Reliques datées** : une relique d'une autre année ne sert plus. Celle donnée par `/give` n'a pas de date et compte.
- **« La grande crue », voie A** : le lieu montré est une épave, dont un coffre garde un cœur de la mer ; celui d'un trésor
  enfoui compte aussi.
- **« Les mauvais rêves », voie A** : deux lieux, l'épave puis le temple ; le carnet passe au second une fois la relique
  sortie.
- **Un fléau vaincu** laisse une relique qui ne sert plus à aucun défi, à exposer.
- **« Le bon cap »** : le socle affiche déjà la distance exacte quand la faveur court. Sa forme doublée reste à coder.
- **Messages au « vous »**, comme le reste du mod.

## À brancher à l'assemblage

Dans `jeu/cartes.rs`, deux fonctions signalées « À BRANCHER » :

- `retour(h, joueur, donner)` rend `true` pour l'instant ; elle doit appeler `boussole::garantir`. `donner` n'est vrai qu'une
  fois, au présage. Elle est relue chaque seconde pour chaque joueur avec `donner = false` : `garantir` doit alors
  rester légère.
- `maison(h, joueur)` rend le lit, sinon le point de départ du monde ; la magnétite reliée doit passer avant.

`domaine::lieux::direction` et `distance` reprennent celles de `domaine::retour`. `demi_journees` et `jours_de_marche` restent
deux règles proches.

## Ce qui manque

- Les effets des 50 cartes et les défis `Action`.
- Le compte des bêtes perdues du bilan : `cartes::bete_perdue()` existe, personne ne l'appelle encore.
- La recherche part de la maison d'un seul joueur, le premier dans l'ordre des UUID. À plusieurs maisons éloignées, les
  distances ne sont justes que pour lui.
- Le Nether n'est pas vérifié : une voie du Nether compte toujours comme possible.
- Une relique perdue (lave, coffre détruit) n'est pas remplacée ; l'autre voie reste ouverte.
- `ember_pot`, `sky_iron`, `bitter_bark`, `bitter_brew` sont déclarés, mais rien ne les donne encore en
  jeu, sauf les deux qui servent de relique de fléau (`ember_pot`, `sky_iron`).

## À essayer en jeu

Rien de ce lot n'a tourné en jeu. Les points marqués ★ reposent sur l'interface sans preuve : à voir d'abord.

| Essai | Résultat attendu |
|---|---|
| Ouvrir un monde de l'alpha.4, puis `/survie cartes` | « Aucune carte en jeu », aucune erreur au journal, réserves et soif intactes |
| Créer un monde neuf, attendre 10 s | « Les cartes de la saison sont tirées », une seule carte, une faveur |
| `/survie cartes poser grippe gel boissec` | ★ dans la minute : l'annonce et trois lignes ; au journal « cartes : main de la saison … » |
| `/survie cartes` ensuite | les lieux avec x, z et distance, entre 400 et 1 600 blocs (plus selon la saison en cours, voir `regles.md`) |
| `/locate biome minecraft:ice_caves` et `/locate biome minecraft:dark_forest` | ★ les mêmes lieux, ou à une maille près |
| `/survie cartes lieu` avec `rouille`, `scorbut`, `reves`, `bois`, `nuit`, `vents`, `crue`, `pillards` | ★ chaque construction est trouvée, ou « rien à portée » ; jamais une erreur |
| Pendant ces recherches, l'écran F3 | ★ pas d'à-coup au-delà de 50 ms par tic (les villages et les mines sont les plus lents) |
| Carnet, onglet Cartes | ★ cinq onglets, trois vignettes nettes, clic sur chacune, « Défi », « Album », molette sur le texte |
| Clic sur la vignette déjà choisie | l'image en grand |
| Le jeu en anglais | tout l'onglet en anglais, aucune clé brute |
| `/survie cartes commencer` | « La grippe commence », faveur annoncée ; `/survie cartes` dit « en cours » |
| `/survie cartes conjurer gel` | ★ la carte dans l'inventaire (image du grand hiver, tranche dorée, nom, sans reflet) et le pot à braise ; « Le bois sec » doublé |
| Poser la carte dans un cadre | ★ l'image se lit |
| `poser neigeaveugle`, aller à l'igloo du carnet, ouvrir son coffre | ★ les lunettes d'os dedans ; la carte se conjure dans la seconde |
| Le même, sur un igloo sans cave ou au coffre déjà vidé | ★ message, coffre marqué posé à moins de 6 blocs, lunettes dedans |
| `poser bois`, descendre dans la mine | ★ la souche dans le premier wagonnet ou un coffre marqué, jamais posé en surface |
| `poser scorbut`, tonneau en main, revenir à moins de 32 blocs du lit | la carte se conjure ; à 40 blocs, non |
| `poser brume`, `/give` de `captain_lantern`, clic droit loin puis près du lit | « Cela ne sert que chez vous », puis conjurée |
| `poser neigeaveugle`, vaincre un vagabond en plaine enneigée | ★ la voie B avance et son bandeau tombe |
| `/survie saison fixer 78`, puis 82, puis 85 (monde âgé de plus de 28 jours, sans fléau tiré) | au 78, la main de l'automne sauté se tire et s'annonce (rattrapage) ; au 82, le présage d'hiver (dès le 78 avec un fléau) ; au 85, le début |
| Mourir, changer de dimension, quitter et revenir | la main, les progrès et l'album restent ; le présage ne se redit pas |
| `[modules] cartes = false`, enregistrer | l'onglet disparaît, `/survie cartes` dit « coupées » ; remis à `true`, la main revient |
| Deux joueurs, `conjurer toux` par l'un | les deux l'apprennent, seul le vainqueur reçoit la carte |

Raccourci : `/tp` jusqu'aux x et z donnés par `/survie cartes`.
