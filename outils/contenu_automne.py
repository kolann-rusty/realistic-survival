"""Objets, blocs, textes et recettes de la partie « automne » des cartes. Appelé par `contenu.py`, dont `c` est le module.
Même organisation que `contenu_retour.py`."""
from PIL import Image

# ---------------------------------------------------------------- le bois vermoulu

# Un tronçon fendu, gris et percé, que le champignon ronge ; la lumière vient d'en haut à gauche.
BOIS = {
    "o": "#2b2119", "d": "#4d3f33", "m": "#6b5a49", "l": "#87755f", "h": "#a3917a",   # l'écorce morte
    "c": "#9c8768", "e": "#b8a382", "r": "#7d6a50",                                   # la coupe, ses cernes
    "t": "#1b140f",                                                                   # les trous
    "v": "#6f7a4a", "w": "#929c64",                                                   # le champignon
}
VERMOULU = [
    "................",
    "..........ooo...",
    "........oolhmo..",
    "......oolhlmmdo.",
    "....oolhltlmwdo.",
    "...olhllmmdvwdo.",
    "..ooohlmtmmmvdo.",
    ".oececolmmdtmdo.",
    "oecrrceolmmmddo.",
    "ocrtercolwmmdo..",
    "oerecrcovvwdo...",
    "ocerrecomvdo....",
    ".ocecetoddo.....",
    "..ooccoooo......",
    "....oo..........",
    "................",
]


def dessin(grille, palette):
    assert len(grille) == 16 and all(len(r) == 16 for r in grille)
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, rang in enumerate(grille):
        for x, k in enumerate(rang):
            if k != ".":
                im.putpixel((x, y), tuple(int(palette[k][i:i + 2], 16) for i in (1, 3, 5)) + (255,))
    return im


def table(c):
    # Le bâton pour gabarit : il brûle aussi mal que lui.
    return [("worm_eaten_wood", "minecraft:stick", None, {}, dessin(VERMOULU, BOIS), "Bois vermoulu", "Worm-Eaten Wood", c.INGREDIENTS)]


# ---------------------------------------------------------------- textes

# clé : (français, anglais)
MESSAGES = {
    "cartes_revele": ("Une structure encore inconnue :", "A structure you had not found yet:"),
    # Les rhumatismes.
    "automne_raide": ("Mouillé, vous avez les articulations raides : vous minez moins vite et ne courez plus. Séchez-vous.",
                      "Soaked, your joints stiffen: you mine slower and cannot run. Dry off."),
    "automne_souple": ("Vous êtes assez sec : vos articulations se dénouent.", "You are dry enough: your joints loosen."),
    "automne_etuve_perdue": ("Coup de chaleur : l'étuve est à reprendre du début.", "Heatstroke: the Steam Room has to start over."),
    # Le mal du noir.
    "automne_noir_avis": ("Presque pas de lumière aujourd'hui. Encore un jour avec moins de %s min de "
                          "lumière du jour, et le mal du noir vous gagnera.",
                          "Hardly any daylight today. One more day with less than %s min of it, and the dark sickness takes you."),
    "automne_noir": ("Deux jours sans voir le jour : la fatigue s'installe, repas et sommeil ne vous réconfortent plus. Passez %s min dehors en plein jour.",
                     "Two days without daylight: weariness sets in, meals and sleep no longer comfort you. Spend %s min outside in broad daylight."),
    "automne_noir_passe": ("La lumière du jour vous remet d'aplomb.", "Daylight puts you back on your feet."),
    "automne_baies": ("Lianes lumineuses autour de votre lit : %s sur %s.", "Glowing vines around your bed: %s of %s."),
    "automne_baies_loin": ("Pour chasser le mal du noir, plantez ces baies à moins de %s blocs de votre lit.",
                           "To chase the dark sickness away, plant these berries within %s blocks of your bed."),
    # La brume.
    "automne_phare_bas": ("Trop bas pour un phare : placez ce feu au-dessus de Y 100 et de vos toits.",
                          "This fire is too low for a lighthouse: above Y 100, and above your roofs."),
    "automne_phare_loin": ("Ce feu est trop loin : on ne le verrait pas de chez vous. 160 blocs au plus.",
                           "This fire is too far: it could not be seen from your home. 160 blocks at most."),
    "automne_phare_cache": ("De chez vous, ce feu est caché : dégagez la vue ou placez-le plus haut.",
                            "From your home, this fire is hidden: clear the view, or raise it."),
    # Les grandes tempêtes.
    "automne_tempete_deux_jours": ("Le ciel se charge : grande tempête dans deux jours, jusqu'à %s km/h. Rentrez vos bêtes.",
                                   "The sky is building up: a great storm in two days, up to %s km/h. Bring your animals in."),
    "automne_tempete_demain": ("Grande tempête demain, jusqu'à %s km/h. Rentrez vos bêtes.",
                               "Great storm tomorrow, up to %s km/h. Bring your animals in."),
    "automne_tempete_ce_jour": ("La grande tempête est pour ce matin, jusqu'à %s km/h. Les bêtes restées dehors vont s'affoler.",
                                "The great storm hits this morning, up to %s km/h. Animals left outside will panic."),
    "automne_betes_affolees": ("La tempête affole vos bêtes restées dehors : un toit ou un mur au vent les protège.",
                               "The storm panics your animals left outside: a roof or a windward wall protects them."),
    "automne_mat_bas": ("Pour lire le vent, il faut un sommet de montagne, au-dessus de Y 160.",
                        "To read the wind, you need a mountain peak, above Y 160."),
    "automne_mat_calme": ("La bannière pend : %s km/h de vent, il en faut 60.", "The banner hangs limp: %s km/h of wind, 60 are needed."),
    "automne_mat_demain": ("Une seule lecture du vent par jour : revenez demain.", "Only one wind reading a day: come back tomorrow."),
    # La moisissure.
    "automne_moisi_grille": ("Cela sent le moisi : grain, pain et farine se gâtent plus vite dans cette "
                             "pièce fermée. Il y faut une grille en cuivre.",
                             "It smells of mould: grain, bread and flour spoil faster in this closed room. It needs a copper grate."),
    "automne_moisi_air": ("Cela sent le moisi : l'air de cette pièce est vicié (moins de 90 %), le grain s'y gâte plus vite.",
                          "It smells of mould: the air in this room is stale (below 90%), and grain spoils faster."),
    # Les rats.
    "automne_rats_terre": ("Les rats sont passés cette nuit : grain et pain mangés : %s, coffres touchés : "
                           "%s. Celui en %s est posé sur la terre : mettez-le sur de la pierre ou du bois.",
                           "Rats came last night: %s grain and bread eaten, chests hit: %s. The one at %s sits on earth: put it on stone or wood."),
    "automne_rats_porte": ("Les rats sont passés cette nuit : grain et pain mangés : %s, coffres touchés : "
                           "%s. Celui en %s est dans une pièce ouverte : fermez la porte.",
                           "Rats came last night: %s grain and bread eaten, chests hit: %s. The one at %s is in an open place: shut the door."),
    "automne_rats_chat": ("Votre chat a fait sa ronde cette nuit : le grain est intact.", "Your cat made its rounds last night: the grain is untouched."),
    "automne_chat_village": ("Ce chat vous suit. Ramenez-le vivant chez vous, à moins de 32 blocs de votre magnétite (de votre lit si vous n'en avez pas).",
                             "This cat follows you. Bring it home alive, within 32 blocks of your lodestone (or your bed if you have none)."),
    # Le mal du bois.
    "automne_vermoulu": ("Ce tronc est vermoulu : plus de planches, à peine de quoi brûler. Les arbres des climats chauds, ceux du Nether et le bois des mines restent sains.",
                         "This trunk is worm-eaten: no more planks, barely enough to burn. Trees of warm climates, those of the Nether and mine timber stay sound."),
    "automne_bois_rien": ("Le mal du bois est passé, ou cet objet date d'une autre année : il ne sert plus.",
                          "The wood blight is over, or this item is from another year: it is of no more use."),
    "automne_souche_geste": ("Allumez un feu de camp dans la mine abandonnée, puis posez-y la souche.",
                             "Light a campfire in the abandoned mine, then put the stump on it."),
    "automne_souche_eteint": ("Ce feu est éteint : rallumez-le d'abord.", "This fire is out: light it first."),
    "automne_souche_mine": ("La souche se brûle sur place : dans une mine abandonnée.", "The stump must burn on the spot: inside an abandoned mine."),
    "automne_souche_deja": ("Une souche brûle déjà.", "A stump is already burning."),
    "automne_souche_brule": ("La souche mère brûle. Tenez le feu 3 min, à moins de 24 blocs : les araignées n'aiment pas cela.",
                             "The mother stump burns. Hold the fire for 3 min, within 24 blocks: the spiders do not like it."),
    "automne_souche_reste": ("Le feu tient\u00a0: encore %s\u00a0s.", "The fire holds: %s s to go."),
    "automne_souche_perdue": ("Le feu est mort avant la souche : elle est tombée à côté. Rallumez un feu de "
                              "camp, le temps déjà écoulé reste acquis.",
                              "The fire died before the stump did: it fell beside it. Light a campfire again, the time already held counts."),
    "automne_remede_geste": ("Clic droit sur une pousse d'arbre pour l'arroser.", "Right-click a tree sapling to water it."),
    "automne_pousse": ("Pousse arrosée : %s sur %s.", "Sapling watered: %s of %s."),
    "automne_pousse_deja": ("Cette pousse a déjà eu son remède.", "This sapling has had its remedy already."),
    # Les pillards.
    "automne_cor": ("Un cor sonne au loin. Les pillards viendront demain, à la nuit tombée : fermez les enclos, descendez les vivres à plus de 8 blocs sous terre.",
                    "A horn sounds in the distance. The pillagers will come tomorrow at nightfall: shut the pens, take the food more than 8 blocks underground."),
    "automne_pillards_paisible": ("Le monde est en Paisible : les pillards ne viendront pas demain.",
                                  "The world is on Peaceful: the pillagers will not come tomorrow."),
    "automne_pillards_arrivent": ("Les pillards arrivent, %s de la maison !", "Pillagers are coming, %s of the house!"),
    "automne_pillards_repousses": ("La patrouille est repoussée : ils n'ont rien pris.", "The patrol is beaten back: they took nothing."),
    "automne_pillards_coffre": ("Les pillards ont forcé le coffre en %s (vivres volés : %s). À plus de 8 "
                                "blocs sous terre, ils ne les auraient pas trouvés.",
                                "The pillagers forced the chest at %s: %s food items gone. More than 8 blocks underground, they would not have found them."),
    "automne_pillards_coffre_voisin": ("Les pillards ont forcé un coffre de la maison (vivres volés : %s).",
                                       "The pillagers forced a chest of the house: %s food items gone."),
    "automne_pillards_bete": ("Un pillard emmène une bête (%s) dont l'enclos était ouvert. Rattrapez-le !",
                              "A pillager is taking an animal (%s) whose pen was open. Catch him!"),
    "automne_pillards_chien": ("Votre chien a donné l'alerte : ils n'ont pas osé approcher des bêtes.",
                               "Your dog raised the alarm: they did not dare come near the animals."),
    "automne_pillards_rien": ("Les pillards n'ont rien trouvé à prendre et s'en vont.", "The pillagers found nothing to take and leave."),
    "automne_pillards_rattrapes": ("Le voleur n'ira pas plus loin : ce qu'il emportait est au sol.", "The thief will go no further: what he carried is on the ground."),
    "automne_pillards_partis": ("Les pillards sont loin, avec leur butin.", "The pillagers are gone, with their loot."),
    # Le bon cap.
    "automne_revele": ("Le bon cap vous révèle un lieu : %s, %s de la maison, à %s blocs. Il est noté au carnet.",
                       "The Right Heading reveals a place: %s, %s of home, %s blocks away. It is noted in the notebook."),
    # /survie automne.
    "cmd_automne_tempetes": ("Grandes tempêtes : jours %s", "Great storms: days %s"),
    "cmd_automne_patrouille": ("Prochaine patrouille : au soir du jour %s", "Next patrol: evening of day %s"),
    "cmd_automne_noir": ("Lumière du jour\u00a0: %s\u00a0s aujourd'hui, il en faut %s\u00a0; jours sombres de suite\u00a0: %s",
                         "Daylight: %s s today, %s needed; dark days in a row: %s"),
    "cmd_automne_bois": ("Souche au feu : %s ; pousses arrosées : %s", "Stump on fire: %s; saplings watered: %s"),
    "cmd_automne_rien": ("Aucune carte d'automne à suivre.", "No autumn card to follow."),
    "cmd_automne_inconnu": ("Essais possibles : cor, pillards, rats.", "Possible tests: cor, pillards, rats."),
    "cmd_automne_inactive": ("« %s » n'est pas en cours : /survie cartes poser, puis commencer.",
                             "“%s” is not in effect: /survie cartes poser, then commencer."),
    "cmd_automne_paisible": ("Le monde est en Paisible : les pillards ne viennent pas.",
                             "The world is on Peaceful: the pillagers do not come."),
    "cmd_automne_fait": ("C'est lancé.", "Launched."),
}

INFOBULLES = {
    "worm_eaten_wood": ("Rongé par le mal du bois : brûle mal, donne des bâtons, pas de planches.",
                        "Eaten away by the wood blight: burns poorly, makes sticks, not planks."),
    "bon_sel": ("Bon sel : se garde 50 % plus longtemps.", "Good salt: keeps 50% longer."),
    "bon_sel_double": ("Bon sel : se garde deux fois plus longtemps.", "Good salt: keeps twice as long."),
}


def objets(c):
    """Écrit les objets et rend leurs langues, comme `c.objets_animaux()`, ou un dictionnaire vide."""
    return c.objets_declares(table(c))


def onglets(c):
    """[(identifiant du bloc, onglet du mode créatif)]."""
    return [(o[0], o[-1]) for o in table(c)]


def textes(c):
    # Un « % » seul se double : le jeu lit un modèle (« %s » reste).
    def modele(t):
        return t.replace(" %)", " %%)").replace("90%)", "90%%)").replace(" % ", " %% ").replace("50% ", "50%% ")

    langues = c.textes_de({k: (modele(fr), modele(en)) for k, (fr, en) in MESSAGES.items()})
    for cle, (fr, en) in INFOBULLES.items():
        langues["fr_fr"][f"infobulle.{c.NS}.{cle}"] = c.insecables(modele(fr))
        langues["en_us"][f"infobulle.{c.NS}.{cle}"] = c.insecables_en(modele(en))
    return langues


def blocs(c):
    pass


def recettes(c):
    c.sans_forme("stick_from_worm_eaten_wood", [f"{c.NS}:worm_eaten_wood"], "minecraft:stick", 2)
