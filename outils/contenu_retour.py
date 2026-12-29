"""Contenu du lot « partir et revenir » : paillasse et sac de couchage (dessins, modèles, recettes,
butins), textes du retour garanti, de la nuit et du couchage. Appelé par `contenu.py`, qui passe ses
propres outils (`c`) : une seule écriture des recettes, des objets et des langues.

Les dessins sont faits ici, à la main (grilles) et par bruit fixe : aucun fichier d'un autre jeu.
"""
import random

from PIL import Image

NS = "realistic_survival"

# ---------------------------------------------------------------- dessins

# Le sac : toile brune usée, laine écrue, sangles de cuir ; la paillasse : paille, toile bise, bois gris.
COULEURS = {
    ".": None,
    "o": "#2f2214", "O": "#443220",                                   # contour
    "a": "#5f5236", "b": "#736442", "c": "#87764f", "d": "#9a895f",   # toile du sac, du sombre au clair
    "l": "#cfc3a6", "L": "#e2d8bf", "m": "#b3a688",                   # laine écrue
    "s": "#5a3a22", "S": "#7a5233", "g": "#a9a08c",                   # sangle, boucle
    "p": "#b8912f", "P": "#d3ad45", "q": "#8f6d20", "Q": "#e6c766",   # paille
    "w": "#5c4a36", "W": "#77624a", "x": "#46382a",                   # bois vieilli
    "t": "#b7a98a", "T": "#cbbfa2", "u": "#978a6c",                   # toile bise
}

ICONE_SAC = """
................
................
................
...oooooooooo...
..obccsScccSso..
.oLLobbsSbbbSsoo
.oLllobbsSbbbSso
oLlmmlobsSbbbSso
oLlmamlobSbbbbSo
oLlmmllobSsbbbSo
oLllllLoabSsaaSo
.oLllLoaaaSsaaSo
.ooLLooaaaaSaaso
..ooooooooooooo.
................
................
""".strip().split("\n")

ICONE_PAILLASSE = """
................
................
................
...oooooooooooo.
..oTTTTPQPPQPPQo
.oTTtTpPPQPPpPQo
.oTtTTPPpPQPPPqo
oTTTtpPQPPPpPPqo
oTtTPPPPpPPQPqqo
oqqupqqpqqpqqqxo
oWWWWWWWWWWWWwxo
owwxwwwwxwwwwxo.
oxoooooooooooxo.
oo..........oo..
................
................
""".strip().split("\n")


def grille(lignes):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, ligne in enumerate(lignes):
        assert len(ligne) == 16, (y, ligne)
        for x, k in enumerate(ligne):
            if COULEURS[k]:
                im.putpixel((x, y), rvb(COULEURS[k]))
    return im


def rvb(h, f=1.0):
    return tuple(min(255, int(int(h[i:i + 2], 16) * f)) for i in (1, 3, 5)) + (255,)


def toile(couleurs, graine, usure=0.10):
    """Une étoffe usée de 16 × 16 : trame serrée, plis larges, quelques points râpés."""
    h = random.Random(graine)
    im = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            k = couleurs[1 + ((x + y) % 2)] if h.random() > 0.35 else couleurs[1]
            if h.random() < usure:
                k = couleurs[h.choice((0, -1))]
            im.putpixel((x, y), rvb(COULEURS[k]))
    return im


def paille(graine):
    """Des brins couchés, en travers et en biais."""
    h = random.Random(graine)
    im = Image.new("RGBA", (16, 16), rvb(COULEURS["p"]))
    for _ in range(46):
        x, y, n, k = h.randrange(16), h.randrange(16), h.randrange(3, 7), h.choice("pPPQq")
        pente = h.choice((0, 0, 1, -1))
        for i in range(n):
            im.putpixel(((x + i) % 16, (y + pente * (i // 2)) % 16), rvb(COULEURS[k]))
    return im


def rectangle(im, x0, y0, x1, y1, k):
    for y in range(y0, y1):
        for x in range(x0, x1):
            im.putpixel((x, y), rvb(COULEURS[k]))


def coller(im, source, x0, y0, x1, y1):
    im.paste(source.crop((x0, y0, x1, y1)), (x0, y0))


def dessins_du_sac():
    laine = toile("mlLl", 11, 0.12)
    corps = toile("abcd", 12)
    # La tête : l'ouverture de laine, le rabat replié et sa couture, puis la toile.
    tete = corps.copy()
    coller(tete, laine, 2, 1, 14, 9)
    for x in range(2, 14):
        tete.putpixel((x, 9), rvb(COULEURS["m"]))
        tete.putpixel((x, 10), rvb(COULEURS["O" if x % 2 else "a"]))
    # Le pied : la fermeture de cuir au milieu, un bout renforcé, une pièce recousue.
    pied = corps.copy()
    for im, y0 in ((tete, 11), (pied, 0)):
        for y in range(y0, 16 if im is tete else 12):
            im.putpixel((7, y), rvb(COULEURS["s"]))
            im.putpixel((8, y), rvb(COULEURS["S" if y % 3 else "g"]))
    rectangle(pied, 1, 12, 15, 15, "a")
    for x in range(2, 14, 2):
        pied.putpixel((x, 12), rvb(COULEURS["O"]))
    rectangle(pied, 11, 4, 14, 7, "d")
    for x, y in ((11, 4), (13, 4), (11, 6), (13, 6)):
        pied.putpixel((x, y), rvb(COULEURS["O"]))
    cote = toile("aabc", 13)
    for x in range(16):
        cote.putpixel((x, 13), rvb(COULEURS["d" if x % 5 else "c"]))
        cote.putpixel((x, 15), rvb(COULEURS["O"]))
    return {"head": tete, "foot": pied, "side": cote, "pillow": laine}


def dessins_de_la_paillasse():
    brins, bise = paille(21), toile("utTt", 22, 0.12)
    tete, pied = brins.copy(), brins.copy()
    coller(tete, bise, 2, 1, 14, 7)
    for x in range(2, 14):
        tete.putpixel((x, 7), rvb(COULEURS["u"]))
        tete.putpixel((x, 8), rvb(COULEURS["q"]))
    # Deux liens de ficelle tiennent la paille.
    for im, y in ((tete, 13), (pied, 4), (pied, 11)):
        for x in range(16):
            im.putpixel((x, y), rvb(COULEURS["S" if x % 3 else "s"]))
    cote = brins.copy()
    for x in range(16):
        cote.putpixel((x, 11), rvb(COULEURS["Q" if x % 4 else "P"]))
        cote.putpixel((x, 13), rvb(COULEURS["q"]))
    h = random.Random(23)
    bois = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            k = "x" if y % 5 == 4 else ("W" if h.random() < 0.55 else "w")
            bois.putpixel((x, y), rvb(COULEURS[k], h.choice((0.94, 1.0, 1.05))))
    return {"head": tete, "foot": pied, "side": cote, "wood": bois}


# ---------------------------------------------------------------- blocs

# (identifiant, hauteur, boîtes de la tête, du pied) : une boîte = (de, à, dessus, flancs).
def boites(nom):
    if nom == "sleeping_bag":
        return ([((1, 0, 1), (15, 3, 16), "head", "side"), ((3, 3, 2), (13, 4, 7), "pillow", "pillow")],
                [((1, 0, 0), (15, 3, 15), "foot", "side")])
    return ([((0, 0, 0), (16, 2, 16), "wood", "wood"), ((1, 2, 1), (15, 5, 16), "head", "side")],
            [((0, 0, 0), (16, 2, 16), "wood", "wood"), ((1, 2, 0), (15, 5, 15), "foot", "side")])


def modele(c, nom, moitie, elements, textures):
    faces_de = lambda x0, y0, z0, x1, y1, z1, dessus, flanc: {  # noqa: E731
        "up": {"texture": f"#{dessus}", "uv": [x0, z0, x1, z1]},
        "down": {"texture": f"#{flanc}", "uv": [x0, z0, x1, z1]},
        **{f: {"texture": f"#{flanc}", "uv": [x0, 16 - y1, x1, 16 - y0]} for f in ("north", "south")},
        **{f: {"texture": f"#{flanc}", "uv": [z0, 16 - y1, z1, 16 - y0]} for f in ("east", "west")},
    }
    c.ecrire(c.ASSETS / "models" / "block" / f"{nom}_{moitie}.json", {
        "parent": "minecraft:block/block",
        "textures": {**{t: f"{NS}:block/{nom}_{t}" for t in textures}, "particle": f"{NS}:block/{nom}_side"},
        "elements": [{"from": list(de), "to": list(a), "faces": faces_de(*de, *a, dessus, flanc)}
                     for de, a, dessus, flanc in elements]})


BLOCS = {
    "sleeping_bag": ("Sac de couchage", "Sleeping Bag", ICONE_SAC, dessins_du_sac),
    "straw_mattress": ("Paillasse", "Straw Mattress", ICONE_PAILLASSE, dessins_de_la_paillasse),
}
ROTATION = {"north": 0, "east": 90, "south": 180, "west": 270}


def blocs(c):
    for nom, (_, _, icone, dessiner) in BLOCS.items():
        images = dessiner()
        for t, im in images.items():
            c.image(f"{nom}_{t}", im)
        for moitie, elements in zip(("head", "foot"), boites(nom)):
            modele(c, nom, moitie, elements, images)
        c.ecrire(c.ASSETS / "blockstates" / f"{nom}.json", {"variants": {
            f"facing={d},part={m}": {"model": f"{NS}:block/{nom}_{m}", **({"y": y} if y else {})}
            for d, y in ROTATION.items() for m in ("foot", "head")}})
        c.ecrire(c.ASSETS / "items" / f"{nom}.json",
                 {"model": {"type": "minecraft:model", "model": f"{NS}:item/{nom}"}})
        c.ecrire(c.ASSETS / "models" / "item" / f"{nom}.json",
                 {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{nom}"}})
        dest = c.ASSETS / "textures" / "item" / f"{nom}.png"
        dest.parent.mkdir(parents=True, exist_ok=True)
        grille(icone).save(dest)
    # La paillasse tombe comme un lit, par sa tête ; le sac n'a pas de butin : le code le rend avec sa
    # doublure (`jeu::couchage::appliquer`).
    c.ecrire(c.DATA / "loot_table" / "blocks" / "straw_mattress.json", {
        "type": "minecraft:block",
        "pools": [{"rolls": 1, "condition": {"type": "minecraft:survives_explosion"}, "entries": [
            {"type": "minecraft:item", "name": f"{NS}:straw_mattress", "condition": {
                "type": "minecraft:match_block", "blocks": f"{NS}:straw_mattress", "state": {"part": "head"}}}]}],
        "random_sequence": f"{NS}:blocks/straw_mattress",
    })
    c.ecrire(c.DATA / "loot_table" / "blocks" / "sleeping_bag.json",
             {"type": "minecraft:block", "pools": [], "random_sequence": f"{NS}:blocks/sleeping_bag"})
    # Des lits pour le jeu : l'orientation du dormeur se lit sur cette étiquette.
    for sorte in ("block", "item"):
        c.ecrire(c.MOD / "data" / "minecraft" / "tags" / sorte / "beds.json",
                 {"replace": False, "values": c.facultatifs(f"{NS}:{b}" for b in BLOCS)})


def recettes(c):
    """Trois pailles sur trois planches ; le sac : trois laines ou toiles de lin, deux fourrures ou une
    doublure de duvet (8 plumes : elles ne tiennent pas dans la grille avec le reste), une ficelle."""
    c.avec_forme("straw_mattress", ["SSS", "PPP"], {"S": f"{NS}:straw", "P": "#minecraft:planks"}, f"{NS}:straw_mattress")
    # La toile de lin et la doublure de duvet viennent du lot des animaux : facultatives.
    c.ecrire(c.DATA / "tags" / "item" / "toile_a_sac.json",
             {"replace": False, "values": ["#minecraft:wool"] + c.facultatifs([f"{NS}:linen_cloth"])})
    c.ecrire(c.DATA / "tags" / "item" / "duvet_a_sac.json",
             {"replace": False, "values": c.facultatifs([f"{NS}:down_lining"])})
    toile_a_sac = [f"#{NS}:toile_a_sac"] * 3
    c.sans_forme("sleeping_bag", toile_a_sac + [f"{NS}:fur"] * 2 + ["minecraft:string"], f"{NS}:sleeping_bag")
    c.sans_forme("sleeping_bag_duvet", toile_a_sac + [f"#{NS}:duvet_a_sac", "minecraft:string"], f"{NS}:sleeping_bag")
    # Le patron qui pose et reprend doublure et enduit : le code décide (`jeu::couchage::Patron`).
    c.ecrire(c.DATA / "recipe" / "doubler_un_sac.json", {"type": f"{NS}:couchage"})


def onglets(fonctionnels):
    return [(b, fonctionnels) for b in BLOCS]


# ---------------------------------------------------------------- textes

MESSAGES = {
    # Le retour garanti.
    "retour_maison": ("Maison : %s, %s", "Home: %s, %s"),
    "retour_portail": ("Portail : %s, %s", "Portal: %s, %s"),
    "retour_pret": ("Votre boussole indique la maison.", "Your compass points home."),
    "retour_pret_ou": ("Votre boussole indique la maison : %s.", "Your compass points home: %s."),
    "retour_demenage": ("Si vous avez déménagé, posez la magnétite dans la nouvelle maison.",
                        "If you have moved, place the lodestone in your new home."),
    "retour_consigne": ("Posez la magnétite chez vous, puis faites un clic droit dessus avec la boussole.",
                        "Place the lodestone at home, then use the compass on it."),
    "retour_donne_deux": ("Pour être sûr de rentrer, vous recevez une magnétite et une boussole.",
                          "To be sure you can get home, you receive a lodestone and a compass."),
    "retour_donne_magnetite": ("Pour être sûr de rentrer, vous recevez une magnétite.",
                               "To be sure you can get home, you receive a lodestone."),
    "retour_donne_boussole": ("Pour être sûr de rentrer, vous recevez une boussole.",
                              "To be sure you can get home, you receive a compass."),
    "retour_boussole_donnee": ("Vous recevez une boussole déjà reliée à la maison.",
                               "You receive a compass already bound to your home."),
    "retour_boussole_retrouvee": ("Votre boussole était perdue : en voici une autre, déjà reliée à la maison.",
                                  "Your compass was lost: here is another one, already bound to your home."),
    "retour_boussole_a_refaire": ("Votre boussole a déjà été remplacée cette saison : retrouvez-la, ou fabriquez-en une et "
                                  "reliez-la à votre magnétite. Le prochain présage vous rendra ce qui vous manque.",
                                  "Your compass was already replaced this season: find it, or craft one and bind it to your "
                                  "lodestone. The next omen will give back what you lack."),
    "retour_magnetite_a_refaire": ("Votre magnétite n'est ni posée chez vous ni dans votre sac : retrouvez-la, ou fabriquez-en "
                                   "une. Le prochain présage vous rendra ce qui vous manque.",
                                   "Your lodestone is neither placed at home nor in your bag: find it, or craft one. The next "
                                   "omen will give back what you lack."),
    "retour_magnetite_posee": ("Faites un clic droit sur la magnétite avec la boussole pour la relier.",
                               "Use the compass on the lodestone to bind it."),
    "retour_magnetite_cassee": ("Votre boussole n'indique plus la maison : reposez la magnétite et reliez-la de nouveau.",
                                "Your compass no longer points home: place the lodestone again and bind it."),
    "retour_demi_tour": ("Demi-tour : il reste juste assez de jour pour rentrer (%s, %s).",
                         "Time to turn back: there is just enough daylight left to get home (%s, %s)."),
    "marche_pres": ("tout près", "close by"),
    "marche_minutes": ("quelques minutes de marche", "a few minutes' walk"),
    "marche_quart": ("un quart de journée de marche", "a quarter day's walk"),
    "marche_demi": ("une demi-journée de marche", "half a day's walk"),
    "marche_un_jour": ("un jour de marche", "a day's walk"),
    "marche_un_jour_et_demi": ("un jour et demi de marche", "a day and a half's walk"),
    "marche_jours": ("%s jours de marche", "%s days' walk"),
    "marche_jours_et_demi": ("%s jours et demi de marche", "%s and a half days' walk"),
    "cap_nord": ("nord", "north"),
    "cap_nord_est": ("nord-est", "northeast"),
    "cap_est": ("est", "east"),
    "cap_sud_est": ("sud-est", "southeast"),
    "cap_sud": ("sud", "south"),
    "cap_sud_ouest": ("sud-ouest", "southwest"),
    "cap_ouest": ("ouest", "west"),
    "cap_nord_ouest": ("nord-ouest", "northwest"),
    "cmd_boussole_prete": ("Retour : prêt, la boussole indique la maison.", "Return: ready, the compass points home."),
    "cmd_boussole_a_relier": ("Retour : il reste à poser la magnétite chez vous, à moins de 64 blocs du lit, et à y relier la boussole.",
                              "Return: place the lodestone at home, within 64 blocks of your bed, and bind the compass to it."),
    "cmd_boussole_perdue": ("Retour : la magnétite est en place, il manque la boussole.",
                            "Return: the lodestone is in place, the compass is missing."),
    "cmd_boussole_manque": ("Retour : il manque la magnétite, la boussole, ou les deux.",
                            "Return: the lodestone, the compass, or both are missing."),
    "cmd_boussole_maison": ("Magnétite en %s %s %s, à %s blocs, %s.", "Lodestone at %s %s %s, %s blocks away, %s."),
    "cmd_boussole_suivie": ("Une boussole perdue sera remplacée au lever du jour, une fois par saison.",
                             "A lost compass will be replaced at sunrise, once per season."),
    "cmd_boussole_pas_suivie": ("Aucun présage encore : /survie boussole donner agit comme un présage.",
                                "No omen yet: /survie boussole donner acts as one."),
    # La nuit.
    "nuit_au_chaud": ("Vous avez bien dormi, au chaud.", "You slept well, in the warmth."),
    "nuit_chambre_froide": ("La chambre est froide : %s °C au réveil.", "The bedroom is cold: %s °C on waking."),
    "nuit_dehors_froide": ("La nuit a été froide : %s °C au réveil.", "It was a cold night: %s °C on waking."),
    "nuit_gele": ("Vous vous réveillez gelé : %s °C.", "You wake up freezing: %s °C."),
    "nuit_gel_protege": ("Il gèle (%s °C), mais votre couchage vous a gardé au chaud : %s °C.",
                         "It is freezing (%s °C), but your bedding kept you warm: %s °C."),
    "nuit_reveil_froid": ("Le froid vous réveille en pleine nuit : %s °C. Allumez un feu avant de vous recoucher.",
                          "The cold wakes you in the middle of the night: %s °C. Light a fire before going back to sleep."),
    "nuit_trop_froid": ("Vous avez trop froid pour dormir : réchauffez-vous d'abord.",
                        "You are too cold to sleep: warm up first."),
    "nuit_annoncee": ("Cette nuit, chambre à %s °C : doublez votre lit ou rallumez le feu.",
                      "Tonight the bedroom will drop to %s °C: line your bed or relight the fire."),
    # Le couchage.
    "couchage_etat": ("%s, %s : tient chaud jusqu'à %s °C.", "%s, %s: keeps you warm down to %s °C."),
    "couchage_lit": ("Lit", "Bed"),
    "couchage_paillasse": ("Paillasse", "Straw mattress"),
    "couchage_sac": ("Sac de couchage", "Sleeping bag"),
    "couches_aucune": ("sans doublure", "no lining"),
    "couches_enduit": ("avec enduit, sans doublure", "coated, no lining"),
    "couches_laine": ("doublure de laine", "wool lining"),
    "couches_laine_enduit": ("doublure de laine et enduit", "wool lining and coating"),
    "couches_fourrure": ("doublure de fourrure", "fur lining"),
    "couches_fourrure_enduit": ("doublure de fourrure et enduit", "fur lining and coating"),
    "couches_duvet": ("doublure de duvet", "down lining"),
    "couches_duvet_enduit": ("doublure de duvet et enduit", "down lining and coating"),
    "couchage_deja": ("Ce couchage a déjà cette couche : retirez-la avec des cisailles.", "This bedding already has one: shears take it off."),
    "couchage_rien_a_reprendre": ("Il n'y a rien à retirer sur ce couchage.", "There is nothing to take off this bedding."),
    "couchage_une_nuit": ("Ce lit de paille ne tient qu'une nuit : une doublure y serait perdue.",
                          "This straw bed only lasts one night: a lining would be lost."),
    "couchages_chunk_plein": ("Trop de couchages doublés dans ce tronçon de 16 × 16 blocs.",
                              "Too much lined bedding in this 16 × 16 block section."),
    "sac_sol_plat": ("Le sac de couchage se déroule sur un sol plat.", "The sleeping bag needs flat ground."),
}

INFOBULLES = {
    "couchage_froid": ("Tient chaud jusqu'à %s °C, au sec", "Keeps you warm down to %s °C, when dry"),
    "couchage_couches": ("Avec : %s", "With: %s"),
    "couchage_doubler": ("Doublure de laine : %s °C ; de fourrure ou de duvet : %s °C", "Lined with wool: %s °C; with fur or down: %s °C"),
    "sac_geste": ("Se déroule au sol, se range d'un clic ; ne change pas votre point de réapparition.",
                  "Unrolls on the ground, packs up with a click; does not change your respawn point."),
    "presage": ("Donnée par le présage : une seule à la fois.", "Given by the omen: only one at a time."),
}


def textes(c):
    langues = c.textes_de(MESSAGES)
    for cle, (fr, en) in INFOBULLES.items():
        langues["fr_fr"][f"infobulle.{NS}.{cle}"] = c.insecables(fr)
        langues["en_us"][f"infobulle.{NS}.{cle}"] = c.insecables_en(en)
    for nom, (fr, en, *_) in BLOCS.items():
        langues["fr_fr"][f"block.{NS}.{nom}"] = fr
        langues["en_us"][f"block.{NS}.{nom}"] = en
    return langues
