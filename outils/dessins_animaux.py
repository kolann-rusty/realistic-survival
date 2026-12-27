"""Dessins 16 x 16 du lot « animaux » (27/12/2026), pixel par pixel, dans le style des autres objets du
mod : '.' est transparent, la lumière vient d'en haut à gauche (h clair, l, m, d foncé, o contour).
Tout est dessiné ici ; aucune image du jeu n'est lue. `outils/contenu.py` appelle `objet`, `bloc` et
`couverture_portee`.
"""
import random

from PIL import Image

LIN = dict(o="#5e4e36", d="#a38c6a", m="#c9b48e", l="#e3d4b3", h="#f4ecd8")
DUVET = dict(o="#6b6457", d="#b7ad9b", m="#d8d0c0", l="#efeadf", h="#fdfbf5", c="#8a6b45", p="#a9b7c4")
CHAIR = dict(o="#4a1712", d="#8e3a30", m="#b8584a", l="#d47c69", h="#e8a591", g="#f0ddc8", b="#efe6d2", k="#a89a7c")
CUITE = dict(o="#2f160a", d="#5e3216", m="#7f4a22", l="#a56a34", h="#c48f50", g="#d8b078", b="#efe6d2", k="#a89a7c")
LARD = dict(o="#6d5a3c", d="#c2ab7e", m="#ded0a8", l="#f0e8cc", h="#fdfaec", t="#4a2615", u="#8a4c2c", v="#b86f45", w="#d99a6c")
CRIN = dict(o="#23150c", d="#3d2515", m="#5b3a22", l="#7c5433", h="#a37748", r="#b8862f")
COUVERTURE = dict(o="#3a1512", d="#6e241e", m="#8f352b", l="#ab4d3c", h="#c46d55", b="#d9c9a4", c="#a8946a", n="#2f3d52")

CHEVRE = [
    "................",
    "................",
    "...oooooo.......",
    "..ohllllmoo.....",
    ".ohlglllllmo....",
    ".ohllllgllmmo...",
    ".olgllllllmmdo..",
    ".ollllglllmmdo..",
    "..omlllllgmmdo..",
    "..ommmglmmmddo..",
    "...oddmmmmddoo..",
    "....ooddddoobko.",
    "......oooo.obbko",
    "............obbo",
    ".............oo.",
    "................",
]
TOILE = [
    "................",
    "................",
    "..oooooooooo....",
    ".ohhhhhhhhllo...",
    ".ohlmlmlmlmmoo..",
    ".ohmlmlmlmlmlmo.",
    ".ohlmlmlmlmmlmo.",
    ".ohmlmlmlmlmlmo.",
    ".ohlmlmlmlmmldo.",
    ".ohmlmlmlmlmlmo.",
    ".ohlmlmlmlmmldo.",
    ".oddddddddddlmo.",
    "..ollmlmlmlmldo.",
    "..oddddddddddo..",
    "...oooooooooo...",
    "................",
]
DOUBLURE = [
    "................",
    "................",
    "..oooooooooooo..",
    "..ohhhhhhhhhlo..",
    "..ohclclclclmo..",
    "..ohllllllhpmo..",
    "..ohlllllhpldo..",
    "..ohllllhpdlmo..",
    "..ohlllhpddlmo..",
    "..ohllhpddlldo..",
    "..ohllcdlllmmo..",
    "..olclclclcldo..",
    "..odmmdmmdmddo..",
    "..oooooooooooo..",
    "................",
    "................",
]
SAINDOUX = [
    "................",
    "................",
    ".....oooo.......",
    "...oohhhloo.....",
    "..ohhlhllllo....",
    ".tohlllllhlmot..",
    ".twoollllmdowt..",
    ".tvwoooooowvut..",
    ".tvwwwwwwvvvut..",
    ".tuvwvvvvvvuut..",
    ".tuvwvvvvvvuut..",
    "..tuvvvvvvuut...",
    "..tuuvvvvuuut...",
    "...ttuuuuutt....",
    ".....ttttt......",
    "................",
]
TOUFFE = [
    "................",
    "...oo..oo..oo...",
    "...oho.olo.omo..",
    "...ohlooloomlo..",
    "....ohlolmoldo..",
    "....ohllmlmdo...",
    ".....ohlmmdo....",
    ".....orrrrro....",
    ".....orrrrro....",
    ".....ohlmmdo....",
    "....ohllmmmdo...",
    "....ohlmlomdo...",
    "...ohlmoolomdo..",
    "...ohmo.olo.odo.",
    "...olo..omo..oo.",
    "....o....o......",
]
PLIEE = [
    "................",
    "................",
    "................",
    "...ooooooooooo..",
    "..ohhhbhhhbhhmo.",
    ".ohhhbcllbcllmo.",
    ".ollbclllbcllmdo",
    ".ommcmmmmcmmmddo",
    ".oooooooooooodd.",
    ".ohhbclllbcllmdo",
    ".olbbcllbbcllmdo",
    ".oddcdddddcdddo.",
    ".onnnnnnnnnnnno.",
    "..oooooooooooo..",
    "................",
    "................",
]
OBJETS = {
    "goat_meat": (CHEVRE, CHAIR),
    "cooked_goat_meat": (CHEVRE, CUITE),
    "linen_cloth": (TOILE, LIN),
    "down_lining": (DOUBLURE, DUVET),
    "lard": (SAINDOUX, LARD),
    "horsehair": (TOUFFE, CRIN),
    "horse_blanket": (PLIEE, COUVERTURE),
}


def rvb(c, f=1.0):
    return tuple(max(0, min(255, int(int(c[i:i + 2], 16) * f))) for i in (1, 3, 5)) + (255,)


def objet(ident):
    """L'image d'un objet du lot."""
    grille, palette = OBJETS[ident]
    assert len(grille) == 16 and all(len(r) == 16 for r in grille), ident
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, rang in enumerate(grille):
        for x, c in enumerate(rang):
            if c != ".":
                im.putpixel((x, y), rvb(palette[c]))
    return im


def bloc(graine=41):
    """Le fumier : une terre brune et grasse, de la paille écrasée dedans, quelques creux sombres. Le
    dessin se raccorde de bord à bord."""
    h = random.Random(graine)
    base = ["#4a3520", "#553d25", "#5f452a", "#432f1c", "#6a4e30"]
    im = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            im.putpixel((x, y), rvb(h.choice(base), h.uniform(0.92, 1.05)))
    paille = ["#b8923a", "#a07b26", "#c9a850", "#8a6a24"]
    for _ in range(11):
        x, y, n = h.randrange(16), h.randrange(16), h.randint(2, 4)
        dx, dy = h.choice([(1, 0), (1, 1), (1, -1), (0, 1)])
        c = h.choice(paille)
        for k in range(n):
            im.putpixel(((x + k * dx) % 16, (y + k * dy) % 16), rvb(c, 1.0 - 0.08 * k))
    for _ in range(9):
        x, y = h.randrange(16), h.randrange(16)
        im.putpixel((x, y), rvb("#2c1d10"))
        im.putpixel(((x + 1) % 16, y), rvb("#37261a"))
    return im


def couverture_portee(graine=7):
    """La couverture sur le cheval : la couche « horse_body » (64 x 64), corps du modèle du cheval seul
    (pavé de 10 x 10 x 22 déplié en 0, 32) : le dos et les deux flancs, sans le ventre ni le poitrail.
    Laine rouge usée, bandes de laine écrue, ourlet sombre. Le dessin est le même d'avant en arrière :
    le dos et les flancs se raccordent quel que soit le sens du déplié."""
    h = random.Random(graine)
    im = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    p = COUVERTURE

    def fil(z, bord):
        """La couleur au rang `z` (0 à 21, du poitrail à la croupe) ; `bord` : l'ourlet du bas."""
        if bord or z in (3, 18):
            c = p["n"]
        elif z in (6, 7, 14, 15):
            c = p["b"] if z in (6, 15) else p["c"]
        else:
            c = h.choice([p["m"], p["m"], p["l"], p["d"]])
        return rvb(c, h.uniform(0.9, 1.06))

    # Le dos : x de 22 à 31, y de 32 à 53 (la croupe en haut du déplié).
    for z in range(3, 19):
        for x in range(10):
            im.putpixel((22 + x, 32 + z), fil(z, False))
    # Les flancs : 22 de long, 7 rangs couverts sur 10, un ourlet au bas.
    for u0 in (0, 32):
        for u in range(22):
            if 3 <= u <= 18:
                for y in range(7):
                    im.putpixel((u0 + u, 54 + y), fil(u, y == 6))
    return im


if __name__ == "__main__":
    # Une planche de contrôle, agrandie dix fois : python outils/dessins_animaux.py <image.png>
    import sys
    images = [objet(i) for i in OBJETS] + [bloc()]
    planche = Image.new("RGBA", (170 * len(images) + 660, 660), (120, 120, 120, 255))
    for i, im in enumerate(images):
        g = im.resize((160, 160), Image.NEAREST)
        planche.paste(g, (170 * i, 5), g)
    g = bloc().resize((160, 160), Image.NEAREST)
    for x in range(3):
        planche.paste(g, (160 * x, 200))
        planche.paste(g, (160 * x, 360))
    g = couverture_portee().resize((640, 640), Image.NEAREST)
    planche.paste(g, (170 * len(images), 10), g)
    planche.save(sys.argv[1])
