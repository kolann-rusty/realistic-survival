# Lot « cartes », partie Été

Les effets, les parades et les défis des 13 cartes de l'été. Référence : `docs/conception-cartes/cartes.json` et
`regles.md`. **Rien de cette partie n'a tourné en jeu** : la liste des essais est en bas.

Règles et chiffres : `src/domaine/cartes_ete.rs` (testés). Accroches : `src/jeu/cartes_ete.rs`. Textes, blocs et recettes :
`outils/contenu_ete.py`. État gardé : pièces jointes `cartes_ete_joueur`, `cartes_ete_monde`, `cartes_ete_bete`.

## Ce qui est fait

| Carte | Effet et parade | Défi |
|---|---|---|
| La pluie d'étoiles | Une nuit sur trois dès la première, 3 pierres par joueur (5 et 6 aux rangs suivants), à 44 à 96 blocs de lui, à plus de 32 blocs des lits, des magnétites et de tout ce qui se voit de bâti. Annonce au coucher du soleil, direction et distance à chaque impact. Cratère de 2 blocs de fond, sur terrain naturel seulement ; l'éclat y donne 2 fers célestes. Feu tenu à 10 blocs et 90 s | A : 3 fers célestes remis (clic droit sur le cadre), puis une obsidienne cassée. B : dans le Nether, casser une obsidienne d'un portail allumé, ou d'un portail en ruine |
| Les vents du midi | Entre 11 h et 18 h de l'horloge, une tempête à 95 % et une seconde à 60 %, de 90 à 150 km/h, par le système existant : poussée, ressenti, dégâts, annonces, `/survie meteo` | A : Breeze vaincu près de la chambre, bâton planté au plus haut de la maison. B : trois feux à ciel ouvert au sommet de trois collines, à 300 blocs l'une de l'autre, le même jour ; un feu refusé dit pourquoi |
| La canicule | +10 °C dans `climat`, montés et levés en deux jours ; les caves n'en ont rien. Les petites mares s'assèchent l'après-midi et reviennent ensuite | A : 8 glaces bleues posées dans l'eau d'une rivière à moins de 512 blocs, après être passé à la mer gelée ; elles fondent en 10 s. B : par le socle |
| L'insolation | 3 min de soleil tête nue, de 11 h à 16 h, au-dessus de 24 °C ; avis à 2 min. Nausée par vagues, soif × 2, course coupée, jusqu'à 5 min d'ombre et une boisson | A : 800 blocs de désert dans la journée. B : 10 min de Nether d'affilée. Un coup de chaleur remet à zéro |
| La fièvre des marais | Piqûre au crépuscule à moins de 16 blocs d'une eau dormante. Avis, puis 20 s pour réagir. Lumière forte sur soi, quatre pièces portées ou pièce close protègent. Fièvre et Lenteur un jour sur deux, 4 jours | Écorcer 16 bûches dans la jungle (A) ou la mangrove (B), puis y boire la décoction |
| Les mauvais rêves | Deuxième nuit dans la même chambre : une fois sur trois, réveil à minuit, sans le bienfait de la chambre. Avis au coucher. Un lit à 8 blocs ou à ciel ouvert y échappe | A : par le socle (amulette au temple). B : 4 membranes, clic droit sur un lit chez soi |
| La sécheresse | Plus de pluie ni d'orage, eau d'irrigation à 2 blocs, chaudrons qui ne se remplissent plus. La terre paillée garde la portée du jeu | A : gourde remplie en grotte luxuriante, vidée dans un chaudron chez soi ; il pleut le jour même. B : 8 glaces posées à moins de 8 blocs d'une terre labourée, fondues en 10 s sans laisser d'eau |
| Les mouches | Vivres frais × 2 au-dessus de 14 °C ; ni réserves ni grain. L'infobulle suit | A : 4 glaces posées chez soi après être passé à un sommet, pièce à 8 °C ou moins deux jours. B : 12 sels mis dans un tonneau chez soi (`jeu/cartes_depots.rs`) |
| Le mal du troupeau | Plus de 8 bêtes d'élevage dans 12 blocs : une malade tous les trois jours, contagion à 6 blocs, mort au cinquième jour. Deux jours de nourriture (main ou râtelier) la guérissent | A : deux bêtes d'une espèce menées depuis plus de 1 000 blocs. B : 8 soufres passés sur les bêtes, à moins de 64 blocs de chez soi (clic droit) |
| Les longues soirées | De 18 h à la nuit, la moitié de l'épuisement de la course et du minage est rendue ; doublée, toute la journée | |
| La moisson dorée | Blé, carotte, pomme de terre, betterave, lin, orge, seigle mûrs : un de plus ; doublée, deux | |
| Les sources claires | Risque de maladie des rivières et des lacs divisé par deux ; doublée, rivière sans risque | |
| La belle étoile | Dormir hors d'une pièce donne le cœur doré ; doublée, la maladie de l'eau recule d'un stade | |

Réglage : `[cartes] feu_des_meteores`. `/survie meteo` dit la chaleur ajoutée et la sécheresse.

## Mes choix

- **Air** : `MeteoJour::cartes` porte l'écart, posé une fois par tic dans `serveur::tick_niveau` ; `climat` l'ajoute partout.
  L'hiver n'a qu'à ajouter le sien à la même ligne.
- **Pierres et sommeil** : une nuit dormie n'en protège pas. Celles qui restaient tombent au matin, une par seconde.
- **« Rien de bâti »** : le mod ne sait pas qui a posé un bloc. Il écarte les lits, les magnétites, les blocs à contenu, et lit le
  dessus d'une colonne sur trois dans les 32 blocs : planche, verre, pavé, torche, terre labourée… Une maison faite
  seulement de terre ou de pierre brute, sans coffre ni lit, ne se reconnaît pas.
- **Un éclat = un fer céleste** : un seul objet. Trois en pioche ou en hache de fer céleste (750 usages).
- **Mares** : 48 blocs d'eau au plus, d'un seul tenant, bordées de nature ; ni rivière, ni mer, ni marais, ni rigole d'un champ. Le
  mod les retient et les remplit après la canicule.
- **Vents** : la part du lieu ne compte pas pour ces tempêtes, sinon une plaine n'en recevrait que la moitié et ne sentirait
  rien. Les lieux abrités (forêts denses, jungle, savane, marais) restent abrités.
- **Bâton** : le Breeze doit être vaincu pendant la carte ; n'importe quel bâton convient ensuite.
- **Soin d'une bête** : le document ne le décrit pas. Une nourriture par jour, deux jours. Accroupi, main vide : son état.
- **Décoction** : une recette n'a que neuf cases, donc huit écorces et un bol. Bue ailleurs, elle donne un jour de répit.
- **Mauvais rêve à plusieurs** : l'horloge est commune, le rêve d'un joueur réveille tout le monde.

## Écarts avec le document

| Document | Codé | Pourquoi |
|---|---|---|
| Rangs II et III : effets × 1,5 et × 2 | La canicule s'arrête à +15 °C | À +20 °C, toutes les bêtes des plaines mourraient |
| « La sécheresse » sauf désert et savane | Sauf tropiques aussi | La pluie des tropiques suit l'horloge, pas le ciel du jour |
| Glace d'un biome froid (sécheresse B) | N'importe quelle glace, même gardée d'avant le présage | Son origine n'est pas notée |
| « Dès le premier jour chaud » (mouches) | Dès le premier jour, au-dessus de 14 °C | C'est le même seuil |

## Ce qui manque

- Les mouches ne comptent ni pour le lait et la viande en attente au tonneau, ni pour un plat resté dans un four.
- Module Hydratation coupé : l'insolation et la fièvre se disent, mais leurs effets ne s'appliquent pas (sauf la fièvre du corps).
- `[nuit] compte = false` : « La belle étoile » n'a pas d'effet.
- Une gourde marquée puis vidée et remplie à la bouilloire garde sa marque.
- Pas de dessin des nouveaux blocs dans les packs de 32, 64 et 128 px.

## À essayer en jeu

Monde d'essai de plus de 28 jours, `/survie saison fixer 30`. Pour chaque carte : `/survie cartes poser <id>`, attendre l'annonce,
puis `/survie cartes commencer`. ★ : repose sur un crochet ou un appel jamais éprouvé par le mod.

`/time set` remet l'horloge au jour 0 et recule le calendrier du mod : le faire avant `/survie saison fixer` et avant de
poser les cartes. Ensuite, avancer seulement, par `/time add`.

| Essai | Résultat attendu |
|---|---|
| Ouvrir un monde de l'alpha.4 sans carte d'été | Rien ne change, aucune erreur au journal |
| `poser canicule`, commencer, `/survie meteo` ; `/time add 24000`, puis encore | « Canicule : 5 °C », puis 10 ; le HUD suit. Sous terre, rien |
| Le même au bout de deux jours, l'après-midi, près d'une petite mare | ★ Elle disparaît d'un coup en une à trois minutes, sans se refaire. Un étang, une rivière, un puits bordé de pavés restent |
| `/survie cartes conjurer canicule`, `/time add 48000` | L'air revient à la normale, la mare aussi |
| Mer gelée, puis 8 glaces bleues dans une rivière près de chez soi | Chacune fond en 10 s, progrès 8 sur 8, carte conjurée |
| `poser vents`, commencer, `/survie meteo` le matin | Une tempête prévue entre 11 h et 18 h ; à l'heure dite, elle pousse aussi en plaine |
| Tuer un Breeze dans la chambre, `/give` d'un bâton, clic sur le dessus d'un bloc du toit | ★ Message du maître vaincu ; plus bas que le faîte, « Plus haut » ; au faîte, le bâton se plante et la carte se lève |
| Trois feux de camp sur trois collines avant la nuit | 1 sur 3, 2 sur 3, conjurée ; le lendemain, tout repart |
| `poser meteores`, commencer, `/time add` jusqu'au tic 11600 du jour | L'annonce ; dès 13 500, traînée, souffle, cratère, message avec direction et distance |
| Aller au cratère | ★ Bloc luisant au fond, 2 fers célestes ; les flammes ne passent pas 10 blocs et s'éteignent vers 90 s |
| Le même, `feu_des_meteores = false` | ★ Les flammes du bord ne gagnent rien |
| Le même, au milieu d'un village ou d'une base de 60 blocs | Rien ne tombe à moins de 32 blocs d'une maison ; le journal dit une pierre perdue s'il n'y a pas de place |
| Se coucher avant la première pierre | Au réveil, trois impacts en trois secondes |
| Portail en ruine : 3 fers célestes sur l'obsidienne, puis la casser | 1 sur 3, 2 sur 3, « Brisez… », conjurée. Casser avant les éclats : le message le dit |
| Nether, casser l'obsidienne d'un portail allumé | ★ Conjurée par la voie B |
| `poser insolation`, commencer, midi, tête nue, `/survie` | ★ Avis à 2 min, insolation à 3 ; nausée par vagues, pas de course ; chapeau : rien |
| Cinq minutes à l'ombre, puis boire | « Buvez », puis « passée » |
| Marcher 800 blocs de désert de jour ; 10 min dans le Nether | Le carnet avance ; un coup de chaleur le remet à zéro |
| `poser marais`, commencer, `/time add` jusqu'au tic 11500 du jour au bord d'un étang | Avis des moustiques ; plus tard, piqûre, frissons et Lenteur. Torche à côté : rien |
| Jungle : écorcer des bûches à la hache | ★ Une écorce tombe à chaque bûche, comptée une seule fois ; à 15, le message de la décoction |
| Établi : huit écorces et un bol ; boire dans la jungle | Conjurée, bol rendu |
| `poser reves`, commencer, dormir plusieurs nuits dans le même lit | Avis au deuxième coucher ; une fois sur trois, ★ réveil à minuit. Lit changé : jamais |
| 4 membranes, clic droit sur son lit | Conjurée, sans se coucher |
| `poser secheresse`, commencer un jour de pluie | La pluie cesse dans la seconde ; un chaudron dehors reste vide ★ |
| Terre labourée à 2 et à 4 blocs de l'eau, `/tick sprint 10m` | ★ À 2 blocs, humide ; à 4, elle sèche ; paillée, humide |
| Gourde remplie en grotte luxuriante, clic sur le chaudron de la maison | ★ L'eau passe au chaudron (le client ne boit pas), conjurée, il pleut |
| `poser mouches`, commencer, viande en main à 20 °C et en cave à 12 °C | L'infobulle perd ses jours deux fois plus vite, sauf en cave |
| Sommet enneigé, puis 4 glaces dans une pièce close | « Glacière prête » ; deux jours sous 8 °C : conjurée ; porte ouverte : « repartent de zéro » |
| `poser troupeau`, commencer, 10 vaches dans un enclos à litière | ★ Dans les 10 s, une malade (particules, message) ; contagion à 6 blocs |
| Blé tendu deux jours de suite à la malade ; une autre laissée | Guérie ; l'autre meurt au cinquième jour, comptée au bilan |
| Deux vaches menées à la laisse depuis plus de 1 000 blocs | « Cette bête vient de loin », puis conjurée à la maison |
| `poser soirees`, `moisson`, `sources`, `belleetoile`, commencer | Course après 18 h : la faim baisse deux fois moins vite. Blé mûr : 2 blés. Nuit dehors : cœur doré |
| Les mêmes avec une épreuve conjurée | Formes doublées |
| Quitter et revenir pendant chaque carte | Insolation, fièvre, éclats, feux, malades et mares s'y retrouvent |
| `[modules] cartes = false`, enregistrer | Air, vent, pluie et irrigation d'avant en une seconde |
