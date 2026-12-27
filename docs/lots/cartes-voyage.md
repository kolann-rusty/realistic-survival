# Lot « cartes », partie Voyage

Règles : `docs/conception-cartes/regles.md` (« Voyager », « Le bivouac », « Le reste », « Le carnet des défis », « La
montée en rang »). Aucun essai en jeu n'a été fait : tout ce qui dépend d'un crochet du jeu est à vérifier (liste en bas).

## Ce qui est fait

| Sujet | Règle | Où |
|---|---|---|
| Tente | Se monte d'un clic sur deux blocs de sol plat, ou au-dessus d'un sac déroulé ; se plie d'un clic, main vide. Dessous : ni vent ni pluie, 3 °C gardés par temps froid, les feux proches comptés comme dans une petite pièce, de jour comme pendant la nuit sautée | `domaine/voyage.rs`, `jeu/voyage.rs`, `jeu/serveur.rs`, `jeu/nuit.rs`, `jeu/vent.rs` |
| Réchaud | Un foyer de plus (`chauffage::Foyer::Rechaud`) : charbon seulement, 4 min par charbon, 16 min au plus. Tiédit la tente, sèche les vêtements à 3 blocs, fait bouillir une bouteille ou une gourde en 30 s de feu, ou une bouilloire posée dessus | `domaine/chauffage.rs`, `jeu/foyer.rs`, `jeu/voyage.rs` |
| Sans feu | `voyage::feu_proche(h, level, centre, rayon)`, avec `RAYON_SANS_FEU` (8 blocs) : réchaud, feu de camp, foyer, four allumés, feu, lave | `jeu/voyage.rs` |
| Haltes | Un joueur arrêté à plus de 150 blocs de chez lui, une tente ou un sac et un feu ou un coffre à 5 blocs : halte au carnet, au nom de son biome. Huit au plus, la plus ancienne part. Elle s'efface quand le joueur y repasse et qu'il n'y reste ni couchage ni coffre | idem |
| Boussole | Accroupi, la ligne montre la dernière halte ; le demi-tour vise le plus proche de la maison et des haltes | `jeu/boussole.rs` |
| Plat chaud | Un ragoût ou une soupe : 3 °C de confort au froid pendant 8 min (`corps::apres_plat_chaud`, seule règle) | `domaine/corps.rs` |
| Quatre groupes | Touchés dans la même journée : minage +10 % pendant 8 min, une fois par jour (attribut `block_break_speed`) | `jeu/voyage.rs` |
| Autonomie | Une fois par minute, à moins de 48 blocs de chez soi : coffres, tonneaux, séchoirs, râteliers, foyers et bêtes à 32 blocs. Au loin, le dernier relevé et son âge ; foin et bois baissent d'un jour par jour | idem |
| Bilan | Au premier jour du printemps : le message du socle, les vivres qui restent, et la page du carnet, en tête les sept premiers jours | `jeu/cartes.rs`, `jeu/voyage.rs` |
| Climat du trajet | « En cette saison, nuit vers -20 °C » sous chaque lieu de défi | `jeu/voyage.rs`, `jeu/hud/cartes.rs` |
| Almanach | Les 34 maux conjurés trois fois : un message et l'almanach complet, une fois par joueur, même absent ce jour-là | `jeu/voyage.rs` |
| Carnet | Onglet « Route » | `jeu/hud/voyage.rs` |
| Réglage | `[modules] voyage = true` ; coupé, tente et réchaud restent des blocs sans effet | `domaine/reglages.rs` |

**Rangs II et III du socle** : relus et essayés de bout en bout (`une_carte_monte_en_rang_jusqu_a_quitter_le_jeu`). Rien à
compléter : II demande plus, III demande les deux voies et un lieu pour chacune, puis la carte quitte le tirage.

**Corrigé en passant** : `cartes::bete_perdue` n'était appelée par personne ; une bête d'élevage morte de froid, de
chaleur ou de faim compte maintenant au bilan. Le bilan d'un monde né en fin d'été ne compte que les jours vécus. Une année
sans aucune épreuve a aussi son bilan.

## Choix

- **La tente est posée un bloc au-dessus du sol**, et ses pans descendent jusqu'à lui : le sol reste libre pour le sac.
  Seul le faîte arrête un joueur ; les pans se traversent. Détruite, elle rend sa toile une fois, quelle que soit la moitié.
- **Un repas « chaud »** est tout ragoût ou toute soupe du jeu : ils ne refroidissent pas. Un aliment avarié ne donne rien.
- **Un groupe est touché** à partir de 4 points d'apport : une miette ne compte pas.
- **Vivres** : les points des quatre groupes, au rythme où un joueur les perd (40 par jour en difficulté modérée). Les
  aliments gâtés ne comptent pas.
- **Bois** : bûches, planches et charbon des coffres plus la charge des foyers allumés, à 60 s par charge, divisés par le
  nombre de foyers allumés.
- **Foin** : balles des coffres et des râteliers, divisées par la ration des bêtes d'élevage présentes. Sans bête à foin,
  la ligne ne parle que des vivres et du bois.
- **La fin de l'almanach** suit le compte du monde, celui qui fixe les rangs, pas la collection de chaque joueur.
- **Nuit d'un lieu** : aube claire, sans vague de froid, à une altitude supposée d'après le biome (sommets 160). Le biome d'une
  construction se demande au générateur du monde.

## Écarts avec le document

| Document | Ce qui est codé | Pourquoi |
|---|---|---|
| 6 toiles de lin, 4 bâtons | 6 toiles, 3 bâtons | Dix objets ne tiennent pas dans neuf cases |
| Une nuit au réchaud sèche les vêtements | Séchés en 20 s environ, éveillé, à 3 blocs du réchaud ; pendant la nuit sautée, la règle commune (au-dessus de 8 °C) | Une seule règle de séchage la nuit |
| « Au-delà, on retrouve une maison froide » | Le carnet le dit, mais un foyer dont le chunk est déchargé ne brûle pas son bois | Règle d'avant ; le relevé est donc prudent |
| Bilan le premier jour du printemps | Dit à la première connexion de l'année | Un joueur absent ce jour-là l'a aussi |

## Manques

- Le plat chaud ne compte pas pendant la nuit sautée.
- Les coffres de cuivre et les coffres d'autres mods ne sont pas relevés pour l'autonomie ; la halte, elle, reconnaît les
  coffres de cuivre.
- Une halte détruite en l'absence du joueur reste au carnet jusqu'à ce qu'il y repasse.
- Le lot « La nuit bleue » doit appeler `voyage::feu_proche` au réveil ; personne ne l'appelle encore.
- Les packs de textures 32, 64 et 128 px n'ont ni la tente ni le réchaud.

## À essayer en jeu

★ : repose sur un crochet ou un appel jamais éprouvé par le mod.

`/time set` remet l'horloge au jour 0 et recule le calendrier du mod : le faire avant `/survie saison fixer` et avant de
poser les cartes. Ensuite, avancer seulement, par `/time add`.

| Essai | Résultat attendu |
|---|---|
| Démarrage | Au journal, ni bloc `pitched_tent` ou `camp_stove` refusé, ni recette ou butin refusé |
| `/give @s realistic_survival:tent`, clic sur un sol plat | ★ Tente de deux blocs dans le sens du regard, entrée vers le joueur, pans jusqu'au sol, message |
| La même au bord d'un trou, dans l'eau, sous un plafond de deux blocs | Refus dit, tente gardée |
| Clic avec la tente sur un sac déroulé, de jour | La tente se monte au-dessus, le sac reste |
| Y entrer debout, s'y accroupir, en sortir | ★ Aucun blocage ; le faîte arrête un saut |
| Main vide sur un pan, puis casser une moitié, puis l'autre, au TNT, en créatif | Une seule tente rendue à chaque fois, aucune en créatif, aucune moitié oubliée |
| `/weather rain`, `/survie` dehors puis sous la tente | ★ « à l'abri », la mouillure ne monte plus, la pluie dessinée s'arrête au faîte |
| `/survie tempete 160` sous la tente | Ni poussée ni dégât |
| `/survie saison fixer 98`, nuit, `/survie` sous la tente, puis avec un réchaud allumé à un bloc | 3 °C de mieux que dehors, puis 5 à 8 °C de plus |
| Dormir dans le sac sous la tente, réchaud plein, puis vide | ★ Le sommeil n'est pas refusé (« lit bloqué ») ; réveil plus chaud avec le réchaud |
| `/give @s realistic_survival:camp_stove`, clic au charbon, puis avec une bûche | Allumé, « encore 4 min » ; bûche refusée avec son message |
| Bouteille d'eau de rivière sur le réchaud, attendre 30 s, clic main vide | ★ Fiole visible, vapeur, puis bouteille d'eau pure ; idem avec une gourde, gorgées gardées |
| Pendant la chauffe : quitter et rouvrir, puis casser le réchaud | L'eau est toujours là ; elle tombe avec le bloc |
| `poser boissec`, commencer, un charbon au réchaud, clic main vide | 4 min, comme sans la faveur ; un poêle, lui, gagne 30 % |
| Vêtements mouillés à deux blocs du réchaud | Secs en 20 s environ |
| `/tp` à 600 blocs, tente et feu de camp, rester 10 s | « Halte notée au carnet : … » ; onglet Route : nom, direction, durée |
| Boussole reliée en main, puis accroupi | « Maison : … », puis « Halte : … » |
| Éteindre le feu, plier la tente, rester 10 s | « Campement levé », la halte quitte le carnet |
| Loin de chez soi, halte à 300 blocs, `/time add` vers le soir | « Demi-tour : … rejoindre votre halte » |
| Manger un ragoût de lapin par grand froid | ★ Deux messages ; le corps baisse moins vite ; la pierre se casse 10 % plus vite pendant 8 min |
| `/kill` puis réapparition pendant l'effet | ★ Le minage accéléré revient en 10 s au plus |
| Rester une minute chez soi, coffre avec 40 pains, 10 bûches et 4 balles, deux vaches nommées | Route : vivres 25 jours, foin 21, bois 1 (un grand coffre ne compte pas double ★) |
| `/tp` au loin, `/survie saison fixer` cinq jours plus tard | « Relevé il y a 5 jours », foin et bois baissés, « Plus de bois à la maison » |
| `/survie cartes poser grippe gel`, onglet Cartes, Défi | ★ « nuit vers … °C » sous chaque lieu ; -30 °C pour la grotte de glace |
| `/survie saison fixer 113` (ou le premier jour du printemps suivant) | Message du bilan, vivres restants, page Route qui commence par lui |
| `/survie cartes poser <id>` puis `conjurer <id>`, trois saisons de suite | Rang II, puis III (« il faut les deux voies »), puis la carte ne se tire plus |
| Les 34 maux conjurés trois fois | Message et almanach complet, une fois |
| `[modules] voyage = false` | Plus d'onglet Route, tente et réchaud sans effet, rien d'autre ne change |
| Monde de l'alpha.4 | S'ouvre sans erreur, page Route vide avec son conseil |
| Carnet, onglet Route | ★ Six onglets sur le bord, le dernier entier ; aucune ligne coupée, en français et en anglais |
