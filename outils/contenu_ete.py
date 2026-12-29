"""Objets, blocs, textes et recettes de la partie « ete » des cartes. Appelé par `contenu.py`, dont `c` est le module.
Même organisation que `contenu_retour.py`. Les dessins sont faits ici, par bruit fixe : aucun fichier d'un autre jeu."""
import random

from PIL import Image

NS = "realistic_survival"

# clé : (français, anglais)
MESSAGES = {
    # L'insolation.
    "ete_soleil_attention": ("Le soleil tape : couvrez-vous la tête ou mettez-vous vite à l'ombre.",
                             "The sun is beating down: cover your head or find shade, quickly."),
    "ete_insolation": ("Insolation : trop de soleil, tête nue. Il vous faut %s minutes d'ombre et une boisson.",
                       "Sunstroke: too much sun on a bare head. You need %s minutes of shade and a drink."),
    "ete_insolation_boire": ("L'ombre vous a fait du bien. Buvez, et l'insolation passera.",
                             "The shade did you good. Drink, and the sunstroke will pass."),
    "ete_insolation_finie": ("Votre insolation est passée. Un chapeau évite la suivante.",
                             "Your sunstroke has passed. A hat prevents the next one."),
    "ete_traversee_perdue": ("Coup de chaleur : l'épreuve du soleil repart de zéro.", "Heatstroke: the trial of the sun starts over."),
    # La fièvre des marais.
    "ete_moustiques": ("Les moustiques sortent de l'eau dormante : allumez une torche, couvrez-vous ou éloignez-vous.",
                       "Mosquitoes rise from the still water: light a torch, cover up or move away."),
    "ete_piqure": ("Un moustique vous a piqué : fièvre des marais, un jour sur deux pendant %s jours. L'écorce amère la fait tomber.",
                   "A mosquito bit you: marsh fever, every other day for %s days. Bitter bark brings it down."),
    "ete_fievre_monte": ("L'accès de fièvre revient : vous grelottez, vos jambes sont lourdes.",
                         "The fever is back: you are shivering, your legs are heavy."),
    "ete_fievre_tombe": ("La fièvre vous laisse en paix aujourd'hui.", "The fever leaves you alone today."),
    "ete_fievre_finie": ("La fièvre des marais est passée.", "The marsh fever has passed."),
    "ete_ecorce_assez": ("Assez d'écorces : faites-en une décoction (huit écorces et un bol) et buvez-la dans cette forêt.",
                         "Enough bark: brew it (eight strips of bark and a bowl) and drink it in this forest."),
    "ete_ecorce_encore": ("Bûches à écorcer ici avant de boire la décoction : %s.", "Logs left to strip here before drinking the brew: %s."),
    "ete_decoction_ailleurs": ("Un jour de répit. Pour guérir, buvez la décoction dans la jungle ou la mangrove.",
                               "A day of relief. To be cured, drink the brew in the jungle or the mangrove."),
    # Les mauvais rêves.
    "ete_reve_risque": ("Deuxième nuit dans la même chambre : un mauvais rêve peut vous réveiller à minuit. Changez de lit, ou dormez dehors.",
                        "Second night in the same room: a bad dream may wake you at midnight. Change beds, or sleep outside."),
    "ete_mauvais_reve": ("Un mauvais rêve vous réveille à minuit : vous n'avez pas dormi. Ailleurs, la nuit serait calme.",
                         "A bad dream wakes you at midnight: you have not slept. Elsewhere, the night would be quiet."),
    "ete_membranes": ("Il faut %s membranes de Phantom pour doubler l'oreiller.", "You need %s phantom membranes to line the pillow."),
    # La sécheresse.
    "ete_eau_profonde": ("Votre gourde contient de l'eau des profondeurs : videz-la dans un chaudron chez vous (clic droit).",
                         "Your canteen holds water from below: empty it into a cauldron at home (right-click)."),
    "ete_eau_sans_effet": ("La sécheresse est finie : gardez cette eau pour vous.", "The drought is over: keep this water for yourself."),
    "ete_glace_au_champ": ("La glace commence à fondre : la terre du champ la boit.", "The ice starts melting: the soil of the field drinks it."),
    "ete_glace_loin_du_champ": ("Trop loin du champ : posez la glace à moins de %s blocs d'une terre labourée.",
                                "Too far from the field: place the ice within %s blocks of tilled soil."),
    "ete_meteo_secheresse": ("Sécheresse : pas de pluie en vue, l'eau n'irrigue que les blocs proches.",
                             "Drought: no rain in sight, water only reaches the nearest tiles."),
    # La canicule.
    "ete_meteo_canicule": ("Canicule : %s °C de plus dans l'air.", "Heatwave: %s °C hotter than usual."),
    "ete_glace_sans_iceberg": ("Il faut la glace d'un iceberg : allez la chercher dans un océan gelé.",
                               "It takes ice from an iceberg: fetch it from the frozen ocean."),
    "ete_glace_hors_riviere": ("Pour rafraîchir la vallée, posez-la dans l'eau d'une rivière, à moins de 512 blocs de chez vous.",
                               "To cool the valley, place it in the water of a river, within 512 blocks of home."),
    "ete_glace_fond": ("La glace commence à fondre dans la rivière…", "The ice starts melting in the river…"),
    # Les mouches.
    "ete_glace_sans_sommet": ("Cette glace rafraîchit, mais les mouches ne craignent que celle d'un sommet enneigé.",
                              "This ice keeps things cold, but flies only fear the ice of a snowy peak."),
    "ete_glaciere_glaces": ("Glacière : %s sur %s blocs de glace.", "Icehouse: %s blocks of ice out of %s."),
    "ete_glaciere_prete": ("Glacière prête : maintenez cette pièce à 8 °C ou moins pendant %s jours. Le "
                           "temps ne compte que si vous êtes chez vous.",
                           "Icehouse ready: keep this room at 8 °C or below for %s days. Time only counts while you are home."),
    "ete_glaciere_glace_perdue": ("Un bloc de glace de la glacière a fondu : il en reste %s sur %s.",
                                  "A block of the icehouse has melted: %s left out of %s."),
    "ete_glaciere_perdue": ("La glacière a dépassé 8 °C : le compte des jours repart de zéro.",
                            "The icehouse rose above 8 °C: the count of days starts over."),
    # Le mal du troupeau.
    # Une ligne pour tout un lot (« 4 vaches »), tournée pour s'accorder avec toute espèce et tout nom.
    "ete_bete_malade": ("Mal du troupeau : %s malades. Éloignez les autres de plus de 6 blocs, et nourrissez chaque malade deux jours de suite.",
                        "Herd sickness: %s ill. Keep the others more than 6 blocks away, and feed each sick one two days in a row."),
    "ete_bete_malade_1": ("Mal du troupeau : %s malade. Éloignez les autres de plus de 6 blocs, et nourrissez chaque malade deux jours de suite.",
                          "Herd sickness: %s ill. Keep the others more than 6 blocks away, and feed each sick one two days in a row."),
    "ete_bete_guerie": ("Guérison du mal du troupeau : %s.", "Herd sickness, healthy again: %s."),
    "ete_bete_morte": ("Le mal du troupeau emporte %s, faute de soins.", "Herd sickness takes %s, for lack of care."),
    "lot_et": (" et ", " and "),
    "lot_cow": ("%s vaches", "%s cows"),
    "lot_cow_1": ("%s vache", "%s cow"),
    "lot_mooshroom": ("%s champimeuhs", "%s mooshrooms"),
    "lot_mooshroom_1": ("%s champimeuh", "%s mooshroom"),
    "lot_sheep": ("%s moutons", "%s sheep"),
    "lot_sheep_1": ("%s mouton", "%s sheep"),
    "lot_pig": ("%s cochons", "%s pigs"),
    "lot_pig_1": ("%s cochon", "%s pig"),
    "lot_chicken": ("%s poules", "%s chickens"),
    "lot_chicken_1": ("%s poule", "%s chicken"),
    "lot_goat": ("%s chèvres", "%s goats"),
    "lot_goat_1": ("%s chèvre", "%s goat"),
    "lot_rabbit": ("%s lapins", "%s rabbits"),
    "lot_rabbit_1": ("%s lapin", "%s rabbit"),
    "lot_llama": ("%s lamas", "%s llamas"),
    "lot_llama_1": ("%s lama", "%s llama"),
    "lot_trader_llama": ("%s lamas de marchand", "%s trader llamas"),
    "lot_trader_llama_1": ("%s lama de marchand", "%s trader llama"),
    "lot_camel": ("%s dromadaires", "%s camels"),
    "lot_camel_1": ("%s dromadaire", "%s camel"),
    "lot_horse": ("%s chevaux", "%s horses"),
    "lot_horse_1": ("%s cheval", "%s horse"),
    "lot_mule": ("%s mules", "%s mules"),
    "lot_mule_1": ("%s mule", "%s mule"),
    "lot_donkey": ("%s ânes", "%s donkeys"),
    "lot_donkey_1": ("%s âne", "%s donkey"),
    "ete_bete_etat": ("Malade depuis %s jour(s), soins : %s sur %s.", "Ill for %s day(s), care: %s out of %s."),
    "ete_bete_soignee": ("Bête soignée pour aujourd'hui. Jour de maladie : %s, soins : %s sur %s.",
                         "Cared for today. Day of illness: %s, care: %s out of %s."),
    "ete_bete_deja_soignee": ("Cette bête a déjà mangé aujourd'hui : revenez demain.", "It has already eaten today: come back tomorrow."),
    "ete_sang_neuf": ("Cette bête vient de loin : ramenez-la chez vous avec une autre de son espèce.",
                      "This animal comes from afar: bring it home with another of its kind."),
    "ete_soufre_passe": ("Soufre passé sur les bêtes : %s sur %s.", "Sulfur rubbed on the animals: %s of %s."),
    "ete_soufre_au_loin": ("Passez ce soufre sur les bêtes de votre enclos, chez vous.", "Rub this sulfur on the animals of your own pen, at home."),
    # La pluie d'étoiles.
    "ete_pierres_annonce": ("Le soleil se couche sur un ciel zébré : des pierres tomberont cette nuit, loin des maisons. Rentrez les bêtes.",
                            "The sun sets on a streaked sky: stones will fall tonight, far from homes. Bring the animals in."),
    "ete_pierre_tombee": ("Une pierre est tombée du ciel %s, à %s blocs. Son cratère renferme du fer céleste.",
                          "A stone fell from the sky to the %s, %s blocks away. Its crater holds sky iron."),
    "ete_portail_eclats": ("Éclats remis au portail : %s sur %s.", "Shards returned to the portal: %s out of %s."),
    "ete_portail_briser": ("Le portail a retrouvé ses éclats. Brisez un bloc de son cadre pour le refermer.",
                           "The portal has its shards back. Break a block of its frame to close it."),
    "ete_portail_sans_eclats": ("Le portail reste ouvert : rendez-lui d'abord ses éclats de fer céleste (encore %s, clic droit sur le cadre).",
                                "The portal stays open: first return its shards of sky iron (%s more, right-click the frame)."),
    # Les vents du midi.
    "ete_breeze_vaincu": ("Le maître des vents est vaincu : plantez un bâton de Breeze au sommet de votre maison.",
                          "The master of the winds is beaten: plant a breeze rod on top of your house."),
    "ete_baton_sans_maitre": ("Ce bâton ne commande rien : il faut d'abord vaincre le Breeze des chambres des épreuves.",
                              "This rod commands nothing: first beat the Breeze of a trial chamber."),
    "ete_baton_plus_haut": ("Plus haut : plantez-le à l'air libre, au point le plus haut de votre maison.",
                            "Higher: plant it in the open, at the highest point of your house."),
    "ete_feu_de_colline": ("Feux allumés sur les collines : %s sur %s. Les autres doivent brûler avant demain.",
                           "Fires lit on the hills: %s out of %s. The others must burn before tomorrow."),
    "ete_feu_refuse": ("Ce feu n'est pas au sommet d'une colline, à ciel ouvert, ou il est à moins de %s blocs d'un autre.",
                       "This fire is not on a hilltop under the open sky, or it is within %s blocks of another."),
    # La belle étoile.
    "ete_belle_etoile": ("La belle étoile : vous avez dormi comme dans une chambre chaude.",
                         "Under the stars: you slept as well as in a warm room."),
    "ete_belle_etoile_guerit": ("La belle étoile : vous avez bien dormi, et votre mal recule d'un cran.",
                                "Under the stars: you slept well, and your illness eases by one stage."),
}

BLOCS = {"meteorite": ("Éclat de météorite", "Meteorite Shard"), "planted_breeze_rod": ("Bâton de Breeze planté", "Planted Breeze Rod")}
INFOBULLES = {
    "bitter_brew": ("Huit écorces dans un bol. À boire dans la jungle ou la mangrove.",
                    "Eight strips of bark in a bowl. Drink it in the jungle or the mangrove."),
}
OUTILS_CELESTES = {"sky_iron_pickaxe": ("Pioche en fer céleste", "Sky Iron Pickaxe", "minecraft:iron_pickaxe", ["###", " I ", " I "]),
                   "sky_iron_axe": ("Hache en fer céleste", "Sky Iron Axe", "minecraft:iron_axe", ["##", "#I", " I"])}


def rvb(h, f=1.0):
    return tuple(min(255, int(int(h[i:i + 2], 16) * f)) for i in (1, 3, 5)) + (255,)


def dessin_de_l_eclat():
    """Une pierre noircie et fendue : la croûte de fusion, des veines encore rouges, des éclats de fer usé."""
    h = random.Random(626)
    im = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            im.putpixel((x, y), rvb(h.choice(("#2b2624", "#332d2a", "#3b3430", "#26211f")), h.choice((0.92, 1.0, 1.06))))
    for x0, y0, pas in ((1, 3, (1, 0)), (12, 0, (0, 1)), (3, 14, (1, -1)), (15, 9, (-1, 0))):
        x, y = x0, y0
        for k in range(8):
            im.putpixel((x % 16, y % 16), rvb("#c8571f" if k % 3 else "#e79a3a"))
            im.putpixel(((x + 1) % 16, y % 16), rvb("#5a2a18"))
            x, y = x + pas[0] + h.choice((0, 0, 1)), y + pas[1] + h.choice((-1, 0, 0, 1))
    for _ in range(9):
        x, y = h.randrange(16), h.randrange(16)
        im.putpixel((x, y), rvb("#8b8079"))
        im.putpixel(((x + 1) % 16, y), rvb("#6b625c"))
    return im


def dessin_du_baton():
    """Un bâton givré, enroulé d'un fil de vent, au milieu d'une image vide."""
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y in range(16):
        im.putpixel((7, y), rvb("#6f7fa8" if y % 4 else "#a9bbdb"))
        im.putpixel((8, y), rvb("#4f5c80" if (y + 2) % 4 else "#8398c2"))
    im.putpixel((7, 0), rvb("#c8d6ee"))
    im.putpixel((8, 0), rvb("#a9bbdb"))
    return im


def objets(c):
    """Écrit les objets et rend leurs langues, comme `c.objets_animaux()`, ou un dictionnaire vide."""
    return {}


def onglets(c):
    """[(identifiant du bloc, onglet du mode créatif)]."""
    return [("meteorite", c.NATURELS)]


def textes(c):
    langues = c.textes_de(MESSAGES)
    fr, en = langues["fr_fr"], langues["en_us"]
    for nom, (f, e) in BLOCS.items():
        fr[f"block.{NS}.{nom}"], en[f"block.{NS}.{nom}"] = f, e
    for nom, (f, e) in INFOBULLES.items():
        fr[f"infobulle.{NS}.{nom}"], en[f"infobulle.{NS}.{nom}"] = c.insecables(f), c.insecables_en(e)
    for nom, (f, e, *_) in OUTILS_CELESTES.items():
        fr[f"item.{NS}.{nom}"], en[f"item.{NS}.{nom}"] = f, e
    return langues


def butin(c, bloc, objet, nombre):
    entree = {"type": "minecraft:item", "name": objet}
    if nombre > 1:
        entree["modifier"] = {"type": "minecraft:set_count", "count": nombre}
    c.ecrire(c.DATA / "loot_table" / "blocks" / f"{bloc}.json", {
        "type": "minecraft:block",
        "pools": [{"rolls": 1, "condition": {"type": "minecraft:survives_explosion"}, "entries": [entree]}],
        "random_sequence": f"{NS}:blocks/{bloc}",
    })


def blocs(c):
    c.image("meteorite", dessin_de_l_eclat())
    c.image("planted_breeze_rod", dessin_du_baton())
    c.ecrire(c.ASSETS / "models" / "block" / "meteorite.json",
             {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/meteorite"}})
    faces = {f: {"texture": "#rod", "uv": [7, 0, 9, 16]} for f in ("north", "south", "east", "west")}
    faces.update({f: {"texture": "#rod", "uv": [7, 0, 9, 2]} for f in ("up", "down")})
    c.ecrire(c.ASSETS / "models" / "block" / "planted_breeze_rod.json", {
        "parent": "minecraft:block/block",
        "textures": {"rod": f"{NS}:block/planted_breeze_rod", "particle": f"{NS}:block/planted_breeze_rod"},
        "elements": [{"from": [7, 0, 7], "to": [9, 16, 9], "faces": faces}]})
    for nom in BLOCS:
        c.ecrire(c.ASSETS / "blockstates" / f"{nom}.json", {"variants": {"": {"model": f"{NS}:block/{nom}"}}})
    c.ecrire(c.ASSETS / "items" / "meteorite.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/meteorite"}})
    butin(c, "meteorite", f"{NS}:sky_iron", 2)
    butin(c, "planted_breeze_rod", "minecraft:breeze_rod", 1)


def recettes(c):
    # La décoction se boit et rend son bol ; l'objet lui-même est déclaré avec les reliques des cartes.
    c.ecrire(c.DATA / "horizon" / "item" / "bitter_brew.json", {
        "template": "minecraft:leather", "max_stack_size": 1,
        "components": {"minecraft:consumable": c.BOIRE, "minecraft:use_remainder": {"id": "minecraft:bowl", "count": 1}}})
    c.sans_forme("bitter_brew", [f"{NS}:bitter_bark"] * 8 + ["minecraft:bowl"], f"{NS}:bitter_brew")
    # Le fer céleste : un outil de fer qui dure trois fois plus.
    for nom, (_, _, outil, motif) in OUTILS_CELESTES.items():
        c.avec_forme(nom, motif, {"#": f"{NS}:sky_iron", "I": "minecraft:stick"}, outil, 1,
                     {"minecraft:max_damage": 750, "minecraft:item_name": {"translate": f"item.{NS}.{nom}"}}, "equipment")
