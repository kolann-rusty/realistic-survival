"""Écrit les fichiers de contenu du mod (objets, blocs, recettes) à partir des dessins validés.

Les textures viennent de `communication/objets` (planches montrées à Kolann le 14/12/2026).
Relancer après tout changement de dessin ou de recette :  python outils/contenu.py
"""
import json
import pathlib
import re
import shutil
import sys

MOD = pathlib.Path(__file__).resolve().parent.parent
OBJETS = MOD.parent.parent / "communication" / "objets"
sys.path.append(str(OBJETS))  # en fin de chemin : un module local ne masque pas une bibliothèque (revue S3)
from blocs import (plante, fleur_lin, BLOCS, FER_BOUILLOIRE, CHENE, CHENE_V, SEL_GEMME,  # noqa: E402
                   BRIQUE, CHEMINEE_FACE, CHEMINEE_FACE_ETEINTE, CHEMINEE_DESSUS, FONTE, POELE_PORTE,
                   POELE_PORTE_ETEINTE, CUIVRE, epi, ORGE_JEUNE, ORGE_MUR, SEIGLE_JEUNE, SEIGLE_MUR,
                   CULTURE_MORTE, CULTURE_MORTE_FANEE, PAILLAGE, PAILLAGE_COTE, VOILE, OMBRIERE_TOILE, ETATS)

import dessins_animaux  # noqa: E402  (à côté de ce script)
import contenu_retour  # noqa: E402  (lot « partir et revenir »)
import contenu_printemps  # noqa: E402
import contenu_ete  # noqa: E402
import contenu_automne  # noqa: E402
import contenu_hiver  # noqa: E402
import contenu_voyage  # noqa: E402

PARTIES_CARTES = [contenu_printemps, contenu_ete, contenu_automne, contenu_hiver, contenu_voyage]

NS = "realistic_survival"
DATA = MOD / "data" / NS
ASSETS = MOD / "assets" / NS


def ecrire(chemin, contenu):
    chemin.parent.mkdir(parents=True, exist_ok=True)
    chemin.write_text(json.dumps(contenu, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


# Les onglets du mode créatif, ceux du jeu (Kolann, 15/12/2026). Chaque objet et chaque bloc dit le
# sien dans sa déclaration ; `src/jeu/onglets.json` en est tiré pour le code (`contenu::remplir_onglet`).
INGREDIENTS = "minecraft:ingredients"
NOURRITURE = "minecraft:food_and_drinks"
OUTILS = "minecraft:tools_and_utilities"
COMBAT = "minecraft:combat"
FONCTIONNELS = "minecraft:functional_blocks"
NATURELS = "minecraft:natural_blocks"

# (identifiant, gabarit, pile, composants, dessin, nom français, nom anglais, onglet). Les serviettes
# s'usent (Kolann, 14/12/2026) : 20 usages.
OBJETS_A1 = [
    ("fur", "minecraft:leather", None, {}, "fur", "Fourrure", "Fur", INGREDIENTS),
    ("flax", "minecraft:wheat", None, {}, "flax", "Fibre de lin", "Flax Fiber", INGREDIENTS),
    ("flax_seeds", "minecraft:wheat_seeds", None, {}, "flax_seeds", "Graines de lin", "Flax Seeds", NATURELS),
    ("straw", "minecraft:wheat", None, {}, "straw", "Paille", "Straw", INGREDIENTS),
    ("wool_lining", "minecraft:leather", 16, {}, "wool_lining", "Doublure de laine", "Wool Lining", INGREDIENTS),
    ("fur_lining", "minecraft:leather", 16, {}, "fur_lining", "Doublure de fourrure", "Fur Lining", INGREDIENTS),
    ("waterproof_coating", "minecraft:leather", 16, {}, "waterproof_coating", "Enduit imperméable",
     "Waterproof Coating", INGREDIENTS),
    ("towel", "minecraft:leather", 1, {"minecraft:max_damage": 20}, "towel", "Serviette", "Towel", OUTILS),
]

# Les objets qui posent un bloc : les graines de lin posent la culture.
BLOC_POSE = {"flax_seeds": "flax"}


def objets():
    return objets_declares(OBJETS_A1)


# Culture du lin : le bloc `flax` (comme le blé, bloc et objet portent le même nom) copie le blé (âge 0 à 7, pousse, poudre d'os) ; 4 dessins pour 8 âges.
STADES_LIN = [
    plante([(4, 2), (8, 3), (12, 2)], "#5f9a2e"),
    plante([(2, 4), (5, 5), (8, 4), (11, 5), (14, 4)], "#5f9a2e", feuilles="#7fbc4a"),
    plante([(2, 8), (5, 10), (8, 9), (11, 10), (14, 8)], "#5f9a2e", feuilles="#7fbc4a"),
    plante([(2, 12), (5, 14), (8, 13), (11, 14), (13, 12)], "#6a8a3a", fleur_lin, feuilles="#8aa84a"),
]
AGE_VERS_STADE = [0, 0, 1, 1, 2, 2, 2, 3]


def culture(nom, graines, stades, fr, en, recolte=(1, 2), paille=False):
    """Une culture qui copie le blé (âge 0 à 7, pousse, poudre d'os) : son bloc `nom` (sans objet,
    la graine le pose), ses 4 dessins pour 8 âges, son butin (mûre : `recolte` `nom` et des graines,
    plus avec Fortune, et 0 ou 1 paille si `paille` ; sinon une graine). Une seule écriture pour le
    lin, l'orge et le seigle."""
    ecrire(DATA / "horizon" / "block" / f"{nom}.json", {
        "template": "minecraft:wheat",
        "item": False,
        "pick_item": f"{NS}:{graines}",
    })
    for i, im in enumerate(stades):
        dest = ASSETS / "textures" / "block" / f"{nom}_stage{i}.png"
        dest.parent.mkdir(parents=True, exist_ok=True)
        im.save(dest)
        ecrire(ASSETS / "models" / "block" / f"{nom}_stage{i}.json",
               {"parent": "minecraft:block/crop", "textures": {"crop": f"{NS}:block/{nom}_stage{i}"}})
    ecrire(ASSETS / "blockstates" / f"{nom}.json", {
        "variants": {f"age={a}": {"model": f"{NS}:block/{nom}_stage{s}"} for a, s in enumerate(AGE_VERS_STADE)}
    })
    # Format des tables de butin de 26.x (relevé sur `data/minecraft/loot_table/blocks/wheat.json`
    # du jeu) : `condition` et `modifier`, chacun avec sa clé `type`, état du bloc par `match_block`.
    mur = {"type": "minecraft:match_block", "blocks": f"{NS}:{nom}", "state": {"age": "7"}}
    ecrire(DATA / "loot_table" / "blocks" / f"{nom}.json", {
        "type": "minecraft:block",
        "modifier": {"type": "minecraft:explosion_decay"},
        "pools": [
            {"rolls": 1, "entries": [{"type": "minecraft:alternatives", "children": [
                {"type": "minecraft:item", "name": f"{NS}:{nom}", "condition": mur,
                 "modifier": {"type": "minecraft:set_count",
                              "count": {"type": "minecraft:uniform", "min": recolte[0], "max": recolte[1]}}},
                {"type": "minecraft:item", "name": f"{NS}:{graines}"},
            ]}]},
            {"rolls": 1, "condition": mur, "entries": [
                {"type": "minecraft:item", "name": f"{NS}:{graines}", "modifier": {
                    "type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune",
                    "formula": "minecraft:binomial_with_bonus_count",
                    "parameters": {"extra": 3, "probability": 0.5714286}}}]},
        ] + ([{"rolls": 1, "condition": mur, "entries": [
                {"type": "minecraft:item", "name": f"{NS}:straw", "modifier": {
                    "type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 0, "max": 1}}}]}]
             if paille else []),
        "random_sequence": f"{NS}:blocks/{nom}",
    })
    return {"fr_fr": {f"block.{NS}.{nom}": fr}, "en_us": {f"block.{NS}.{nom}": en}}


def culture_lin():
    return culture("flax", "flax_seeds", STADES_LIN, "Lin", "Flax")


def avancement(nom, cle):
    """Le livre de recettes montre la recette dès qu'on tient `cle` (revue E1)."""
    objet = {"items": cle}  # une étiquette garde son « # » (« #minecraft:wool »), comme dans le jeu
    ecrire(DATA / "advancement" / "recipes" / "misc" / f"{nom}.json", {
        "parent": "minecraft:recipes/root",
        "criteria": {
            "a_l_ingredient": {"trigger": "minecraft:inventory_changed", "conditions": {"items": [objet]}},
            "a_la_recette": {"trigger": "minecraft:recipe_unlocked", "conditions": {"recipes": f"{NS}:{nom}"}},
        },
        "requirements": [["a_l_ingredient", "a_la_recette"]],
        "rewards": {"recipes": [f"{NS}:{nom}"]},
    })


def avec_forme(nom, motif, cles, resultat, nombre=1, composants=None, categorie="misc"):
    avancement(nom, next(iter(cles.values())))
    sortie = {"id": resultat, "count": nombre}
    if composants:
        sortie["components"] = composants
    ecrire(DATA / "recipe" / f"{nom}.json", {
        "type": "minecraft:crafting_shaped", "category": categorie,
        "pattern": motif, "key": cles,
        "result": sortie,
    })


def sans_forme(nom, ingredients, resultat, nombre=1):
    avancement(nom, ingredients[0])
    ecrire(DATA / "recipe" / f"{nom}.json", {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ingredients,
        "result": {"id": resultat, "count": nombre},
    })


def recettes():
    # 3 blés en colonne : en ligne, c'est le pain du jeu (revue F1).
    avec_forme("straw", ["#", "#", "#"], {"#": "minecraft:wheat"}, f"{NS}:straw")
    sans_forme("wool_lining", ["#minecraft:wool", "#minecraft:wool", "minecraft:string"], f"{NS}:wool_lining")
    sans_forme("fur_lining", [f"{NS}:fur", f"{NS}:fur", "minecraft:string"], f"{NS}:fur_lining")
    sans_forme("waterproof_coating", ["minecraft:honeycomb", "minecraft:leather"], f"{NS}:waterproof_coating")
    sans_forme("towel", ["#minecraft:wool", "minecraft:string"], f"{NS}:towel")


# ---------------------------------------------------------------- lot B, l'eau (15/12/2026)

# Boire comme le jeu boit une potion ; la gourde reste en main (le mod la rend, une gorgée de moins).
BOIRE = {"consume_seconds": 1.6, "animation": "drink", "sound": "minecraft:entity.generic.drink",
         "has_consume_particles": False}
BOUTEILLE_RENDUE = {"minecraft:use_remainder": {"id": "minecraft:glass_bottle", "count": 1}}
# Si le mod ne reconnaît pas une gourde bue, le jeu rend la gourde vide plutôt que rien (revue F6).
def GOURDE_RENDUE(ident):
    return {"minecraft:use_remainder": {"id": f"{NS}:{ident}", "count": 1}}

# (identifiant, gabarit, pile, composants, dessin, nom français, nom anglais, onglet)
OBJETS_B = [
    ("leather_canteen", "minecraft:leather", 1, {"minecraft:consumable": BOIRE, **GOURDE_RENDUE("leather_canteen")},
     "leather_canteen",
     "Gourde en cuir", "Leather Canteen", NOURRITURE),
    ("insulated_canteen", "minecraft:leather", 1,
     {"minecraft:consumable": BOIRE, **GOURDE_RENDUE("insulated_canteen")}, "insulated_canteen",
     "Gourde isotherme", "Insulated Canteen", NOURRITURE),
    ("charcoal_filter", "minecraft:leather", 1, {"minecraft:max_damage": 8}, "charcoal_filter",
     "Filtre à charbon", "Charcoal Filter", OUTILS),
    ("herbal_tea", "minecraft:leather", 16, {"minecraft:consumable": BOIRE, **BOUTEILLE_RENDUE}, "herbal_tea",
     "Tisane chaude", "Hot Herbal Tea", NOURRITURE),
    # Le dessin s'appelle `cool_drink` sur la planche ; l'objet garde l'identifiant que le code connaît.
    ("cold_drink", "minecraft:leather", 16, {"minecraft:consumable": BOIRE, **BOUTEILLE_RENDUE}, "cool_drink",
     "Boisson fraîche", "Cool Drink", NOURRITURE),
    ("fruit_juice", "minecraft:leather", 16, {"minecraft:consumable": BOIRE, **BOUTEILLE_RENDUE}, "fruit_juice",
     "Jus de fruits", "Fruit Juice", NOURRITURE),
    ("rehydration_salts", "minecraft:leather", 16, {"minecraft:consumable": BOIRE, **BOUTEILLE_RENDUE},
     "rehydration_salts", "Sels de réhydratation", "Rehydration Salts", NOURRITURE),
    ("salt", "minecraft:sugar", None, {}, "salt", "Sel", "Salt", INGREDIENTS),
]

# Bouteille d'eau potable (bouillie, filtrée ou de pluie) : la provenance que le mod écrit dans
# l'objet, et l'eau elle-même : une potion marquée « pure » par une commande n'en est pas (revue S8).
EAU_POTABLE = {"neoforge:ingredient_type": "neoforge:components", "items": "minecraft:potion",
               "components": {"minecraft:potion_contents": {"potion": "minecraft:water"},
                              "minecraft:custom_data": {f"{NS}:eau": "pure"}}}

# Les fleurs qui font une tisane : les petites fleurs du jeu, sans la rose de wither ni le muguet,
# toxiques (revue E17).
FLEURS_A_TISANE = ["minecraft:dandelion", "minecraft:poppy", "minecraft:blue_orchid", "minecraft:allium",
                   "minecraft:azure_bluet", "minecraft:red_tulip", "minecraft:orange_tulip",
                   "minecraft:white_tulip", "minecraft:pink_tulip", "minecraft:oxeye_daisy",
                   "minecraft:cornflower", "minecraft:torchflower"]

# Les noms des eaux, comme le mod les écrit sur les bouteilles (`Provenance::libelle`, vérifié par
# un test du mod).
EAUX = {
    "souterraine": ("Eau souterraine\u00a0: à faire bouillir", "Groundwater: boil before drinking"),
    "riviere": ("Eau de rivière\u00a0: à faire bouillir", "River water: boil before drinking"),
    "lac": ("Eau de lac\u00a0: à faire bouillir", "Lake water: boil before drinking"),
    "marais": ("Eau de marais\u00a0: très souillée, à faire bouillir", "Swamp water: very dirty, boil before drinking"),
    "mer": ("Eau de mer\u00a0: salée, elle donne soif", "Sea water: salty, it makes you thirsty"),
    "pure": ("Eau potable\u00a0: bouillie, filtrée ou de pluie", "Safe water: boiled, filtered or rain"),
    "inconnue": ("Eau d'origine inconnue\u00a0: à faire bouillir", "Water of unknown origin: boil before drinking"),
}

# Les messages du lot B (revue E15) : le code ne connaît que leurs clés.
MESSAGES_B = {
    "gourde_pleine": ("La gourde est pleine.", "The canteen is full."),
    "isotherme_seule": ("Seule la gourde isotherme peut contenir une tisane ou une boisson fraîche.",
                        "Only the insulated canteen holds herbal tea or a cool drink."),
    "gourde_autre_contenu": ("La gourde contient autre chose\u00a0: finissez-la d'abord.",
                             "The canteen holds something else: finish it first."),
    "gourde_autre_eau": ("La gourde contient une autre eau\u00a0: accroupissez-vous pour la verser d'abord dans "
                         "la bouilloire.",
                         "The canteen holds different water: crouch to pour it into the kettle first."),
    "gourde_pile": ("Une gourde à la fois\u00a0: séparez la pile.", "One canteen at a time: split the stack."),
    # Revue de la passe 5 : au chaudron, sans bouilloire en vue ; feu de camp plein ; lieu protégé.
    "gourde_autre_eau_chaudron": ("La gourde contient une autre eau que ce chaudron\u00a0: buvez-la, ou "
                                  "accroupissez-vous pour la verser dans une bouilloire avant d'y puiser.",
                                  "Your canteen holds different water from this cauldron: drink it, or crouch to pour it into a kettle, before filling up here."),
    "feu_plein": ("Le feu de camp est plein\u00a0: 4 objets au maximum. Attendez qu'une place se libère.",
                  "The campfire is full: four items at most. Wait for a spot to free up."),
    "lieu_protege": ("Vous ne pouvez pas construire ici.",
                     "You can't build here."),
    "gourde_vide": ("La gourde est vide\u00a0: visez une source d'eau pour la remplir.",
                    "The canteen is empty: aim at a water source to fill it."),
    "gourde_remplie": ("Gourde remplie. %s", "Canteen filled. %s"),
    "gourde_melange": ("Eaux mélangées\u00a0: la plus sale l'emporte. %s", "Water mixed, the dirtier one wins. %s"),
    "gourde_versee": ("Versé dans la gourde.", "Poured into the canteen."),
    "gourde_aspersion": ("Vous vous versez de l'eau sur la tête.", "You pour water over your head."),
    "verser_sans_temperature": ("Module température désactivé\u00a0: se verser de l'eau n'aurait aucun effet.",
                                "The temperature module is off: pouring water over yourself would do nothing."),
    "bouteille_remplie": ("Fiole remplie. %s", "Bottle filled. %s"),
    "filtre_mer": ("Le charbon ne retire pas le sel de l'eau de mer\u00a0: il faut une bouilloire.",
                   "Charcoal does not remove salt: boil sea water in a kettle."),
    "deja_potable": ("Cette eau est déjà potable.", "This water is already safe to drink."),
    "filtre_une_bouteille": ("Une fiole à la fois.", "One bottle at a time."),
    "filtre_rien": ("Le filtre n'a rien pu faire.", "The filter could not do anything."),
    "filtre_autre_main": ("Tenez dans l'autre main la fiole ou la gourde d'eau à filtrer.",
                          "Hold the water bottle or canteen to filter in your other hand."),
    "filtre_use": ("Filtre trop usé pour toute cette eau\u00a0: il ne lui reste que %s utilisations.",
                   "The filter is too worn for that much water: only %s uses left."),
    "filtre_use_1": ("Le filtre est trop usé pour toute cette eau\u00a0: il ne lui reste qu'une utilisation.",
                     "The filter is too worn for that much water: only 1 use left."),
    "filtre_use_0": ("Le filtre est trop usé pour toute cette eau\u00a0: il ne lui reste aucune utilisation.",
                     "The filter is too worn for that much water: 0 uses left."),
    "filtre_ok": ("L'eau a été filtrée au charbon\u00a0: elle est potable.", "The water runs through the charcoal: it is safe now."),
    "feu_boisson": ("Une tisane ou une boisson fraîche ne va pas sur le feu.",
                    "Herbal tea or a cool drink does not go on the fire."),
    "feu_deja_potable": ("Cette eau est déjà potable\u00a0: inutile de la faire bouillir.",
                         "This water is already safe: nothing to boil."),
    "feu_mer": ("L'eau de mer reste salée, même bouillie\u00a0: une bouilloire en tire du sel.",
                "Sea water stays salty even boiled: a kettle draws salt from it."),
    "feu_ame": ("Le feu des âmes est froid\u00a0: il ne fait pas bouillir l'eau.", "Soul fire is cold: it does not boil water."),
    "feu_gourde_inconnue": ("Le feu de camp ne reconnaît pas cette gourde\u00a0: videz-la, puis remplissez-la.",
                            "The campfire does not recognize this canteen: empty it, then fill it again."),
    "feu_eteint": ("Le feu de camp est éteint\u00a0: allumez-le pour faire bouillir l'eau.",
                   "The campfire is out: light it so the water boils."),
    "feu_chauffe_bouteille": ("L'eau chauffe\u00a0: dans une minute, la fiole tombera à côté du feu.",
                              "The water is heating: in one minute the bottle drops beside the fire."),
    "feu_chauffe_gourde": ("L'eau chauffe\u00a0: dans une minute, la gourde tombera à côté du feu.",
                           "The water is heating: in one minute the canteen drops beside the fire."),
    "bouilloire_sel": ("Il reste du sel au fond\u00a0: prenez-le à main nue.",
                       "There is salt at the bottom: take it with an empty hand."),
    "bouilloire_pleine": ("La bouilloire est pleine\u00a0: 4 doses d'eau au maximum.", "The kettle is full: four bottles at most."),
    "bouilloire_eau_seule": ("Seule l'eau va dans la bouilloire.", "Only water goes into the kettle."),
    "bouilloire_sel_pris": ("Vous prenez le sel.", "You take the salt."),
    "bouilloire_vide": ("La bouilloire est vide.", "The kettle is empty."),
    "bouilloire_sel_au_fond": ("Il y a du sel au fond de la bouilloire\u00a0: prenez-le à main nue.",
                               "Salt at the bottom of the kettle: take it with an empty hand."),
    "bouilloire_potable_1": ("1 dose d'eau potable.", "1 bottle of safe water."),
    "bouilloire_potable": ("%s doses d'eau potable.", "%s bottles of safe water."),
    "bouilloire_mer_pleine": ("4 doses d'eau de mer\u00a0: sur le feu, elles donnent du sel en une minute.",
                              "4 bottles of sea water: on a fire, they leave salt in one minute."),
    "bouilloire_mer_1": ("1 dose d'eau de mer\u00a0: il en faut 4 pour obtenir du sel.", "1 bottle of sea water: 4 are needed for salt."),
    "bouilloire_mer": ("%s doses d'eau de mer\u00a0: il en faut 4 pour obtenir du sel.", "%s bottles of sea water: 4 are needed for salt."),
    "bouilloire_a_bouillir_1": ("1 dose d'eau à faire bouillir.", "1 bottle of water to boil."),
    "bouilloire_a_bouillir": ("%s doses d'eau à faire bouillir.", "%s bottles of water to boil."),
    "bouilloire_hors_du_feu": ("%s Posez-la sur un feu de camp allumé, un feu, de la lave ou du magma.",
                               "%s Put it on a lit campfire, fire, lava or magma."),
    "chaudron_potable": ("L'eau du chaudron est potable.", "The cauldron water is safe to drink."),
    "chaudron_mer": ("Eau de mer\u00a0: elle reste salée, même bouillie.", "Sea water: salty, even boiled."),
    "chaudron_a_bouillir": ("L'eau du chaudron est à faire bouillir.", "The cauldron water needs boiling."),
    "chaudron_hors_du_feu": ("%s Posez le chaudron sur un feu de camp allumé, un feu, de la lave ou un bloc de magma.",
                             "%s Put the cauldron on a lit campfire, fire, lava or magma."),
    "eau_chauffe_encore": ("%s Elle chauffe\u00a0: encore %s\u00a0s.", "%s Heating: %s s left."),
    "ligne_gourde_vide": ("Vide\u00a0: visez une source d'eau pour la remplir.", "Empty: aim at a water source to fill it."),
    "ligne_tisane_chaude": ("Tisane chaude", "Hot herbal tea"),
    "ligne_tisane_refroidie": ("Tisane refroidie", "Cold herbal tea"),
    "ligne_fraiche": ("Boisson fraîche", "Cool drink"),
    "ligne_fraiche_tiedie": ("Boisson tiédie", "Lukewarm drink"),
    "ligne_gorgees": ("%s gorgée(s) sur %s", "%s of %s sips"),
    "ligne_isotherme": ("Garde une tisane chaude ou une boisson fraîche dix minutes.",
                        "Keeps herbal tea hot or a drink cool for ten minutes."),
    "ligne_gestes": ("Accroupi\u00a0: transvase la fiole de l'autre main\u00a0; en regardant le ciel, verse une gorgée "
                     "d'eau sur la tête.",
                     "Crouch to pour from a bottle in your other hand; look up to pour a sip over your head."),
    "ligne_bouteille_tisane": ("Chaude\u00a0: réchauffe le corps pendant deux minutes.",
                               "Hot: warms the body for two minutes."),
    "ligne_bouteille_tisane_refroidie": ("Refroidie\u00a0: elle ne réchauffe plus.", "Cold: it no longer warms you."),
    "ligne_bouteille_fraiche": ("Fraîche\u00a0: rafraîchit le corps pendant deux minutes.",
                                "Cool: cools the body for two minutes."),
    "ligne_bouteille_fraiche_tiedie": ("Tiédie\u00a0: elle ne rafraîchit plus.", "Lukewarm: it no longer cools you."),
}

# Les infobulles des objets du lot B sans lignes à eux.
INFOBULLES_B = {
    "charcoal_filter": ("Clic droit\u00a0: rend potable l'eau tenue dans l'autre main. Huit utilisations, sauf l'eau de mer.",
                        "Right-click: the water held in your other hand becomes safe. Eight uses, not sea water."),
    "fruit_juice": ("Hydratation +7, apporte des végétaux.", "Hydration +7, feeds the plant food group."),
    "rehydration_salts": ("Hydratation +8\u00a0; aide à guérir la dysenterie.", "Hydration +8; helps cure dysentery."),
    "kettle": ("Sur un feu\u00a0: l'eau bout en 30\u00a0s\u00a0; 4 doses d'eau de mer donnent 1 unité de sel en 60\u00a0s. "
               "Cassée, elle perd son eau.",
               "On a fire: water boils in 30 s; 4 bottles of sea water give 1 salt in 60 s. If broken, it loses its water."),
    "rock_salt_ore": ("Sel gemme des déserts et des badlands\u00a0: donne 1 à 3 unités de sel.",
                      "Rock salt of deserts and badlands: 1 to 3 salt."),
    "salt": ("Au tonneau\u00a0: salaison de la viande et du poisson, fabrication du fromage. Sert aussi aux sels "
             "de réhydratation.",
             "In a cask: salting meat and fish, cheese. And rehydration salts."),
}


def textes_b():
    langues = {"fr_fr": {}, "en_us": {}}
    for prefixe, table in ((f"message.{NS}", MESSAGES_B), (f"eau.{NS}", EAUX), (f"infobulle.{NS}", INFOBULLES_B)):
        for cle, (fr, en) in table.items():
            langues["fr_fr"][f"{prefixe}.{cle}"] = fr
            langues["en_us"][f"{prefixe}.{cle}"] = en
    return langues


def objets_b():
    return objets_declares(OBJETS_B)


def objets_declares(table):
    """Les objets d'une table (identifiant, gabarit, pile, composants, dessin, noms, onglet) :
    déclaration, modèle, texture et noms. Une seule écriture pour les lots A1, B et C (revue F10)."""
    langues = {"fr_fr": {}, "en_us": {}}
    for ident, gabarit, pile, composants, dessin, fr, en, _onglet in table:
        if gabarit is None:
            # L'objet d'un bloc : le bloc le déclare et le nomme (`block.<mod>.<id>`) ; ici son dessin.
            ecrire_dessin_d_objet(ident, dessin)
            continue
        decl = {"template": gabarit}
        if pile:
            decl["max_stack_size"] = pile
        if ident in BLOC_POSE:
            decl["block"] = f"{NS}:{BLOC_POSE[ident]}"
        if composants:
            decl["components"] = composants
        ecrire(DATA / "horizon" / "item" / f"{ident}.json", decl)
        ecrire_dessin_d_objet(ident, dessin)
        langues["fr_fr"][f"item.{NS}.{ident}"] = fr
        langues["en_us"][f"item.{NS}.{ident}"] = en
    return langues


def ecrire_dessin_d_objet(ident, dessin):
    """Le modèle plat d'un objet, tiré de son dessin validé."""
    ecrire(ASSETS / "items" / f"{ident}.json",
           {"model": {"type": "minecraft:model", "model": f"{NS}:item/{ident}"}})
    ecrire(ASSETS / "models" / "item" / f"{ident}.json",
           {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{ident}"}})
    dest = ASSETS / "textures" / "item" / f"{ident}.png"
    dest.parent.mkdir(parents=True, exist_ok=True)
    if hasattr(dessin, "save"):  # dessiné par un script de `outils/` (lot « animaux »)
        dessin.save(dest)
        return
    shutil.copyfile(OBJETS / "textures" / f"{dessin}.png", dest)


# Noms des textures des modèles en boîtes, par dessin de la planche.
NOMS_DE_TEXTURES = [(FER_BOUILLOIRE, "iron"), (CHENE, "oak"), (CHENE_V, "oak_side"), (BRIQUE, "brick"),
                    (CHEMINEE_FACE, "front"), (CHEMINEE_DESSUS, "top"), (FONTE, "iron"), (POELE_PORTE, "door"),
                    (CUIVRE, "copper")]


def modele_en_boites(nom, dos="south", remplacer=(), fichier=None, boites=None):
    """Le modèle de bloc tiré des boîtes de la planche (`blocs.py`) : chaque boîte garde sa texture,
    dessus et dessous comme le dessus, le sud comme la face sud, le nord comme `dos` (la face sud,
    ou l'est pour un bloc qui n'a qu'une façade), est et ouest comme l'est.
    `remplacer` : (dessin, dessin de remplacement, nom) pour une variante (foyer éteint) ;
    `fichier` : le nom du modèle, `nom` par défaut ; `boites` : celles d'un état visible (`ETATS`),
    dont les textures prennent le nom du fichier. Un dessin sans nom connu prend `part<n>`."""
    prefixe = fichier if boites is not None else nom
    if boites is None:
        boites = next(b[4] for b in BLOCS if b[1] == nom)
    noms = {id(im): n for im, n in NOMS_DE_TEXTURES}
    images = {}
    locaux = {}
    substitutions = {id(de): (vers, n) for de, vers, n in remplacer}
    textures = {}
    elements = []
    for b in boites:
        (x0, y0, z0), (x1, y1, z1) = b["de"], b["a"]
        faces = {}
        for face, cle, uv in (
            ("up", "up", [x0, z0, x1, z1]), ("down", "up", [x0, z0, x1, z1]),
            ("north", dos, [x0, 16 - y1, x1, 16 - y0]), ("south", "south", [x0, 16 - y1, x1, 16 - y0]),
            ("east", "east", [z0, 16 - y1, z1, 16 - y0]), ("west", "east", [z0, 16 - y1, z1, 16 - y0]),
        ):
            image = b[cle]
            if id(image) in substitutions:
                image, t = substitutions[id(image)]
            else:
                t = noms.get(id(image)) or locaux.setdefault(id(image), f"part{len(locaux)}")
            images[t] = image
            textures[t] = f"{NS}:block/{prefixe}_{t}"
            faces[face] = {"texture": f"#{t}", "uv": uv}
        elements.append({"from": [x0, y0, z0], "to": [x1, y1, z1], "faces": faces})
    for t, image in images.items():
        dest = ASSETS / "textures" / "block" / f"{prefixe}_{t}.png"
        dest.parent.mkdir(parents=True, exist_ok=True)
        image.save(dest)
    textures["particle"] = textures.get("iron") or textures.get("brick") or next(iter(textures.values()))
    modele = {"parent": "minecraft:block/block", "textures": textures, "elements": elements}
    ecrire(ASSETS / "models" / "block" / f"{fichier or nom}.json", modele)
    return modele


# Les blocs du lot B et leur onglet du mode créatif.
BLOCS_B = {"kettle": FONCTIONNELS, "rock_salt_ore": NATURELS}


def facultatifs(ids):
    """Les entrées du mod dans une étiquette du jeu : chacune facultative, pour qu'un objet ou un bloc
    absent ne fasse pas refuser toute l'étiquette fusionnée (revue S1 : la pioche ne minerait plus
    rien, aucun casque ne s'enchanterait plus)."""
    return [{"id": i, "required": False} for i in ids]


def blocs_b():
    """La bouilloire et le sel gemme : le code les déclare (`contenu::blocs`, états à eux) ; ici,
    leurs modèles, textures, butins, étiquettes et la génération du sel gemme."""
    modele_en_boites("kettle")
    # Un seul modèle pour tous les états (contenu, niveau) : la bouilloire dit son contenu au clic.
    ecrire(ASSETS / "blockstates" / "kettle.json", {"variants": {"": {"model": f"{NS}:block/kettle"}}})
    dest = ASSETS / "textures" / "block" / "rock_salt_ore.png"
    SEL_GEMME.save(dest)
    ecrire(ASSETS / "models" / "block" / "rock_salt_ore.json",
           {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/rock_salt_ore"}})
    ecrire(ASSETS / "blockstates" / "rock_salt_ore.json",
           {"variants": {"": {"model": f"{NS}:block/rock_salt_ore"}}})
    for bloc in ("kettle", "rock_salt_ore"):
        ecrire(ASSETS / "items" / f"{bloc}.json",
               {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bloc}"}})
    # Butins, au format de 26.x (conditions et modificateurs à clé `type`, relevés sur les mods
    # installés) : la bouilloire se reprend, avec son sel s'il y en a.
    ecrire(DATA / "loot_table" / "blocks" / "kettle.json", {
        "type": "minecraft:block",
        "pools": [
            {"rolls": 1, "condition": {"type": "minecraft:survives_explosion"},
             "entries": [{"type": "minecraft:item", "name": f"{NS}:kettle"}]},
            {"rolls": 1, "condition": {"type": "minecraft:match_block", "blocks": f"{NS}:kettle",
                                       "state": {"contenu": "sel"}},
             "entries": [{"type": "minecraft:item", "name": f"{NS}:salt"}]},
        ],
        "random_sequence": f"{NS}:blocks/kettle",
    })
    soie = {"type": "minecraft:match_tool", "predicate": {"predicates": {"minecraft:enchantments": [
        {"enchantments": "minecraft:silk_touch", "levels": {"min": 1}}]}}}
    ecrire(DATA / "loot_table" / "blocks" / "rock_salt_ore.json", {
        "type": "minecraft:block",
        "pools": [{"rolls": 1, "entries": [{"type": "minecraft:alternatives", "children": [
            {"type": "minecraft:item", "name": f"{NS}:rock_salt_ore", "condition": soie},
            {"type": "minecraft:item", "name": f"{NS}:salt", "modifier": [
                {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 1, "max": 3}},
                {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune",
                 "formula": "minecraft:ore_drops"},
                {"type": "minecraft:explosion_decay"},
            ]},
        ]}]}],
        "random_sequence": f"{NS}:blocks/rock_salt_ore",
    })
    tags = MOD / "data" / "minecraft" / "tags"
    # Les blocs de la pioche, lots B et C : ce fichier est réécrit en entier à chaque passage.
    ecrire(tags / "block" / "mineable" / "pickaxe.json",
           {"replace": False, "values": facultatifs(f"{NS}:{b}" for b in tuple(BLOCS_B) + tuple(BLOCS_C) + ("millstone",))})
    ecrire(DATA / "tags" / "item" / "fruits.json", {"replace": False, "values": [
        "minecraft:apple", "minecraft:sweet_berries", "minecraft:glow_berries", "minecraft:melon_slice"]})
    # Le sel gemme : des filons dans la pierre et le grès des déserts et des badlands, entre Y 40 et
    # 80 (format de 26.x : `worldgen/feature`, état par `id`, relevé sur nethersdelight).
    cibles = [
        {"target": {"predicate_type": "minecraft:tag_match", "tag": "minecraft:stone_ore_replaceables"},
         "state": {"id": f"{NS}:rock_salt_ore"}},
        {"target": {"predicate_type": "minecraft:block_match", "block": "minecraft:sandstone"},
         "state": {"id": f"{NS}:rock_salt_ore"}},
        {"target": {"predicate_type": "minecraft:tag_match", "tag": "minecraft:terracotta"},
         "state": {"id": f"{NS}:rock_salt_ore"}},
    ]
    ecrire(DATA / "worldgen" / "feature" / "rock_salt_ore.json",
           {"type": "minecraft:ore", "size": 8, "discard_chance_on_air_exposure": 0.0, "targets": cibles})
    ecrire(DATA / "worldgen" / "placed_feature" / "rock_salt_ore.json", {
        "feature": f"{NS}:rock_salt_ore",
        "placement": [
            {"type": "minecraft:count", "count": 6},
            {"type": "minecraft:in_square"},
            {"type": "minecraft:height_range", "height": {"type": "minecraft:uniform",
                                                          "min_inclusive": {"absolute": 40},
                                                          "max_inclusive": {"absolute": 80}}},
            {"type": "minecraft:biome"},
        ],
    })
    ecrire(DATA / "neoforge" / "biome_modifier" / "rock_salt_ore.json", {
        "type": "neoforge:add_features",
        "biomes": ["minecraft:desert", "minecraft:badlands", "minecraft:eroded_badlands",
                   "minecraft:wooded_badlands"],
        "features": f"{NS}:rock_salt_ore",
        "step": "underground_ores",
    })
    return {
        "fr_fr": {f"block.{NS}.kettle": "Bouilloire", f"block.{NS}.rock_salt_ore": "Sel gemme"},
        "en_us": {f"block.{NS}.kettle": "Kettle", f"block.{NS}.rock_salt_ore": "Rock Salt Ore"},
    }


def recettes_b():
    """Recettes du lot B ; celles que l'inventaire ne précise pas sont proposées, à valider en jeu
    (notées dans `vault/13`)."""
    sans_forme("leather_canteen", ["minecraft:leather", "minecraft:leather", "minecraft:string"],
               f"{NS}:leather_canteen")
    sans_forme("insulated_canteen", ["minecraft:iron_ingot", "#minecraft:wool", f"{NS}:leather_canteen"],
               f"{NS}:insulated_canteen")
    sans_forme("charcoal_filter", ["minecraft:charcoal", "minecraft:paper", "minecraft:string"],
               f"{NS}:charcoal_filter")
    # Proposée : une fleur infusée dans une eau bouillie (l'inventaire dit « chaudron ou table de
    # cuisson », que le mod n'a pas).
    ecrire(DATA / "tags" / "item" / "fleurs_a_tisane.json", {"replace": False, "values": FLEURS_A_TISANE})
    sans_forme("herbal_tea", [f"#{NS}:fleurs_a_tisane", EAU_POTABLE], f"{NS}:herbal_tea")
    sans_forme("cold_drink", ["minecraft:ice", EAU_POTABLE], f"{NS}:cold_drink")
    # Sans glace sous la main : quatre boules de neige (revue E2).
    sans_forme("cold_drink_neige", ["minecraft:snowball"] * 4 + [EAU_POTABLE], f"{NS}:cold_drink")
    # Proposée : trois fruits pressés dans une bouteille vide.
    sans_forme("fruit_juice", ["#realistic_survival:fruits", "#realistic_survival:fruits",
                               "#realistic_survival:fruits", "minecraft:glass_bottle"], f"{NS}:fruit_juice")
    sans_forme("rehydration_salts", [f"{NS}:salt", "minecraft:sugar", EAU_POTABLE], f"{NS}:rehydration_salts")
    # Proposée : un chaudron de fer en petit, anse de bois.
    avec_forme("kettle", [" S ", "I I", "III"], {"I": "minecraft:iron_ingot", "S": "minecraft:stick"},
               f"{NS}:kettle")


# ---------------------------------------------------------------- lot C, chauffage et air (15/12/2026)

# Les blocs du lot C et leur onglet du mode créatif.
BLOCS_C = {"fireplace": FONCTIONNELS, "stove": FONCTIONNELS, "air_pump": FONCTIONNELS}

EQUIPER_TETE = {"slot": "head", "equip_sound": "minecraft:item.armor.equip_leather", "damage_on_hurt": False}

# Le casque de scaphandre protège comme un casque de cuivre : 2 points d'armure (revue E17).
ARMURE_SCAPHANDRE = [{"type": "minecraft:armor", "amount": 2, "id": f"{NS}:armure_scaphandre",
                      "operation": "add_value", "slot": "head"}]

# Valeurs tenues par le code (`domaine::air`), vérifiées par un test Rust sur les fichiers produits.
USURE_MASQUE = 60
SECONDES_BOUTEILLE = 240

# (identifiant, gabarit, pile, composants, dessin, nom français, nom anglais, onglet)
OBJETS_C = [
    # Le charbon du masque s'use d'un point par minute de filtrage (`domaine::air::USURE_MASQUE`).
    ("filter_mask", "minecraft:leather", 1,
     {"minecraft:max_damage": USURE_MASQUE, "minecraft:equippable": {**EQUIPER_TETE, "asset_id": "minecraft:leather"}},
     "filter_mask", "Masque filtrant", "Filter Mask", COMBAT),
    ("diving_helmet", "minecraft:leather", 1,
     {"minecraft:equippable": {**EQUIPER_TETE, "equip_sound": "minecraft:item.armor.equip_iron",
                               "asset_id": "minecraft:copper"},
      "minecraft:enchantable": {"value": 10},
      "minecraft:attribute_modifiers": ARMURE_SCAPHANDRE},
     "diving_helmet", "Casque de scaphandre", "Diving Helmet", COMBAT),
    # 240 points d'usure : les secondes d'air vidées (`domaine::air::SECONDES_BOUTEILLE`).
    ("air_tank", "minecraft:leather", 1, {"minecraft:max_damage": SECONDES_BOUTEILLE}, "air_tank",
     "Bouteille d'air", "Air Tank", OUTILS),
]

MESSAGES_C = {
    # Le stade de l'air, suivi du conseil de sa cause (revue E8).
    "air_lourd": ("L'air est lourd. %s", "The air is heavy. %s"),
    "air_vicie": ("L'air est vicié\u00a0: vous étouffez. %s", "The air is foul: you are choking. %s"),
    "air_asphyxie": ("Asphyxie\u00a0! %s", "Suffocating! %s"),
    "air_plus": ("Plus d'air\u00a0! %s", "No air left! %s"),
    "conseil_fumee": ("Ouvrez une porte ou posez une grille en cuivre.", "Open a door or place a copper grate."),
    "conseil_soufre": ("Un masque filtrant aide contre le soufre.", "A filter mask helps against the sulfur."),
    "conseil_oxygene": ("Remontez, ou posez de la mousse éclairée.", "Go back up, or place some lit moss."),
    "conseil_vide": ("Il faut un casque de scaphandre et des bouteilles d'air.", "You need a diving helmet and air tanks."),
    "air_end": ("Il n'y a pas d'air dans l'End\u00a0: 30 secondes avant d'étouffer sans casque de scaphandre.",
                "The End has no air: 30 seconds before you choke without a diving helmet."),
    "air_revenu": ("Vous respirez de nouveau.", "You can breathe again."),
    "flamme_vive": ("La flamme de la lanterne est vive\u00a0: l'air est bon.", "The lantern flame is bright: the air is good."),
    "flamme_pale": ("La flamme de la lanterne pâlit\u00a0: l'air est lourd.", "The lantern flame is pale: the air is heavy."),
    "flamme_faible": ("La flamme de la lanterne faiblit\u00a0: l'air est vicié.",
                      "The lantern flame is weak: the air is foul."),
    "flamme_eteinte": ("La flamme de la lanterne vacille et s'éteint\u00a0: l'air manque.",
                       "The lantern flame gutters out: there is no air."),
    "feu_etouffe": ("Faute d'air, le feu s'étouffe.", "Starved of air, the fire goes out."),
    "masque_use": ("Le charbon du masque est usé\u00a0: rechargez-le avec du charbon de bois.",
                   "The mask's charcoal is spent: refill it with charcoal."),
    "bouteille_alarme": ("Bouteilles d'air presque vides\u00a0!", "Air tanks almost empty!"),
    "bouteilles_vides": ("Le casque n'a plus d'air\u00a0: toutes les bouteilles sont vides.",
                         "The helmet has no air left: every tank is empty."),
    "air_coupe": ("Le module air est désactivé\u00a0: l'air est toujours bon, cet objet ne sert à rien.",
                  "The air module is off: the air is always good, this item does nothing."),
    "bouteille_vide": ("La bouteille est vide\u00a0: remplissez-la avec une pompe à air.",
                       "The tank is empty: refill it at an air pump."),
    "bouteille_ouverte": ("La bouteille se vide dans la pièce\u00a0: +%s\u00a0%% d'air pour %s blocs.",
                          "The tank empties into the room: +%s%% air for %s blocks."),
    "bouteille_air_bon": ("L'air de la pièce est déjà bon\u00a0: gardez la bouteille.",
                          "The room's air is already good: keep the tank."),
    "bouteille_dehors": ("Ouvrez la bouteille dans une pièce close\u00a0: dehors, son air se perd.",
                         "Open the tank in a closed room: outside, its air is lost."),
    "bouteille_une_a_la_fois": ("Une bouteille à la fois\u00a0: séparez la pile.", "One tank at a time: split the stack."),
    "bouteille_pleine": ("La bouteille est pleine.", "The tank is full."),
    "pompe_air_vicie": ("La pompe ne capte que l'air libre de la surface\u00a0: dehors, au-dessus de Y\u00a0=\u00a00, hors "
                        "d'une pièce close.",
                        "The pump only draws fresh surface air: outdoors, above Y 0, outside a closed room."),
    "pompe_tenir_bouteille": ("Tenez une bouteille d'air pour la remplir.", "Hold an air tank to fill it."),
    "pompe_coup": ("Bouteille remplie à %s\u00a0%%.", "Tank %s%% full."),
    "reveil_lourd": ("Nuit agitée\u00a0: l'air de la chambre était lourd. Aérez-la ou dormez plus près de la surface.",
                     "A restless night: the bedroom air was stale. Air it out, or sleep less deep underground."),
    "reveil_fumee": ("Mauvaise nuit\u00a0: l'air de la chambre était vicié. Aérez-la et n'y laissez pas brûler de feu.",
                     "A bad night: the bedroom air was foul. Air it out, and don't leave a fire burning in it."),
    "reveil_asphyxie": ("Vous vous réveillez à moitié asphyxié\u00a0: un feu consumait l'air de la chambre.",
                        "You wake up half suffocated: a fire was burning the bedroom's air."),
    "foyer_vide": ("Le foyer est vide\u00a0: mettez-y du bois ou du charbon.", "The hearth is empty: add wood or coal."),
    "foyer_plein": ("Le foyer est plein\u00a0: %s charges sur %s.", "The hearth is full: %s loads out of %s."),
    "foyer_pas_la_place": ("Plus assez de place pour ce combustible (charges\u00a0: %s/%s).",
                           "No room for this fuel: %s loads out of %s."),
    "foyer_bois_du_nether": ("Le bois du Nether ne brûle pas.", "Nether wood does not burn."),
    "foyer_trop_petit": ("Trop petit pour le foyer\u00a0: mettez des bûches, des planches ou du charbon.",
                         "Too small for the hearth: logs, planks or coal."),
    "foyer_trop_nombreux": ("Trop de foyers allumés dans le monde\u00a0: celui-ci ne s'allume pas.",
                            "Too many hearths burning in the world: this one won't light."),
    "foyer_eteint": ("Le foyer est éteint\u00a0: mettez-y du bois ou du charbon pour l'allumer.",
                     "The hearth is out: add wood or coal to light it."),
    "foyer_eteint_charge": ("Le foyer est éteint, mais chargé\u00a0: rallumez-le avec un briquet ou en ajoutant une bûche.",
                            "The hearth is out but loaded: relight it with flint and steel or one more log."),
    "foyer_allume": ("Le feu brûlera encore %s\u00a0min et chauffe la pièce close (%s blocs).",
                     "The fire will burn for %s more min and heat the closed room (%s blocks)."),
    "foyer_allume_seul": ("Le feu brûlera encore %s\u00a0min.", "The fire will burn for %s more min."),
    "foyer_sans_piece": ("Le feu brûlera encore %s\u00a0min, mais ne chauffe aucune pièce close\u00a0: fermez la pièce.",
                         "The fire will burn for %s more min, but heats no closed room: close the room."),
    "foyer_allume_sans_conduit": ("Le feu brûlera encore %s\u00a0min, mais la cheminée n'a pas de conduit vers le "
                                  "ciel\u00a0: elle enfume la pièce.",
                                  "The fire will burn for %s more min, but the fireplace has no flue to the sky: "
                                  "it smokes the room out."),
}

INFOBULLES_C = {
    "filter_mask": ("Porté sur la tête, sous 80\u00a0% d'air\u00a0: +30\u00a0% contre la fumée et le soufre. Une heure "
                    "d'autonomie.",
                    "Worn on the head, below 80% air: +30% against smoke and sulfur. One hour of filtering."),
    "diving_helmet": ("Puise dans les bouteilles d'air de l'inventaire sous 60\u00a0% d'air ou sous l'eau. "
                      "Isolation 1, ventilation -2.",
                      "Draws on the air tanks in your inventory below 60% air or underwater. "
                      "Insulation 1, ventilation -2."),
    "air_tank": ("4\u00a0min d'air pour le casque de scaphandre\u00a0; sort vide de l'établi. Accroupi + clic droit\u00a0: "
                 "la vide dans une pièce close.",
                 "4 min of air for the diving helmet; comes out of the crafting table empty. Crouch and right-click: empties "
                 "it into the closed room."),
    "air_pump": ("Bouteille en main\u00a0: 20 clics la remplissent, ou 10\u00a0s près de la pompe alimentée en "
                 "redstone. À l'air libre en surface uniquement.",
                 "Tank in hand: 20 clicks fill it, or 10 s near the pump powered by redstone. Fresh surface air only."),
    "fireplace": ("Chauffe toute la pièce close. Bois ou charbon. Conduit\u00a0: une colonne d'air entourée de "
                  "murs jusqu'au ciel, sinon elle fume.",
                  "Heats the whole closed room. Wood or coal. Flue: air right above it, walled in, up to the sky; "
                  "otherwise it smokes."),
    "stove": ("Chauffe toute la pièce close, un peu moins que la cheminée. Bois ou charbon, sans fumée, plus économe.",
              "Heats the whole closed room, a little less than a fireplace. Wood or coal, no smoke, thriftier."),
    "ender_eye": ("L'End n'a pas d'air\u00a0: prévoyez un casque de scaphandre et des bouteilles d'air.",
                  "The End has no air: diving helmet and tanks."),
}

# La mort par l'air (revue E4) : son type de dégâts et son message.
MORT_ASPHYXIE = ("%1$s est mort(e) asphyxié(e)", "%1$s suffocated.")
MORT_ASPHYXIE_JOUEUR = ("%1$s est mort(e) asphyxié(e) en combattant %2$s", "%1$s suffocated while fighting %2$s.")
MORT_TEMPETE = ("%1$s a succombé à la tempête", "%1$s was battered to death by the storm.")
MORT_TEMPETE_JOUEUR = ("%1$s a succombé à la tempête en combattant %2$s",
                       "%1$s was battered to death by the storm while fighting %2$s.")

# Façade au sud dans le modèle : la direction du bloc tourne le modèle.
ROTATION = {"south": 0, "west": 90, "north": 180, "east": 270}


def blocs_c():
    """La cheminée, le poêle et la pompe à air : le code les déclare (`contenu::blocs`) ; ici leurs
    modèles (allumé, éteint), états, textures, butins."""
    variantes = {
        "fireplace": (CHEMINEE_FACE, CHEMINEE_FACE_ETEINTE, "front_off"),
        "stove": (POELE_PORTE, POELE_PORTE_ETEINTE, "door_off"),
    }
    for nom, (allume, eteint, t) in variantes.items():
        modele_en_boites(nom, dos="east")
        modele_en_boites(nom, dos="east", remplacer=[(allume, eteint, t)], fichier=f"{nom}_off")
        ecrire(ASSETS / "blockstates" / f"{nom}.json", {"variants": {
            f"facing={f},lit={lit}": {"model": f"{NS}:block/{nom}" + ("" if lit == "true" else "_off"),
                                      **({"y": y} if y else {})}
            for f, y in ROTATION.items() for lit in ("true", "false")
        }})
    modele_en_boites("air_pump")
    ecrire(ASSETS / "blockstates" / "air_pump.json", {"variants": {"": {"model": f"{NS}:block/air_pump"}}})
    for bloc in BLOCS_C:
        ecrire(ASSETS / "items" / f"{bloc}.json",
               {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bloc}"}})
        ecrire(DATA / "loot_table" / "blocks" / f"{bloc}.json", {
            "type": "minecraft:block",
            "pools": [{"rolls": 1, "condition": {"type": "minecraft:survives_explosion"},
                       "entries": [{"type": "minecraft:item", "name": f"{NS}:{bloc}"}]}],
            "random_sequence": f"{NS}:blocks/{bloc}",
        })
    # Le casque de scaphandre prend les enchantements de casque (Respiration, Aqua Affinity).
    ecrire(MOD / "data" / "minecraft" / "tags" / "item" / "enchantable" / "head_armor.json",
           {"replace": False, "values": facultatifs([f"{NS}:diving_helmet"])})
    # Le type de dégâts de l'air : il traverse l'armure comme la noyade.
    ecrire(DATA / "damage_type" / "asphyxie.json",
           {"message_id": f"{NS}.asphyxie", "exhaustion": 0.0, "scaling": "when_caused_by_living_non_player"})
    # Le type de dégâts de la tempête (de 150 à 200 km/h) : l'armure le réduit, il ne repousse pas
    # (le vent pousse déjà) ; le bouclier n'y peut rien.
    ecrire(DATA / "damage_type" / "tempete.json",
           {"message_id": f"{NS}.tempete", "exhaustion": 0.0, "scaling": "when_caused_by_living_non_player"})
    etiquettes = {
        "bypasses_armor": [f"{NS}:asphyxie"],
        "no_knockback": [f"{NS}:asphyxie", f"{NS}:tempete"],
        "bypasses_shield": [f"{NS}:asphyxie", f"{NS}:tempete"],
    }
    for etiquette, ids in etiquettes.items():
        ecrire(MOD / "data" / "minecraft" / "tags" / "damage_type" / f"{etiquette}.json",
               {"replace": False, "values": facultatifs(ids)})
    noms = {"fireplace": ("Cheminée", "Fireplace"), "stove": ("Poêle", "Stove"), "air_pump": ("Pompe à air", "Air Pump")}
    langues = {
        "fr_fr": {f"block.{NS}.{b}": fr for b, (fr, _) in noms.items()},
        "en_us": {f"block.{NS}.{b}": en for b, (_, en) in noms.items()},
    }
    for lang, k in (("fr_fr", 0), ("en_us", 1)):
        langues[lang][f"subtitles.{NS}.souffle"] = ("Respiration sifflante", "Wheezing breath")[k]
        langues[lang][f"death.attack.{NS}.asphyxie"] = MORT_ASPHYXIE[k]
        langues[lang][f"death.attack.{NS}.asphyxie.player"] = MORT_ASPHYXIE_JOUEUR[k]
        langues[lang][f"death.attack.{NS}.tempete"] = MORT_TEMPETE[k]
        langues[lang][f"death.attack.{NS}.tempete.player"] = MORT_TEMPETE_JOUEUR[k]
    return langues


def objets_c():
    return objets_declares(OBJETS_C)


def textes_c():
    langues = {"fr_fr": {}, "en_us": {}}
    for prefixe, table in ((f"message.{NS}", MESSAGES_C), (f"infobulle.{NS}", INFOBULLES_C)):
        for cle, (fr, en) in table.items():
            langues["fr_fr"][f"{prefixe}.{cle}"] = fr
            langues["en_us"][f"{prefixe}.{cle}"] = en
    return langues


def recettes_c():
    """Recettes du lot C. Celles du masque, du casque et de la bouteille suivent l'inventaire ; la
    cheminée, le poêle et la pompe sont proposés, à valider en jeu (notés dans `vault/13`)."""
    # Inventaire : laine, charbon de bois, ficelle.
    sans_forme("filter_mask", ["#minecraft:wool", "minecraft:charcoal", "minecraft:string"], f"{NS}:filter_mask")
    # Recharger un masque usé : un masque et un charbon de bois redonnent un masque neuf.
    sans_forme("filter_mask_recharge", [f"{NS}:filter_mask", "minecraft:charcoal"], f"{NS}:filter_mask")
    # Inventaire : cuivre ×5 et verre (un casque de cuivre et sa visière).
    avec_forme("diving_helmet", ["CCC", "CGC"], {"C": "minecraft:copper_ingot", "G": "minecraft:glass_pane"},
               f"{NS}:diving_helmet")
    # Deux lingots de cuivre autour d'une bouteille en verre, en colonne (revue E1 : trois lingots en
    # colonne sont le paratonnerre du jeu). Elle sort vide : on la remplit à la pompe (revue F7).
    avec_forme("air_tank", ["C", "B", "C"], {"C": "minecraft:copper_ingot", "B": "minecraft:glass_bottle"},
               f"{NS}:air_tank", composants={"minecraft:damage": SECONDES_BOUTEILLE})
    # Proposée : un âtre de briques autour d'un feu de camp.
    avec_forme("fireplace", ["BBB", "B B", "BFB"], {"B": "minecraft:bricks", "F": "minecraft:campfire"},
               f"{NS}:fireplace")
    # Proposée : un fourneau habillé de fer.
    avec_forme("stove", ["III", "IFI", "I I"], {"I": "minecraft:iron_ingot", "F": "minecraft:furnace"},
               f"{NS}:stove")
    # Proposée : un piston dans un corps de cuivre (6 lingots), une poudre de redstone pour le mécanisme.
    avec_forme("air_pump", ["C C", "CPC", "CRC"],
               {"C": "minecraft:copper_ingot", "P": "minecraft:piston", "R": "minecraft:redstone"},
               f"{NS}:air_pump")


# ---------------------------------------------------------------- lot D, cultures (15/12/2026)

# Les quatre stades de l'orge et du seigle : la levée, puis les dessins de la planche (jeune, mûr) et,
# entre eux, un stade d'épiaison encore vert, dessiné au lot D dans le même style.
STADES_ORGE = [
    plante([(4, 2), (8, 3), (12, 2)], "#5f9a2e"),
    ORGE_JEUNE,
    plante([(1, 8), (4, 10), (7, 9), (10, 10), (13, 8)], "#6f9a3a", epi("#8aa848", "#a8c060", "#c0d080"),
           feuilles="#7fbc4a"),
    ORGE_MUR,
]
STADES_SEIGLE = [
    plante([(4, 2), (8, 3), (12, 2)], "#4f8a3e"),
    SEIGLE_JEUNE,
    plante([(1, 10), (4, 12), (7, 11), (10, 12), (13, 10)], "#5f8a4a", epi("#7a9a60", "#98b078", "#b0c090"),
           feuilles="#6fa85a"),
    SEIGLE_MUR,
]

# (identifiant, gabarit, pile, composants, dessin, nom français, nom anglais, onglet). Le voile et
# l'ombrière sont les objets de leurs blocs, déclarés en code (`contenu::blocs`, gabarit du tapis).
OBJETS_D = [
    ("barley_seeds", "minecraft:wheat_seeds", None, {}, "barley_seeds", "Graines d'orge", "Barley Seeds", NATURELS),
    ("rye_seeds", "minecraft:wheat_seeds", None, {}, "rye_seeds", "Graines de seigle", "Rye Seeds", NATURELS),
    ("barley", "minecraft:wheat", None, {}, "barley", "Orge", "Barley", INGREDIENTS),
    ("rye", "minecraft:wheat", None, {}, "rye", "Seigle", "Rye", INGREDIENTS),
    # Gabarit `None` : l'objet du bloc, que le bloc déclare (même identifiant) ; ici son dessin.
    ("winter_fleece", None, None, {}, "winter_fleece", "Voile d'hivernage", "Winter Fleece", FONCTIONNELS),
    ("shade_cloth", None, None, {}, "shade_cloth", "Ombrière", "Shade Cloth", FONCTIONNELS),
]
BLOC_POSE.update({"barley_seeds": "barley", "rye_seeds": "rye"})

# Les cultures nouvelles, et ce que les fermiers des villages replantent.
CULTURES_SEMEES = {"flax": "flax_seeds", "barley": "barley_seeds", "rye": "rye_seeds"}

# Arguments des annonces de mort : culture, température, seuil (revue E1 du lot D). Une annonce par
# champ, par sorte et par jour : elle ne compte pas les plants, qui meurent un à un dans la nuit.
MESSAGES_D = {
    "paillage_fait": ("Terre paillée\u00a0: +3\u00a0°C contre le gel et protection contre la sécheresse.",
                      "Farmland mulched: 3 °C more against frost, safe from drought."),
    "paillage_deja": ("Cette terre est déjà paillée.", "This farmland is already mulched."),
    "paillage_terre": ("Labourez d'abord cette terre à la houe\u00a0: la paille se pose sur une terre labourée.",
                       "Till this soil with a hoe first: straw goes on farmland."),
    "paillage_plante": ("La terre paillée n'accepte que les cultures des champs\u00a0: retirez d'abord cette plante.",
                        "Mulched farmland only holds field crops: remove this plant first."),
    "voile_refuse": ("Le voile se pose au-dessus d'une culture des champs, d'un buisson de baies ou d'une culture morte.",
                     "The fleece goes over a field crop, a berry bush or a dead crop."),
    "ombriere_refusee": ("L'ombrière doit s'appuyer sur un piquet, une barrière ou un mur, à %s blocs au "
                         "plus de toile en toile\u00a0; jamais sur une plante ni sur une autre ombrière.",
                         "The shade cloth must rest on a post, a fence or a wall, at most %s blocks away along the cloth; never on a plant or on another shade cloth."),
    "ombriere_occupee": ("La place est prise\u00a0: l'ombrière ne peut pas s'étendre de ce côté.",
                         "That spot is taken: the shade cloth cannot extend this way."),
    "poudre_refusee": ("Trop froid, trop chaud ou trop sombre\u00a0: la poudre d'os n'a aucun effet sur cette culture.",
                       "Too cold, too hot or too dark: bone meal does nothing to this crop."),
    "mort_gel": ("Le gel tue vos cultures (%s) ici\u00a0: %s\u00a0°C (gel sous %s\u00a0°C). Elles laissent de la paille.",
                 "Frost is killing your crops (%s) here: %s °C, frost below %s °C. They leave straw."),
    "mort_chaleur": ("La chaleur tue vos cultures (%s) ici\u00a0: %s\u00a0°C (mortel au-dessus de %s\u00a0°C). Une ombrière "
                     "les protège.",
                     "Heat is killing your crops (%s) here: %s °C, lethal above %s °C. A shade cloth protects them."),
    "mort_secheresse": ("La sécheresse tue vos cultures (%s) ici\u00a0: %s\u00a0°C sans eau (mortel au-dessus de "
                        "%s\u00a0°C). Arrosez ou paillez.",
                        "Drought is killing your crops (%s) here: %s °C without water, above %s °C. Water or mulch them."),
    # Un champ que le joueur n'a pas semé, loin de chez lui (celui d'un village).
    "mort_gel_voisin": ("Le gel tue un champ voisin (%s)\u00a0: %s\u00a0°C, gel sous %s\u00a0°C.", "Frost is killing a nearby field (%s): %s °C, frost below %s °C."),
    "mort_chaleur_voisin": ("La chaleur tue un champ voisin (%s)\u00a0: %s\u00a0°C, mortel au-dessus de %s\u00a0°C.",
                            "Heat is killing a nearby field (%s): %s °C, deadly above %s °C."),
    "mort_secheresse_voisin": ("La sécheresse tue un champ voisin (%s).", "Drought is killing a nearby field (%s)."),
    "mort_ombre": ("Vos cultures (%s) meurent sans lumière du ciel\u00a0: %s\u00a0°C, plus de %s jours sous terre.",
                   "Your crops (%s) are dying without skylight: %s °C, over %s days underground."),
    "gel_menace": ("Gel en vue\u00a0: vos cultures (%s) sont à %s\u00a0°C et mourront sous %s\u00a0°C. Récoltez-les, "
                   "paillez ou posez un voile.",
                   "Frost ahead: your crops (%s) are at %s °C and will die below %s °C. Harvest them, or cover them with fleece or mulch."),
    "ombriere_autre_chunk": ("La toile ne s'étend pas plus loin par le dessus (limite de chunk)\u00a0: posez la "
                             "suivante contre le bord de la dernière toile.",
                             "The cloth can't extend further from the top here (chunk border): place the next one against the side of the last cloth."),
    "etat_culture": ("%s\u00a0: %s\u00a0°C ici\u00a0; meurt sous %s\u00a0°C et au-dessus de %s\u00a0°C\u00a0; pousse à %s\u00a0%% de la vitesse "
                     "normale.",
                     "%s: %s °C here; dies below %s °C and above %s °C; grows at %s%% of normal speed."),
    "etat_culture_inconnu": ("%s\u00a0: le climat d'ici n'est pas encore connu\u00a0; réessayez dans un instant.",
                             "%s: the climate here is not known yet; check again in a moment."),
}

# Où l'on trouve l'orge et le seigle (revue E8) : les biomes froids, nommés.
OU_RUSTIQUES = ("Graines trouvées dans l'herbe et les fougères des biomes froids\u00a0: taïga, plaines enneigées, prairie, "
                "bosquet, collines venteuses.",
                "Seeds found by breaking grass and ferns in cold biomes: taiga, snowy plains, meadow, grove, windswept hills.")
INFOBULLES_D = {
    "straw": ("Clic droit sur de la terre labourée ou une culture\u00a0: paille le sol (+3\u00a0°C contre le gel, "
              "protège de la sécheresse).",
              "Right-click farmland or its crop: mulch, +3 °C against frost, no drought."),
    "flax_seeds": ("Se sèment sur terre labourée. Trouvées dans l'herbe des plaines.",
                   "Sown on farmland. Found by breaking grass in plains."),
    "barley_seeds": ("Orge rustique\u00a0: pousse de 6 à 20\u00a0°C, 20\u00a0% plus vite que le blé, gèle sous -12\u00a0°C. " + OU_RUSTIQUES[0],
                     "Hardy barley: grows from 6 to 20 °C, 20% faster than wheat, dies of frost below -12 °C. " + OU_RUSTIQUES[1]),
    "rye_seeds": ("Seigle rustique\u00a0: pousse de 6 à 20\u00a0°C, gèle sous -15\u00a0°C. " + OU_RUSTIQUES[0],
                  "Hardy rye: grows from 6 to 20 °C, dies of frost below -15 °C. " + OU_RUSTIQUES[1]),
    "seuils_culture": ("Pousse de %s à %s\u00a0°C\u00a0; meurt sous %s\u00a0°C et au-dessus de %s\u00a0°C.",
                       "Grows from %s to %s °C; dies below %s °C and above %s °C."),
    "barley": ("Trois en ligne\u00a0: un pain\u00a0; trois en colonne\u00a0: de la paille.",
               "Three in a row: bread; three in a column: straw."),
    "rye": ("Trois en ligne\u00a0: un pain\u00a0; trois en colonne\u00a0: de la paille.",
            "Three in a row: bread; three in a column: straw."),
    "winter_fleece": ("Posé sur une culture, des baies ou une culture morte\u00a0: +4\u00a0°C contre le gel, pousse "
                      "ralentie de 20\u00a0%. Retirez-le au printemps.",
                      "Placed over a field crop, berries or a dead crop: +4 °C against frost, 20% slower growth. Remove it in spring."),
    "shade_cloth": ("Tendue en hauteur sur des barrières, murets ou bûches\u00a0: -5\u00a0°C contre la chaleur pour "
                    "les cultures jusqu'à 3 blocs en dessous. Clic droit sur le dessus\u00a0: s'étend dans la "
                    "direction où vous regardez.",
                    "Laid flat up high on fences or posts: -5 °C against heat for crops up to 3 blocks below. "
                    "Right-click its top: it extends the way you look."),
}

# Les blocs du lot D sans objet à eux (la paille paille la terre, une culture tuée laisse la
# culture morte) et ceux que posent le voile et l'ombrière.
BLOCS_D_NOMS = {
    "mulch": ("Terre paillée", "Mulched Farmland"),
    "dead_crop": ("Culture morte", "Dead Crop"),
    "winter_fleece": ("Voile d'hivernage", "Winter Fleece"),
    "shade_cloth": ("Ombrière", "Shade Cloth"),
}


def objets_d():
    return objets_declares(OBJETS_D)


def cultures_d():
    langues = {"fr_fr": {}, "en_us": {}}
    # L'orge et le seigle rendent comme le blé (un grain), et un peu de paille (revue E12).
    for nom, graines, stades, fr, en in (("barley", "barley_seeds", STADES_ORGE, "Orge", "Barley"),
                                         ("rye", "rye_seeds", STADES_SEIGLE, "Seigle", "Rye")):
        for lang, textes in culture(nom, graines, stades, fr, en, recolte=(1, 1), paille=True).items():
            langues[lang].update(textes)
    return langues


def textes_d():
    langues = {"fr_fr": {}, "en_us": {}}
    for prefixe, table in ((f"message.{NS}", MESSAGES_D), (f"infobulle.{NS}", INFOBULLES_D)):
        for cle, (fr, en) in table.items():
            langues["fr_fr"][f"{prefixe}.{cle}"] = fr
            langues["en_us"][f"{prefixe}.{cle}"] = en
    return langues


def assombrir(im, f):
    """Le même dessin, plus sombre (terre mouillée)."""
    from PIL import Image
    r, g, b, a = im.convert("RGBA").split()
    r, g, b = (c.point(lambda v: int(v * f)) for c in (r, g, b))
    return Image.merge("RGBA", (r, g, b, a))


def image(nom, im):
    dest = ASSETS / "textures" / "block" / f"{nom}.png"
    dest.parent.mkdir(parents=True, exist_ok=True)
    im.save(dest)


def blocs_d():
    """Terre paillée, culture morte, voile d'hivernage et ombrière : le code les déclare
    (`contenu::blocs`) ; ici leurs modèles, textures, états, butins et étiquettes."""
    # Terre paillée : le modèle de la terre labourée du jeu, le paillage dessus, le flanc à bord de
    # paille ; sèche (humidité 0 à 6) ou mouillée (7), plus sombre, comme la terre labourée (E3).
    image("mulch", PAILLAGE)
    image("mulch_moist", assombrir(PAILLAGE, 0.72))
    image("mulch_side", PAILLAGE_COTE)
    # Horizon n'a pas `template_farmland` : le pavé de 15 pixels de la terre labourée, écrit ici.
    cote = {"uv": [0, 1, 16, 16], "texture": "#dirt"}
    for modele, dessus in (("mulch", "mulch"), ("mulch_moist", "mulch_moist")):
        ecrire(ASSETS / "models" / "block" / f"{modele}.json", {
            "textures": {"dirt": f"{NS}:block/mulch_side", "top": f"{NS}:block/{dessus}",
                         "particle": f"{NS}:block/mulch_side"},
            "elements": [{"from": [0, 0, 0], "to": [16, 15, 16], "faces": {
                "down": {"uv": [0, 0, 16, 16], "texture": "#dirt", "cullface": "down"},
                "up": {"uv": [0, 0, 16, 16], "texture": "#top"},
                **{f: dict(cote, cullface=f) for f in ("north", "south", "east", "west")}}}]})
    ecrire(ASSETS / "blockstates" / "mulch.json", {"variants": {
        f"moisture={m}": {"model": f"{NS}:block/{'mulch_moist' if m == 7 else 'mulch'}"} for m in range(8)}})
    # Culture morte : couchée, brune et grise (E4), puis plus basse quand elle retourne à la terre.
    image("dead_crop", CULTURE_MORTE)
    image("dead_crop_faded", CULTURE_MORTE_FANEE)
    for modele in ("dead_crop", "dead_crop_faded"):
        ecrire(ASSETS / "models" / "block" / f"{modele}.json",
               {"parent": "minecraft:block/crop", "textures": {"crop": f"{NS}:block/{modele}"}})
    ecrire(ASSETS / "blockstates" / "dead_crop.json", {"variants": {
        f"fane={f},jeune={j}": {"model": f"{NS}:block/{'dead_crop_faded' if f >= 2 else 'dead_crop'}"}
        for f in range(4) for j in ("false", "true")}})
    # Voile d'hivernage : posé dans le bloc au-dessus de la culture, il retombe sur elle (le modèle
    # descend d'un bloc, comme sur la planche : un voile laiteux qui couvre la culture).
    image("winter_fleece", VOILE)
    faces = {f: {"texture": "#voile", "uv": [0, 0, 16, 16]} for f in ("up", "down", "north", "south", "east", "west")}
    ecrire(ASSETS / "models" / "block" / "winter_fleece.json", {
        "ambientocclusion": False,
        "textures": {"voile": f"{NS}:block/winter_fleece", "particle": f"{NS}:block/winter_fleece"},
        "elements": [{"from": [0.5, -16, 0.5], "to": [15.5, 1, 15.5], "faces": faces}]})
    ecrire(ASSETS / "blockstates" / "winter_fleece.json",
           {"variants": {"": {"model": f"{NS}:block/winter_fleece"}}})
    # Ombrière : la toile ajourée de la planche, à plat comme un tapis.
    image("shade_cloth", OMBRIERE_TOILE)
    faces = {f: {"texture": "#toile", "uv": [0, 0, 16, 1] if f not in ("up", "down") else [0, 0, 16, 16]}
             for f in ("up", "down", "north", "south", "east", "west")}
    ecrire(ASSETS / "models" / "block" / "shade_cloth.json", {
        "ambientocclusion": False,
        "textures": {"toile": f"{NS}:block/shade_cloth", "particle": f"{NS}:block/shade_cloth"},
        "elements": [{"from": [0, 0, 0], "to": [16, 1, 16], "faces": faces}]})
    ecrire(ASSETS / "blockstates" / "shade_cloth.json", {"variants": {"": {"model": f"{NS}:block/shade_cloth"}}})
    # Butins, au format de 26.x : la terre paillée rend sa terre et sa paille (E4), la culture morte
    # sa paille (une fois sur trois si elle est morte en levée, S6), le voile et l'ombrière se
    # reprennent.
    une = {"type": "minecraft:survives_explosion"}
    jeune = {"type": "minecraft:match_block", "blocks": f"{NS}:dead_crop", "state": {"jeune": "true"}}
    pools = {
        "mulch": [[{"type": "minecraft:item", "name": "minecraft:dirt"}],
                  [{"type": "minecraft:item", "name": f"{NS}:straw"}]],
        "dead_crop": [[{"type": "minecraft:alternatives", "children": [
            {"type": "minecraft:item", "name": f"{NS}:straw", "condition": {"type": "minecraft:all_of", "terms": [
                jeune, {"type": "minecraft:random_chance", "chance": 1 / 3}]}},
            {"type": "minecraft:item", "name": f"{NS}:straw",
             "condition": {"type": "minecraft:inverted", "term": jeune}}]}]],
        "winter_fleece": [[{"type": "minecraft:item", "name": f"{NS}:winter_fleece"}]],
        "shade_cloth": [[{"type": "minecraft:item", "name": f"{NS}:shade_cloth"}]],
    }
    for bloc, entrees in pools.items():
        ecrire(DATA / "loot_table" / "blocks" / f"{bloc}.json", {
            "type": "minecraft:block",
            "pools": [{"rolls": 1, "condition": une, "entries": e} for e in entrees],
            "random_sequence": f"{NS}:blocks/{bloc}",
        })
    tags = MOD / "data" / "minecraft" / "tags"
    # La terre paillée se prend à la pelle, comme la terre labourée.
    # Le fumier aussi (lot « animaux »).
    ecrire(tags / "block" / "mineable" / "shovel.json",
           {"replace": False, "values": facultatifs([f"{NS}:mulch", f"{NS}:manure"])})
    ecrire(DATA / "tags" / "item" / "cereales_rustiques.json",
           {"replace": False, "values": facultatifs([f"{NS}:barley", f"{NS}:rye"])})
    # La terre paillée fait pousser comme une terre humide (F1 : `SolPaille::is_fertile`), et porte
    # les citrouilles et les pastèques des tiges (E5 : `#minecraft:supports_stem_fruit`, relevée en jeu).
    ecrire(tags / "block" / "grows_crops.json", {"replace": False, "values": facultatifs([f"{NS}:mulch"])})
    ecrire(tags / "block" / "supports_stem_fruit.json", {"replace": False, "values": facultatifs([f"{NS}:mulch"])})
    # Le grain nourrit les bêtes qui mangent le blé, les graines les volailles (E13).
    for etiquette in ("cow_food", "sheep_food", "goat_food", "horse_food", "llama_food"):
        ecrire(tags / "item" / f"{etiquette}.json",
               {"replace": False, "values": facultatifs([f"{NS}:barley", f"{NS}:rye"])})
    for etiquette in ("chicken_food", "parrot_food"):
        ecrire(tags / "item" / f"{etiquette}.json",
               {"replace": False, "values": facultatifs([f"{NS}:barley_seeds", f"{NS}:rye_seeds"])})
    return {
        "fr_fr": {f"block.{NS}.{b}": fr for b, (fr, _) in BLOCS_D_NOMS.items()},
        "en_us": {f"block.{NS}.{b}": en for b, (_, en) in BLOCS_D_NOMS.items()},
    }


def recettes_d():
    """Recettes du lot D, proposées, à valider en jeu (notées dans `vault/13`). Aucune ne recouvre
    une recette du jeu : le pain de blé est en ligne de blé, la paille de blé en colonne de blé."""
    cereales = f"#{NS}:cereales_rustiques"
    # Trois grains d'orge ou de seigle en ligne : un pain, comme le blé.
    avec_forme("bread_from_rustic_grain", ["###"], {"#": cereales}, "minecraft:bread")
    # Trois en colonne : de la paille, comme le blé (lot A1).
    avec_forme("straw_from_rustic_grain", ["#", "#", "#"], {"#": cereales}, f"{NS}:straw")
    # Voile : trois laines tendues sur deux bâtons, six voiles (un tapis donne 1,5 par laine).
    avec_forme("winter_fleece", ["WWW", "S S"], {"W": "#minecraft:wool", "S": "minecraft:stick"},
               f"{NS}:winter_fleece", 6)
    # Ombrière : trois fibres de lin tendues sur deux bâtons, six ombrières.
    avec_forme("shade_cloth", ["FFF", "S S"], {"F": f"{NS}:flax", "S": "minecraft:stick"}, f"{NS}:shade_cloth", 6)

# ---------------------------------------------------------------- lot E, réserves et élevage (15/12/2026)

# Manger comme le jeu mange (le gabarit, le cuir, n'est pas un aliment).
MANGER = {"consume_seconds": 1.6, "animation": "eat", "sound": "minecraft:entity.generic.eat",
          "has_consume_particles": True}


def aliment(nourriture, saturation, *autres):
    """Les composants d'un aliment du mod : faim et saturation du jeu, la bouchée."""
    c = {"minecraft:food": {"nutrition": nourriture, "saturation": saturation}, "minecraft:consumable": MANGER}
    for a in autres:
        c.update(a)
    return c


BOCAL_RENDU = {"minecraft:use_remainder": {"id": f"{NS}:jar", "count": 1}}

# (identifiant, gabarit, pile, composants, dessin, nom français, nom anglais, onglet). Leurs durées de
# garde, leur apport aux 4 jauges et la soif de la salaison sont dans le code (`domaine::conservation`,
# `nutrition`, `hydratation`).
OBJETS_E = [
    ("flour", "minecraft:sugar", None, {}, "flour", "Farine", "Flour", INGREDIENTS),
    ("jar", "minecraft:sugar", None, {}, "jar", "Bocal", "Jar", INGREDIENTS),
    ("cheese", "minecraft:leather", 64, aliment(5, 6.0), "cheese", "Fromage", "Cheese", NOURRITURE),
    ("salted_meat", "minecraft:leather", 64, aliment(6, 9.6), "salted_meat", "Viande salée", "Salted Meat", NOURRITURE),
    ("salted_fish", "minecraft:leather", 64, aliment(5, 6.0), "salted_fish", "Poisson salé", "Salted Fish", NOURRITURE),
    ("smoked_meat", "minecraft:leather", 64, aliment(8, 12.0), "smoked_meat", "Viande fumée", "Smoked Meat", NOURRITURE),
    ("smoked_fish", "minecraft:leather", 64, aliment(6, 9.6), "smoked_fish", "Poisson fumé", "Smoked Fish", NOURRITURE),
    ("jerky", "minecraft:leather", 64, aliment(4, 6.4), "jerky", "Viande séchée", "Jerky", NOURRITURE),
    ("dried_fruit", "minecraft:leather", 64, aliment(3, 3.6), "dried_fruit", "Fruits secs", "Dried Fruit", NOURRITURE),
    ("preserves", "minecraft:leather", 16, aliment(6, 7.2, BOCAL_RENDU), "preserves", "Conserve", "Preserves",
     NOURRITURE),
]

# Les blocs du lot E (déclarés en code, `contenu::blocs_des_reserves`) et leur onglet.
BLOCS_E = {"millstone": FONCTIONNELS, "cask": FONCTIONNELS, "drying_rack": FONCTIONNELS,
           "hay_rack": FONCTIONNELS, "bedding": FONCTIONNELS}
BLOCS_E_NOMS = {
    "millstone": ("Meule", "Millstone"),
    "cask": ("Tonneau", "Cask"),
    "drying_rack": ("Séchoir", "Drying Rack"),
    "hay_rack": ("Râtelier", "Hay Rack"),
    "bedding": ("Litière", "Straw Bedding"),
}

# Les messages du lot E : le code ne connaît que leurs clés (un test vérifie qu'aucune ne manque).
# Une clé `<clé>_1` est le singulier, choisie par le code quand le nombre vaut 1 (revue E18).
MESSAGES_E = {
    "nombre_decimal": ("%s,%s", "%s.%s"),
    "duree_heures": ("%s heures", "%s hours"),
    "duree_heures_1": ("%s heure", "%s hour"),
    "duree_jours": ("%s jours", "%s days"),
    "duree_jours_1": ("%s jour", "%s day"),
    "duree_et": ("%s et %s", "%s and %s"),
    "reserves_attente": ("Les réserves de ce monde se chargent\u00a0: réessayez dans un instant.",
                         "This world's stores are loading: try again in a moment."),
    "reserves_figees": ("Réserves d'une version plus récente du mod\u00a0: impossible de les modifier ici.",
                        "These stores come from a newer version of the mod: nothing changes here."),
    "reserves_chunk_plein": ("Trop de réserves remplies ici\u00a0: %s tonneaux, séchoirs et râteliers garnis au "
                             "maximum par tronçon de 16\u00a0×\u00a016 blocs.",
                             "Too many filled stores here: at most %s casks, drying racks and filled hay racks per 16 × 16 block section."),
    "litieres_chunk_plein": ("Trop de litières dans ces 16 × 16 blocs\u00a0: celle-ci ne peut pas être posée.",
                             "Too much bedding in this 16 × 16 block section: this one is not placed."),
    "gate_refuse": ("%s\u00a0: cet aliment est avarié et ne sert plus qu'au compost.", "%s is spoiled: it is only good for compost now."),
    "meule_vide": ("Meule\u00a0: du blé, de l'orge ou du seigle donne de la farine (se conserve 120 jours). "
                   "Accroupissez-vous pour moudre toute la pile.",
                   "Millstone: one wheat, barley or rye gives one flour, which keeps 120 days. Crouch for the whole handful."),
    "meule_refuse": ("La meule ne moud que le blé, l'orge et le seigle (refusé\u00a0: %s).",
                     "The millstone only grinds wheat, barley and rye, not: %s."),
    "tonneau_vide": ("Tonneau vide\u00a0: un seau de lait et du sel pour faire du fromage, ou de la viande ou du "
                     "poisson crus avec du sel. Accroupissez-vous pour mettre toute la pile.",
                     "Empty cask: a bucket of milk and one salt for cheese, or raw meat or fish and salt. Crouch for the whole stack."),
    "tonneau_lait": ("%s seaux de lait sur %s\u00a0: ajoutez du sel pour lancer l'affinage du fromage (4 jours). "
                     "Un seau vide permet de reprendre le lait. Sans sel, le lait vieillit comme à l'air "
                     "libre.",
                     "%s of %s buckets of milk: add one salt, the cheese ripens in 4 days. An empty bucket takes milk back. Without salt, the milk ages as in the open."),
    "tonneau_lait_1": ("%s seau de lait sur %s\u00a0: ajoutez du sel pour lancer l'affinage du fromage (4 jours). "
                       "Un seau vide permet de reprendre le lait. Sans sel, le lait vieillit comme à l'air "
                       "libre.",
                       "%s of %s buckets of milk: add one salt, the cheese ripens in 4 days. An empty bucket takes milk back. Without salt, the milk ages as in the open."),
    "tonneau_cru": ("%s sur %s morceaux (%s)\u00a0: ajoutez %s unités de sel, la salaison prend un jour. "
                    "Accroupissez-vous à main nue pour les reprendre.",
                    "%s of %s pieces (%s): add %s salt, salting takes one day. Crouch with an empty hand to take them back."),
    "tonneau_cru_1": ("%s sur %s morceaux (%s)\u00a0: ajoutez %s unité de sel, la salaison prend un jour. "
                      "Accroupissez-vous à main nue pour les reprendre.",
                      "%s of %s pieces (%s): add %s salt, salting takes one day. Crouch with an empty hand to take them back."),
    "tonneau_affinage": ("Le fromage s'affine\u00a0: encore %s.", "The cheese is ripening: %s left."),
    "tonneau_salaison": ("En saumure\u00a0: encore %s.", "In brine: %s left."),
    "tonneau_pris": ("Vous sortez %s × %s.", "You take out %s: %s."),
    "tonneau_pris_1": ("Vous sortez %s × %s.", "You take out %s: %s."),
    "tonneau_repris": ("Vous reprenez %s × %s.", "You take back %s: %s."),
    "tonneau_seau_pour_lait": ("Le lait se reprend avec un seau vide en main.", "Take milk back with an empty bucket in hand."),
    "tonneau_pas_de_lait": ("Il n'y a pas de lait à reprendre dans ce tonneau.", "There is no milk to take back from this cask."),
    "tonneau_autre_sorte": ("Une seule sorte à la fois dans ce tonneau.", "One kind at a time in this cask."),
    "tonneau_plein": ("Le tonneau est plein.", "The cask is full."),
    "tonneau_occupe": ("Le tonneau travaille déjà\u00a0: attendez la fin, puis videz-le à main nue.",
                       "The cask is already at work: wait, then empty it with an empty hand."),
    "tonneau_contient": ("Ce tonneau contient déjà\u00a0: %s. Une seule sorte à la fois\u00a0; accroupissez-vous à "
                         "main nue pour reprendre le contenu.",
                         "This cask already holds: %s. One kind at a time; crouch with an empty hand to take it back."),
    "tonneau_rien_a_saler": ("Rien à saler\u00a0: mettez d'abord du lait, de la viande ou du poisson crus.",
                             "Nothing to salt: put in milk, raw meat or raw fish first."),
    "tonneau_deja_sale": ("C'est déjà salé\u00a0: attendez la fin.", "Already salted: wait until it is done."),
    "tonneau_pas_assez_de_sel": ("Il faut %s unités de sel\u00a0: 1 pour le lait, 1 pour 8 morceaux.",
                                 "It needs %s salt: one for milk, one per 8 pieces."),
    "tonneau_pas_assez_de_sel_1": ("Il faut %s unité de sel\u00a0: 1 pour le lait, 1 pour 8 morceaux.",
                                   "It needs %s salt: one for milk, one per 8 pieces."),
    "tonneau_refuse": ("Le tonneau n'accepte pas\u00a0: %2$s. Il accepte le lait, le sel, la viande et le poisson crus.",
                       "The cask does not take: %2$s. It takes milk, salt, raw meat or raw fish."),
    "sechoir_vide": ("Séchoir vide\u00a0: fruits ou viande crue (%s au maximum). Le séchage se fait à l'air "
                     "libre, par temps sec, quand vous restez dans les parages. Accroupissez-vous pour poser "
                     "toute la pile.",
                     "Empty drying rack: fruit or raw meat, %s at most. It dries in the open, in dry weather, while you stay nearby. Crouch for the whole stack."),
    "sechoir_pose": ("%s sur %s au séchoir\u00a0: comptez un jour de temps sec.", "%s of %s on the rack: one day of dry weather."),
    "sechoir_seche": ("%s morceaux, secs à %s\u00a0%%\u00a0: encore %s de beau temps.", "%s pieces, %s%% dry: %s more of dry weather."),
    "sechoir_seche_1": ("%s morceau, sec à %s\u00a0%%\u00a0: encore %s de beau temps.", "%s piece, %s%% dry: %s more of dry weather."),
    "sechoir_toit": ("Rien ne sèche sous un toit\u00a0: le séchoir doit être à ciel ouvert.",
                     "Nothing dries under a roof: the rack needs open sky above it."),
    "sechoir_pluie": ("Il pleut\u00a0: rien ne sèche tant que la pluie dure.", "It is raining: nothing dries while the rain lasts."),
    "sechoir_hiver": ("L'hiver est humide ici\u00a0: rien ne sèche avant le printemps.",
                      "Winter is damp here: nothing dries before spring."),
    "sechoir_end": ("Rien ne sèche dans l'End. Dans le Nether, tout sèche.", "Nothing dries in the End. In the Nether, everything dries."),
    "sechoir_pris": ("Vous reprenez %s morceaux\u00a0: %s.", "You take %s pieces: %s."),
    "sechoir_pris_1": ("Vous reprenez %s morceau\u00a0: %s.", "You take %s piece: %s."),
    "sechoir_en_cours": ("Séchage en cours\u00a0: videz-le, accroupi et main nue, avant d'en remettre.",
                         "Already drying: crouch with an empty hand to take it back before adding more."),
    "sechoir_contient": ("Ce séchoir contient déjà\u00a0: %s. Une seule sorte à la fois.", "This rack already holds: %s. One kind at a time."),
    "sechoir_autre_sorte": ("Une seule sorte à la fois sur ce séchoir.", "One kind at a time on this rack."),
    "sechoir_plein": ("Le séchoir est plein\u00a0: %s au maximum.", "The rack is full: %s at most."),
    "sechoir_refuse": ("Le séchoir n'accepte pas\u00a0: %2$s. Il accepte les fruits et la viande crue.",
                       "The rack does not take: %2$s. It takes fruit and raw meat."),
    "ratelier_vide": ("Râtelier vide : du foin pour les herbivores, du grain pour les poules, des légumes pour les cochons et les lapins. Accroupi, toute la pile.",
                      "Empty hay rack: hay for grazers, seeds for chickens, vegetables for pigs and rabbits. Crouch for the whole stack."),
    "ratelier_contenu": ("Râtelier\u00a0: %s/%s bottes de paille, graines\u00a0: %s, légumes\u00a0: %s. L'hiver, les bêtes "
                         "à moins de 8 blocs qui le voient viennent y manger.",
                         "Hay rack: %s of %s hay bales, %s seeds, %s vegetables. In winter, animals within 8 blocks that can see it eat here."),
    "ratelier_plein": ("Le râtelier n'a plus de place pour\u00a0: %2$s.", "The hay rack has no more room for: %2$s."),
    "ratelier_autre_sorte": ("Une seule sorte de graines et de légumes à la fois\u00a0: %2$s attendra.",
                             "One kind of seed and one of vegetable at a time: %2$s will have to wait."),
    "ratelier_refuse": ("Le râtelier refuse\u00a0: %2$s. Il accepte bottes de paille, graines et légumes.",
                        "The hay rack does not take: %2$s. It takes hay, seeds and vegetables."),
    "aliment_avarie": ("Cet aliment était avarié\u00a0: il ne remplit vos réserves qu'à moitié et peut vous rendre malade.",
                       "This food was spoiled: it only half feeds your body's reserves and may make you sick."),
    # Le froid (règles validées par Kolann le 17/12/2026) : congelé, il ne se mange pas ; le titre
    # d'un conteneur ouvert dit sa température, après le nom du jeu (« Coffre · 3 °C · réfrigéré »).
    "aliment_congele": ("Congelé\u00a0: laissez-le dégeler 2 h (1 h près d'un feu), ou cuisez-le s'il est cru.",
                        "Frozen: thaw it (2 h > 0 °C, 1 h near a fire), or cook if raw."),
    "conteneur_titre": (" · %s\u00a0°C · %s", " · %s °C · %s"),
    "conteneur_temperature": (" · %s\u00a0°C", " · %s °C"),
    "conteneur_ligne": ("%s\u00a0°C · %s", "%s °C · %s"),
    "conteneur_congelation": ("congélation", "freezer"),
    "conteneur_refrigere": ("réfrigéré", "fridge"),
    "conteneur_cave": ("cave", "cellar"),
    "conteneur_tempere": ("tempéré", "mild"),
    "conteneur_chaud": ("chaud", "warm"),
    "elevage_grace": ("Élevage\u00a0: le froid, la chaleur et la faim hivernale affecteront les bêtes dans %s "
                      "jours. Garnissez râteliers et litières.",
                      "Husbandry: cold, heat and winter hunger will count for animals in %s days. Fill hay racks and bedding."),
    # À la première bête d'élevage d'un joueur, la grâce passée ; le premier message d'un monde neuf.
    "elevage_compte": ("Élevage\u00a0: le froid, la chaleur et la faim en hiver comptent pour vos bêtes. "
                       "Garnissez râteliers et litières.",
                       "Husbandry: cold, heat and winter hunger count for your animals. Fill hay racks and bedding."),
    "accueil": ("Premier jour\u00a0: trouvez à boire, un abri et un lit. Le carnet, dans l'inventaire, explique le reste.",
                "First day: find water, shelter and a bed. The notebook, in your inventory, explains the rest."),
    "elevage_grace_1": ("Élevage\u00a0: le froid, la chaleur et la faim hivernale affecteront les bêtes dans %s "
                        "jour. Garnissez râteliers et litières.",
                        "Husbandry: cold, heat and winter hunger will count for animals in %s day. Fill hay racks and bedding."),
    "bete_calme": ("Calme", "Calm"),
    "bete_se_calme": ("Stress %s/100, en baisse", "Stress %s/100, easing"),
    "bete_stressee": ("Stress %s/100\u00a0: %s", "Stress %s/100: %s"),
    "bete_encore_calme": ("Encore calme\u00a0: %s", "Still calm: %s"),
    "bete_confort": ("confort %s à %s\u00a0°C", "comfort %s to %s °C"),
    "bete_survie": ("survie %s à %s\u00a0°C", "survival %s to %s °C"),
    "bete_des_caves": ("bête des cavernes\u00a0: ni saison ni ciel", "cave creature: no season, no sky"),
    "bete_en_grace": ("période de grâce", "days of grace"),
    "bete_nourrie": ("Nourrie pour la journée.", "Fed for the day."),
    "bete_souffre": ("%s souffre (%s) et perd de la vie.", "%s is suffering (%s) and losing health."),
    "cause_froid": ("froid", "cold"),
    "cause_chaleur": ("chaleur", "heat"),
    "cause_faim": ("pas de fourrage", "no fodder"),
    "cause_ciel": ("pas de fenêtre", "no window"),
    "cause_air": ("air vicié", "stale air"),
    "lait_stress": ("Trop stressée pour donner du lait\u00a0: %s.", "Too stressed to give milk: %s."),
    "lait_attente": ("Pas encore de lait\u00a0: à traire dans %s\u00a0h de jeu environ.", "No milk yet: ready in about %s in-game h."),
    "lait_attente_jours": ("Pas encore de lait\u00a0: à traire dans %s jours environ.", "No milk yet: ready in about %s days."),
    "laine_stress": ("Trop stressé pour que sa laine vaille la tonte\u00a0: %s.", "Too stressed for its wool to be worth shearing: %s."),
    "stress_en_baisse": ("stress en baisse, à laisser au calme", "stress easing, leave it in peace"),
    "tonte_hiver": ("Tondu en plein hiver, ce mouton craint le froid sous %s\u00a0°C.", "Sheared in winter, this sheep suffers from cold below %s °C."),
    "tonte_automne": ("Si sa laine ne repousse pas avant l'hiver, ce mouton craindra le froid sous %s\u00a0°C.",
                      "If its wool has not grown back by winter, this sheep will suffer from cold below %s °C."),
    "naissance_stress": ("Ces bêtes sont trop stressées pour avoir un petit (froid, chaleur ou faim).",
                         "These animals are too stressed to have young (cold, heat or hunger)."),
    "naissance_automne": ("Pas de petit cette fois\u00a0: les bêtes se reproduisent peu en automne.",
                          "No young this time: animals rarely breed in autumn."),
    "naissance_hiver": ("Pas de petit en hiver, sauf dans une étable chauffée.", "No young in winter, except in a heated barn."),
}

INFOBULLES_E = {
    "millstone": ("Moud le blé, l'orge et le seigle en farine, qui se garde 120 jours (le grain, 60).",
                  "Grinds wheat, barley and rye into flour, which keeps 120 days (grain, 60)."),
    "cask": ("Lait + sel\u00a0: fromage en 4 jours. Viande ou poisson crus + sel\u00a0: salaison en un jour "
             "(conservation ×10).",
             "Milk + salt: cheese in 4 days. Raw meat or fish + salt: salted in one day (keeps ×10)."),
    "drying_rack": ("Fruits ou viande crue, à l'air libre et par temps sec\u00a0: séchés en un jour (conservation "
                    "×6). Ne sèche que si vous restez dans les parages.",
                    "Fruit or raw meat, in the open and dry weather: dried in one day (keeps ×6). Only dries while you stay nearby."),
    "hay_rack": ("L'hiver, nourrit les bêtes à 8 blocs qui le voient : foin, grain ou légumes. Une balle : 4 bêtes, 4 jours.",
                 "In winter, feeds animals within 8 blocks that can see it: hay, seeds or vegetables. One bale: 4 animals, 4 days."),
    "bedding": ("Paille au sol de l'étable, sous un toit\u00a0: jusqu'à +4\u00a0°C pour les bêtes couchées dessus, "
                "sans dépasser leur température de confort.",
                "Straw on the barn floor, under a roof: up to +4 °C for animals lying on it, never above their comfort."),
    "jar": ("Avec trois fruits ou légumes\u00a0: une conserve, qui se garde 120 jours.",
            "With three fruits or vegetables: preserves, which keep 120 days."),
    "flour": ("Se garde 120 jours. Trois en ligne\u00a0: un pain.", "Keeps 120 days. Three in a row: bread."),
    "cheese": ("Riche en graisses. Se garde 40 jours.", "Rich in fat. Keeps 40 days."),
    "salted": ("Se garde 30 jours, mais donne soif. Nourrit autant que sa version cuite.", "Keeps 30 days, but makes you thirsty. Feeds like the cooked cut."),
    "smoked": ("Au fumoir\u00a0: se garde 25 jours. Nourrit autant que sa version cuite.", "Smoked in a smoker: keeps 25 days. Feeds like the cooked cut."),
    "dried": ("Au séchoir\u00a0: se garde six fois plus longtemps.", "Dried on a rack: keeps six times longer."),
    "preserves": ("Se garde 120 jours\u00a0; rend son bocal.", "Keeps 120 days; gives back its jar."),
    "fraicheur_jours": ("Fraîcheur\u00a0: encore %s jours dans une pièce tempérée.", "Freshness: %s more days at room temperature."),
    "fraicheur_jour": ("Fraîcheur\u00a0: encore %s jour dans une pièce tempérée.", "Freshness: %s more day at room temperature."),
    "fraicheur_moins_d_un_jour": ("Fraîcheur\u00a0: moins d'un jour.", "Freshness: less than a day."),
    "fraicheur_a_part": ("A changé de lieu de conservation\u00a0: ne s'empile qu'avec les piles conservées de la même façon.", "Stored elsewhere since: only stacks with piles kept the same way."),
    "fraicheur_avarie": ("Avarié\u00a0: nourrit moitié moins, peut rendre malade.", "Spoiled: feeds only half, may make you sick."),
    "fraicheur_compost": ("Gâté\u00a0: ne sert plus qu'au compost.", "Spoiled: only good for compost now."),
    "fraicheur_congele": ("Congelé\u00a0: ne s'abîme plus tant qu'il reste sous 0\u00a0°C. Décongelez-le avant de le manger.",
                          "Frozen: stops spoiling while below 0 °C. Thaw it before eating."),
    "fraicheur_congele_garde": ("Congelé\u00a0: ne s'abîme plus tant qu'il reste sous 0\u00a0°C.", "Frozen: stops spoiling while below 0 °C."),
    "fraicheur_congele_avarie": ("Congelé\u00a0: décongelez-le avant de le manger.", "Frozen: thaw it before eating."),
}


def objets_e():
    return objets_declares(OBJETS_E)


def textes_e():
    langues = {"fr_fr": {}, "en_us": {}}
    for prefixe, table in ((f"message.{NS}", MESSAGES_E), (f"infobulle.{NS}", INFOBULLES_E)):
        for cle, (fr, en) in table.items():
            langues["fr_fr"][f"{prefixe}.{cle}"] = fr
            langues["en_us"][f"{prefixe}.{cle}"] = en
    return langues


def blocs_e():
    """La meule, le tonneau, le séchoir, le râtelier et la litière : le code les déclare
    (`contenu::blocs_des_reserves`) ; ici leurs modèles (boîtes de la planche), textures, butins et
    étiquettes d'outil. La litière garde le dessin de la planche, une botte de paille jaune, bien
    distinct du paillage redessiné au lot D en terre sombre à sillons."""
    etats = {bloc: (prop, valeurs) for bloc, prop, valeurs in ETATS}
    for bloc in BLOCS_E:
        modele_en_boites(bloc)
        if bloc in etats:
            # Un modèle par état visible (revue E5) ; l'objet garde le modèle de la planche.
            prop, valeurs = etats[bloc]
            variantes = {}
            for valeur, boites in valeurs.items():
                fichier = f"{bloc}_{valeur}"
                modele_en_boites(bloc, fichier=fichier, boites=boites)
                variantes[f"{prop}={valeur}"] = {"model": f"{NS}:block/{fichier}"}
            ecrire(ASSETS / "blockstates" / f"{bloc}.json", {"variants": variantes})
        else:
            ecrire(ASSETS / "blockstates" / f"{bloc}.json", {"variants": {"": {"model": f"{NS}:block/{bloc}"}}})
        ecrire(ASSETS / "items" / f"{bloc}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bloc}"}})
        ecrire(DATA / "loot_table" / "blocks" / f"{bloc}.json", {
            "type": "minecraft:block",
            "pools": [{"rolls": 1, "condition": {"type": "minecraft:survives_explosion"},
                       "entries": [{"type": "minecraft:item", "name": f"{NS}:{bloc}"}]}],
            "random_sequence": f"{NS}:blocks/{bloc}",
        })
    tags = MOD / "data" / "minecraft" / "tags"
    # Le bois à la hache, la paille à la houe (la meule va à la pioche, avec les blocs des lots B et C).
    ecrire(tags / "block" / "mineable" / "axe.json",
           {"replace": False, "values": facultatifs([f"{NS}:cask", f"{NS}:drying_rack", f"{NS}:hay_rack"])})
    ecrire(tags / "block" / "mineable" / "hoe.json", {"replace": False, "values": facultatifs([f"{NS}:bedding"])})
    # Ce qui se met en conserve (étiquette du mod, toutes ses entrées existent). Le fumoir a une
    # recette par source (`recettes_e`) : les étiquettes de viandes et poissons cuits n'ont plus d'usage.
    for ancien in ("viandes_cuites", "poissons_cuits"):
        (DATA / "tags" / "item" / f"{ancien}.json").unlink(missing_ok=True)
    ecrire(DATA / "tags" / "item" / "a_conserver.json", {"replace": False, "values": [
        "#realistic_survival:fruits", "minecraft:carrot", "minecraft:beetroot", "minecraft:baked_potato"]})
    return {
        "fr_fr": {f"block.{NS}.{b}": fr for b, (fr, _) in BLOCS_E_NOMS.items()},
        "en_us": {f"block.{NS}.{b}": en for b, (_, en) in BLOCS_E_NOMS.items()},
    }


# Les sources des réserves (revue E19 du lot E) : (aliment cru, salé en, séché en, faim, saturation,
# aliment cuit que le fumoir fume). Fumer, saler ou sécher ne fait pas gagner de faim : le produit
# garde la faim et la saturation de l'aliment cuit d'origine (valeurs du jeu de base), ou du fruit
# cru plus un point de faim pour un fruit sec. Le code (`domaine::sources`) et le fumoir lisent cette
# seule table ; le produit porte la faim de sa source dans sa pile (composant `minecraft:food`).
SOURCES_E = [
    ("minecraft:beef", "Viande", "Viande", 8, 12.8, "minecraft:cooked_beef"),
    ("minecraft:porkchop", "Viande", "Viande", 8, 12.8, "minecraft:cooked_porkchop"),
    ("minecraft:mutton", "Viande", "Viande", 6, 9.6, "minecraft:cooked_mutton"),
    ("minecraft:chicken", "Viande", None, 6, 7.2, "minecraft:cooked_chicken"),
    ("minecraft:rabbit", "Viande", "Viande", 5, 6.0, "minecraft:cooked_rabbit"),
    ("minecraft:cod", "Poisson", None, 5, 6.0, "minecraft:cooked_cod"),
    ("minecraft:salmon", "Poisson", None, 6, 9.6, "minecraft:cooked_salmon"),
    ("minecraft:apple", None, "Fruit", 5, 3.0, None),
    ("minecraft:sweet_berries", None, "Fruit", 3, 1.0, None),
    ("minecraft:glow_berries", None, "Fruit", 3, 1.0, None),
    ("minecraft:melon_slice", None, "Fruit", 3, 1.8, None),
    # Lot « animaux ». Toujours à la fin : un tonneau ou un séchoir garde le rang de sa source.
    (f"{NS}:goat_meat", "Viande", "Viande", 6, 9.6, f"{NS}:cooked_goat_meat"),
]


def sources():
    """La table des sources pour le code (`src/domaine/sources.rs`)."""
    def option(sorte, valeur):
        return f"Some({sorte}::{valeur})" if valeur else "None"
    lignes = ["// Écrit par `outils/contenu.py` (`SOURCES_E`) : ne pas modifier à la main.",
              "use super::reserves::{Sale, Seche, Source};", "",
              "/// Ce que le tonneau sale et le séchoir sèche, et la faim que garde leur produit.",
              "pub const SOURCES: &[Source] = &["]
    for ident, sale, seche, faim, sat, _ in SOURCES_E:
        lignes.append(f'    Source {{ id: "{ident}", sale: {option("Sale", sale)}, seche: {option("Seche", seche)}, '
                      f'faim: {faim}, saturation: {sat} }},')
    lignes.append("];")
    (MOD / "src" / "domaine" / "sources.rs").write_text("\n".join(lignes) + "\n", encoding="utf-8")


def fumage(nom, ingredient, resultat, composants=None):
    """Une recette du fumoir du jeu (format de 26.x, ingrédient simple : jamais de composants, lot A1 J3).
    Le résultat peut porter des composants (la faim de sa source)."""
    avancement(nom, ingredient)
    rendu = {"id": resultat}
    if composants:
        rendu["components"] = composants
    ecrire(DATA / "recipe" / f"{nom}.json", {
        "type": "minecraft:smoking", "category": "food", "cookingtime": 200, "experience": 0.35,
        "ingredient": ingredient, "result": rendu,
    })


def recettes_e():
    """Recettes du lot E. Celles de la meule, du tonneau, du séchoir, du râtelier, de la litière et
    du bocal sont proposées, à valider en jeu (notées dans `vault/13`). Aucune ne recouvre une
    recette du jeu."""
    # Proposée : une meule de pierre lisse sur un socle de pierre, un bâton pour la manivelle.
    avec_forme("millstone", [" K ", "SSS", "CCC"],
               {"K": "minecraft:stick", "S": "minecraft:smooth_stone", "C": "minecraft:cobblestone"}, f"{NS}:millstone")
    # Proposée : des douelles de planches cerclées de fer (le baril du jeu est en dalles, sans fer).
    avec_forme("cask", ["PIP", "P P", "PIP"], {"P": "#minecraft:planks", "I": "minecraft:iron_ingot"}, f"{NS}:cask")
    # Proposée : deux montants et une ficelle tendue.
    avec_forme("drying_rack", ["KSK", "K K"], {"K": "minecraft:stick", "S": "minecraft:string"}, f"{NS}:drying_rack")
    # Proposée : une auge de planches entre deux barrières.
    avec_forme("hay_rack", ["F F", "PPP"], {"F": "#minecraft:wooden_fences", "P": "#minecraft:planks"}, f"{NS}:hay_rack")
    # Proposée : trois pailles en ligne, trois litières (comme le tapis).
    avec_forme("bedding", ["SSS"], {"S": f"{NS}:straw"}, f"{NS}:bedding", 3)
    # Proposée : un couvercle de bois sur du verre, un bocal par verre (revue E19).
    avec_forme("jar", ["W", "G"], {"W": "#minecraft:wooden_slabs", "G": "minecraft:glass"}, f"{NS}:jar")
    # La conserve : un bocal et trois fruits ou légumes. La cuisson est comprise dans la recette
    # (simplification : le jeu n'a pas de cuisson à deux ingrédients).
    sans_forme("preserves", [f"{NS}:jar"] + [f"#{NS}:a_conserver"] * 3, f"{NS}:preserves")
    # La farine se garde ; trois en ligne font un pain (le pain de blé reste en ligne de blé).
    avec_forme("bread_from_flour", ["FFF"], {"F": f"{NS}:flour"}, "minecraft:bread")
    # Le fumoir du jeu fume la viande et le poisson cuits (aucune recette du jeu ne part d'eux), une
    # recette par source : le produit garde la faim de l'aliment cuit (revue E19).
    for ancien in ("smoked_meat", "smoked_fish"):
        (DATA / "recipe" / f"{ancien}.json").unlink(missing_ok=True)
        (DATA / "advancement" / "recipes" / "misc" / f"{ancien}.json").unlink(missing_ok=True)
    for cru, sale, _, faim, sat, cuit in SOURCES_E:
        if cuit:
            produit = "smoked_meat" if sale == "Viande" else "smoked_fish"
            fumage(f"{produit}_from_{cuit.split(':')[1]}", cuit, f"{NS}:{produit}",
                   # La viande crue d'origine (`reserves::CLE_VIANDE`) : la réserve nourrit comme elle.
                   {"minecraft:food": {"nutrition": faim, "saturation": sat},
                    "minecraft:custom_data": {f"{NS}:viande": cru}})


# ---------------------------------------------------------------- lot A2, vêtements (15/12/2026)

# Les pièces portées et leur emplacement. Les valeurs d'isolation et de ventilation sont dans le code
# (`domaine::vetements::piece`) ; ici, ce que le jeu en voit : armure, usure, enchantement, réparation.
# Équilibrage : la formule du jeu (usure = base de l'emplacement × facteur de la matière ; cuir 5) ;
# le lin, léger, s'use plus vite (4) et protège moins que le cuir ; la fourrure, épaisse, protège
# comme le cuir et dure plus (6) ; la paille s'use vite (3) et ne protège pas.
BASE_USURE = {"head": 11, "chest": 16, "legs": 15, "feet": 13}
# (identifiant, emplacement, armure, facteur d'usure, enchantabilité, réparé par, nom français, nom anglais)
VETEMENTS_A2 = [
    ("linen_shirt", "chest", 1, 4, 15, f"{NS}:flax", "Chemise de lin", "Linen Shirt"),
    ("linen_trousers", "legs", 1, 4, 15, f"{NS}:flax", "Pantalon de lin", "Linen Trousers"),
    ("linen_hat", "head", 0, 4, 15, f"{NS}:flax", "Chapeau de lin", "Linen Hat"),
    ("linen_boots", "feet", 0, 4, 15, f"{NS}:flax", "Bottes de lin", "Linen Boots"),
    ("straw_hat", "head", 0, 3, 10, f"{NS}:straw", "Chapeau de paille", "Straw Hat"),
    ("fur_coat", "chest", 3, 6, 15, f"{NS}:fur", "Manteau de fourrure", "Fur Coat"),
    ("fur_hat", "head", 1, 6, 15, f"{NS}:fur", "Chapeau fourré", "Fur Hat"),
    ("fur_boots", "feet", 1, 6, 15, f"{NS}:fur", "Bottes fourrées", "Fur Boots"),
]
# Étiquette du jeu de chaque emplacement : enchantements d'armure, Solidité, Raccommodage.
ETIQUETTE_EMPLACEMENT = {"head": "head_armor", "chest": "chest_armor", "legs": "leg_armor", "feet": "foot_armor"}


def composants_vetement(ident, slot, armure, facteur, enchant, repare):
    c = {
        "minecraft:max_damage": BASE_USURE[slot] * facteur,
        "minecraft:equippable": {"slot": slot, "equip_sound": "minecraft:item.armor.equip_leather",
                                 "asset_id": f"{NS}:{ident}"},
        "minecraft:enchantable": {"value": enchant},
        "minecraft:repairable": {"items": repare},
        # Sans armure, la liste vide retire celle du gabarit.
        "minecraft:attribute_modifiers": [
            {"type": "minecraft:armor", "amount": armure, "id": f"{NS}:armure_{slot}",
             "operation": "add_value", "slot": slot}] if armure else [],
    }
    return c


def objets_a2():
    table = [(ident, "minecraft:leather_" + {"head": "helmet", "chest": "chestplate", "legs": "leggings",
                                              "feet": "boots"}[slot], 1,
              composants_vetement(ident, slot, armure, facteur, enchant, repare), ident, fr, en, COMBAT)
             for ident, slot, armure, facteur, enchant, repare, fr, en in VETEMENTS_A2]
    langues = objets_declares(table)
    # Le dessin porté : une couche « humanoid » (le pantalon : « humanoid_leggings »), tirée des
    # dessins validés `communication/objets/textures/equipment/`.
    for ident, slot, *_ in VETEMENTS_A2:
        couche = "humanoid_leggings" if slot == "legs" else "humanoid"
        ecrire(ASSETS / "equipment" / f"{ident}.json", {"layers": {couche: [{"texture": f"{NS}:{ident}"}]}})
        dest = ASSETS / "textures" / "entity" / "equipment" / couche / f"{ident}.png"
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(OBJETS / "textures" / "equipment" / f"{ident}.png", dest)
    tags = MOD / "data" / "minecraft" / "tags" / "item"
    for slot, etiquette in ETIQUETTE_EMPLACEMENT.items():
        ids = [f"{NS}:{v[0]}" for v in VETEMENTS_A2 if v[1] == slot]
        ecrire(tags / f"{etiquette}.json", {"replace": False, "values": facultatifs(ids)})
    # La fourrure garde du gel de la neige poudreuse, comme le cuir du jeu (revue F7).
    fourres = [f"{NS}:{v[0]}" for v in VETEMENTS_A2 if v[0].startswith("fur_")]
    ecrire(tags / "freeze_immune_wearables.json", {"replace": False, "values": facultatifs(fourres)})
    return langues


INFOBULLES_A2 = {
    # Les valeurs viennent du code (`jeu::vetements`), en arguments (revue F4) : « Froid », c'est
    # l'isolation, « Chaleur », la ventilation (revue E2).
    "vetement_valeurs": ("Froid %s · %s · Pluie\u00a0: %s", "Cold %s · %s · Rain: %s"),
    "vetement_chaleur": ("Chaleur %s", "Heat %s"),
    "vetement_chaleur_etouffe": ("Chaleur %s (étouffant)", "Heat %s (stifling)"),
    "vetement_pluie_oui": ("oui", "yes"),
    "vetement_pluie_non": ("non", "no"),
    "vetement_metal": ("Métal\u00a0: froid -1 sous -10\u00a0°C", "Metal: cold -1 below -10 °C"),
    "vetement_soleil": ("Couvre la tête\u00a0: protège du soleil direct", "Covers the head: blocks direct sunlight"),
    "vetement_doublure": ("Doublure\u00a0: %s (dont froid %s, chaleur %s)", "Lining: %s (of which cold %s, heat %s)"),
    "vetement_matiere_laine": ("laine", "wool"),
    "vetement_matiere_fourrure": ("fourrure", "fur"),
    "vetement_enduit": ("Enduit\u00a0: protège un quart du corps de la pluie (dont chaleur %s)",
                        "Coating: keeps the rain off a quarter of the body (of which heat %s)"),
    # Lignes courtes : l'infobulle ne revient pas à la ligne.
    "vetement_couture": ("Établi\u00a0: se double ou s'enduit\u00a0; des cisailles retirent une couche",
                         "Crafting table: can be lined or coated; shears remove a layer"),
    "vetement_couture_enduit": ("Établi\u00a0: s'enduit\u00a0; des cisailles retirent l'enduit",
                                "Crafting table: can be coated; shears remove the coating"),
    "vetement_reparer": ("Grille de fabrication\u00a0: décousez avant de réparer\u00a0; l'enclume conserve les couches",
                         "Grid: unpick before repairing; the anvil keeps the layers"),
    "nom_cousu": ("%s (%s)", "%s (%s)"),
    "vetement_etiquette_laine": ("doublure de laine", "wool lining"),
    "vetement_etiquette_fourrure": ("doublure de fourrure", "fur lining"),
    "vetement_etiquette_enduit": ("enduit imperméable", "coated"),
    "vetement_etiquette_deux": ("%s, %s", "%s, %s"),
    "doublure_objet": ("Froid %s, chaleur %s sur un vêtement du mod", "Cold %s, heat %s on a mod garment"),
    "doublure_objet_jeu": ("Froid %s sur une armure du jeu", "Cold %s on game armor"),
    "doublure_objet_exclus": ("Pas sur le chapeau de paille ni le casque de scaphandre",
                              "Not on the straw hat or the diving helmet"),
    "ajout_geste": ("Établi\u00a0: avec une pièce d'équipement\u00a0; se retire avec des cisailles",
                    "Crafting table: with a worn piece; shears take it off"),
    "enduit_objet": ("Protège un quart du corps de la pluie par pièce",
                     "Keeps the rain off a quarter of the body per piece"),
    "enduit_objet_quatre": ("Les quatre\u00a0: humidité de la pluie divisée par %s (hors nage)",
                            "All four: rain wetting divided by %s (not swimming)"),
    "enduit_objet_chaleur": ("Chaleur %s", "Heat %s"),
    "vetement_lin": ("Léger et ventilé\u00a0: pour l'été et le désert\u00a0; ne protège pas du soleil.",
                     "Light and airy: for summer and the desert; does not block the sun."),
    "vetement_fourre": ("Chaud pour l'hiver\u00a0; fait transpirer en été. Trempé, il perd jusqu'à 70\u00a0% de sa "
                        "protection contre le froid.",
                        "Warm, for winter; in summer, makes you sweat. When soaked, it loses up to 70% of its cold "
                        "protection."),
    "straw_hat": ("Léger, pour l'été aux champs.", "Light, for summer in the fields."),
    "towel": ("Clic droit\u00a0: vous sèche. Vingt utilisations.", "Right-click: dries you. Twenty uses."),
    "fur": ("Matière des vêtements fourrés et de la doublure de fourrure.", "Material for fur clothes and fur lining."),
    "flax": ("Matière des vêtements de lin et de l'ombrière.", "Material for linen clothes and shade cloth."),
}


def textes_a2():
    langues = {"fr_fr": {}, "en_us": {}}
    for cle, (fr, en) in INFOBULLES_A2.items():
        langues["fr_fr"][f"infobulle.{NS}.{cle}"] = fr
        langues["en_us"][f"infobulle.{NS}.{cle}"] = en
    return langues


def recettes_a2():
    """Recettes du lot A2, proposées, à valider en jeu (notées dans `vault/13`). Les formes sont celles
    des armures du jeu, pour qu'on les devine ; aucune ne prend un ingrédient d'une recette du jeu à
    la même place."""
    lin, paille, fourrure, cuir = f"{NS}:flax", f"{NS}:straw", f"{NS}:fur", "minecraft:leather"
    avec_forme("linen_shirt", ["L L", "LLL", "LLL"], {"L": lin}, f"{NS}:linen_shirt", categorie="equipment")
    avec_forme("linen_trousers", ["LLL", "L L", "L L"], {"L": lin}, f"{NS}:linen_trousers", categorie="equipment")
    avec_forme("linen_hat", ["LLL", "L L"], {"L": lin}, f"{NS}:linen_hat", categorie="equipment")
    avec_forme("linen_boots", ["L L", "L L"], {"L": lin}, f"{NS}:linen_boots", categorie="equipment")
    avec_forme("straw_hat", ["PPP", "P P"], {"P": paille}, f"{NS}:straw_hat", categorie="equipment")
    # Fourrure + cuir : la fourrure dehors, le cuir pour la tenue (dos, bandeau, semelles).
    avec_forme("fur_coat", ["F F", "FCF", "FFF"], {"F": fourrure, "C": cuir}, f"{NS}:fur_coat", categorie="equipment")
    avec_forme("fur_hat", ["FFF", "FCF"], {"F": fourrure, "C": cuir}, f"{NS}:fur_hat", categorie="equipment")
    avec_forme("fur_boots", ["F F", "C C"], {"F": fourrure, "C": cuir}, f"{NS}:fur_boots", categorie="equipment")
    # Les patrons d'artisanat (`jeu::vetements::Patron`) : une pièce portée et une doublure ou un
    # enduit, sans forme ; une pièce et une cisaille pour ôter la dernière couche. Le code décide.
    ecrire(DATA / "recipe" / "coudre.json", {"type": f"{NS}:couture", "geste": "coudre"})
    ecrire(DATA / "recipe" / "decoudre.json", {"type": f"{NS}:couture", "geste": "decoudre"})


# ---------------------------------------------------------------- lot « sol » : neige et feuilles mortes
# Aucun objet ni bloc nouveau : la couche de neige et la litière sont celles du jeu, posées par le code
# (`jeu::sol`). Seul le bilan de `/survie sol` a des textes.
MESSAGES_SOL = {
    # Ce que voit le joueur (revue E11) : l'air ici, ce qui tombe, la neige sous ses pieds, les feuilles
    # mortes de la saison, et quand la neige tient.
    "sol_ici": ("Ici : air à %s °C ; %s.", "Here: air at %s °C; %s."),
    "sol_ici_inconnu": ("Ici : la température de l'air n'est pas encore relevée, réessayez dans une seconde.",
                        "Here: the air has not been read yet, try again in a second."),
    "sol_tombe_neige": ("il neige", "it is snowing"),
    "sol_tombe_pluie": ("il pleut", "it is raining"),
    "sol_tombe_rien": ("rien ne tombe", "nothing is falling"),
    "sol_epaisseur": ("Neige sous vos pieds : %s couche(s) ; le mod en pose 4 au maximum, 2 près d'une "
                      "barrière. Sol couvert autour de vous : %s %%.",
                      "Snow under your feet: %s layer(s); the mod lays 4 at most, 2 next to a fence. "
                      "Ground covered around you: %s%%."),
    "sol_neige_coupee": ("Neige au sol : module désactivé ; la neige déjà posée par le mod fond sans être remplacée.",
                         "Ground snow: module off; snow already laid by the mod melts and is not replaced."),
    "sol_feuilles_automne": ("Feuilles mortes : elles tombent sous les chênes, les bouleaux et les chênes noirs "
                             "jusqu'à la fin de l'automne, pas sous les conifères, les cerisiers ni les acacias.",
                             "Fallen leaves: they fall under oaks, birches and dark oaks until the end of autumn, "
                             "not under conifers, cherry or acacia trees."),
    "sol_feuilles_decomposition": ("Feuilles mortes : celles de l'automne se décomposent peu à peu, jusqu'au printemps.",
                                   "Fallen leaves: last autumn's leaves rot away little by little, until spring."),
    "sol_feuilles_ete": ("Feuilles mortes : elles tomberont à l'automne.", "Fallen leaves: they will fall in autumn."),
    "sol_feuilles_coupees": ("Feuilles mortes : module ou saisons désactivés.",
                             "Fallen leaves: module off, or seasons off."),
    # Le conseil (revue E7) : dit une fois à la première neige posée près du joueur, et dans /survie sol.
    "sol_conseil_neige": ("La neige tient sous 0 °C ; un toit ou une torche proche l'en empêche.",
                          "Snow stays below 0 °C; a roof or a nearby torch keeps it off."),
    # Pour les opérateurs (revue S10) : ce que le sol a fait et coûté.
    "sol_bilan": ("Sol des saisons, pour les opérateurs (neige : %s ; feuilles : %s). Depuis le lancement : "
                  "%s couches de neige posées, %s fondues ; %s feuilles mortes ajoutées, %s retirées ; neige "
                  "du jeu refusée %s fois sur %s, glace du jeu refusée %s fois ; herbe gardée sous la neige "
                  "%s fois, dont %s sous un feuillu, et laissée au jeu sous 2 à 4 couches %s fois (sous un "
                  "toit, elle devient de la terre). Balayage : %s rangées de 16 colonnes en %s ticks, %s µs "
                  "par tick en moyenne, %s µs au pire ; %s ticks au-delà de 1 ms, %s au-delà de 5 ms. Hooks "
                  ": block_form %s appels, %s µs en tout ; herbe sous la neige %s appels, %s µs en tout, %s "
                  "µs au pire.",
                  "Seasonal ground, for operators (snow: %s; leaves: %s). Since launch: %s snow layers laid, %s "
                  "melted; %s fallen leaves added, %s removed; game snow refused %s times out of %s, game ice refused "
                  "%s times; grass kept under snow %s times, %s of them under a broadleaf tree, and left to the game "
                  "under 2 to 4 layers %s times (under a roof, it turns to dirt). Scan: %s rows of 16 columns in %s "
                  "ticks, %s µs per tick on average, %s µs at worst; %s ticks over 1 ms, %s over 5 ms. Hooks: "
                  "block_form %s calls, %s µs in all; grass under snow %s calls, %s µs in all, %s µs at worst."),
    "sol_allume": ("activé", "on"),
    "sol_coupe": ("désactivé", "off"),
}


# Lot « jour » (revue E2, E8, E12, E13) : /survie jour en phrases séparées, le réveil, le conseil des
# longues nuits, le pack de shaders.
MESSAGES_JOUR = {
    "jour_heure": ("Il est %s.", "It is %s."),
    "jour_soleil": ("Soleil : lever à %s, coucher à %s, %s de jour.",
                    "Sun: rises at %s, sets at %s, %s of daylight."),
    "jour_midi": ("À midi, il monte à %s° au-dessus de l'horizon.",
                  "At noon it climbs %s° above the horizon."),
    "jour_nuit": ("Nuit de %s ; un lit vous réveille au lever du soleil (%s demain).",
                  "%s of night; a bed wakes you at sunrise (%s tomorrow)."),
    "jour_amplitude": ("Durée du jour réglée à %s\u00a0%% de l'écart réel par rapport à 12\u00a0h (amplitude_jour).",
                       "Day length set to %s%% of the real difference from 12 h (amplitude_jour)."),
    "jour_coupe": ("Durée saisonnière du jour désactivée\u00a0: cycle normal du jeu (12\u00a0h de jour).",
                   "Seasonal daylight off: the game's own day, 12 h of daylight."),
    "jour_horloge": ("Le mod règle /time rate : l'horloge avance actuellement à ×%s.",
                     "The mod sets /time rate: the clock runs at ×%s right now."),
    "jour_horloge_attente": ("Le mod règle /time rate : vitesse pas encore définie.",
                             "The mod sets /time rate: speed not set yet."),
    "jour_repere": ("Repère de /time set : 0 = lever, 6000 = midi, 12000 = coucher, 18000 = minuit.",
                    "For /time set: 0 = sunrise, 6000 = noon, 12000 = sunset, 18000 = midnight."),
    "jour_tiers": ("Attention : l'horloge a avancé à ×%s ; une autre source (commande /time rate ou autre mod) la modifie.",
                   "Warning: the clock ran at ×%s; something else (a /time rate command, another mod) changes it."),
    "jour_reveil": ("%s de sommeil, réveil au lever du soleil (%s)", "%s of sleep, woken at sunrise (%s)"),
    "jour_conseil_nuit": ("Les nuits d'hiver sont longues : %s cette nuit. Un lit vous réveille au lever du soleil, "
                          "vers %s.",
                          "Winter nights are long: %s tonight. A bed wakes you at sunrise, around %s."),
    # Revue E5 du lot des feuillus : le froid attendu à l'aube.
    "jour_conseil_nuit_froid": ("Les nuits d'hiver sont longues et froides : %1$s cette nuit, vers %3$s °C à "
                                "l'aube. Un lit vous réveille au lever du soleil, vers %2$s.",
                                "Winter nights are long and cold: %1$s tonight, down to about %3$s °C at dawn. "
                                "A bed wakes you at sunrise, around %2$s."),
    "jour_shaders": ("Un pack de shaders dessine le ciel : le soleil y reste au zénith à midi. Pour le soleil "
                     "des saisons, réglez astres_du_mod = \"oui\" dans les réglages du mod (sans garantie).",
                     "A shader pack draws the sky: its sun stays at the zenith at noon. For the seasonal sun, set "
                     "astres_du_mod = \"oui\" in the mod's settings (not guaranteed)."),
}

PACK_ASTRES_TEXTES = {
    "pack.realistic_survival.astres": ("Realistic Survival : astres", "Realistic Survival: sky bodies"),
    "pack.realistic_survival.astres.description": (
        "Masque le soleil et la lune du jeu ; le mod les affiche à leur hauteur saisonnière.",
        "Hides the game's sun and moon; the mod draws them at their seasonal height"),
}


# Lot « amplitudes » : pluie des tropiques (revues E3, E4, E5, E12) et climat de la partie (E6, E7).
MESSAGES_AMPLITUDES = {
    "tropiques_averse": ("Tropiques\u00a0: averse chaque jour de %s\u00a0h à %s\u00a0h.",
                         "Tropics: a shower every day from %s:00 to %s:00."),
    "tropiques_mousson": ("Tropiques, mousson\u00a0: pluie de %s\u00a0h à %s\u00a0h, orage de %s\u00a0h à %s\u00a0h.",
                          "Tropics, monsoon: rain from %s:00 to %s:00, thunderstorm from %s:00 to %s:00."),
    "tropiques_mousson_jours": ("Mousson du jour %s au jour %s de l'été.",
                                "Monsoon from day %s to day %s of summer."),
    "tropiques_mousson_jour": ("Mousson le jour %s de l'été.", "Monsoon on day %s of summer."),
    "tropiques_mousson_demain": ("La mousson commence demain\u00a0: pluie de %s\u00a0h à %s\u00a0h, orage de %s\u00a0h à %s\u00a0h.",
                                 "The monsoon starts tomorrow: rain from %s:00 to %s:00, "
                                 "thunderstorm from %s:00 to %s:00."),
    "tropiques_eclairs": ("Orage sur le reste du monde : des éclairs peuvent tomber ici.",
                          "Thunderstorm over the rest of the world: lightning can strike here."),
    "tropiques_vent": ("Vent : %s km/h.", "Wind: %s km/h."),
    "tropiques_vent_chaleur": ("Vent : %s km/h. Vague de chaleur : %s °C au-dessus de la normale.",
                               "Wind: %s km/h. Heat wave: %s °C above normal."),
    "tropiques_vent_froid": ("Vent : %s km/h. Vague de froid : %s °C sous la normale.",
                             "Wind: %s km/h. Cold spell: %s °C below normal."),
    "tropiques_conseil": ("Sous les tropiques, la pluie suit l'horloge\u00a0: une averse chaque jour de 18\u00a0h à "
                          "19\u00a0h, et la mousson pendant la seconde moitié de l'été. /survie meteo les annonce.",
                          "In the tropics, rain follows the clock: a shower every day from 18:00 to 19:00, "
                          "and the monsoon in the second half of summer. /survie meteo announces them."),
    "tropiques_conseil_sans_mousson": ("Sous les tropiques, la pluie suit l'horloge\u00a0: une averse chaque jour "
                                       "de 18\u00a0h à 19\u00a0h. /survie meteo l'annonce.",
                                       "In the tropics, rain follows the clock: a shower every day from "
                                       "18:00 to 19:00. /survie meteo announces it."),
    "climat_partie": ("Climat de la partie : écarts de température ×%s (%s).",
                      "Climate of this world: seasonal and day–night ranges ×%s (%s)."),
    "climat_partie_deux": ("Climat de la partie : écarts saisonniers ×%s, écarts jour/nuit ×%s (%s).",
                           "Climate of this world: seasonal ranges ×%s, day–night ranges ×%s (%s)."),
    "climat_origine_accessible": ("difficulté accessible", "easy difficulty"),
    "climat_origine_moderee": ("difficulté modérée", "normal difficulty"),
    "climat_origine_exigeante": ("difficulté exigeante", "hard difficulty"),
    "climat_origine_reglage": ("réglage du serveur", "server setting"),
    # Revue E5 du lot des feuillus : l'hiver s'annonce, au lieu du joueur.
    "hiver_bientot": ("L'hiver arrive dans trois jours : températures vers %s °C à l'aube ici. Prévoyez des "
                      "vêtements fourrés et un abri chauffé.",
                      "Winter comes in three days: dawns around %s °C here. Fur-lined clothes and a heated shelter."),
    "hiver_arrive": ("L'hiver est là : températures vers %s °C à l'aube ici. Prévoyez des vêtements fourrés "
                     "et un abri chauffé.",
                     "Winter is here: dawns around %s °C here. Fur-lined clothes and a heated shelter."),
    # Revue E12 : un nombre décimal selon la langue.
    "nombre_decimal": ("%s,%s", "%s.%s"),
    "climat_change": ("Climat : écarts de température ×%s → ×%s (%s), dès maintenant.",
                      "Climate: seasonal and day–night ranges ×%s → ×%s (%s), from now on."),
}


# Revue E12 : /survie saison, /survie meteo et les cartes du HUD (touche H) passent par les fichiers de
# langue. Les clés « hud_ » et les noms (saisons, ciel, état du corps, stades, groupes) sont lus par le
# client (`src/jeu/langue.rs`, liste `CLES_CLIENT`) ; les autres par le serveur.
MESSAGES_LANGUE = {
    # /survie saison
    "saison_du_jour": ("Jour %s : %s, jour %s sur %s de la saison, année %s.",
                       "Day %s: %s, day %s of %s in the season, year %s."),
    "saisons_coupees_rappel": ("Les saisons sont désactivées : on reste toujours en fin de printemps.",
                               "Seasons are off: it is always late spring."),
    "date_debut_printemps": ("début du printemps", "early spring"),
    "date_coeur_printemps": ("cœur du printemps", "mid-spring"),
    "date_fin_printemps": ("fin du printemps", "late spring"),
    "date_debut_ete": ("début de l'été", "early summer"),
    "date_coeur_ete": ("cœur de l'été", "midsummer"),
    "date_fin_ete": ("fin de l'été", "late summer"),
    "date_debut_automne": ("début de l'automne", "early autumn"),
    "date_coeur_automne": ("cœur de l'automne", "mid-autumn"),
    "date_fin_automne": ("fin de l'automne", "late autumn"),
    "date_debut_hiver": ("début de l'hiver", "early winter"),
    "date_coeur_hiver": ("cœur de l'hiver", "midwinter"),
    "date_fin_hiver": ("fin de l'hiver", "late winter"),
    # /survie meteo ; « Ici » reprend `sol_ici` et `sol_tombe_*` de /survie sol.
    "meteo_coupee": ("Module météo désactivé : la météo est celle du jeu de base, sans vent ni prévision du mod.",
                     "Weather module off: the game's own weather, without the mod's wind or forecast."),
    "meteo_du_jour": ("Aujourd'hui : %s, vent moyen %s km/h%s. Demain : %s (baromètre %s).%s",
                      "Today: %s, average wind %s km/h%s. Tomorrow: %s (barometer %s).%s"),
    "meteo_hors_tempete": (" hors tempête%s", " outside the storm%s"),
    "meteo_vague_chaleur": (", vague de chaleur : %s °C au-dessus de la normale", ", heat wave: %s °C above normal"),
    "meteo_vague_froid": (", vague de froid : %s °C sous la normale", ", cold spell: %s °C below normal"),
    "meteo_vague_chaleur_demain": (" Une vague de chaleur arrive demain.", " A heat wave arrives tomorrow."),
    "meteo_vague_froid_demain": (" Une vague de froid arrive demain.", " A cold spell arrives tomorrow."),
    "meteo_cette_nuit": ("Cette nuit : jusqu'à %s °C.", "Tonight: down to %s °C."),
    "barometre": ("%s/15, %s", "%s/15, %s"),
    "barometre_tempete": ("tempête", "stormy"),
    "barometre_pluie": ("pluie", "rain"),
    "barometre_variable": ("variable", "changeable"),
    "barometre_beau": ("beau fixe", "set fair"),
    # Le ciel : celui du jour (`meteo::Ciel`) et celui que voit le joueur (`hud::places::CielVu`).
    "ciel_anticyclone": ("beau temps", "fair weather"),
    "ciel_depression": ("pluie et vent", "rain and wind"),
    "ciel_orage": ("orage", "thunderstorm"),
    "ciel_brouillard": ("brouillard", "fog"),
    "ciel_nuit_claire": ("nuit claire", "clear night"),
    "ciel_neige": ("neige", "snow"),
    # Les saisons : le nom, « de printemps » (encore 8 jours de…), « du printemps » (dernier jour du…).
    "saison_printemps": ("printemps", "spring"),
    "saison_ete": ("été", "summer"),
    "saison_automne": ("automne", "autumn"),
    "saison_hiver": ("hiver", "winter"),
    "saison_de_printemps": ("de printemps", "of spring"),
    "saison_de_ete": ("d'été", "of summer"),
    "saison_de_automne": ("d'automne", "of autumn"),
    "saison_de_hiver": ("d'hiver", "of winter"),
    "saison_du_printemps": ("du printemps", "of spring"),
    "saison_du_ete": ("de l'été", "of summer"),
    "saison_du_automne": ("de l'automne", "of autumn"),
    "saison_du_hiver": ("de l'hiver", "of winter"),
    # L'état du corps (`corps::EtatCorps`), la fièvre, les stades de la maladie, les groupes d'aliments.
    "corps_mort_froid": ("froid mortel", "freezing to death"),
    "corps_hypothermie_severe": ("hypothermie sévère", "severe hypothermia"),
    "corps_hypothermie": ("hypothermie", "hypothermia"),
    "corps_frissons": ("frissons", "shivering"),
    "corps_normal": ("normal", "normal"),
    "corps_chaud": ("chaud", "hot"),
    "corps_hyperthermie": ("hyperthermie", "hyperthermia"),
    "corps_coup_de_chaleur": ("coup de chaleur", "heatstroke"),
    "corps_mort_chaud": ("chaleur mortelle", "dying of heat"),
    "fievre": ("fièvre", "fever"),
    "fievre_frissons": ("frissons de fièvre", "fever chills"),
    "stade_sain": ("en bonne santé", "healthy"),
    "stade_malaise": ("mal au ventre (1/4)", "stomach ache (1/4)"),
    "stade_gastro": ("gastro-entérite (2/4)", "gastroenteritis (2/4)"),
    "stade_dysenterie": ("dysenterie (3/4)", "dysentery (3/4)"),
    "stade_epuisement": ("épuisement (4/4)", "exhaustion (4/4)"),
    "groupe_glucides": ("glucides", "carbohydrates"),
    "groupe_proteines": ("protéines", "proteins"),
    "groupe_vegetaux": ("végétaux", "vegetables"),
    "groupe_graisses": ("graisses", "fats"),
    # Les cartes du HUD (touche H) et le médaillon.
    "hud_temperature": ("Température", "Temperature"),
    "hud_corps": ("Corps %s", "Body %s"),
    "hud_en_hausse": (", en hausse", ", rising"),
    "hud_en_baisse": (", en baisse", ", falling"),
    "hud_ressenti": ("Ressenti %s", "Feels like %s"),
    "hud_air": (" (air %s)", " (air %s)"),
    "hud_abri_a": ("à l'abri, %s", "sheltered, %s"),
    "hud_abri": ("à l'abri", "sheltered"),
    "hud_sans_abri": ("pas d'abri", "no shelter"),
    "hud_vent": ("vent %s km/h", "wind %s km/h"),
    "hud_vent_tempete": ("tempête %s km/h", "windstorm %s km/h"),
    "hud_vent_dangereux": ("tempête %s km/h, dangereuse", "windstorm %s km/h, dangerous"),
    "hud_mouille": ("mouillé %s %%", "wet %s%%"),
    "hud_sec": ("sec", "dry"),
    "hud_soif": ("Soif", "Thirst"),
    "hud_eau": ("Eau : %s", "Water: %s"),
    "hud_sur_20": ("%s sur 20", "%s out of 20"),
    "hud_sur_20_court": ("%s/20", "%s/20"),
    "hud_malade": ("Malade : %s", "Sick: %s"),
    "hud_malade_avarie": ("Malade : %s (aliment avarié)", "Sick: %s (spoiled food)"),
    "hud_nutrition": ("Nutrition", "Nutrition"),
    "hud_nutri_plein": ("%s %s %%", "%s %s%%"),
    "hud_nutri_creux": ("%s %s %% : pas de cœur doré", "%s %s%%: no golden heart"),
    "hud_nutri_bientot": ("! %s %s %% : bientôt en manque", "! %s %s%%: running low"),
    "hud_nutri_manque": ("! %s %s %% : en manque", "! %s %s%%: lacking"),
    "hud_ciel": ("Ciel : %s", "Sky: %s"),
    "hud_saison_titre": ("%s, jour %s sur %s", "%s, day %s of %s"),
    "hud_saison_jour": ("%s, jour %s", "%s, day %s"),
    "hud_medaillon": ("%s · jour %s", "%s · day %s"),
    "hud_dernier_jour": ("Dernier jour", "Last day"),
    "hud_encore_un": ("Encore 1 jour", "1 more day"),
    "hud_encore": ("Encore %s jours", "%s more days"),
}


# Revue de la passe 5 : textes restés en dur (lave, serviette).
MESSAGES_PASSE5 = {
    "lave_seau": ("Le seau fondrait au contact de la lave : impossible d'en puiser.", "The bucket would melt in the lava: it can't be scooped up."),
    "serviette_rien": ("Rien à sécher.", "Nothing to dry."),
    "serviette_sec": ("Vous voilà au sec.", "You're dry now."),
    "serviette_essuie": ("Vous vous essuyez.", "You dry yourself off."),
}


def textes_passe5():
    return textes_de(MESSAGES_PASSE5)


# Revue E12, suite : les derniers textes en dur. Les conseils (`serveur::Avertissement`, constat et
# remède), les messages des stades de la maladie, le corps des pages du carnet, l'apport d'un aliment
# dans son infobulle, et les branches de /survie hors du lot des saisons. Les clés lues par le client
# (conseils, stades, pages et carnet) figurent dans `CLES_CLIENT` de `src/jeu/langue.rs`.
MESSAGES_TEXTES_RESTANTS = {
    # Les conseils : le constat, puis le remède (la barre d'action et les cartes disent les deux,
    # une page du carnet le remède seul).
    "avert_hypothermie_severe": ("Hypothermie sévère : vous perdez de la vie.", "Severe hypothermia: you are losing health."),
    "avert_hypothermie_severe_remede": ("Réchauffez-vous tout de suite.", "Warm up right away."),
    "avert_coup_de_chaleur": ("Coup de chaleur : vous perdez de la vie.", "Heatstroke: you are losing health."),
    "avert_coup_de_chaleur_remede": ("Mettez-vous à l'ombre, buvez, allégez vos vêtements.",
                                     "Get into the shade, drink and wear lighter clothes."),
    "avert_deshydratation": ("Déshydratation : vous perdez de la vie.", "Dehydration: you are losing health."),
    "avert_deshydratation_remede": ("Buvez.", "Drink."),
    "avert_hypothermie": ("Hypothermie : vous ralentissez.", "Hypothermia: you are slowing down."),
    "avert_hypothermie_remede": ("Approchez-vous d'un feu et mettez des vêtements secs.",
                                 "Get close to a fire and put on dry clothes."),
    "avert_fievre": ("La fièvre vous brûle : vous ne pouvez plus courir.", "The fever is burning you up: you can no longer sprint."),
    "avert_fievre_remede": ("Reposez-vous et buvez de l'eau bouillie.", "Rest and drink boiled water."),
    "avert_hyperthermie": ("Vous avez trop chaud : vous ne pouvez plus courir.", "You are too hot: you can no longer sprint."),
    "avert_hyperthermie_remede": ("Mettez-vous à l'ombre et buvez.", "Get into the shade and drink."),
    "avert_soif": ("Vous avez soif : vous ne pouvez plus courir.", "You are thirsty: you can no longer sprint."),
    "avert_soif_remede": ("Buvez.", "Drink."),
    "avert_frissons": ("Vous frissonnez.", "You are shivering."),
    "avert_frissons_remede": ("Abritez-vous, séchez-vous ou approchez-vous d'un feu.",
                              "Take shelter, dry off or get close to a fire."),
    "avert_glucides": ("Manque de glucides : vous minez plus lentement.", "Low on carbs: you mine more slowly."),
    "avert_glucides_remede": ("Mangez du pain ou des pommes de terre.", "Eat bread or potatoes."),
    "avert_proteines": ("Manque de protéines : vous frappez moins fort.", "Low on protein: your blows are weaker."),
    "avert_proteines_remede": ("Mangez viande ou poisson.", "Eat meat or fish."),
    "avert_graisses": ("Manque de graisses : vous avez froid plus vite.", "Low on fat: you get cold faster."),
    "avert_graisses_remede": ("Mangez viande, poisson ou laitage.", "Eat meat, fish or dairy."),
    # Les stades de la maladie : quand elle s'aggrave (barre d'action, carte Soif, page Eau), quand
    # elle recule (barre d'action).
    "stade_message_malaise": ("Mal au ventre : eau ou aliment souillé. Buvez de l'eau bouillie.",
                              "Stomach ache: tainted water or food. Drink boiled water."),
    "stade_message_gastro": ("Gastro-entérite : eau bouillie et repos. Le lait soulage les symptômes.",
                             "Gastroenteritis: boiled water and rest. Milk soothes the symptoms."),
    "stade_message_dysenterie": ("Dysenterie : chaque crise vous épuise. Buvez de l'eau bouillie et dormez.",
                                 "Dysentery: every bout drains you. Drink boiled water, sleep."),
    "stade_message_epuisement": ("Épuisement : eau bouillie, nourriture et un lit, vite.",
                                 "Exhaustion: boiled water, food and a bed, quickly."),
    "stade_mieux_sain": ("Vous êtes guéri.", "You are cured."),
    "stade_mieux_malaise": ("Vous allez mieux : il ne reste qu'un mal de ventre.",
                            "You feel better: only a stomach ache remains."),
    "stade_mieux_gastro": ("Vous allez mieux : ce n'est plus qu'une gastro-entérite.",
                           "You feel better: it is only gastroenteritis now."),
    "stade_mieux_dysenterie": ("Vous allez un peu mieux, mais la dysenterie persiste.",
                               "You feel a little better, but the dysentery persists."),
    "stade_mieux_epuisement": ("Vous êtes toujours épuisé.", "You are still exhausted."),
    # Le carnet : son nom, ses onglets, ses refus et ses notes.
    "carnet_titre": ("Carnet de survie", "Survival notebook"),
    "carnet_refus_livre": ("Fermez le livre de recettes pour ouvrir le carnet",
                           "Close the recipe book to open the notebook"),
    "carnet_refus_etroit": ("Écran trop étroit : réduisez la taille de l'interface pour ouvrir le carnet",
                            "Screen too narrow: lower the GUI scale to open the notebook"),
    "carnet_effets_caches": ("Effets en cours : fermez le carnet pour les voir.",
                             "Active effects: close the notebook to see them."),
    "carnet_touche": ("En jeu, maintenez %s pour afficher le détail", "In game, hold %s: details on screen"),
    "carnet_touche_courte": ("En jeu, maintenez %s pour le détail", "In game, hold %s: details"),
    "carnet_rien": ("Rien à signaler.", "Nothing to report."),
    "onglet_corps": ("Corps", "Body"),
    "onglet_eau": ("Eau et maladie", "Water and sickness"),
    "onglet_nutrition": ("Nutrition", "Nutrition"),
    "onglet_saison": ("Saison et météo", "Season and weather"),
    # Page Corps.
    "corps_effet_frissons": ("Effet : vous dépensez plus d'énergie, la faim vient %s %% plus vite.",
                             "Effect: you burn more, hunger comes %s%% faster."),
    "corps_effet_hypothermie": ("Effet : lenteur, minage ralenti, la faim vient %s %% plus vite.",
                                "Effect: slowness, slower mining, hunger comes %s%% faster."),
    "corps_effet_vie": ("Effet : vous perdez de la vie.", "Effect: you are losing health."),
    "corps_effet_chaud": ("Effet : vous avez soif %s %% plus vite.", "Effect: you get thirsty %s%% faster."),
    "corps_effet_hyperthermie": ("Effet : impossible de courir, la soif vient plus vite.",
                                 "Effect: no sprinting, thirst comes faster."),
    "page_mouille": ("Mouillé à %s %%", "Wet %s%%"),
    "page_ressenti": ("Ressenti %s · air %s", "Feels like %s · air %s"),
    "page_ressenti_dehors": ("Ressenti %s · dehors %s", "Feels like %s · outside %s"),
    "regle_frissons": ("Sous %s : frissons, la faim vient %s %% plus vite.",
                       "Below %s: shivering, hunger comes %s%% faster."),
    "regle_hypothermie": ("Sous %s : hypothermie, lenteur, minage ralenti.",
                          "Below %s: hypothermia, slowness, slower mining."),
    "regle_hypothermie_severe": ("Sous %s : vous perdez de la vie.", "Below %s: you lose health."),
    "regle_chaud": ("Au-dessus de %s : vous avez chaud et soif plus vite.", "Above %s: hot, you get thirsty faster."),
    "regle_hyperthermie": ("Au-dessus de %s : impossible de courir.", "Above %s: no sprinting."),
    "regle_coup_de_chaleur": ("Au-dessus de %s : vous perdez de la vie.", "Above %s: you lose health."),
    # Page Eau.
    "regle_eau_manque": ("À %s ou moins : ni course ni régénération.", "At %s or less: no sprinting, no regeneration."),
    "regle_eau_lenteur": ("À %s ou moins : lenteur.", "At %s or less: slowness."),
    "regle_eau_zero": ("À 0 : dégâts.", "At 0: damage."),
    "regle_eau_rythme": ("Un point toutes les %s min au repos, plus vite à l'effort, au chaud ou malade.",
                         "One point every %s min at rest, faster when exerting yourself, hot or sick."),
    # Page Nutrition.
    "manque_glucides": ("minage ralenti", "slower mining"),
    "manque_proteines": ("coups moins forts", "weaker blows"),
    "manque_graisses": ("froid plus vite", "get cold faster"),
    "regle_nutri_sous": ("Sous %s %% :", "Below %s%%:"),
    "regle_nutri_alerte": ("! dès %s %% : mangez avant %s %%.", "! from %s%%: eat before %s%%."),
    "regle_nutri_coeur": ("Les quatre au-dessus de %s %% : cœur doré au réveil.",
                          "All four above %s%%: golden heart on waking."),
    "regle_nutri_repetition": ("Un même plat répété rapporte %s %% de moins.", "The same dish eaten again gives %s%% less."),
    # Page Saison : les cultures.
    "regle_cultures_gel": ("Cultures : hors de leur plage de température (gel, chaleur), elles perdent un "
                           "stade une fois sur %s.",
                           "Crops: outside their range (frost, heat), 1 chance in %s to lose a growth stage."),
    "regle_paillage": ("Paillage : +%s °C", "Mulch: +%s °C"),
    "regle_voile": ("Voile d'hivernage : +%s °C, pousse -%s %%", "Winter fleece: +%s °C, growth -%s%%"),
    "regle_ombriere": ("Ombrière : -%s °C contre la chaleur", "Shade cloth: -%s °C against heat"),
    "regle_cultures_mort": ("Une pousse au stade 0 qui recule meurt ; à maturité, elle meurt sous son seuil de gel.",
                            "A crop that falls back from stage 0 dies; once ripe, it dies below its frost threshold."),
    "regle_cultures_paille": ("Mortes de gel, de chaleur, de sécheresse ou sans lumière du ciel : elles "
                              "donnent de la paille.",
                              "Killed by frost, heat, drought or lack of sky: straw."),
    "regle_cultures_etat": ("Accroupi et à main nue, clic droit sur une culture pour voir son état.",
                            "Crouch and right-click a crop with an empty hand: its state."),
    "conseil_cultures_gel": ("%s °C : le blé gèle sous %s °C. Paillez vos cultures ou posez un voile.",
                             "%s °C: wheat freezes below %s °C. Mulch or cover your crops."),
    "conseil_cultures_chaleur": ("%s °C : arrosez vos cultures, tendez une ombrière.",
                                 "%s °C: water your crops, put up a shade cloth."),
    "conseil_cultures_hiver": ("Paillez vos cultures ou couvrez-les d'un voile.", "Mulch or cover your crops."),
    "conseil_cultures_automne": ("Récoltez avant les gelées.", "Harvest before the frosts."),
    # L'apport d'un aliment, dans son infobulle (traduit par le jeu du joueur).
    "apport_glucides": ("Glucides +%s %%", "Carbohydrates +%s%%"),
    "apport_proteines": ("Protéines +%s %%", "Protein +%s%%"),
    "apport_vegetaux": ("Végétaux +%s %%", "Vegetables +%s%%"),
    "apport_graisses": ("Graisses +%s %%", "Fats +%s%%"),
    # /survie : les refus communs.
    "cmd_en_jeu": ("Cette commande s'applique au joueur qui la saisit ; depuis la console, utilisez /execute "
                   "as <joueur> run survie …",
                   "This command applies to the player who types it; from the console, use /execute as <player> run survie …"),
    "cmd_pas_charge": ("Votre état de survie n'est pas encore chargé : rien n'a été changé.",
                       "Your survival state is not loaded yet: nothing was changed."),
    "cmd_operateur": ("Cette commande est réservée aux opérateurs (niveau 2).",
                      "This command is for operators only (level 2)."),
    # /survie saison fixer
    "cmd_fixer_fait": ("Calendrier fixé au jour %s%s (%s). La météo change dans un instant.",
                       "Calendar set to day %s%s (%s). The weather changes in a moment."),
    "cmd_fixer_borne": (" (demandé : %s ; au plus %s)", " (requested: %s; at most %s)"),
    "cmd_fixer_deja": ("Le calendrier est déjà au jour %s.", "The calendar is already on day %s."),
    "cmd_fixer_sans_saisons": ("Les saisons sont désactivées dans les réglages : le calendrier n'a aucun effet.",
                               "Seasons are off in the settings: the calendar has no effect."),
    "cmd_fixer_invalide": ("Le jour doit être supérieur ou égal à 1 (1 = premier jour du printemps).",
                           "The day must be 1 or more (1 = first day of spring)."),
    "cmd_fixer_sans_jour": ("Indiquez un jour, par exemple : /survie saison fixer 30",
                            "Give a day, for example: /survie saison fixer 30"),
    # /survie corps, soif, maladie
    "cmd_corps_fait": ("Température du corps fixée à %s °C%s.", "Body temperature set to %s °C%s."),
    "cmd_corps_borne": (" (demandé : %s ; bornes 20 à 45 °C)", " (requested: %s; limits 20 to 45 °C)"),
    "cmd_corps_sans": ("Indiquez une température en °C, par exemple : /survie corps 37",
                       "Give a temperature in °C, for example: /survie corps 37"),
    "cmd_soif_fait": ("Eau fixée à %s sur 20%s.", "Water set to %s out of 20%s."),
    "cmd_soif_borne": (" (demandé : %s ; l'eau va de 0 à 20)", " (requested: %s; water goes from 0 to 20)"),
    "cmd_soif_sans": ("Indiquez un niveau de 0 à 20, par exemple : /survie soif 20",
                      "Give a level from 0 to 20, for example: /survie soif 20"),
    "cmd_maladie_fait": ("Gravité de la maladie fixée à %s (%s)%s.", "Sickness severity set to %s (%s)%s."),
    "cmd_maladie_borne": (" (demandé : %s ; la gravité va de 0 à %s dans cette difficulté)",
                          " (requested: %s; severity goes from 0 to %s at this difficulty)"),
    "cmd_maladie_coupe": ("Le module hydratation est désactivé : aucun effet.", "The hydration module is off: no effect."),
    "cmd_maladie_sans": ("Indiquez une gravité de 0 à 100, par exemple : /survie maladie 30 (0 guérit).",
                         "Give a severity from 0 to 100, for example: /survie maladie 30 (0 cures)."),
    # /survie chaleur
    "cmd_chaleur_coupee": ("Les abris ne sont pas calculés sur ce serveur (réglages [modules] habitat et temperature).",
                           "Shelters are not computed on this server (settings [modules] habitat and temperature)."),
    "cmd_chaleur_piece": ("Vous êtes dans une pièce close, à %s °C.", "You are in a closed room, at %s °C."),
    "cmd_chaleur_pas_piece": ("Vous n'êtes pas dans une pièce close.", "You are not in a closed room."),
    "cmd_chaleur_simple": ("Ce serveur calcule les abris avec le modèle simple : la chaleur ne se propage "
                           "pas de bloc en bloc (réglage [habitat] modele).",
                           "This server computes shelters with the simple model: heat does not spread from block to block "
                           "(setting [habitat] modele)."),
    "cmd_chaleur_spectateur": ("La chaleur n'est pas suivie en mode spectateur.", "Heat is not tracked in spectator mode."),
    "cmd_chaleur_pas_lue": ("La température autour de vous n'est pas encore relevée ; réessayez dans une seconde.",
                            "The heat around you has not been read yet; try again in a second."),
    # /survie etat
    "cmd_etat_pas_charge": ("Votre état de survie n'est pas encore chargé ; réessayez dans une seconde.",
                            "Your survival state is not loaded yet; try again in a second."),
    "cmd_etat_pause": ("Mode créatif ou spectateur : la survie est en pause, les chiffres ci-dessous sont figés.",
                       "Creative or spectator mode: survival is paused, the figures below are frozen."),
    "cmd_etat_temperature_coupee": ("Module température désactivé : la température corporelle et le ressenti "
                                    "ne sont pas suivis.",
                                    "Temperature module off: body and feels-like temperatures are not tracked."),
    "cmd_etat_corps": ("Corps %s °C%s · ressenti %s °C · air %s °C%s", "Body %s °C%s · feels like %s °C · air %s °C%s"),
    "cmd_etat_corps_dehors": ("Corps %s °C%s · ressenti %s °C · dehors %s °C%s",
                              "Body %s °C%s · feels like %s °C · outside %s °C%s"),
    "cmd_etat_abri": (" · à l'abri (%s °C dedans)", " · sheltered (%s °C inside)"),
    "cmd_etat_hydratation_coupee": ("Module hydratation désactivé : l'hydratation et la maladie ne sont pas suivies.",
                                    "Hydration module off: water and sickness are not tracked."),
    "cmd_etat_eau": ("Eau %s sur 20 · mouillé %s %% · %s", "Water %s out of 20 · wet %s%% · %s"),
    "cmd_etat_malade": (" · malade : %s", " · sick: %s"),
    "cmd_etat_gravite": (" · gravité %s sur 100", " · severity %s out of 100"),
    "cmd_etat_incubation": (", incubation\u00a0: encore %s\u00a0s", ", incubating, %s s left"),
    "cmd_etat_nutrition_coupee": ("Module nutrition désactivé.", "Nutrition module off."),
    "cmd_etat_nutrition": ("Nutrition (sur 100) : %s%s", "Nutrition (out of 100): %s%s"),
    "cmd_nutri_epuise": ("%s 0 (épuisé)", "%s 0 (depleted)"),
    "cmd_nutri_manque": ("%s %s (manque)", "%s %s (lacking)"),
    "cmd_nutri_jauge": ("%s %s", "%s %s"),
    "cmd_etat_bien_nourri": (" · bien nourri", " · well fed"),
    "acclim_aucune": ("pas acclimaté", "not acclimatized"),
    "acclim_froid": ("habitué au froid (%s %%)", "used to the cold (%s%%)"),
    "acclim_chaud": ("habitué à la chaleur (%s %%)", "used to the heat (%s%%)"),
    # « Ressenti : air 5 · vent -5 · habits trempés -6 » (/survie etat).
    "ressenti_detail": ("Ressenti : %s", "Feels like: %s"),
    "ressenti_eau": ("eau %s", "water %s"),
    "ressenti_piece": ("pièce %s", "room %s"),
    "ressenti_air": ("air %s", "air %s"),
    "ressenti_vent": ("vent %s", "wind %s"),
    "ressenti_vent_chaud": ("vent brûlant %s", "hot wind %s"),
    "ressenti_moite": ("chaleur moite %s", "muggy heat %s"),
    "ressenti_soleil": ("soleil %s", "sun %s"),
    "ressenti_trempe": ("habits trempés %s", "soaked clothes %s"),
    "ressenti_sources": ("feu et sources %s", "fire and heat sources %s"),
}


def textes_restants():
    return textes_de(MESSAGES_TEXTES_RESTANTS)


def textes_langue():
    return textes_de(MESSAGES_LANGUE)


def textes_amplitudes():
    return textes_de(MESSAGES_AMPLITUDES)


# Lot « vent » : le vent qui pousse le joueur à découvert (`src/jeu/vent.rs`), dit par /survie meteo
# et au-dessus de la barre d'objets quand il forcit.
DIRECTIONS_VENT = [("du nord", "from the north"), ("du nord-est", "from the northeast"), ("d'est", "from the east"),
                   ("du sud-est", "from the southeast"), ("du sud", "from the south"),
                   ("du sud-ouest", "from the southwest"), ("d'ouest", "from the west"),
                   ("du nord-ouest", "from the northwest")]
MESSAGES_VENT = {
    "vent_presente": ("Tempête de vent %s : à découvert, elle vous pousse, encore plus fort en rafales. "
                      "Accroupi, vous tenez mieux ; un toit ou un mur face au vent vous en abrite. À ciel "
                      "ouvert, elle vous refroidit par temps froid ; quand l'air dépasse 37 °C, elle vous "
                      "réchauffe au contraire, d'autant plus qu'elle souffle fort. Un toit ou des arbres "
                      "au-dessus de vous vous en protègent. Au-delà de 150 km/h, elle vous blesse aussi à "
                      "découvert ; l'armure et la position accroupie réduisent les dégâts. La poussière et "
                      "le souffle annoncent chaque rafale. /survie meteo indique le vent ici.",
                      "Windstorm %s: out in the open it pushes you, harder in gusts. "
                      "Crouch to hold your ground; a roof or a wall on the windward side shelters you from it. "
                      "Under open sky it chills you in the cold; when the air is above 37 °C, it heats you instead, the more so the harder it blows. A roof or trees overhead block this. "
                      "Above 150 km/h it also hurts you in the open; armor and crouching reduce the damage. "
                      "Dust and a rush of air warn of each gust. /survie meteo shows the wind where you stand."),
    "vent_forcit": ("Tempête de vent %s : à découvert, elle vous pousse. Accroupi, vous tenez mieux.",
                    "Windstorm %s: out in the open it pushes you. Crouch to hold your ground."),
    "vent_ici": ("Vent ici : %s, %s km/h, %s, en rafales ; à pied et à découvert, il vous pousse, moins si vous êtes accroupi.",
                 "Wind here: %s, %s km/h, %s, gusty; on foot in the open it pushes you, less when you crouch."),
    "vent_ici_abri": ("Vent ici : %s, %s km/h, %s, en rafales ; vous êtes abrité ici, mais il vous poussera à découvert.",
                      "Wind here: %s, %s km/h, %s, gusty; sheltered here, it will push you in the open."),
    "vent_sans_poussee": ("Vent ici : %s, %s km/h, %s ; il ne pousse qu'à partir de 90 km/h.",
                          "Wind here: %s, %s km/h, %s; it only pushes at 90 km/h or more."),
    "vent_ici_leger": ("Vent ici : %s, %s km/h, %s.", "Wind here: %s, %s km/h, %s."),
    "vent_trop_faible": ("Vent ici : %s, %s km/h, %s ; trop faible ici pour vous pousser (réglage du serveur).",
                         "Wind here: %s, %s km/h, %s; not strong enough to push you here (server setting)."),
    "vent_ici_blesse": ("Vent ici : %s, %s km/h, %s, en rafales ; à découvert, il vous blesse, même sur une "
                        "monture ou dans un bateau : abritez-vous.",
                        "Wind here: %s, %s km/h, %s, gusty; in the open it hurts you, even riding: take shelter."),
    "vent_ici_blesse_abri": ("Vent ici : %s, %s km/h, %s, en rafales ; vous êtes abrité ici, mais il vous "
                             "blesserait à découvert.",
                             "Wind here: %s, %s km/h, %s, gusty; sheltered here, it would hurt you in the open."),
    "vent_tempete_prevue": ("Tempête de vent aujourd'hui de %s à %s : jusqu'à %s km/h sur les côtes, les sommets et "
                            "les terrains dégagés, moitié moins ailleurs, rien en forêt dense. Au-delà de 150 km/h, "
                            "elle blesse à découvert.",
                            "Windstorm today from %s to %s: up to %s km/h on coasts, peaks and open ground, "
                            "half that elsewhere, none in dense forest. Above 150 km/h it hurts you in the open."),
    "vent_tempete_forcee": ("Tempête de vent déclenchée par un opérateur : jusqu'à %s km/h sur les côtes, les sommets "
                            "et les terrains dégagés, moitié moins ailleurs ; encore %s min. Au-delà de 150 km/h, "
                            "elle blesse à découvert.",
                            "Windstorm started by an operator: up to %s km/h on coasts, peaks and open ground, "
                            "half that elsewhere; %s min left. Above 150 km/h it hurts you in the open."),
    "vent_tempete_en_cours": ("Tempête de vent en cours, jusqu'à %s ; vent jusqu'à %s km/h sur les côtes, les sommets "
                              "et les terrains dégagés, moitié moins ailleurs. Au-delà de 150 km/h, elle blesse à découvert.",
                              "Windstorm under way until %s, up to %s km/h on coasts, peaks and open ground, "
                              "half that elsewhere. Above 150 km/h it hurts you in the open."),
    "vent_en_selle": ("Vent ici : %s, %s km/h, %s ; sur une monture ou dans un bateau, il ne vous pousse pas.",
                      "Wind here: %s, %s km/h, %s; while you ride, it does not push you."),
    "vent_tombe": ("Le vent tombe : il ne vous pousse plus.", "The wind is dropping: it no longer pushes you."),
    "vent_blesse": ("Tempête dangereuse : elle vous blesse à découvert. Abritez-vous sous un toit ou des "
                    "arbres, derrière un mur de deux blocs face au vent, en forêt dense ou sous terre ; "
                    "accroupi, vous subissez moitié moins de dégâts.",
                    "Dangerous storm: it hurts you in the open. Shelter under a roof or trees, behind a two-block "
                    "wall on the windward side, in a dense forest or underground; crouching halves the damage."),
    "vent_couvert": ("Vent ici : vous êtes à couvert (dehors : %s, %s km/h, %s).",
                     "Wind here: you are under cover (outside: %s, %s km/h, %s)."),
    "vent_niveau_nul": ("calme", "calm"),
    "vent_niveau_faible": ("faible", "light"),
    "vent_niveau_modere": ("modéré", "moderate"),
    "vent_niveau_fort": ("fort", "strong"),
    "vent_niveau_violent": ("de tempête", "storm-force"),
}
for _i, (_fr, _en) in enumerate(DIRECTIONS_VENT):
    MESSAGES_VENT[f"vent_de_{_i}"] = (_fr, _en)


def textes_vent():
    return textes_de(MESSAGES_VENT)


# Lot « anglais pour l'alpha » : tout texte joueur encore écrit en dur dans le code (bouteilles
# d'eau, glace, repos, /survie elevage/air/vetements/chaleur/tempete/musique, heures).
EAUX_ANGLAIS_ALPHA = {
    "comment_bouillir": (
        "Faites bouillir une minute sur un feu de camp allumé, ou utilisez une bouilloire, un chaudron sur "
        "le feu ou un filtre à charbon.",
        "Boil 1 min on a lit campfire, or use a kettle, heated cauldron, or charcoal filter",
    ),
}

INFOBULLES_ANGLAIS_ALPHA = {
    "glace_froid": ("Froid restant : %s %%", "Cold remaining: %s%%"),
    "glace_froid_goutte": ("Froid restant : %s %% (goutte une fois posée)",
                           "Cold remaining: %s%% (drips once placed)"),
}

MESSAGES_ANGLAIS_ALPHA = {
    # Pourcentage du carnet (`carnet.rs`, F-M1 / E-M2).
    "hud_pourcent": ("%s %%", "%s%%"),
    # Glace et repos.
    "glace_conseil_pioche": (
        "La glace se récolte à la pioche, n'importe laquelle : elle tombe entière. Sans pioche, "
        "la glace redevient de l'eau ; la glace compactée et la glace bleue sont perdues.",
        "Mine ice with any pickaxe so it drops whole. Without a pickaxe, ice turns back into "
        "water; packed ice and blue ice are lost.",
    ),
    "repos_gueri": ("Le repos vous a guéri.", "Rest has cured you."),
    "repos_bien": ("Le repos vous a fait du bien.", "Rest has done you good."),
    # Heures d'horloge et durées en heures/minutes (`jour.rs`, `vent.rs`).
    "heure_horloge": ("%s\u00a0h\u00a0%s", "%s:%s"),
    "duree_hm": ("%s\u00a0h\u00a0%s", "%sh\u00a0%sm"),
    # /survie elevage (`serveur.rs`).
    "cmd_elevage_bilan": (
        "Élevage : %s ; apparitions naturelles depuis le lancement : %s autorisées, %s refusées (trop froid "
        "ou trop chaud pour survivre), %s sans température lisible%s.",
        "Husbandry: %s; natural spawns since startup: %s allowed, %s blocked "
        "(too cold or too hot to survive), %s with unreadable temperature%s.",
    ),
    "cmd_elevage_inactif": ("le stress des bêtes n'est pas encore activé dans ce monde",
                            "animal stress is not active yet in this world"),
    "cmd_elevage_grace": ("période de grâce jusqu'au jour %s",
                          "first days' grace until day %s"),
    "cmd_elevage_actif": ("stress des bêtes actif", "animal stress active"),
    "cmd_elevage_plus_froid": (", endroit le plus froid : %s °C", ", coldest spot %s °C"),
    # /survie (ligne air, `air.rs`).
    "cmd_air_coupe": ("Module air désactivé : l'air est toujours bon.",
                      "Air module off: the air is always good."),
    "cmd_air_inconnu": ("Air : pas encore mesuré (mode créatif, spectateur ou connexion toute récente).",
                        "Air: not measured yet (creative, spectator, or just joined)."),
    "cmd_air_ligne": ("Air respiré %s %% · %s %s %%%s · %s",
                      "Air breathed %s%% · %s %s%%%s · %s"),
    "cmd_air_lieu_piece": ("pièce close", "closed room"),
    "cmd_air_lieu_ici": ("ici", "here"),
    "cmd_air_corps_suit": (" · le corps suit (%s %%)", " · body adjusting (%s%%)"),
    "cmd_air_stade_bon": ("bon", "good"),
    "cmd_air_stade_lourd": ("lourd", "heavy"),
    "cmd_air_stade_vicie": ("vicié", "foul"),
    "cmd_air_stade_asphyxie": ("asphyxie", "suffocating"),
    "cmd_air_stade_plus_d_air": ("plus d'air", "no air left"),
    # /survie (ligne vêtements, `vetements.rs`).
    "cmd_vetements_aucun": ("Vêtements : aucun · confort de %s à %s °C",
                            "Clothing: none · comfort from %s to %s °C"),
    "cmd_vetements_ligne": ("Vêtements : isolation %s%s · ventilation %s%s · confort habillé de %s à %s °C%s",
                            "Clothing: insulation %s%s · ventilation %s%s · comfort (dressed) %s to %s °C%s"),
    "cmd_vetements_mouilles": (", réduite à %s (mouillés)", ", reduced to %s while wet"),
    "cmd_vetements_enduit": (" · enduit sur %s %% du corps", " · waterproofed (%s%%)"),
    "cmd_vetements_trop_couvert": (" · trop couvert", " · overdressed"),
    # /survie tempete (`commandes.rs`).
    "cmd_tempete_pas_pret": (
        "La Surface n'est pas encore prête : relancez la commande dans un instant.",
        "The Overworld has not started ticking yet: run the command again in a moment.",
    ),
    "cmd_tempete_plafond": (" (plafonnée à 200 km/h)", " (capped at 200 km/h)"),
    "cmd_tempete_lancee": (
        "Tempête de vent de %s km/h%s lancée pour 10 minutes dans toute la Surface ; /survie tempete 0 l'arrête.",
        "Windstorm of %s km/h%s started for 10 minutes across the Overworld; /survie tempete 0 stops it.",
    ),
    "cmd_tempete_detail": (
        "Elle souffle à %s km/h sur les côtes, les sommets et les terrains dégagés, à %s km/h ailleurs, "
        "pas du tout en forêt dense, jungle, marais ou savane ; elle ne pousse que là où elle dépasse 90 km/h.%s",
        "It blows at %s km/h on coasts, peaks and open ground, %s km/h elsewhere, and not at all in dense forest, "
        "jungle, swamp or savanna; it only pushes at 90 km/h or more.%s",
    ),
    "cmd_tempete_sans_poussee": (" À cette vitesse, elle ne pousse nulle part.",
                                 " At this speed, it does not push anywhere."),
    "cmd_tempete_blesse": (" Au-delà de 150 km/h, elle blesse les joueurs à découvert.",
                           " Above 150 km/h, it hurts players in the open."),
    "cmd_tempete_arretee": ("Tempête arrêtée : le vent du jour reprend.",
                            "Storm stopped: the daily wind resumes."),
    "cmd_tempete_aucune": ("Aucune tempête d'essai en cours : rien à arrêter.",
                           "No test storm is running: nothing to stop."),
    "cmd_tempete_vent_coupe": (
        "Le vent est désactivé dans les réglages ([vent] actif, module météo) : il ne vous poussera pas.",
        "Wind is disabled in settings ([vent] actif, weather module): the wind will not push players.",
    ),
    "cmd_tempete_usage": (
        "Indiquez la vitesse du vent en km/h, de 0 à 200, par exemple : /survie tempete 120 (0 arrête la tempête).",
        "Give the wind speed in km/h, from 0 to 200, for example: /survie tempete 120 (0 stops the storm).",
    ),
    # /survie chaleur (`thermique.rs`).
    "cmd_chaleur_piece_close": ("Vous êtes dans une pièce close de %s, à %s °C (dehors %s °C).",
                                "You are in a closed room of %s, at %s °C (outside %s °C)."),
    "cmd_chaleur_bloc_air_0": ("%s bloc d'air", "%s air blocks"),
    "cmd_chaleur_bloc_air_1": ("%s bloc d'air", "%s air block"),
    "cmd_chaleur_bloc_air_n": ("%s blocs d'air", "%s air blocks"),
    "cmd_chaleur_rechauffe": ("La pièce se réchauffe (+%s °C par minute).",
                              "The room is warming up (+%s °C per minute)."),
    "cmd_chaleur_refroidit": ("La pièce se refroidit (%s °C par minute).",
                              "The room is cooling down (%s °C per minute)."),
    "cmd_chaleur_equilibre": ("La pièce a trouvé son équilibre.",
                              "The room has reached equilibrium."),
    "cmd_chaleur_recue": ("Chaleur reçue : %s.", "Heat input: %s."),
    "cmd_chaleur_feux": ("feux et lumières %s\u00a0W", "fires and lights %s\u00a0W"),
    "cmd_chaleur_froid_ame": ("froid des feux des âmes %s\u00a0W", "soul fire chill %s\u00a0W"),
    "cmd_chaleur_soleil": ("soleil par les vitres", "sunlight through glass"),
    "cmd_chaleur_corps": ("votre corps 100\u00a0W", "your body 100\u00a0W"),
    "cmd_chaleur_dehors": ("Vous êtes dehors : air à %s °C.", "You are outdoors: air at %s °C."),
    "cmd_chaleur_ouverte": ("Pas de pièce close ici : l'air s'échappe vers l'extérieur. Air : %s °C.",
                            "No closed room here: air leaks outside. Air: %s °C."),
    "cmd_chaleur_indice": ("Cherchez une porte ouverte, un trou ou une pièce de plus de 12 blocs.",
                           "Look for an open door, a hole, or a room larger than 12 blocks."),
    "cmd_chaleur_eau": ("Vous êtes dans l'eau : c'est l'eau qui compte pour le ressenti.",
                        "You are in water: water temperature sets how it feels."),
    "cmd_chaleur_bloc": ("Votre tête est dans un bloc (dalle, escalier) : la température de l'air n'est pas relevée ici.",
                         "Your head is inside a block (slab, stairs): air temperature is not read here."),
    "cmd_chaleur_delai": ("Un mur posé, cassé ou poussé est pris en compte en 1 à 3\u00a0s.",
                          "A wall placed, broken or pushed takes effect in 1 to 3\u00a0s."),
    "cmd_chaleur_op_zone": ("Opérateur : zone de %s × %s × %s blocs, %s, %s.",
                            "Operator: %s × %s × %s block zone, %s, %s."),
    "cmd_chaleur_op_piece_0": ("%s pièce close", "%s closed rooms"),
    "cmd_chaleur_op_piece_1": ("%s pièce close", "%s closed room"),
    "cmd_chaleur_op_piece_n": ("%s pièces closes", "%s closed rooms"),
    "cmd_chaleur_op_joueur_0": ("%s joueur suivi", "%s tracked players"),
    "cmd_chaleur_op_joueur_1": ("%s joueur suivi", "%s tracked player"),
    "cmd_chaleur_op_joueur_n": ("%s joueurs suivis", "%s tracked players"),
    "cmd_chaleur_op_cout": ("Coût : lecture %s ms, seconde de calcul %s ms, %s faute de relecture.",
                            "Cost: scan %s ms, 1\u00a0s simulation step %s ms, %s due to rescan."),
    "cmd_chaleur_op_sautee_0": ("%s seconde sautée", "%s skipped seconds"),
    "cmd_chaleur_op_sautee_1": ("%s seconde sautée", "%s skipped second"),
    "cmd_chaleur_op_sautee_n": ("%s secondes sautées", "%s skipped seconds"),
    "cmd_chaleur_op_suivi": ("Suivi : origine %s, %s à relire, %s, %s, %s d'après le jeu.",
                             "Tracking: origin %s, %s to rescan, %s, %s, %s reported by the game."),
    "cmd_chaleur_op_tranche_0": ("%s tranche", "%s slices"),
    "cmd_chaleur_op_tranche_1": ("%s tranche", "%s slice"),
    "cmd_chaleur_op_tranche_n": ("%s tranches", "%s slices"),
    "cmd_chaleur_op_eq_oui": ("équilibre atteint", "converged"),
    "cmd_chaleur_op_eq_non": ("équilibre en cours", "converging"),
    "cmd_chaleur_op_lecture_0": ("%s lecture complète", "%s full scans"),
    "cmd_chaleur_op_lecture_1": ("%s lecture complète", "%s full scan"),
    "cmd_chaleur_op_lecture_n": ("%s lectures complètes", "%s full scans"),
    "cmd_chaleur_op_bloc_0": ("%s bloc changé", "%s changed blocks"),
    "cmd_chaleur_op_bloc_1": ("%s bloc changé", "%s changed block"),
    "cmd_chaleur_op_bloc_n": ("%s blocs changés", "%s changed blocks"),
    "cmd_chaleur_op_simulees": ("Secondes simulées : %s, dont %s ignorées (valeurs non finies).",
                                "Simulated seconds: %s (%s skipped for non-finite conditions)."),
    "cmd_chaleur_op_glace": ("Depuis le démarrage du serveur : %s, %s ; %s (file pleine).",
                             "Since server start: %s, %s; %s (queue full)."),
    "cmd_chaleur_op_fondu_0": ("%s bloc de glace fondu", "%s ice blocks melted"),
    "cmd_chaleur_op_fondu_1": ("%s bloc de glace fondu", "%s ice block melted"),
    "cmd_chaleur_op_fondu_n": ("%s blocs de glace fondus", "%s ice blocks melted"),
    "cmd_chaleur_op_gele_0": ("%s source gelée", "%s water sources frozen"),
    "cmd_chaleur_op_gele_1": ("%s source gelée", "%s water source frozen"),
    "cmd_chaleur_op_gele_n": ("%s sources gelées", "%s water sources frozen"),
    "cmd_chaleur_op_perdu_0": ("%s échange non compté", "%s dropped updates"),
    "cmd_chaleur_op_perdu_1": ("%s échange non compté", "%s dropped update"),
    "cmd_chaleur_op_perdu_n": ("%s échanges non comptés", "%s dropped updates"),
    # /survie et /survie musique (`musique.rs`).
    "musique_sit_mort": ("mort", "death"),
    "musique_sit_hypothermie": ("hypothermie", "hypothermia"),
    "musique_sit_hyperthermie": ("hyperthermie", "hyperthermia"),
    "musique_sit_combat": ("combat", "combat"),
    "musique_sit_apres_combat": ("après le combat", "after combat"),
    "musique_sit_blizzard": ("blizzard", "blizzard"),
    "musique_sit_grand_froid": ("grand froid", "bitter cold"),
    "musique_sit_pays_chauds": ("pays chauds", "hot lands"),
    "musique_sit_jardinage": ("jardinage", "farming"),
    "musique_sit_bucheronnage": ("bûcheronnage", "woodcutting"),
    "musique_sit_veillee_au_feu": ("veillée au feu", "campfire night"),
    "musique_sit_grotte": ("grotte", "cave"),
    "musique_sit_aube": ("aube", "dawn"),
    "musique_sit_crepuscule": ("crépuscule", "dusk"),
    "musique_sit_nuit_dehors": ("nuit dehors", "night outdoors"),
    "musique_sit_balade": ("balade", "wandering"),
    # Les 26 titres de morceaux (`domaine/musique.rs::MORCEAUX`).
    "musique_morceau_mort_a": ("Ce qui reste", "What Remains"),
    "musique_morceau_mort_b": ("Retour à la terre", "Return to the Earth"),
    "musique_morceau_hypothermie": ("Le Dernier Frisson", "The Last Shiver"),
    "musique_morceau_hyperthermie": ("La Fièvre blanche", "White Fever"),
    "musique_morceau_combat_a": ("Le Fer et la Peur", "Iron and Fear"),
    "musique_morceau_combat_b": ("Tenir la ligne", "Hold the Line"),
    "musique_morceau_apres_combat": ("Reprendre son souffle", "Catching One's Breath"),
    "musique_morceau_blizzard": ("La Bouche du nord", "Mouth of the North"),
    "musique_morceau_grand_froid_a": ("Souffle de givre", "Breath of Frost"),
    "musique_morceau_grand_froid_b": ("Le Lac immobile", "The Still Lake"),
    "musique_morceau_pays_chauds_a": ("Les Puits du sud", "Wells of the South"),
    "musique_morceau_pays_chauds_b": ("Caravane de midi", "Noon Caravan"),
    "musique_morceau_jardinage_flow_1_houe_lente": ("La Houe et le Souffle", "The Hoe and the Breath"),
    "musique_morceau_jardinage_flow_2_bourdon": ("Terre grave", "Deep Earth"),
    "musique_morceau_jardinage_flow_3_voix_seule": ("Celle qui sarcle", "She Who Tends the Rows"),
    "musique_morceau_jardinage_flow_4_equipe": ("Les Bras du sillon", "Arms of the Furrow"),
    "musique_morceau_bucheronnage": ("Le Chant de la cognée", "Song of the Axe"),
    "musique_morceau_veillee_au_feu": ("Braises", "Embers"),
    "musique_morceau_grotte": ("Le Ventre de la pierre", "The Belly of the Stone"),
    "musique_morceau_grotte_longue_a": ("Le Silence d'en bas", "The Silence Below"),
    "musique_morceau_grotte_longue_b": ("Les Eaux dormantes", "Sleeping Waters"),
    "musique_morceau_aube": ("Ce que la nuit rend", "What the Night Gives Back"),
    "musique_morceau_crepuscule": ("L'Heure des ombres longues", "The Hour of Long Shadows"),
    "musique_morceau_nuit_dehors": ("Le Ciel sans toit", "The Roofless Sky"),
    "musique_morceau_balade_a": ("Le Chemin sans hâte", "The Unhurried Path"),
    "musique_morceau_balade_b": ("L'Air des sentes", "Air of the Byways"),
    # Lignes de /survie et /survie musique.
    "musique_coupee_ambiance": ("Musique : désactivée ([modules] ambiance = false).",
                                "Music: off ([modules] ambiance = false)."),
    "musique_coupee_actif": ("Musique : désactivée ([musique] actif = false).",
                             "Music: off ([musique] actif = false)."),
    "musique_muet_court": (" (muette hors écran)", " (muted offscreen)"),
    "musique_muet_debug": (" [muette hors écran]", " [muted offscreen]"),
    "musique_etat_joue": ("Musique : « %s » (%s)%s", "Music: \"%s\" (%s)%s"),
    "musique_etat_silence": ("Musique : silence (encore %s\u00a0s)%s", "Music: silence (%s s left)%s"),
    "musique_etat_aucune": ("Musique : aucune (%s)%s", "Music: none (%s)%s"),
    "musique_dbg_entete": ("%s : %s · volume %s %% · fondu %s\u00a0s · silence %s–%s\u00a0s",
                           "%s: %s · volume %s%% · fade %s s · silence %s–%s s"),
    "musique_dbg_prefixe_serveur": ("Réglages serveur (musique jouée côté client)",
                                    "Server settings (music plays on client)"),
    "musique_dbg_prefixe_mod": ("Musique du mod", "Mod music"),
    "musique_dbg_statut_ambiance": ("désactivée ([modules] ambiance = false)",
                                    "off ([modules] ambiance = false)"),
    "musique_dbg_statut_actif": ("désactivée ([musique] actif = false)",
                                 "off ([musique] actif = false)"),
    "musique_dbg_statut_active": ("active", "on"),
    "musique_dbg_lieux": ("Lieux : sous terre (%s) · Nether (%s) · End (%s)",
                          "Areas: underground (%s) · Nether (%s) · End (%s)"),
    "musique_dbg_grotte_seule": ("grotte seule", "cave only"),
    "musique_dbg_dangers_seuls": ("dangers seuls", "dangers only"),
    "musique_dbg_silence": ("silence", "silent"),
    "musique_dbg_en_cours_joue": ("En cours : « %s » (%s) · %s%s", "Now playing: \"%s\" (%s) — %s%s"),
    "musique_dbg_en_cours_silence": ("En cours\u00a0: silence (encore %s\u00a0s) · %s%s",
                                     "Now: silence (%s s left) — %s%s"),
    "musique_dbg_en_cours_aucune": ("En cours : aucune (%s)%s", "Now: none (%s)%s"),
    "musique_dbg_signaux": ("Signaux : combat %s · jardinage %s · bûcheronnage %s · marche %s/%s\u00a0s",
                            "Signals: combat %s · farming %s · woodcutting %s · walking %s/%s s"),
    "musique_dbg_actif": ("actif", "active"),
    "musique_dbg_non": ("non", "off"),
    "musique_dbg_bloc_0": ("%s\u00a0bloc", "%s blocks"),
    "musique_dbg_bloc_1": ("%s\u00a0bloc", "%s block"),
    "musique_dbg_bloc_n": ("%s\u00a0blocs", "%s blocks"),
    "musique_dbg_signaux_serveur": ("Signaux serveur : combat #%s · jardinage #%s · bûcheronnage #%s · lieu : %s",
                                    "Server signals: combat #%s · farming #%s · woodcutting #%s · conditions: %s"),
    "musique_dbg_client_lieu": ("Musique gérée côté client · lieu vu du serveur : %s.",
                                "Music managed client-side · conditions seen by server: %s."),
    "musique_dbg_client_sans_signal": ("Musique gérée côté client (aucun signal serveur enregistré).",
                                       "Music managed client-side (no server signal recorded)."),
    "musique_dbg_coupees": ("Situations désactivées : %s.", "Disabled situations: %s."),
    "musique_drapeau_ciel": ("ciel visible", "open sky"),
    "musique_drapeau_neige": ("neige", "snow"),
    "musique_drapeau_orage": ("orage", "thunderstorm"),
    "musique_drapeau_feu": ("feu de camp", "campfire"),
    "musique_drapeau_aucun": ("aucun", "none"),
    # Motifs de changement de musique (`domaine/musique.rs::MotifMusique`).
    "musique_motif_aucune": ("aucune musique lancée", "no music started yet"),
    "musique_motif_fin_morceau": ("fin du morceau « %s » (%s)", "track \"%s\" ended (%s)"),
    "musique_motif_ambiance_coupee": ("module ambiance désactivé ([modules] ambiance = false)",
                                      "ambiance module off ([modules] ambiance = false)"),
    "musique_motif_musique_coupee": ("musique du mod désactivée ([musique] actif = false)",
                                     "mod music off ([musique] actif = false)"),
    "musique_motif_volume_nul": ("volume de la musique du mod à 0 %%", "mod music volume at 0%%"),
    "musique_motif_silence_nether": ("silence dans le Nether", "silent in the Nether"),
    "musique_motif_silence_end": ("silence dans l'End", "silent in the End"),
    "musique_motif_silence_sous_terre": ("silence sous terre (réglage)", "silent underground (settings)"),
    "musique_motif_situation_coupee": ("situation « %s » désactivée dans les réglages",
                                       "situation \"%s\" disabled in settings"),
    "musique_motif_ecran_mort": ("écran de mort", "death screen"),
    "musique_motif_passage_sous_terre": ("passage sous terre", "went underground"),
    "musique_motif_retour_surface": ("retour à la surface", "returned to surface"),
    "musique_motif_fin_combat": ("fin du combat", "combat ended"),
    "musique_motif_fin_situation": ("fin de la situation « %s »", "situation \"%s\" ended"),
    "musique_motif_grotte": ("sous terre à %s blocs de la surface (seuil %s blocs)",
                             "underground, %s blocks below the surface (threshold %s blocks)"),
    "musique_motif_corps_hypothermie": ("hypothermie", "hypothermia"),
    "musique_motif_corps_hypothermie_severe": ("hypothermie sévère", "severe hypothermia"),
    "musique_motif_corps_froid_mortel": ("froid mortel", "deadly cold"),
    "musique_motif_corps_hyperthermie": ("hyperthermie", "hyperthermia"),
    "musique_motif_corps_coup_de_chaleur": ("coup de chaleur", "heatstroke"),
    "musique_motif_corps_chaleur_mortelle": ("chaleur mortelle", "deadly heat"),
    "musique_motif_combat_en_cours": ("combat en cours", "in combat"),
    "musique_motif_sortie_combat": ("sortie de combat", "leaving combat"),
    "musique_motif_blizzard": ("tempête de neige à découvert (vent %s km/h)",
                               "snowstorm in the open (wind %s km/h)"),
    "musique_motif_grand_froid": ("ressenti %s\u00a0°C (sous %s\u00a0°C depuis %s\u00a0s dehors)",
                                  "feels like %s °C (below %s °C for %s s outdoors)"),
    "musique_motif_pays_chauds_aride": ("climat aride dehors de jour", "arid climate outdoors by day"),
    "musique_motif_pays_chauds_tropical": ("climat tropical dehors de jour", "tropical climate outdoors by day"),
    "musique_motif_pays_chauds_savane": ("savane dehors de jour", "savanna outdoors by day"),
    "musique_motif_pays_chauds_autre": ("pays chaud dehors de jour", "hot climate outdoors by day"),
    "musique_motif_jardinage": ("gestes de culture répétés", "repeated farming actions"),
    "musique_motif_bucheronnage": ("coupe de bûches répétée", "repeated woodcutting"),
    "musique_motif_veillee_0": ("nuit près d'un feu de camp (déplacement %s\u00a0bloc)",
                                "night by a campfire (moved %s blocks)"),
    "musique_motif_veillee_1": ("nuit près d'un feu de camp (déplacement %s\u00a0bloc)",
                                "night by a campfire (moved %s block)"),
    "musique_motif_veillee_n": ("nuit près d'un feu de camp (déplacement %s\u00a0blocs)",
                                "night by a campfire (moved %s blocks)"),
    "musique_motif_aube": ("lever du soleil (jour %s)", "sunrise (day %s)"),
    "musique_motif_crepuscule": ("coucher du soleil (jour %s)", "sunset (day %s)"),
    "musique_motif_nuit_dehors": ("nuit à découvert", "night under open sky"),
    "musique_motif_balade_0": ("marche dehors de jour (%s\u00a0bloc en %s\u00a0s)",
                               "walking outdoors by day (%s blocks in %s s)"),
    "musique_motif_balade_1": ("marche dehors de jour (%s\u00a0bloc en %s\u00a0s)",
                               "walking outdoors by day (%s block in %s s)"),
    "musique_motif_balade_n": ("marche dehors de jour (%s\u00a0blocs en %s\u00a0s)",
                               "walking outdoors by day (%s blocks in %s s)"),
    "musique_motif_audio_refuse": ("lecture refusée par le moteur audio", "playback refused by audio engine"),
    "musique_motif_joueur_absent": ("joueur local absent", "local player absent"),
}


def textes_anglais_alpha():
    langues = textes_de(MESSAGES_ANGLAIS_ALPHA)
    for prefixe, table in ((f"eau.{NS}", EAUX_ANGLAIS_ALPHA), (f"infobulle.{NS}", INFOBULLES_ANGLAIS_ALPHA)):
        for cle, (fr, en) in table.items():
            langues["fr_fr"][f"{prefixe}.{cle}"] = insecables(fr)
            langues["en_us"][f"{prefixe}.{cle}"] = insecables_en(en)
    return langues


def textes_jour():
    langues = textes_de(MESSAGES_JOUR)
    for cle, (fr, en) in PACK_ASTRES_TEXTES.items():
        langues["fr_fr"][cle] = insecables(fr)
        langues["en_us"][cle] = en
    return langues


def insecables_en(texte):
    """En anglais, espace insécable uniquement entre un nombre et son unité (C-m4 : frontières \\b)."""
    return re.sub(r"(%s|%\d\$s|\d) (°C|µs\b|ms\b|km/h\b|min\b)", "\\1\u00a0\\2", texte)


def textes_de(table):
    langues = {"fr_fr": {}, "en_us": {}}
    for cle, (fr, en) in table.items():
        langues["fr_fr"][f"message.{NS}.{cle}"] = insecables(fr)
        langues["en_us"][f"message.{NS}.{cle}"] = insecables_en(en)
    return langues


def insecables(texte):
    """Espaces insécables de la typographie (revue E12 du lot « sol ») : avant les deux-points, le
    point-virgule, les points d'exclamation et d'interrogation, dans les guillemets, et entre un
    nombre et son unité."""
    texte = re.sub(r" ([:;!?»])", "\u00a0\\1", texte)
    texte = texte.replace("« ", "«\u00a0")
    return re.sub(r"(%s|%\d\$s|\d) (°C|%%|µs\b|ms\b|km/h\b|min\b)", "\\1\u00a0\\2", texte)


def textes_sol():
    return textes_de(MESSAGES_SOL)


# Anciennes clés remplacées par le lot E et retirées à la régénération (contre-revue CR-m1).
CLES_ORPHELINES = (
    f"message.{NS}.sechoir_attend",
    f"message.{NS}.sechoir_pose_mouille",
    f"message.{NS}.ratelier_foin",
    f"message.{NS}.reserves_trop_nombreuses",
    f"message.{NS}.bete_plage",
    # Le carnet dit la marche avec les mots de la boussole (28/12/2026).
    f"message.{NS}.cartes_marche_demi",
    f"message.{NS}.cartes_marche_un",
    f"message.{NS}.cartes_marche_un_et_demi",
    f"message.{NS}.cartes_marche_jours",
)


def largeur_de_texte(texte):
    """Pixels d'interface d'un texte dans la police du jeu, à peu de chose près ; un argument compte 30."""
    etroits = {"i": 2, "l": 3, "t": 4, "I": 4, "f": 5, "k": 5, " ": 4, "\u00a0": 4, "\u202f": 4, ".": 2, ",": 2, ":": 2, ";": 2,
               "!": 2, "'": 2, "\u2019": 2, "|": 2, "(": 4, ")": 4, "[": 4, "]": 4, "î": 4, "ï": 4}
    corps, n = re.subn(r"%(\d+\$)?s", "", texte)
    return sum(etroits.get(c, 6) for c in corps) + 30 * n


# Au-delà, un message au-dessus de la barre d'objets sort de l'écran (1280 × 720, échelle 3 : 426 px).
LARGEUR_DE_LA_BARRE = 400


def messages_longs(contenus):
    """Les messages trop longs pour la ligne au-dessus de la barre : `eau::dire` les met dans la discussion."""
    prefixe = f"message.{NS}."
    longs = sorted({k[len(prefixe):] for texte in contenus.values() for k, v in json.loads(texte).items()
                    if k.startswith(prefixe) and largeur_de_texte(v) > LARGEUR_DE_LA_BARRE})
    lignes = ["// Écrit par `outils/contenu.py` : ne pas modifier à la main.",
              "/// Les messages trop longs pour la ligne au-dessus de la barre d'objets, triés.", "pub const LONGS: &[&str] = &["]
    lignes += [f'    "{k}",' for k in longs] + ["];"]
    (MOD / "src" / "jeu" / "messages_longs.rs").write_text("\n".join(lignes) + "\n", encoding="utf-8")


def langues(*ajouts):
    contenus = {}
    for lang in ("fr_fr", "en_us"):
        p = ASSETS / "lang" / f"{lang}.json"
        d = json.loads(p.read_text(encoding="utf-8"))
        for a in ajouts:
            d.update(a[lang])
        for cle in CLES_ORPHELINES:
            d.pop(cle, None)
        if lang == "en_us":
            d = {k: insecables_en(v) for k, v in d.items()}
        texte = json.dumps(d, ensure_ascii=False, indent=2) + "\n"
        p.write_text(texte, encoding="utf-8")
        contenus[lang] = texte
    messages_longs(contenus)
    # Variantes francophones officielles du jeu (F-M2 : sans `fr_ca.json`, Minecraft replie sur `en_us`).
    (ASSETS / "lang" / "fr_ca.json").write_text(contenus["fr_fr"], encoding="utf-8")


def fermiers():
    """Les fermiers des villages replantent le lin (revue F8) ; le lin est une culture pour le jeu :
    il garde sa terre labourée (sans l'étiquette, la terre sèche redevenait de la terre et le lin
    tombait, essai du 14/12/2026) et compte parmi les cultures (abeilles, lapins)."""
    tags = MOD / "data" / "minecraft" / "tags"
    ecrire(tags / "item" / "villager_plantable_seeds.json",
           {"replace": False, "values": facultatifs(f"{NS}:{g}" for g in CULTURES_SEMEES.values())})
    # La culture morte garde aussi sa terre labourée (revue F7) : sinon la terre sèche redevient de la
    # terre et la culture morte tombe ; elle n'est pas une culture pour les abeilles.
    ecrire(tags / "block" / "maintains_farmland.json",
           {"replace": False, "values": facultatifs([f"{NS}:{c}" for c in CULTURES_SEMEES] + [f"{NS}:dead_crop"])})
    ecrire(tags / "block" / "crops.json",
           {"replace": False, "values": facultatifs(f"{NS}:{c}" for c in CULTURES_SEMEES)})


def onglets():
    """Les onglets du mode créatif de chaque objet et bloc du mod, tirés de leurs déclarations, pour
    le code (`contenu::remplir_onglet`)."""
    par_onglet = {}
    entrees = [(o[0], o[-1]) for o in OBJETS_A1 + OBJETS_B + OBJETS_C + OBJETS_D + OBJETS_E + OBJETS_ANIMAUX]
    entrees += [(v[0], COMBAT) for v in VETEMENTS_A2]
    entrees += [(r[0], INGREDIENTS) for r in RELIQUES_CARTES] + [(OBJET_CARTE, OUTILS)]
    entrees += list(BLOCS_B.items()) + list(BLOCS_C.items()) + list(BLOCS_E.items())
    entrees += list(BLOCS_ANIMAUX.items())
    entrees += contenu_retour.onglets(FONCTIONNELS)
    for partie in PARTIES_CARTES:
        entrees += partie.onglets(sys.modules[__name__])
    for ident, onglet in entrees:
        par_onglet.setdefault(onglet, []).append(f"{NS}:{ident}")
    # Un fichier Rust : la construction du jeu ne recopie que les sources Rust du mod.
    lignes = ["// Écrit par `outils/contenu.py` : ne pas modifier à la main.",
              "/// Les objets du mod par onglet du mode créatif (onglet du jeu, objets).",
              "pub const ONGLETS: &[(&str, &[&str])] = &["]
    for onglet, ids in par_onglet.items():
        lignes.append(f'    ("{onglet}", &[{", ".join(chr(34) + i + chr(34) for i in ids)}]),')
    lignes.append("];")
    (MOD / "src" / "jeu" / "onglets.rs").write_text("\n".join(lignes) + "\n", encoding="utf-8")
    ancien = MOD / "src" / "jeu" / "onglets.json"
    if ancien.exists():
        ancien.unlink()


# ---------------------------------------------------------------- lot « animaux » (27/12/2026)

# Un rôle par bête : `docs/conception-cartes/animaux.md`. Les butins sont dans le code
# (`contenu::chutes_du_lot`), les apports et les rations dans le domaine ; les dessins, dans
# `outils/dessins_animaux.py`. La toile de lin et la doublure de duvet servent aussi au couchage.
OBJETS_ANIMAUX = [
    ("goat_meat", "minecraft:leather", 64, aliment(2, 1.2), dessins_animaux.objet("goat_meat"),
     "Chèvre crue", "Raw Goat", NOURRITURE),
    ("cooked_goat_meat", "minecraft:leather", 64, aliment(6, 9.6), dessins_animaux.objet("cooked_goat_meat"),
     "Chèvre rôtie", "Cooked Goat", NOURRITURE),
    ("lard", "minecraft:sugar", None, {}, dessins_animaux.objet("lard"), "Saindoux", "Lard", INGREDIENTS),
    ("linen_cloth", "minecraft:leather", None, {}, dessins_animaux.objet("linen_cloth"), "Toile de lin", "Linen Cloth",
     INGREDIENTS),
    ("down_lining", "minecraft:leather", 16, {}, dessins_animaux.objet("down_lining"), "Doublure de duvet", "Down Lining",
     INGREDIENTS),
    ("horsehair", "minecraft:string", None, {}, dessins_animaux.objet("horsehair"), "Crin de cheval", "Horsehair",
     INGREDIENTS),
    # Une couverture se met à la place de l'armure du cheval (`produits::couvrir`).
    ("horse_blanket", "minecraft:leather", 1,
     {"minecraft:equippable": {"slot": "body", "equip_sound": "minecraft:item.armor.equip_leather",
                               "asset_id": f"{NS}:horse_blanket", "allowed_entities": ["minecraft:horse"],
                               "damage_on_hurt": False}},
     dessins_animaux.objet("horse_blanket"), "Couverture de cheval", "Horse Blanket", OUTILS),
]
BLOCS_ANIMAUX = {"manure": NATURELS}

MESSAGES_ANIMAUX = {
    "laine_courte": ("Laine trop courte : à tondre dans %s jours environ.", "Wool too short: ready to shear in about %s days."),
    "brosse_faite": ("Brossé.", "Brushed."),
    "brosse_saison": ("Sa fourrure tient encore : brossez-la au printemps.", "Its fur still holds: brush it in spring."),
    "brosse_sauvage": ("Trop sauvage pour se laisser brosser : apprivoisez-le d'abord.",
                       "Too wild to be brushed: tame it first."),
    "brosse_attente": ("Déjà brossé : à rebrosser dans %s jours environ.", "Already brushed: ready again in about %s days."),
    "brosse_stress": ("Trop stressé pour se laisser brosser : %s.", "Too stressed to be brushed: %s."),
    "soupe_attente": ("Plus de soupe aujourd'hui\u00a0: un bol dans %s\u00a0h de jeu environ.",
                      "No more stew today: a bowl in about %s in-game h."),
    "couverture_mise": ("Couverture posée : +%s °C contre le froid.", "Blanket on: %s °C better against the cold."),
    "meule_cheval": ("La bête attelée tourne la meule : %s grains d'un coup.", "The hitched animal turns the millstone: %s grains at once."),
    "ratelier_vide": ("Râtelier vide : des bottes de paille pour les herbivores, des graines pour les "
                      "poules, des légumes pour les cochons et les lapins, et des aliments avariés pour les "
                      "cochons. Accroupissez-vous pour déposer toute la pile.",
                      "Empty hay rack: hay for grazers, seeds for chickens, vegetables for pigs and rabbits, spoiled food for pigs. "
                      "Sneak for the whole stack."),
    "ratelier_contenu_restes": ("Râtelier : %s/%s bottes de paille, graines : %s, légumes : %s, restes pour "
                                "les cochons : %s.",
                                "Hay rack: %s of %s hay bales, %s seeds, %s vegetables, %s scraps for pigs."),
    "cmd_chaleur_betes": ("bêtes %s\u00a0W", "animals %s W"),
    "avert_vegetaux": ("Manque de végétaux : vos blessures guérissent deux fois moins vite.",
                       "Low on vegetables: your wounds heal half as fast."),
    "avert_vegetaux_remede": ("Mangez fruits, légumes ou soupe.", "Eat fruit, vegetables or stew."),
    "manque_vegetaux": ("guérison lente", "slow healing"),
    "regle_couche_chaude": ("Fumier sous le champ : +%s °C pendant %s jours", "Manure under the field: +%s °C for %s days"),
}
INFOBULLES_ANIMAUX = {
    "lard": ("Graisse de porc. Avec du cuir : un enduit imperméable.", "Pig fat. With leather: a waterproof coating."),
    "linen_cloth": ("Quatre fibres de lin en donnent deux. Sert pour la doublure de duvet, le masque "
                    "filtrant, le voile d'hivernage et le couchage.",
                    "Four flax fibers make two. Down lining, mask, winter fleece, bedding."),
    "horsehair": ("Récupéré sur un cheval au pinceau. Permet de fabriquer de la ficelle.", "From a horse, with a brush. Makes string."),
    "horse_blanket": ("Clic droit sur un cheval apprivoisé sans armure : le garde à l'aise jusqu'à -15 °C.",
                      "Right-click a tamed horse with no armor: comfortable down to -15 °C."),
    "manure": ("Posé sous la terre d'un champ : +5 °C contre le gel pendant 10 jours, sur 9 blocs. Puis il "
               "devient de la terre. Une vache ou un cheval sur sa litière en donne un tous les deux jours.",
               "Placed under a field's soil: +5 °C against frost for 10 days, over 9 squares. Then it turns to dirt. "
               "A cow or horse on its bedding gives one every two days."),
    "brush": ("Une fois par semaine : fourrure de chèvre au printemps, laine de lama, crin de cheval.",
              "Once a week: goat fur in spring, llama wool, horsehair."),
    "viande_de": ("Viande d'origine : %s", "Made from: %s"),
    "fur": ("Sert à confectionner les vêtements fourrés et la doublure de fourrure. Deux peaux de lapin en donnent une.",
            "Material for fur clothes and fur lining. Two rabbit hides make one."),
    "flax": ("Sert à confectionner les vêtements de lin, l'ombrière et la toile de lin.", "Material for linen clothes, shade cloth and linen cloth."),
    "hay_rack": ("L'hiver, nourrit les bêtes qui le voient dans un rayon de 8 blocs : bottes de paille, "
                 "graines, légumes, aliments avariés pour les cochons. Une botte : 4 moutons pendant 4 jours "
                 "; la vache mange une fois et demie autant, le cheval deux fois autant.",
                 "In winter, feeds animals within 8 blocks that can see it: hay, seeds, vegetables, spoiled food for pigs. "
                 "One bale: 4 sheep, 4 days; a cow eats one and a half times that, a horse twice."),
    "vetement_matiere_duvet": ("duvet", "down"),
    "vetement_etiquette_duvet": ("doublure de duvet", "down lining"),
    "vetement_doublure_trempee": ("Trempée, la doublure garde %s %% de sa chaleur", "Soaked, the lining keeps %s%% of its warmth"),
    "doublure_objet_trempee": ("Trempée, elle garde %s %% de sa chaleur", "Soaked, it keeps %s%% of its warmth"),
}


def objets_animaux():
    langues = objets_declares(OBJETS_ANIMAUX)
    # La couverture sur le cheval : la couche de son armure.
    ecrire(ASSETS / "equipment" / "horse_blanket.json",
           {"layers": {"horse_body": [{"texture": f"{NS}:horse_blanket"}]}})
    dest = ASSETS / "textures" / "entity" / "equipment" / "horse_body" / "horse_blanket.png"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dessins_animaux.couverture_portee().save(dest)
    # La chèvre est une viande : les loups la mangent.
    ecrire(MOD / "data" / "minecraft" / "tags" / "item" / "meat.json",
           {"replace": False, "values": facultatifs([f"{NS}:goat_meat", f"{NS}:cooked_goat_meat"])})
    return langues


def blocs_animaux():
    """Le fumier : le code le déclare (`contenu::fumier`), son état garde le jour de sa pose. Neuf, il se
    reprend ; entamé, il ne rend que de la terre (repris et reposé, il chaufferait sans fin)."""
    image("manure", dessins_animaux.bloc())
    ecrire(ASSETS / "models" / "block" / "manure.json",
           {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/manure"}})
    ecrire(ASSETS / "blockstates" / "manure.json", {"variants": {"": {"model": f"{NS}:block/manure"}}})
    ecrire(ASSETS / "items" / "manure.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/manure"}})
    neuf = {"type": "minecraft:match_block", "blocks": f"{NS}:manure", "state": {"pose": "neuf"}}
    ecrire(DATA / "loot_table" / "blocks" / "manure.json", {
        "type": "minecraft:block",
        "pools": [{"rolls": 1, "condition": {"type": "minecraft:survives_explosion"},
                   "entries": [{"type": "minecraft:alternatives", "children": [
                       {"type": "minecraft:item", "name": f"{NS}:manure", "condition": neuf},
                       {"type": "minecraft:item", "name": "minecraft:dirt"}]}]}],
        "random_sequence": f"{NS}:blocks/manure",
    })
    return {"fr_fr": {f"block.{NS}.manure": "Fumier"}, "en_us": {f"block.{NS}.manure": "Manure"}}


def textes_animaux():
    langues = textes_de(MESSAGES_ANIMAUX)
    for cle, (fr, en) in INFOBULLES_ANIMAUX.items():
        langues["fr_fr"][f"infobulle.{NS}.{cle}"] = insecables(fr)
        langues["en_us"][f"infobulle.{NS}.{cle}"] = insecables_en(en)
    return langues


def cuisson(nom, sorte, duree, cru, cuit):
    """Une cuisson du jeu (four, fumoir, feu de camp), au format de 26.x."""
    avancement(nom, cru)
    ecrire(DATA / "recipe" / f"{nom}.json", {
        "type": f"minecraft:{sorte}", "category": "food", "cookingtime": duree, "experience": 0.35,
        "ingredient": cru, "result": {"id": cuit},
    })


def recettes_animaux():
    """Recettes du lot « animaux » : la laine n'est plus obligatoire partout. Aucune ne recouvre une
    recette du jeu (quatre peaux de lapin font toujours un cuir)."""
    lin, toile, plume, cuir = f"{NS}:flax", f"{NS}:linen_cloth", "minecraft:feather", "minecraft:leather"
    avec_forme("linen_cloth", ["FF", "FF"], {"F": lin}, toile, 2)
    sans_forme("down_lining", [plume] * 8 + [toile], f"{NS}:down_lining")
    sans_forme("fur_from_rabbit_hides", ["minecraft:rabbit_hide"] * 2, f"{NS}:fur")
    # Libérer la laine : une autre matière pour chaque objet.
    sans_forme("towel_from_flax", [lin] * 3, f"{NS}:towel")
    sans_forme("filter_mask_from_linen", [toile, "minecraft:charcoal", "minecraft:string"], f"{NS}:filter_mask")
    avec_forme("winter_fleece_from_linen", ["TT", "TT", "SS"], {"T": toile, "S": "minecraft:stick"}, f"{NS}:winter_fleece", 6)
    sans_forme("insulated_canteen_from_feathers", [plume] * 4 + ["minecraft:iron_ingot", f"{NS}:leather_canteen"],
               f"{NS}:insulated_canteen")
    sans_forme("insulated_canteen_from_fur", [f"{NS}:fur", "minecraft:iron_ingot", f"{NS}:leather_canteen"],
               f"{NS}:insulated_canteen")
    sans_forme("waterproof_coating_from_lard", [f"{NS}:lard", cuir], f"{NS}:waterproof_coating")
    sans_forme("string_from_horsehair", [f"{NS}:horsehair"], "minecraft:string")
    # Quatre laines et deux ficelles : une couverture et ses sangles.
    avec_forme("horse_blanket", ["WWW", "SWS"], {"W": "#minecraft:wool", "S": "minecraft:string"}, f"{NS}:horse_blanket")
    for suffixe, sorte, duree in (("", "smelting", 200), ("_from_smoking", "smoking", 200),
                                  ("_from_campfire_cooking", "campfire_cooking", 600)):
        cuisson(f"cooked_goat_meat{suffixe}", sorte, duree, f"{NS}:goat_meat", f"{NS}:cooked_goat_meat")


# ---------------------------------------------------------------- lot « cartes » : cartes des saisons
# Les textes français viennent du cahier, les anglais de `cartes_en.py`, les dessins de
# `cartes_dessins.py` ; les images des cartes, de petites scènes du projet, sont déjà réduites en
# 240 × 160. Quand le dossier des images manque (dépôt seul), celles du mod restent.
CARTES = json.loads((MOD / "docs" / "conception-cartes" / "cartes.json").read_text(encoding="utf-8"))
IMAGES_CARTES = MOD.parent.parent / "game-design" / "cartes-des-saisons" / "images"
CHAMPS_CARTES = ("nom", "effet", "declencheur", "parade", "lien", "defi", "voie_a", "voie_b", "reste", "doublee")

# (identifiant, pile, nom français, nom anglais, infobulle française, anglaise)
RELIQUES_CARTES = [
    ("ancient_grain_jar", 1, "Jarre de grain ancien", "Jar of Ancient Grain",
     "Du grain d'avant la rouille. Clic droit chez vous : le semer.", "Grain from before the rust. Right-click at home: sow it."),
    ("witch_vial", 1, "Fiole de la sorcière", "Witch's Vial",
     "Un remède des marais, contre la fièvre des tiques.", "A swamp remedy against tick fever."),
    ("mother_stump", 1, "Souche mère", "Mother Stump",
     "Le mal du bois en vient. À brûler sur place.", "The wood blight comes from it. Burn it on the spot."),
    ("wood_remedy", 1, "Remède du bois", "Wood Remedy",
     "De quoi arroser des pousses malades.", "To water sick saplings with."),
    ("captain_banner", 1, "Bannière du capitaine", "Captain's Banner",
     "Sans elle, les pillards se dispersent.", "Without it, the pillagers scatter."),
    ("captain_lantern", 1, "Lanterne du capitaine", "Captain's Lantern",
     "Elle perce la brume. Clic droit chez vous pour l'allumer.", "It cuts through the mist. Right-click at home: light it."),
    ("dark_lantern", 1, "Lanterne sourde", "Dark Lantern",
     "Elle garde un peu de jour. À rapporter chez vous.", "It keeps a little daylight. Bring it home."),
    ("temple_amulet", 1, "Amulette du temple", "Temple Amulet",
     "Volée dans une tombe. Clic droit au temple de la jungle pour la rendre.",
     "Stolen from a tomb. Right-click at the jungle temple: give it back."),
    ("ship_log", 1, "Journal de bord", "Ship's Log",
     "Le capitaine y notait chaque tempête. À rapporter chez vous.", "The captain wrote down every storm. Bring it home."),
    ("igloo_ice", 1, "Glace de la cave", "Cellar Ice",
     "Elle n'a pas fondu depuis des années. À rapporter chez vous.", "It has not melted in years. Bring it home."),
    ("bone_goggles", 1, "Lunettes en os", "Bone Goggles",
     "Une fente étroite, contre la neige aveugle.", "A narrow slit, against snow blindness."),
    ("stray_headband", 16, "Bandeau du vagabond", "Stray's Headband",
     "Laine raidie par le givre, prise sur un vagabond.", "Wool stiff with frost, taken from a stray."),
    ("berry_cask", 1, "Tonneau de baies confites", "Cask of Candied Berries",
     "De quoi passer l'hiver sans scorbut. À rapporter chez vous.", "Enough to winter without scurvy. Bring it home."),
    ("ember_pot", 1, "Pot à braise", "Ember Pot",
     "Une braise du Nether, tant qu'elle dure.", "An ember from the Nether, while it lasts."),
    ("sky_iron", 64, "Fer céleste", "Sky Iron",
     "Un éclat tombé du ciel, encore tiède.", "A shard fallen from the sky, still warm."),
    ("bitter_bark", 64, "Écorce amère", "Bitter Bark",
     "Fait tomber la fièvre des marais.", "Brings marsh fever down."),
    ("bitter_brew", 1, "Décoction amère", "Bitter Brew",
     "Seize écorces dans un bol. Très amer.", "Sixteen strips of bark in a bowl. Very bitter."),
]
OBJET_CARTE = "season_card"

LIEUX_CARTES = {
    "village_plains": ("Village des plaines", "Plains village"),
    "village_desert": ("Village du désert", "Desert village"),
    "village_savanna": ("Village de la savane", "Savanna village"),
    "village_snowy": ("Village des neiges", "Snowy village"),
    "village_taiga": ("Village de la taïga", "Taiga village"),
    "desert_pyramid": ("Pyramide du désert", "Desert temple"),
    "jungle_pyramid": ("Temple de la jungle", "Jungle temple"),
    "igloo": ("Igloo", "Igloo"),
    "swamp_hut": ("Cabane de sorcière", "Witch hut"),
    "shipwreck": ("Épave", "Shipwreck"),
    "monument": ("Monument océanique", "Ocean monument"),
    "mineshaft": ("Mine abandonnée", "Abandoned mine"),
    "pillager_outpost": ("Avant-poste de pillards", "Pillager outpost"),
    "ruined_portal": ("Portail en ruine", "Ruined portal"),
    "trial_chambers": ("Chambres des épreuves", "Trial chamber"),
    "ancient_city": ("Cité antique", "Ancient city"),
    "autre": ("Structure", "Structure"),
}

# Ce que compte chaque défi, au pluriel : « soufre : 5 sur 8 ».
UNITES_CARTES = {
    "abeille": ("abeilles", "bees"), "amulette": ("amulette", "amulet"), "aube": ("aubes", "dawns"),
    "baie": ("baies", "berries"), "banniere": ("bannières", "banner"), "baton": ("bâton planté", "rod planted"),
    "bete": ("bêtes", "animals"), "bloc": ("blocs", "blocks"), "braise": ("braise", "ember"), "chat": ("chats", "cats"),
    "coeur": ("cœurs", "hearts"), "echange": ("échanges", "trades"), "ecorce": ("écorces", "bark"),
    "epi": ("épis", "ears"), "eponge": ("éponges", "sponges"), "feu": ("feux", "fires"), "fiole": ("fiole", "vial"),
    "fourrure": ("fourrures", "furs"), "glace": ("glace", "ice"), "gourde": ("gourdes", "canteens"),
    "jarre": ("jarre", "jar"), "jour": ("jours", "days"), "journal": ("journal de bord", "log"),
    "lanterne": ("lanterne", "lantern"), "louve": ("louve", "she-wolf"), "lunettes": ("lunettes", "goggles"),
    "membrane": ("membranes", "membranes"), "miel": ("miel", "honey"), "nuit": ("nuits", "nights"),
    "phare": ("phare", "lighthouse"), "poisson": ("poissons", "fish"), "portail": ("portail", "portal"),
    "poudre": ("poudre", "powder"), "pousse": ("pousses", "saplings"), "raid": ("invasion", "raid"),
    "resine": ("résine", "resin"), "ruche": ("ruches", "hives"), "seconde": ("secondes", "seconds"),
    "sel": ("sel", "salt"), "soufre": ("soufre", "sulfur"), "tonneau": ("tonneau", "cask"),
    "vagabond": ("vagabonds", "strays"),
}

MESSAGES_CARTES = {
    "onglet_cartes": ("Cartes de la saison", "Season cards"),
    "cartes_vue_effet": ("Carte", "Card"),
    "cartes_vue_defi": ("Défi", "Quest"),
    "cartes_vue_album": ("Album", "Album"),
    "cartes_aucune": ("Aucune carte pour l'instant. Un présage annonce les prochaines quelques jours avant la saison.",
                      "No cards for now. An omen announces the next ones a few days before the season."),
    "cartes_genre_fleau": ("Fléau", "Plague"),
    "cartes_genre_corps": ("Épreuve du corps", "Trial of the body"),
    "cartes_genre_domaine": ("Épreuve du domaine", "Trial of the land"),
    "cartes_genre_faveur": ("Faveur", "Boon"),
    "cartes_rang": ("%s, rang %s", "%s, rank %s"),
    "cartes_etat_conjuree": ("Conjurée", "Lifted"),
    "cartes_etat_demain": ("Commence demain", "Starts tomorrow"),
    "cartes_etat_dans": ("Commence dans %s jours", "Starts in %s days"),
    "cartes_etat_reste": ("En cours. %s", "In effect. %s"),
    "cartes_atteint": ("Vous en êtes atteint", "You have it"),
    "cartes_pas_atteint": ("Pas atteint", "You do not have it"),
    "cartes_titre_effet": ("L'effet", "Effect"),
    "cartes_titre_quand": ("Ce qui la déclenche", "What sets it off"),
    "cartes_titre_parade": ("La parade", "How to cope"),
    "cartes_titre_reste": ("Ce qui reste possible", "What is still possible"),
    "cartes_titre_doublee": ("Si les épreuves sont conjurées", "If the trials are lifted"),
    "cartes_titre_doublee_oui": ("Faveur doublée !", "Boon doubled!"),
    "cartes_titre_lien": ("Pourquoi ça marche", "Why it works"),
    "cartes_effet_rang2": ("Rang %s : effets augmentés de moitié.", "Rank %s: effects half again as strong."),
    "cartes_effet_rang3": ("Rang %s : effets doublés.", "Rank %s: effects doubled."),
    "cartes_effet_froid": ("Rang %s : %s °C de moins, au lieu de %s °C.", "Rank %s: %s °C colder, instead of %s."),
    "cartes_effet_chaud": ("Rang %s : %s °C de plus, au lieu de %s °C.", "Rank %s: %s °C hotter, instead of %s."),
    "cartes_effet_fixe": ("Rang %s : l'effet reste le même, le défi s'allonge.", "Rank %s: same effect, a longer quest."),
    "cartes_faveur_sans_defi": ("Une faveur n'a pas de défi. Conjurez toutes les épreuves de la saison, ou un fléau, pour la doubler.",
                                "A boon has no quest. Lift every trial of the season, or a plague, to double it."),
    "cartes_faveur_seule": ("Aucune épreuve cette saison, seulement cette faveur.", "No trials this season, only this boon."),
    "cartes_deux_voies": ("Les deux voies, dans la même saison :", "Both ways, in the same season:"),
    "cartes_une_des_voies": ("L'une de ces deux voies :", "Either of these two ways:"),
    "cartes_defi_rang": ("À ce rang, le défi demande davantage : fiez-vous aux barres de progression.",
                         "At this rank the quest asks for more: trust the bars."),
    "cartes_voie_reussie": ("Voie réussie", "Way completed"),
    "cartes_progres": ("%s : %s sur %s", "%s: %s of %s"),
    "cartes_lieu": ("%s, %s de la maison, %s", "%s, %s of home, %s"),
    "cartes_lieu_loin": ("À plus de %s blocs de la maison", "More than %s blocks from home"),
    "cartes_boussole": ("Reliez votre boussole pour connaître la direction", "Bind your compass to learn the direction"),
    "cartes_proche": ("Vous approchez", "You are getting close"),
    "cartes_sans_lieu": ("Aucun lieu connu à portée", "No known place within reach"),
    "cartes_blocs": ("%s blocs", "%s blocks"),
    "cartes_dir_nord": ("au nord", "north"),
    "cartes_dir_nord_est": ("au nord-est", "northeast"),
    "cartes_dir_est": ("à l'est", "east"),
    "cartes_dir_sud_est": ("au sud-est", "southeast"),
    "cartes_dir_sud": ("au sud", "south"),
    "cartes_dir_sud_ouest": ("au sud-ouest", "southwest"),
    "cartes_dir_ouest": ("à l'ouest", "west"),
    "cartes_dir_nord_ouest": ("au nord-ouest", "northwest"),
    "cartes_album_vues": ("Cartes vues : %s sur %s", "Cards seen: %s of %s"),
    "cartes_album_maitres": ("Maîtrisées : %s sur %s", "Mastered: %s of %s"),
    "cartes_album_inconnue": ("Carte jamais vue", "Card never seen"),
    "cartes_album_conjuree": ("Conjurée %s fois, an %s", "Lifted %s times, year %s"),
    "cartes_album_traversee": ("Traversée %s fois", "Endured %s times"),
    "cartes_album_vue": ("Vue, pas traversée", "Seen, not endured yet"),
    # Ce que dit la discussion.
    "cartes_presage": ("Présage %s : la saison commence dans %s jours. Ses cartes sont tirées.",
                       "Omen %s: the season starts in %s days. Its cards are drawn."),
    "cartes_presage_demain": ("Présage %s : la saison commence demain. Ses cartes sont tirées.",
                              "Omen %s: the season starts tomorrow. Its cards are drawn."),
    "cartes_presage_ouvert": ("Les cartes de la saison sont tirées.", "The season's cards are drawn."),
    "cartes_presage_ligne": ("- %s : %s", "- %s: %s"),
    "cartes_presage_carnet": ("Leurs effets et leurs défis sont dans le carnet de survie, onglet Cartes (inventaire).",
                              "Their effects and quests are in the survival notebook, Cards tab (inventory)."),
    "cartes_commence": ("« %s » commence. %s", "“%s” begins. %s"),
    # Une épreuve du corps ou du domaine : son risque d'abord, s'il faut s'y exposer ; une autre est là pour tous.
    "cartes_risque": ("Risque : %3$s « %1$s » vous guette : %2$s", "Risk: %3$s “%1$s” is here: %2$s"),
    "cartes_est_la": ("« %s » s'installe : %s", "“%s” is here: %s"),
    "cartes_commence_faveur": ("Faveur de la saison, « %s » : %s", "Boon of the season, “%s”: %s"),
    "cartes_finie": ("« %s » s'en va avec la saison.", "“%s” leaves with the season."),
    "cartes_finies": ("Ces cartes s'en vont avec la saison : %s.", "Leaving with the season: %s."),
    "cartes_conjuree": ("La carte « %s » est conjurée !", "“%s” is lifted!"),
    "cartes_conjuree_par": ("%s a conjuré « %s » pour tout le monde.", "%s lifted “%s” for everyone."),
    "cartes_une_voie": ("« %s » : une voie est réussie, il reste l'autre avant la fin de la saison.",
                        "“%s”: one way is done; the other is needed too before the season ends."),
    "cartes_approche": ("Vous approchez : %s", "You are getting close: %s"),
    "cartes_coffre_marque": ("Aucun coffre à fouiller ici. Un coffre marqué vous attend tout près, pour « %s ».",
                             "No chest left to search here. A marked chest awaits you close by, for “%s”."),
    "cartes_sel_range": ("Sel rangé : %s sur %s", "Salt stored: %s of %s"),
    "cartes_pas_chez_soi": ("Cela ne fonctionne que chez vous, à moins de 32 blocs de votre magnétite (ou de "
                            "votre lit si vous n'en avez pas).",
                            "This only works at home, within 32 blocks of your lodestone (or your bed if you have none)."),
    "cartes_pas_au_lieu": ("Ce n'est pas le bon endroit : consultez la carte dans le carnet.",
                           "This is not the right place: see the card in the notebook."),
    "cartes_bilan": ("Bilan de l'année %s : %s jours passés · épreuves conjurées : %s · traversées : %s · "
                     "bêtes perdues : %s.",
                     "Review of year %s: days spent %s, trials lifted %s, endured %s, animals lost %s."),
    "cartes_objet_date": ("Conjurée (%s, année %s)", "Lifted, %s of year %s"),
    # /survie cartes.
    "cmd_cartes_coupees": ("Les cartes des saisons sont désactivées, ou le monde n'est pas encore prêt.",
                           "Season cards are off, or the world is not ready yet."),
    "cmd_cartes_aucune": ("Aucune carte en jeu. Le présage tombe quelques jours avant la saison.",
                          "No card in play. The omen comes a few days before the season."),
    "cmd_cartes_ligne": ("%s : %s, rang %s, %s", "%s: %s, rank %s, %s"),
    "cmd_cartes_conjuree": ("conjurée", "lifted"),
    "cmd_cartes_en_cours": ("en cours jusqu'à la fin du jour %s", "in effect until the end of day %s"),
    "cmd_cartes_doublee": ("doublée, jusqu'à la fin du jour %s", "doubled, until the end of day %s"),
    "cmd_cartes_a_venir": ("commence au jour %s", "starts on day %s"),
    "cmd_cartes_progres": ("  voie %s, %s : %s sur %s", "  way %s, %s: %s of %s"),
    "cmd_cartes_lieu": ("  lieu %s : %s, x %s, z %s, à %s blocs de la maison", "  place %s: %s, x %s, z %s, %s blocks from home"),
    "cmd_cartes_sans_lieu": ("  lieu %s : rien à portée", "  place %s: nothing within reach"),
    "cmd_cartes_libre": ("  lieu %s : aucun en particulier", "  place %s: nowhere in particular"),
    "cmd_cartes_tirage": ("Une recherche de lieux est en cours.", "A search for places is in progress."),
    "cmd_cartes_tire": ("Nouvelle main en cours de tirage : elle sera annoncée dès que ses lieux seront trouvés.",
                        "Drawing a new hand: it is announced as soon as its places are found."),
    "cmd_cartes_posees": ("Cartes posées : elles seront annoncées dès que leurs lieux seront trouvés.",
                          "Cards placed: they are announced as soon as their places are found."),
    "cmd_cartes_inconnue": ("Carte inconnue : %s. Utilisez un identifiant de carte (grippe, gel, toux…).",
                            "Unknown card: %s. Use the ids of the design notes (grippe, gel, toux…)."),
    "cmd_cartes_deja_conjuree": ("« %s » : déjà conjurée cette saison. Posez d'abord une autre main, ou attendez la saison suivante.",
                                 "“%s”: already lifted this season. Deal another hand first, or wait for the next season."),
    "cmd_cartes_rien_a_commencer": ("Toutes les cartes annoncées ont déjà commencé.", "Every announced card has already begun."),
    "cmd_cartes_pas_encore": ("Les lieux des nouvelles cartes sont encore en cours de recherche : réessayez "
                              "dès qu'elles seront annoncées.",
                              "The places of the new cards are still being searched for: try again once they are announced."),
    "cmd_cartes_commencent": ("Cartes qui commencent aujourd'hui : %s", "Cards starting today: %s"),
    "cmd_cartes_pas_en_jeu": ("« %s » n'est pas en jeu, ou n'a pas de défi à relever.",
                              "“%s” is not in play, or has no quest to take on."),
    "cmd_cartes_conjurer_fait": ("Carte « %s » conjurée par commande.", "“%s”: lifted by command."),
    "cmd_cartes_cherche": ("Recherche des lieux de « %s »…", "Searching for the places of “%s”…"),
}


def pourcents(texte):
    """Un « % » d'un texte se double : le jeu lit un modèle."""
    return texte.replace("%", "%%")


def textes_cartes():
    from cartes_en import CARTES_EN
    langues = textes_de(MESSAGES_CARTES)
    fr, en = langues["fr_fr"], langues["en_us"]
    for c in CARTES:
        anglais = CARTES_EN[c["id"]]
        champs = [k for k in CHAMPS_CARTES if k in c]
        assert sorted(champs) == sorted(anglais), (c["id"], set(champs) ^ set(anglais))
        for k in champs:
            fr[f"carte.{NS}.{c['id']}.{k}"] = insecables(pourcents(c[k]))
            en[f"carte.{NS}.{c['id']}.{k}"] = insecables_en(pourcents(anglais[k]))
    assert set(CARTES_EN) == {c["id"] for c in CARTES}
    for nom, (f, e) in LIEUX_CARTES.items():
        fr[f"cartes_lieu.{NS}.{nom}"], en[f"cartes_lieu.{NS}.{nom}"] = f, e
    for nom, (f, e) in UNITES_CARTES.items():
        fr[f"message.{NS}.cartes_unite_{nom}"], en[f"message.{NS}.cartes_unite_{nom}"] = f, e
    fr[f"container.{NS}.coffre_marque"], en[f"container.{NS}.coffre_marque"] = "Coffre marqué", "Marked Chest"
    for ident, _pile, nom_fr, nom_en, bulle_fr, bulle_en in RELIQUES_CARTES:
        fr[f"item.{NS}.{ident}"], en[f"item.{NS}.{ident}"] = nom_fr, nom_en
        fr[f"infobulle.{NS}.{ident}"], en[f"infobulle.{NS}.{ident}"] = insecables(bulle_fr), bulle_en
    fr[f"item.{NS}.{OBJET_CARTE}"], en[f"item.{NS}.{OBJET_CARTE}"] = "Carte de saison", "Season Card"
    return langues


def objets_cartes():
    """Les reliques et la carte gagnée. Une seule carte est déclarée : celle qu'on gagne porte son image
    par le composant `minecraft:item_model` (`jeu::cartes::pile_carte`), une par carte du jeu."""
    import cartes_dessins as dessins
    from PIL import Image

    def objet(chemin, im):
        ecrire(ASSETS / "items" / f"{chemin}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{chemin}"}})
        ecrire(ASSETS / "models" / "item" / f"{chemin}.json",
               {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{chemin}"}})
        dest = ASSETS / "textures" / "item" / f"{chemin}.png"
        dest.parent.mkdir(parents=True, exist_ok=True)
        im.save(dest, optimize=True)

    for ident, pile, *_ in RELIQUES_CARTES:
        ecrire(DATA / "horizon" / "item" / f"{ident}.json", {"template": "minecraft:leather", "max_stack_size": pile})
        objet(ident, dessins.relique(ident))
    ecrire(DATA / "horizon" / "item" / f"{OBJET_CARTE}.json", {"template": "minecraft:leather", "max_stack_size": 1})
    objet(OBJET_CARTE, dessins.dos())
    if not IMAGES_CARTES.is_dir():
        print("images des cartes absentes : celles du mod restent")
        return
    for c in CARTES:
        source = Image.open(IMAGES_CARTES / f"{c['icone']}.png")
        dest = ASSETS / "textures" / "gui" / "cartes" / f"{c['id']}.png"
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(IMAGES_CARTES / f"{c['icone']}.png", dest)
        objet(f"card/{c['id']}", dessins.carte(source, c["saison"], c["genre"], c["id"]))


# Jour des saisons (lot « jour ») : le soleil et la lune du jeu sont toujours au zénith à midi ; le
# mod les dessine lui-même à leur hauteur de la saison (`src/jeu/ciel.rs`). Un mod n'écrit pas les
# images du jeu (espace `minecraft`) : il les remplace par un pack de ressources rangé dans le sien,
# `assets/realistic_survival/resourcepacks/astres`, toujours actif et caché, que le crochet
# `add_pack_finders` déclare (`src/lib.rs`). Ce pack ne contient que des images transparentes.
PHASES_LUNE = ["full_moon", "waning_gibbous", "third_quarter", "waning_crescent", "new_moon",
               "waxing_crescent", "first_quarter", "waxing_gibbous"]
PACK_ASTRES = ASSETS / "resourcepacks" / "astres"


def astres_transparents():
    from PIL import Image
    ecrire(PACK_ASTRES / "pack.mcmeta", {"pack": {
        "description": {"translate": "pack.realistic_survival.astres.description",
                        "fallback": "Realistic Survival: hides the game's sun and moon (drawn by the mod)"},
        "pack_format": 34, "supported_formats": [15, 999],
        "min_format": [15, 0], "max_format": [999, 0]}})
    celeste = PACK_ASTRES / "assets" / "minecraft" / "textures" / "environment" / "celestial"
    for nom in ["sun"] + [f"moon/{p}" for p in PHASES_LUNE]:
        chemin = celeste / f"{nom}.png"
        chemin.parent.mkdir(parents=True, exist_ok=True)
        Image.new("RGBA", (32, 32), (0, 0, 0, 0)).save(chemin)


def main():
    astres_transparents()
    langues(objets(), culture_lin(), objets_b(), blocs_b(), textes_b(), objets_c(), blocs_c(), textes_c(),
            objets_d(), cultures_d(), blocs_d(), textes_d(), objets_e(), blocs_e(), textes_e(), objets_a2(),
            textes_a2(), textes_sol(), textes_jour(), textes_amplitudes(), textes_langue(), textes_passe5(),
            textes_restants(), textes_vent(), textes_anglais_alpha(), contenu_retour.textes(sys.modules[__name__]),
            # Lot « animaux », en dernier : il redit quelques textes d'avant.
            objets_animaux(), blocs_animaux(), textes_animaux(), textes_cartes(),
            *[t for p in PARTIES_CARTES for t in (p.objets(sys.modules[__name__]), p.textes(sys.modules[__name__])) if t])
    objets_cartes()
    onglets()
    sources()
    fermiers()
    recettes()
    recettes_b()
    recettes_c()
    recettes_d()
    recettes_e()
    recettes_a2()
    recettes_animaux()
    contenu_retour.blocs(sys.modules[__name__])
    contenu_retour.recettes(sys.modules[__name__])
    for partie in PARTIES_CARTES:
        partie.blocs(sys.modules[__name__])
        partie.recettes(sys.modules[__name__])
    print("contenu des lots A1, A2, B, C, D, E, du sol, du jour, des animaux et des cartes écrit")


if __name__ == "__main__":
    main()

