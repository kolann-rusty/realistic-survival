# Contrat de code du lot « cartes »

Lire d'abord `ARCHITECTURE.md`, puis `regles.md`, `hiver.md`, `animaux.md` et `cartes.json` de ce dossier : ils font
foi pour les règles et les valeurs. Quand un texte est flou, trancher au plus simple et l'écrire dans le compte rendu.

## Qui écrit quoi

| Partie | Fichiers propres |
|---|---|
| Retour, nuit, couchage | `domaine/nuit.rs`, `domaine/couchage.rs`, `domaine/retour.rs`, `jeu/nuit.rs`, `jeu/couchage.rs`, `jeu/boussole.rs` |
| Animaux | `domaine/{elevage,nutrition,vetements,reserves}.rs`, `jeu/{produits,vetements,reserves}.rs`, `jeu/fumier.rs`, `domaine/fumier.rs` |
| Socle des cartes | `domaine/cartes.rs`, `domaine/lieux.rs`, `jeu/cartes.rs`, `jeu/lieux.rs`, `jeu/hud/cartes.rs` |
| Cartes d'une saison (vague 2) | `domaine/cartes_<saison>.rs`, `jeu/cartes_<saison>.rs` |

Les fichiers communs (`lib.rs`, `etat.rs`, `reglages.rs`, `serveur.rs`, `contenu.rs`, `outils/contenu.py`, langues) se
modifient le moins possible : une ligne d'appel vers son propre module, groupée sous un commentaire de lot. Les fichiers
JSON générés ne s'écrivent jamais à la main : on change `outils/contenu.py` et on le relance.

## Fonctions partagées

`jeu/boussole.rs` (retour) :

```rust
/// Ce qui manque au joueur pour rentrer ; donne magnétite et boussole si `donner`.
pub fn garantir(h: &mut dyn ServerHost, joueur: PlayerRef, donner: bool) -> Retour; // Pret | Donne | AFaire
/// La position de la magnétite reliée du joueur, dans la Surface.
pub fn maison(h: &dyn ServerHost, joueur: PlayerRef) -> Option<[i32; 3]>;
```

`domaine/retour.rs` : `cap(de: [i32; 3], vers: [i32; 3]) -> Cap` (huit directions) et
`jours_de_marche(blocs: f32, minutes_de_jour: f32) -> f32`.

`jeu/nuit.rs` : `dernier_reveil(uuid) -> Option<Reveil>` (température du corps, de la chambre, couchage, lieu, date).

`jeu/cartes.rs` (socle), lisible sans verrou long, serveur sauf mention :

```rust
pub fn active(id: &str) -> bool;                       // l'effet du monde est en cours (jour atteint, pas conjuré)
pub fn active_pour(uuid: u128, id: &str) -> bool;      // idem, et ce joueur ne l'a pas conjuré
pub fn force(id: &str) -> f32;                         // 1, 1.5 ou 2 selon le rang
pub fn faveur(id: &str) -> Option<bool>;               // Some(doublée) si la faveur est en cours
pub fn avancer(h, joueur, id, voie: Voie, n: u32);     // progrès d'un défi ; conjure au bout
pub fn conjurer(h, joueur: Option<PlayerRef>, id);     // le mal du corps : ce joueur ; sinon tout le monde
pub fn lieu(id: &str, voie: Voie) -> Option<Lieu>;     // lieu retenu au tirage (position, sorte)
pub fn active_client(id: &str) -> bool;                // côté client, d'après l'état synchronisé
```

## Règles de travail

- Le noyau `src/domaine/` n'importe jamais `mod_api` ; toute règle chiffrée y vit, avec ses tests.
- Chaque nouveau système a son interrupteur dans `reglages.rs`, et coupé il ne change rien au jeu d'avant.
- Un monde de l'alpha.4 s'ouvre sans perte : tout champ ajouté à une pièce jointe a une valeur par défaut à la lecture.
- Textes en français et en anglais, par les clés de langue. « Kolann » ou « l'auteur », jamais d'autre nom ; aucun
  chemin local ni adresse dans le dépôt.
- Pas de `cargo fmt` sur tout le projet. Rien de coûteux par tic : une fois par seconde ou moins, budget fixe.
- Un commit par sujet, par chemin, au nom de Kolann.
