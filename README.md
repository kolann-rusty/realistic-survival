<p align="center"><img src="docs/presentation/logo.png" alt="Realistic Survival" width="420"></p>

<p align="center"><b>A more demanding survival game, where staying alive is truly rewarding.</b><br>
A native Rust mod for <a href="https://playhorizon.dev">Horizon</a> (Minecraft 26.4.1).</p>

<p align="center"><img src="docs/presentation/titre-boucle.gif" alt="Title screen" width="640"></p>

[Version française plus bas](#version-française)

## What it does

Realistic Survival makes Minecraft harder on purpose. The climate, the seasons, thirst and food all push back, so
every winter you get through, every herd you keep alive and every full cellar feels earned. Where you build, what you
wear and what you store start to matter.

- **Body temperature.** Biome, altitude, time of day, weather and wind set the air temperature. Clothes, wetness and
  shelter decide how you feel it. You acclimatize over time.
- **Clothing.** Linen, straw and fur, each with its own warmth and its own breathability. Sew a wool, down or
  fur lining into any piece, coat it against rain. Down is the warmest when dry, wool the best when soaked.
- **Seasons.** Seasons last 28 days. Day length, the sun's path, light and foliage colors change smoothly through the
  year. Snow falls and stays in winter.
- **Wind.** From 90 km/h, windstorms push you out in the open, warned beforehand by ground-tinted dust. Storms make cold bite harder, and desert winds carry burning heat.
- **Thirst.** Drink from rivers, rain or a flask. Raw water can make you sick: boil it or filter it.
- **Farming.** Each crop has its own temperature range and season. Frost kills, heat scorches; mulch, fleece and shade
  cloth protect.
- **Husbandry.** Each animal has its own comfort range. Stressed animals stop breeding, give less milk, eggs and wool,
  then lose health; they do not spawn where the climate would kill them. A cow, goat or mooshroom gives one bucket a day, less in
  autumn and winter; hens lay less in the cold months, less so in a lit barn, and a sheep sheared in winter suffers from the cold.
  Every animal has a role: cows for meat, sheep for wool, pigs for lard and leftovers, hens for eggs and down, horses for manure that keeps a field from freezing.
- **Shelter and heat.** Heat spreads block by block. A fireplace or a stove warms a room; air goes bad deep underground and in closed rooms with a fire. Brown bubbles above the food bar and a wheeze
  say so: open a door or add a copper grate. Stale air makes you dizzy after a while, and sleeping in it is a bad night.
- **Season cards.** Each season draws up to three cards: two trials and one boon, sometimes a blight that hits the whole land. Flu,
  worm-eaten wood, a storm every noon... Live with it, protect your home, or lift it by completing its challenge, often far away:
  an abandoned mine, an ice cave, a pale garden. 50 cards, all explained in the survival notebook.
- **Travel.** A bound compass points back home before a challenge sends you far. A tent, a lined sleeping bag and a camp stove
  get you through the night; an unlined bed in the cold now costs you.
- **Food storage.** Food spoils. Salt it, dry it, smoke it or put it in jars; keep it cool in a cellar or a blue ice fridge, where food freezes below 0 °C.

Every value can be read: the HUD and the `/survie` command tell you why you are cold, thirsty or sick.

## Texture pack and music

The project comes with its own **128 px texture pack** (PBR: relief and reflections; 64 and 32 px versions too),
released separately, and with **new music**: a title theme and 26 situational ambient tracks included in the mod.

## Screenshots

![128 px texture pack sample](docs/presentation/echantillon-blocs-128.jpg)

![The seasons in a forest, same place: spring, summer, early, mid and late autumn, winter](docs/presentation/saisons-128.jpg)

| | |
|---|---|
| ![Winter snow](docs/presentation/hiver-neige.jpg) | ![Sunset](docs/presentation/coucher-de-soleil.jpg) |
| ![Water](docs/presentation/gros-plan-eau.jpg) | ![Soil, grass and water](docs/presentation/gros-plan-terre-herbe-eau.jpg) |
| ![Stone and wood](docs/presentation/gros-plan-pierre-bois.jpg) | ![The mod's HUD](docs/presentation/hud-du-mod.jpg) |

Shown with the author's 128 px texture pack (released separately, not yet published) and the *Galaxie* shader
pack by Hipped. The mod works with any texture pack. The title screen above is drawn by the mod.

## Compatibility

| | |
|---|---|
| Game | Horizon for Minecraft 26.4.1, **Nightly 2026-12-28 · a397cae** only (pick it in the launcher; for older builds, see *Which version?* below) |
| Type | native mod (compiled on your machine by the Horizon launcher) |
| Side | client and server; on a server, every player needs the mod |
| Languages | English and French (items, blocks, title screen, HUD, notebook, tooltips, messages and `/survie` command) |
| Version | 0.1.0-alpha.5 |

## Install

Available in alpha from the GitHub pre-release: in the Horizon launcher, use *Install from GitHub* on a **Nightly 2026-12-28 · a397cae** instance. The Horizon mod registry (*Mods* tab) still lists 0.1.0-alpha.1, for Nightly 2026-12-13 only.

Which version? Nightly 2026-12-28 (Minecraft 26.4.1): 0.1.0-alpha.5. Nightly 2026-12-24: 0.1.0-alpha.4 (GitHub release `v0.1.0-alpha.4`). Nightly 2026-12-20: 0.1.0-alpha.3 (GitHub release `v0.1.0-alpha.3`). Nightly 2026-12-13: keep 0.1.0-alpha.1 (GitHub release `v0.1.0-alpha.1`). Pin your instance so the launcher does not update the game on its own, and back up your worlds before moving them to a new build: a world opened in 26.4.1 may not open again in 26.3.

The ice caves of Minecraft 26.4 are at -30 °C: wear fur, or do not stay long.

## License

Code under [GPL-3.0](LICENSE), textures and sounds under [CC BY-SA 4.0](LICENSE-ASSETS): see
[LICENCES.md](LICENCES.md). The mod contains no Minecraft, Mojang or Microsoft files.

By **Kolann**.

---

## Version française

**Un jeu de survie plus exigeant, où tenir en vie apporte une vraie satisfaction.** Mod natif en Rust pour Horizon
(Minecraft 26.4.1). Le climat, les saisons, la soif et les vivres résistent : chaque hiver passé, chaque troupeau
gardé en vie, chaque cave pleine se mérite.

- **Température du corps** : le biome, l'altitude, l'heure, la météo et le vent font la température de l'air ; les
  vêtements, la mouillure et l'abri décident de ce que l'on ressent. Le corps s'acclimate.
- **Vêtements** : lin, paille et fourrure ; une doublure de laine, de duvet ou de fourrure se coud dans n'importe quelle pièce,
  un enduit la protège de la pluie. Sec, le duvet est le plus chaud pour son poids ; trempée, la laine garde le mieux.
- **Saisons** de 28 jours : la durée du jour, la course du soleil, la lumière et la couleur des feuilles changent tout
  au long de l'année. La neige tombe et tient l'hiver.
- **Vent** : à partir de 90 km/h, les tempêtes poussent à découvert, annoncées par une poussière teintée du sol. Elles durcissent le froid et deviennent brûlantes dans le désert.
- **Soif** : rivières, pluie, gourde. L'eau crue peut rendre malade : on la fait bouillir ou on la filtre.
- **Cultures** : chaque plante a sa plage de température et sa saison ; le gel tue, la chaleur brûle ; paillage,
  voile et ombrière protègent.
- **Élevage** : chaque animal a sa plage de confort ; stressé, il ne se reproduit plus, donne moins, puis perd de la vie ; il
  n'apparaît pas là où le climat le tuerait. Une vache, une chèvre ou un champimeuh donne un seau par jour, moins en
  automne et en hiver ; les poules pondent moins à la mauvaise saison, un peu plus dans une étable éclairée, et un mouton tondu l'hiver craint le froid.
  Chaque bête a son rôle : la vache pour la viande, le mouton pour la laine, le cochon pour le saindoux et les restes, la poule pour les œufs et le duvet, le cheval pour le fumier qui garde un champ du gel.
- **Abri et chaleur** : la chaleur passe de bloc en bloc ; cheminée et poêle chauffent une pièce ; l'air se vicie dans
  les profondeurs et dans les pièces closes où brûle un feu. Des bulles brunes au-dessus de la faim et une respiration
  sifflante le disent : ouvrez une porte ou posez une grille de cuivre. Un air vicié finit par donner le vertige, et y
  dormir fait une mauvaise nuit.
- **Cartes des saisons** : chaque saison tire jusqu'à trois cartes, deux épreuves et une faveur, parfois un fléau qui touche tout le
  pays. La grippe, le bois qui pourrit, une tempête chaque midi… On fait avec, on s'en protège chez soi, ou on la conjure en
  réussissant son défi, souvent loin : une mine abandonnée, une grotte de glace, un jardin pâle. 50 cartes, toutes expliquées dans le
  carnet de survie.
- **Voyage** : une boussole reliée ramène à la maison avant qu'un défi n'envoie au loin. Une tente, un sac de couchage doublé et un
  réchaud font passer la nuit ; dormir au froid sans doublure se paie.
- **Réserves** : les vivres se gâtent ; on les sale, les sèche, les fume ou les met en bocal, et on les garde au frais en cave ou dans un frigo à glace bleue, qui congèle sous 0 °C.

Tout se lit : le HUD et la commande `/survie` disent pourquoi on a froid, soif ou mal.

Le projet apporte aussi son **pack de textures 128 px** (PBR : relief et reflets ; versions 64 et 32 px), diffusé à
part, et de **nouvelles musiques** : un thème d'écran titre et 26 musiques d'ambiance par situation dans le mod.

Les captures montrent le pack de textures 128 px de l'auteur (diffusé à part, pas encore publié) et le pack de
shaders *Galaxie* de Hipped ; le mod marche avec n'importe quel pack de textures.

Compatibilité : Horizon pour Minecraft 26.4.1, **Nightly 2026-12-28 · a397cae** seulement (pour une version plus ancienne, voir plus bas) ; client et serveur, sur un serveur chaque joueur a besoin du mod ; français et anglais (objets, blocs, écran titre, HUD, carnet, infobulles, messages et commande `/survie`).

Quelle version prendre ? Nightly du 28/12 (Minecraft 26.4.1) : 0.1.0-alpha.5. Nightly du 24/12 : 0.1.0-alpha.4 (release GitHub `v0.1.0-alpha.4`). Nightly du 20/12 : 0.1.0-alpha.3 (release GitHub `v0.1.0-alpha.3`). Nightly du 13/12 : gardez la 0.1.0-alpha.1 (release GitHub `v0.1.0-alpha.1`). Épinglez votre instance pour que le lanceur ne change pas la version du jeu tout seul, et sauvegardez vos mondes avant de les passer à une nouvelle build : un monde ouvert en 26.4.1 peut ne plus se rouvrir en 26.3.

Les grottes de glace de Minecraft 26.4 sont à -30 °C : portez de la fourrure, ou n'y restez pas longtemps.

Version `0.1.0-alpha.5` installable depuis la pré-release GitHub (lanceur Horizon, *Install from GitHub*, sur **Nightly 2026-12-28 · a397cae**) ; le registre des mods d'Horizon (onglet *Mods*) propose encore la 0.1.0-alpha.1, pour la Nightly du 13/12 seulement. Code sous GPL-3.0, images et sons sous CC BY-SA 4.0. Par **Kolann**.
