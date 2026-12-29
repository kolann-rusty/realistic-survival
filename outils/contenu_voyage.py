"""Objets, blocs, textes et recettes de la partie « voyage » des cartes : la tente, le réchaud, la relique de
l'almanach et la page « Route » du carnet. Appelé par `contenu.py`, dont `c` est le module. Même organisation que
`contenu_retour.py` : les dessins sont faits ici, par grilles et par bruit fixe, sans aucun fichier du jeu."""
import random

from PIL import Image

NS = "realistic_survival"

# ---------------------------------------------------------------- dessins

COULEURS = {
    ".": None,
    "o": "#2f2214", "O": "#4d3a24",                                   # contour
    "a": "#857857", "b": "#9c8e69", "c": "#b0a27b", "d": "#c4b790",   # toile de lin écrue, usée
    "r": "#6d6247", "R": "#8f5f3a",                                   # couture, pièce rapportée
    "w": "#5c4a36", "W": "#77624a", "x": "#46382a",                   # bois vieilli
    "k": "#5a2f1c", "K": "#7b4428", "u": "#a05f38", "U": "#c08153",   # cuivre terni
    "v": "#5f8a78", "V": "#7fa893",                                   # vert-de-gris
    "n": "#1c1917", "N": "#35302b", "e": "#8a3414", "E": "#e0752a", "y": "#f6c25a",  # charbon, braise
    "g": "#7f9aa6", "G": "#b9cfd6", "h": "#e4eef0",                   # verre, eau
    "l": "#6b2f1f", "L": "#8f4730", "m": "#c79a3e", "M": "#ecd07a", "p": "#d8cba6", "P": "#efe6cc",  # almanach
}

ICONE_TENTE = """
................
......W..W......
.......WW.......
......obdo......
......obdo......
.....orbdco.....
.....orbdco.....
....oabndcdo....
....orbnNcdo....
...oarbnNbcdo...
...oabnnNNcdo...
..oaRbnnNNbcdo..
..oarbnnNNbccdo.
.oaabnnnNNNbccdo
.oooooooooooooo.
................
""".strip().split("\n")

ICONE_ALMANACH = """
................
...ooooooooo....
..olLLLLLLLlo...
..oLmLLLLLmLoP..
..oLLLLMLLLLopP.
..oLLLMyMLLLoPp.
..oLLMyyyMLLopP.
..oLLLMyMLLLoPp.
..oLLLLMLLLLopP.
..oLLLLLLLLLoPp.
..oLmLLLLLmLopP.
..olLLLLLLLloPp.
..ooooooooooopo.
...opPpPpPpPpo..
....ooooooooo...
................
""".strip().split("\n")


def rvb(cle, f=1.0):
    h = COULEURS[cle]
    return tuple(min(255, int(int(h[i:i + 2], 16) * f)) for i in (1, 3, 5)) + (255,)


def grille(lignes):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, ligne in enumerate(lignes):
        assert len(ligne) == 16, (y, ligne)
        for x, k in enumerate(ligne):
            if COULEURS[k]:
                im.putpixel((x, y), rvb(k))
    return im


def matiere(couleurs, graine, usure=0.12):
    """Une matière usée de 16 × 16 : deux tons serrés, des points plus sombres ou râpés."""
    h = random.Random(graine)
    im = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            k = couleurs[1 + (x + y) % 2] if h.random() > 0.4 else couleurs[1]
            if h.random() < usure:
                k = couleurs[h.choice((0, -1))]
            im.putpixel((x, y), rvb(k, h.choice((0.97, 1.0, 1.03))))
    return im


def toile_de_tente():
    im = matiere("abcd", 41)
    for y in range(16):  # une couture, et une pièce recousue
        im.putpixel((3, y), rvb("r" if y % 3 else "O"))
    for y in range(9, 13):
        for x in range(9, 13):
            im.putpixel((x, y), rvb("O" if x in (9, 12) and y % 2 else "a"))
    return im


def bois():
    im = matiere("xwWW", 42, 0.2)
    for y in range(16):
        im.putpixel((5, y), rvb("x"))
        im.putpixel((11, y), rvb("x"))
    return im


def cuivre(graine):
    im = matiere("kuUK", graine, 0.16)
    h = random.Random(graine + 1)
    for _ in range(14):  # le vert-de-gris prend dans les coins
        im.putpixel((h.choice((0, 1, 2, 13, 14, 15)), h.randrange(16)), rvb(h.choice("vV")))
    return im


def flanc(allume):
    """La façade du réchaud : une fente où l'on voit le charbon."""
    im, h = cuivre(43), random.Random(47)
    for x in range(5, 11):
        for y in range(11, 14):
            k = h.choice("eEEy" if y > 11 else "ene") if allume else h.choice("nnN")
            im.putpixel((x, y), rvb(k))
        im.putpixel((x, 10), rvb("k"))
    return im


def charbons(allume):
    h = random.Random(44)
    im = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            im.putpixel((x, y), rvb(h.choice("eEEy" if allume else "nnNN") if h.random() > 0.3 else h.choice("nN")))
    return im


def fer():
    return matiere("nNNN", 45, 0.1)


def fiole(prete):
    im = matiere("gGGh", 46, 0.14)
    if prete:  # l'eau frémit : des bulles
        for x, y in ((3, 4), (7, 2), (11, 5), (5, 9), (9, 11), (13, 8), (2, 13)):
            im.putpixel((x, y), rvb("h", 1.1))
    return im


def vapeur():
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y in range(16):
        x = 7 + [0, 1, 1, 2, 1, 0, -1, -1][y % 8]
        for dx in (0, 1):
            im.putpixel((x + dx, y), rvb("h")[:3] + (40 + 9 * y,))
    return im


# ---------------------------------------------------------------- modèles

def faces(x0, y0, z0, x1, y1, z1, tex, sauf=()):
    """Les six faces d'une boîte, chacune à l'échelle de sa matière ; `y` peut sortir du bloc (la tente descend
    au sol, un bloc plus bas) : la texture recommence tous les seize pixels."""
    v0, h = (16 - y1) % 16, y1 - y0
    v0 = v0 if v0 + h <= 16 else 16 - h
    cadre = lambda a, b: [max(0, min(16, a)), v0, max(0, min(16, b)), v0 + h]  # noqa: E731
    large = lambda a, b: cadre(a % 16, a % 16 + b - a) if a % 16 + b - a <= 16 else cadre(16 - min(16, b - a), 16)  # noqa: E731
    toutes = {
        "up": [max(0, x0), max(0, z0), min(16, x1), min(16, z1)], "down": [max(0, x0), max(0, z0), min(16, x1), min(16, z1)],
        "north": large(x0, x1), "south": large(x0, x1), "east": large(z0, z1), "west": large(z0, z1),
    }
    return {f: {"texture": f"#{tex}", "uv": [round(u, 3) for u in uv]} for f, uv in toutes.items() if f not in sauf}


def boite(de, a, tex, rotation=None, sauf=()):
    e = {"from": list(de), "to": list(a), "faces": faces(*de, *a, tex, sauf)}
    if rotation:
        axe, angle, origine = rotation
        e["rotation"] = {"origin": list(origine), "axis": axe, "angle": angle}
    return e


BAS = 13.25      # demi-largeur de la tente au sol : 32 px de haut, pans à 22,5°
PAN = 34.64      # longueur d'un pan, du sol au faîte


def elements_de_la_tente(moitie):
    """Une moitié, sens nord : l'entrée (`foot`) au sud, le fond (`head`) au nord. Le bloc est un bloc au-dessus du
    sol : le sol est à y = -16."""
    e = []
    for cote, angle in ((-1, -22.5), (1, 22.5)):
        x = 8 + cote * BAS
        pivot = ("z", angle, (x, -16, 8))
        for y0, y1 in ((-16, 0), (0, 16), (16, PAN - 16)):
            e.append(boite((x - 0.25, y0, 0), (x + 0.25, y1, 16), "toile", pivot, ("up", "down")))
        z = 14.5 if moitie == "foot" else 0.5
        for y0, y1 in ((-16, 0), (0, 16), (16, 21)):
            e.append(boite((x - 0.6, y0, z), (x + 0.6, y1, z + 1), "bois", pivot, () if y1 == 21 else ("up", "down")))
    e.append(boite((7.6, 14.6, 0), (8.4, 15.6, 16), "bois"))
    if moitie == "head":  # le fond fermé, en bandes : une boîte n'a pas de pente
        for k in range(8):
            demi = (32 - 4 * (k + 1)) * 0.4142 + 0.7
            e.append(boite((round(8 - demi, 2), -16 + 4 * k, 1.6), (round(8 + demi, 2), -12 + 4 * k, 1.9), "toile", None, ("up", "down")))
    return e


def elements_du_rechaud(popote):
    e = [boite((x, 0, z), (x + 2, 1, z + 2), "fer") for x in (3, 11) for z in (3, 11)]
    e.append(boite((3, 1, 3), (13, 6, 13), "flanc", None, ("up", "down")))
    e.append(boite((3, 1, 3), (13, 1.5, 13), "cuivre"))
    e.append(boite((4, 5, 4), (12, 5.4, 12), "charbon", None, ("down",)))
    for x0, z0, x1, z1 in ((3, 3, 13, 4), (3, 12, 13, 13), (3, 4, 4, 12), (12, 4, 13, 12)):
        e.append(boite((x0, 6, z0), (x1, 7, z1), "cuivre"))
    for z in (5.5, 7.5, 9.5):
        e.append(boite((3, 7, z), (13, 7.6, z + 1), "fer"))
    if popote != "non":
        e += [boite((6, 7.6, 6), (10, 11, 10), "fiole"), boite((7, 11, 7), (9, 12.4, 9), "fiole")]
    if popote == "prete":
        e.append(boite((4, 12.4, 8), (12, 16, 8.01), "vapeur", None, ("up", "down", "east", "west")))
    return e


def modele(c, nom, elements, textures):
    c.ecrire(c.ASSETS / "models" / "block" / f"{nom}.json", {
        "parent": "minecraft:block/block",
        "textures": {k: f"{NS}:block/{v}" for k, v in textures.items()},
        "elements": elements})


ROTATION = {"north": 0, "east": 90, "south": 180, "west": 270}


def blocs(c):
    images = {
        "tent_cloth": toile_de_tente(), "tent_pole": bois(), "camp_stove_copper": cuivre(43), "camp_stove_iron": fer(),
        "camp_stove_side": flanc(False), "camp_stove_side_lit": flanc(True), "camp_stove_coal": charbons(False),
        "camp_stove_coal_lit": charbons(True), "camp_stove_flask": fiole(False), "camp_stove_flask_hot": fiole(True),
        "camp_stove_steam": vapeur(),
    }
    for nom, im in images.items():
        c.image(nom, im)
    for moitie in ("foot", "head"):
        modele(c, f"pitched_tent_{moitie}", elements_de_la_tente(moitie),
               {"toile": "tent_cloth", "bois": "tent_pole", "particle": "tent_cloth"})
    c.ecrire(c.ASSETS / "blockstates" / "pitched_tent.json", {"variants": {
        f"facing={d},part={m}": {"model": f"{NS}:block/pitched_tent_{m}", **({"y": y} if y else {})}
        for d, y in ROTATION.items() for m in ("foot", "head")}})
    variantes = {}
    for allume in (False, True):
        for popote in ("non", "eau", "prete"):
            feu = "_lit" if allume else ""
            nom = f"camp_stove{feu}" + {"non": "", "eau": "_flask", "prete": "_boiled"}[popote]
            modele(c, nom, elements_du_rechaud(popote), {
                "flanc": f"camp_stove_side{feu}", "charbon": f"camp_stove_coal{feu}", "cuivre": "camp_stove_copper",
                "fer": "camp_stove_iron", "fiole": "camp_stove_flask" + ("_hot" if popote == "prete" else ""),
                "vapeur": "camp_stove_steam", "particle": "camp_stove_copper"})
            variantes[f"lit={str(allume).lower()},popote={popote}"] = {"model": f"{NS}:block/{nom}"}
    c.ecrire(c.ASSETS / "blockstates" / "camp_stove.json", {"variants": variantes})
    c.ecrire(c.ASSETS / "items" / "camp_stove.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/camp_stove"}})
    # La tente n'a pas de butin : le code rend la toile une fois, quelle que soit la moitié partie
    # (`jeu::voyage::ramasser_les_tentes`). L'eau d'un réchaud cassé tombe par le code aussi.
    c.ecrire(c.DATA / "loot_table" / "blocks" / "pitched_tent.json",
             {"type": "minecraft:block", "pools": [], "random_sequence": f"{NS}:blocks/pitched_tent"})
    c.ecrire(c.DATA / "loot_table" / "blocks" / "camp_stove.json", {
        "type": "minecraft:block",
        "pools": [{"rolls": 1, "condition": {"type": "minecraft:survives_explosion"},
                   "entries": [{"type": "minecraft:item", "name": f"{NS}:camp_stove"}]}],
        "random_sequence": f"{NS}:blocks/camp_stove",
    })


# ---------------------------------------------------------------- objets, onglets, recettes

def table_des_objets(c):
    return [
        ("tent", "minecraft:leather", 1, {}, grille(ICONE_TENTE), "Tente", "Tent", c.OUTILS),
        ("complete_almanac", "minecraft:leather", 1, {"minecraft:enchantment_glint_override": True}, grille(ICONE_ALMANACH),
         "Almanach complet", "Complete Almanac", c.OUTILS),
    ]


def objets(c):
    langues = c.objets_declares(table_des_objets(c))
    for cle, (fr, en) in {"camp_stove": ("Réchaud", "Camp Stove"), "pitched_tent": ("Tente", "Tent")}.items():
        langues["fr_fr"][f"block.{NS}.{cle}"] = fr
        langues["en_us"][f"block.{NS}.{cle}"] = en
    return langues


def onglets(c):
    return [(o[0], o[-1]) for o in table_des_objets(c)] + [("camp_stove", c.FONCTIONNELS)]


def recettes(c):
    # Six toiles et quatre bâtons ne tiennent pas dans neuf cases : trois bâtons.
    c.avec_forme("tent", ["CCC", "CCC", "SSS"], {"C": f"{NS}:linen_cloth", "S": "minecraft:stick"}, f"{NS}:tent")
    c.avec_forme("camp_stove", ["ICI", "III"], {"I": "minecraft:copper_ingot", "C": "#minecraft:coals"}, f"{NS}:camp_stove")


# ---------------------------------------------------------------- textes

# clé : (français, anglais)
MESSAGES = {
    # La tente.
    "tente_montee": ("Tente montée : ni vent ni pluie dessous. Un clic droit, main vide, la replie.",
                     "Tent pitched: no wind or rain inside. Click it empty-handed to pack it up."),
    "tente_montee_sac": ("Tente montée au-dessus de votre sac.", "Tent pitched over your sleeping bag."),
    "tente_sol_plat": ("La tente demande deux blocs de sol plat, devant vous.", "The tent needs two blocks of flat ground in front of you."),
    "tente_place": ("Pas assez de place : il faut deux blocs de long et deux de haut, libres.",
                    "Not enough room: it takes two free blocks in length and two in height."),
    # Le réchaud.
    "rechaud_charbon": ("Le réchaud ne brûle que du charbon ou du charbon de bois.", "The camp stove only burns coal or charcoal."),
    "rechaud_allume": ("Réchaud allumé : encore %s min de charbon.", "Camp stove lit: %s min of coal left."),
    "rechaud_eteint": ("Réchaud éteint : mettez-y du charbon.", "The camp stove is out: add some coal."),
    "rechaud_occupe": ("Il y a déjà de l'eau sur le réchaud.", "There is already water on the camp stove."),
    "rechaud_trop": ("Trop de réchauds en service dans cette dimension.", "Too many camp stoves in use in this dimension."),
    "rechaud_chauffe": ("L'eau chauffe\u00a0: elle bouillira dans %s\u00a0s.", "The water is heating: it boils in %s s."),
    "rechaud_encore": ("L'eau chauffe encore\u00a0: %s\u00a0s restantes. Accroupissez-vous pour la reprendre telle quelle.",
                       "Still heating: %s s of fire to go. Sneak to take it back as it is."),
    "rechaud_prete": ("Eau bouillie : vous pouvez la boire.", "Boiled water: safe to drink."),
    "rechaud_reprise": ("Eau reprise avant l'ébullition.", "Water taken back before it boiled."),
    # Les haltes.
    "voyage_halte": ("Halte : %s, %s", "Camp: %s, %s"),
    "voyage_halte_neuve": ("Halte notée au carnet : %s.", "Camp added to your notebook: %s."),
    "voyage_halte_levee": ("Campement levé : la halte quitte le carnet.", "Camp struck: it leaves your notebook."),
    "voyage_demi_tour_halte": ("Demi-tour : il reste juste assez de jour pour rejoindre votre halte (%s, %s).",
                               "Time to turn back: there is just enough daylight left to reach your camp (%s, %s)."),
    # Les repas.
    "repas_chaud": ("Un plat chaud : le froid pèse %s °C de moins pendant %s min.", "A hot meal: the cold bites %s °C less for %s min."),
    "repas_quatre": ("Les quatre groupes dans la journée : vous minez %s %% plus vite pendant %s min.",
                     "All four food groups in one day: you mine %s%% faster for %s min."),
    # Le bilan et l'almanach.
    "voyage_bilan_vivres": ("À la maison, il vous reste %s jours de vivres.", "At home, you have %s days of food left."),
    "almanach_complet": ("L'almanach est complet : les 34 épreuves et fléaux ne reviendront plus. Voici de quoi le raconter.",
                         "The almanac is complete: the 34 trials and plagues will not come back. Here is something to tell the tale."),
    # Le carnet.
    "cartes_lieu_nuit": ("En cette saison, nuits autour de %s °C.", "This season, nights around %s °C."),
    "onglet_route": ("Route", "Travel"),
    "route_maison": ("À la maison : vivres %s jours, foin %s, bois %s.", "At home: food for %s days, hay %s, wood %s."),
    "route_maison_sans_betes": ("À la maison : vivres %s jours, bois %s.", "At home: food for %s days, wood %s."),
    "route_releve_hier": ("Relevé d'hier ; bois et foin baissent.", "Counted yesterday; wood and hay go down."),
    "route_releve_le": ("Relevé il y a %s jours ; bois et foin baissent.", "Counted %s days ago; wood and hay go down."),
    "route_maison_inconnue": ("Restez une minute chez vous : le carnet comptera vivres, foin et bois.",
                              "Stay home for a minute: the notebook will count food, hay and wood."),
    "route_sans_maison": ("Pas encore de maison : dormez dans un lit ou reliez une boussole.",
                          "No home yet: sleep in a bed or bind a compass."),
    "route_froid": ("Plus de bois à la maison : vous la retrouverez froide.", "No wood left at home: you will find it cold."),
    "route_plat_chaud": ("Plat chaud : +%s °C contre le froid, encore %s min.", "Hot meal: +%s °C against the cold, %s min left."),
    "route_quatre": ("Quatre groupes : minage +%s %%, encore %s min.", "Four food groups: mining +%s%%, %s min left."),
    "route_haltes": ("Haltes (depuis la maison) :", "Camps, from home:"),
    "route_halte": ("%s, %s\u00a0: %s\u00a0j", "%s, %s: %s d"),
    "route_haltes_autres": ("et %s autres.", "and %s more."),
    "route_haltes_autres_1": ("et %s autre.", "and %s more."),
    "route_haltes_au_carnet": ("%s haltes notées.", "%s camps noted."),
    "route_haltes_au_carnet_1": ("%s halte notée.", "%s camp noted."),
    "route_aucune_halte": ("Aucune halte notée. Une halte, c'est un campement loin de chez vous : une tente ou un sac, avec un feu ou un coffre.",
                           "No camp noted. A camp, far from home, is a tent or a sleeping bag with a fire or a chest."),
    "route_bilan": ("An %s : %s jours, épreuves conjurées %s, traversées %s, bêtes perdues %s.",
                    "Year %s: %s days, trials lifted %s, endured %s, animals lost %s."),
    "route_bilan_vivres": ("Au printemps, il restait %s jours de vivres.", "In spring, %s days of food were left."),
    "route_regle_quatre": ("Les quatre groupes dans la journée : minage +%s %%, %s min.", "All four food groups in a day: mining +%s%%, %s min."),
}

INFOBULLES = {
    "tent": ("Se monte d'un clic sur deux blocs de sol plat, ou au-dessus d'un sac de couchage déroulé ; se "
             "replie à main nue. Coupe le vent et la pluie, garde un peu de chaleur.",
             "Pitches with a click on two blocks of flat ground, or over an unrolled sleeping bag; packs up empty-handed. "
             "Stops wind and rain, keeps a little warmth."),
    "camp_stove": ("Charbon ou charbon de bois. Tiédit une tente, sèche les vêtements, fait bouillir une "
                   "fiole ou une gourde. Compte comme un feu pour les défis « sans feu ».",
                   "Coal or charcoal. Takes the chill off a tent, dries clothes, boils a bottle or a canteen. "
                   "It is a fire: \"no fire\" quests count it."),
    "complete_almanac": ("Les 34 épreuves et fléaux, conjurés trois fois chacun. À exposer chez vous.",
                         "The 34 trials and plagues, each lifted three times. Display it at home."),
    "plat_chaud": ("Plat chaud : +%s °C contre le froid pendant %s min", "Hot meal: +%s °C against the cold for %s min"),
}


def textes(c):
    langues = c.textes_de(MESSAGES)
    for cle, (fr, en) in INFOBULLES.items():
        langues["fr_fr"][f"infobulle.{NS}.{cle}"] = c.insecables(fr)
        langues["en_us"][f"infobulle.{NS}.{cle}"] = c.insecables_en(en)
    return langues
