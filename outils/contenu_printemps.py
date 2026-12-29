"""Objets, blocs, textes et recettes de la partie « printemps » des cartes. Appelé par `contenu.py`, dont `c` est le module.
Même organisation que `contenu_retour.py`. Les cartes du printemps n'ajoutent aucun objet : des textes seulement."""

NS = "realistic_survival"

# clé : (français, anglais)
MESSAGES = {
    # La rouille des blés.
    "printemps_mort_rouille": ("La rouille a noirci vos cultures (%s).", "Rust has blackened your crops (%s)."),
    "printemps_etat_rouille": ("%s : la rouille du pays l'arrête. Une verrière n'y change rien.",
                               "%s: the country's rust stops it. A glass roof makes no difference."),
    "printemps_jarre_terre": ("Semez ce grain sur une terre labourée et libre, chez vous.",
                              "Sow this grain on free tilled soil, at home."),
    "printemps_jarre_semee": ("Le grain ancien est en terre : la rouille ne peut rien contre lui.",
                              "The ancient grain is in the ground: rust cannot touch it."),
    # La grande crue.
    "printemps_mort_crue": ("Les racines ont pourri dans la boue (%s). Au-dessus de Y 66, la terre reste ferme.",
                            "The roots have rotted in the mud (%s). Above Y 66 the ground stays firm."),
    "printemps_etat_crue": ("%s : la crue noie ses racines. Semez au-dessus de Y 66.",
                            "%s: the flood is drowning its roots. Sow above Y 66."),
    "printemps_boue": ("La crue a changé la terre en boue : marchez sur des planches, un chemin, ou prenez un bateau.",
                       "The flood has turned the ground to mud: walk on planks or a path, or take a boat."),
    # Le rhume des foins.
    "printemps_eternue": ("Atchoum ! Le pollen des fleurs vous fait éternuer : fauchez-les, portez un masque filtrant ou sortez après la pluie.",
                          "Achoo! Flower pollen makes you sneeze: cut the flowers, wear a filter mask or go out after the rain."),
    "printemps_coup_rate": ("L'éternuement vous fait rater votre coup.", "The sneeze makes you miss."),
    "printemps_miel_d_ici": ("Ce miel vient d'un pays que vous connaissez déjà : cherchez plus loin, là où vous n'avez jamais dormi.",
                             "This honey comes from a land you already know: look further, where you have never slept."),
    "printemps_miel_pris": ("Du miel d'un pays inconnu. Mangez-le.", "Honey from an unknown land. Eat it."),
    "printemps_mer_commence": ("Aucune terre à 200 blocs : tenez la mer jusqu'au lever du soleil.",
                               "No land within 200 blocks: stay at sea until sunrise."),
    "printemps_mer_rompue": ("La terre est trop proche : la nuit en mer ne compte plus.",
                             "Land is too close: this night at sea no longer counts."),
    # Les eaux troubles.
    "printemps_eau_trouble": ("La fonte a troublé cette eau : faites-la bouillir ou filtrez-la avant de la boire.",
                              "Meltwater has muddied this water: boil or filter it before drinking."),
    "printemps_source_haute": ("Source haute : à boire chez vous", "High spring: drink it at home"),
    "printemps_source_luxuriante": ("Source d'une caverne luxuriante : à boire chez vous", "Lush cave spring: drink it at home"),
    "printemps_source_prise": ("Une eau claire, prise à la source. Buvez-la chez vous.", "Clear water, taken at the spring. Drink it at home."),
    "printemps_gourde_pas_vide": ("Videz d'abord votre gourde : l'eau de la source s'y mélangerait.",
                                  "Empty your canteen first: the spring water would get mixed."),
    "printemps_source_encore": ("Eau de source. Gorgées restantes : %s.", "Spring water. Sips left to drink: %s."),
    "printemps_source_pas_chez_soi": ("Cette eau de source se boit chez vous, jusqu'à la dernière gorgée.",
                                      "This spring water is to be drunk at home, down to the last sip."),
    "printemps_feu_source": ("Cette eau de source est claire : buvez-la telle quelle, chez vous.",
                             "This spring water is clear: drink it as it is, at home."),
    # La fièvre des tiques.
    "printemps_piqure": ("Une tique vous a piqué aux jambes dans les hautes herbes : la fièvre monte. Des "
                         "jambières ou un pantalon vous auraient protégé.",
                         "A tick has bitten your legs in the tall grass: a fever is rising. Leggings would have protected you."),
    "printemps_fievre_revient": ("La fièvre des tiques revient.", "The tick fever is back."),
    "printemps_fievre_repit": ("La fièvre des tiques vous laisse un jour de répit.", "The tick fever gives you a day's rest."),
    # Les gelées tardives.
    "printemps_gelee_demain": ("Gelée tardive demain dans la nuit : %s °C sous la normale. Couvrez vos semis.",
                               "Late frost tomorrow night: %s °C below normal. Cover your seedlings."),
    "printemps_gelee_ce_soir": ("Il gèlera tard cette nuit : %s °C sous la normale.", "Late frost tonight: %s °C below normal."),
    "printemps_epi": ("Un épi du nord. À ressemer chez vous : %s.", "An ear from the north. To sow at home: %s."),
    "printemps_epi_d_ici": ("Ce grain n'est pas du nord : il faut l'orge ou le seigle d'un pays froid, loin de chez vous.",
                            "This grain is not from the north: you need barley or rye from a cold land, far from home."),
    "printemps_feu_commence": ("Le feu de veille a pris : la pluie ne l'éteindra pas. Restez à moins de 48 "
                               "blocs jusqu'au lever du soleil.",
                               "The watch fire is lit: rain will not put it out. Stay within 48 blocks until sunrise."),
    "printemps_feu_rompu": ("Le feu de veille s'est éteint, faute de bois ou à cause de l'eau : la nuit ne compte pas.",
                            "The watch fire went out, for want of wood or because of water: this night does not count."),
    "printemps_feu_quitte": ("Vous avez quitté le feu de veille : la nuit ne compte pas.",
                             "You left the watch fire: this night does not count."),
    # Les mises bas difficiles.
    "printemps_mise_bas": ("Le petit n'a pas survécu et la mère est blessée. Il lui faut une étable à %s °C, avec une litière.",
                           "The young did not survive and the mother is hurt. She needs a stable at %s °C, with bedding."),
    "printemps_berger_voisin": ("Ce berger est du pays : cherchez-en un à plus de %s blocs de chez vous.",
                                "This shepherd is a neighbour: look for one more than %s blocks from home."),
    "printemps_baies_d_ici": ("Il faut des baies d'une caverne luxuriante : allez d'abord les y cueillir.",
                              "You need berries from a lush cave: go and pick them there first."),
    "printemps_mere_au_loin": ("Donnez ces baies à vos bêtes, chez vous.", "Give these berries to your animals, at home."),
    "printemps_mere_nourrie": ("Elle mange les baies : la prochaine mise bas sera plus facile.", "She eats the berries: her next birth will be easier."),
    "printemps_jumeaux": ("Deux petits d'un coup !", "Two young at once!"),
    # Les ruches muettes.
    "printemps_sans_abeilles": ("Sans abeilles, ni citrouilles, ni pastèques, ni baies ne se forment.",
                                "Without bees, no pumpkins, melons or berries form."),
    "printemps_sans_pommes": ("Sans abeilles, les arbres n'ont pas de pommes.", "Without bees, the trees bear no apples."),
    "printemps_etat_abeilles": ("%s : aucune abeille n'a visité ses fleurs, aucun fruit ne se formera.",
                                "%s: no bee has visited its flowers, it will bear nothing."),
    "printemps_ruche_en_route": ("Posez cette ruche chez vous : ici, ses abeilles se perdraient.",
                                 "Place this hive at home: its bees would get lost here."),
    "printemps_abeille_prise": ("Une abeille de la cerisaie. Ramenez-la chez vous en laisse.", "A bee from the cherry grove. Lead it home on a leash."),
}


def objets(c):
    """Écrit les objets et rend leurs langues, comme `c.objets_animaux()`, ou un dictionnaire vide."""
    return {}


def onglets(c):
    """[(identifiant du bloc, onglet du mode créatif)]."""
    return []


def textes(c):
    langues = c.textes_de(MESSAGES)
    # La jarre se sème sur une terre labourée : son infobulle le dit.
    langues["fr_fr"][f"infobulle.{NS}.ancient_grain_jar"] = c.insecables(
        "Du grain d'avant la rouille. Clic droit sur de la terre labourée chez vous pour le semer.")
    langues["en_us"][f"infobulle.{NS}.ancient_grain_jar"] = "Grain from before the rust. Right-click tilled soil at home: sow it."
    return langues


def blocs(c):
    pass


def recettes(c):
    pass
