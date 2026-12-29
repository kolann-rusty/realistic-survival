"""Objets, blocs, textes et recettes de la partie « hiver » des cartes. Appelé par `contenu.py`, dont `c` est le module.
Même organisation que `contenu_retour.py`."""

# clé : (français, anglais)
MESSAGES = {
    # La grippe.
    "hiver_grippe_froid": ("Vous avez pris froid : la grippe couve. Demain, la fièvre.",
                           "You have caught a chill: the flu is brewing. Fever tomorrow."),
    "hiver_grippe_chambre": ("Réveil transi, après une nuit sous 8 °C : la grippe couve. Demain, la fièvre.",
                             "You wake chilled after a night below 8 °C: the flu is brewing. Fever tomorrow."),
    "hiver_grippe_contact": ("Un malade vous a passé la grippe : elle couve. Demain, la fièvre.",
                             "Someone sick gave you the flu: it is brewing. Fever tomorrow."),
    "hiver_grippe_fievre": ("La fièvre monte : faiblesse et soif. Une tisane et une nuit au chaud (16 °C) la raccourcissent d'un jour.",
                            "Fever rises: weakness and thirst. Herbal tea and a warm night (16 °C) shorten it by a day."),
    "hiver_grippe_guerie": ("La fièvre est tombée.", "The fever has broken."),
    "hiver_grippe_tisane": ("La tisane fait du bien. Avec une nuit au chaud, un jour de fièvre en moins.",
                            "The tea does you good. With a warm night, one day of fever less."),
    "hiver_grippe_nuit": ("Vous avez dormi au chaud, mais la fièvre vous a fatigué.", "You slept in the warmth, but the fever wore you out."),
    "hiver_nuit_bleue": ("Nuit bleue réussie : %s °C au réveil.", "You held through the blue night: %s °C on waking."),
    "hiver_nuit_bleue_sac": ("Nuit bleue manquée : il faut dormir dans un sac de couchage.",
                             "Blue night missed: you must sleep in a sleeping bag."),
    "hiver_nuit_bleue_feu": ("Nuit bleue manquée : un feu brûlait à moins de 8 blocs.",
                             "Blue night missed: a fire was burning within 8 blocks."),
    "hiver_nuit_bleue_ecourtee": ("Nuit bleue manquée : il faut dormir toute la nuit.", "Blue night missed: you must sleep the whole night."),
    "hiver_nuit_bleue_corps": ("Nuit bleue manquée : %s °C au réveil, il en faut 36. Arrivez sec et réchauffé, doublez le sac.",
                               "Blue night missed: %s °C on waking, you need 36. Arrive dry and warm, line the bag."),
    # Les engelures.
    "hiver_engelure": ("Engelure : un cœur de moins. Une nuit dans une chambre à 16 °C vous le rend.",
                       "Frostbite: one heart less. A night in a 16 °C bedroom gives it back."),
    "hiver_engelure_rendue": ("La nuit au chaud a guéri une engelure : un cœur de plus.", "The warm night healed one frostbite: one heart back."),
    "hiver_engelures_finies": ("Vos engelures sont guéries.", "Your frostbite has healed."),
    "hiver_peche_sans_glace": ("Pour la pêche sur glace, lancez votre ligne dans un trou dans la glace.", "For ice fishing, cast into a hole in the ice."),
    # Le scorbut.
    "hiver_scorbut_bientot": ("Trois jours sans légume ni fruit : le scorbut se déclare dans deux jours.",
                              "Three days without vegetables or fruit: scurvy sets in two days from now."),
    "hiver_scorbut": ("Scorbut : la vie remonte mal, manger donne moins de force. Il vous faut %s repas de légumes, de fruits ou de conserves.",
                      "Scurvy: health returns slowly, food gives less strength. You need %s meals of vegetables, fruit or preserves."),
    "hiver_scorbut_repas": ("Contre le scorbut : repas %s sur %s", "Against scurvy: meal %s of %s"),
    "hiver_scorbut_gueri": ("Vous êtes guéri du scorbut.", "You are cured of scurvy."),
    "hiver_baies_cueillies": ("Baies de taïga à manger : %s", "Taiga berries to eat: %s"),
    "hiver_baies_assez": ("Assez de baies pour ce repas : attendez cinq minutes.", "Enough berries for this meal: wait five minutes."),
    # La neige aveugle.
    "hiver_neige_eblouit": ("La neige vous éblouit : couvrez-vous la tête ou cherchez l'ombre.",
                            "The snow is dazzling you: cover your head or find some shade."),
    "hiver_neige_aveugle": ("Vous n'y voyez plus : trop longtemps tête nue sur la neige. Cela dure une minute.",
                            "You can no longer see: too long bareheaded on the snow. It lasts a minute."),
    # La toux des étables.
    "hiver_cause_toux": ("toux", "cough"),
    "hiver_toux_air": ("Une bête tousse (%s) : l'air de l'étable est à %s %%. Aérez, elle en contamine une par jour.",
                       "An animal is coughing (%s): the stable's air is at %s%%. Air it out, it infects one more each day."),
    "hiver_toux_nombre": ("Une bête tousse (%s) : elles sont %s dans la même pièce. Séparez-les, elle en contamine une par jour.",
                          "An animal is coughing (%s): there are %s in the same room. Split them up, it infects one more each day."),
    "hiver_toux_contagion": ("La toux gagne aussi %s. Isolez les malades.", "The cough also spreads to %s. Isolate the sick."),
    "hiver_feu_eteint": ("Le feu est éteint : allumez-le d'abord.", "The fire is out: light it first."),
    "hiver_pas_une_etable": ("Aucune bête à moins de 8 blocs : la fumée doit soigner l'étable.",
                             "No livestock within 8 blocks: the smoke must treat the stable."),
    "hiver_brule_soufre": ("Le soufre brûle : %s sur %s", "The sulfur burns: %s of %s"),
    "hiver_brule_poudre": ("La poudre brûle : %s sur %s", "The powder burns: %s of %s"),
    "hiver_brule_coeur": ("Le cœur pâle brûle : %s sur %s", "The pale heart burns: %s of %s"),
    # Les loups affamés.
    "hiver_loups_chien": ("Votre chien gronde : une meute approche, %s.", "Your dog growls: a pack is coming, to the %s."),
    "hiver_loups_garde": ("Cette nuit, votre chien a tenu une meute à distance.", "Last night, your dog kept a pack at bay."),
    "hiver_loups_repousses": ("La meute est repoussée.", "The pack has been driven off."),
    "hiver_loups_dehors": ("Les loups ont pris une bête (%s) : elle dormait dehors.", "The wolves took an animal (%s): it was sleeping outside."),
    "hiver_loups_noir": ("Les loups ont pris une bête (%s) : il faisait noir dans l'étable.", "The wolves took an animal (%s): the stable was dark."),
    "hiver_louve_nom": ("La louve grise", "The grey she-wolf"),
    "hiver_louve_traces": ("Des traces fraîches : la louve grise est %s. Un os l'apprivoise, ou une lame l'arrête.",
                           "Fresh tracks: the grey she-wolf is to the %s. A bone will tame her, or a blade will stop her."),
    "hiver_louve_piste": ("La louve grise : %s", "The grey she-wolf: to the %s"),
    "hiver_offrande_peu": ("Viandes au sol : %s sur %s", "Meat on the ground: %s of %s"),
    "hiver_offrande": ("La meute viendra manger ici. Nuit %s sur %s, sans en manquer une.", "The pack will feed here. Night %s of %s, without missing one."),
    # La disette.
    "hiver_disette_vivres": ("La disette : ce village n'a plus de vivres à vendre.", "The Lean Season: this village has no food left to sell."),
    "hiver_disette_peche": ("Le poisson manque : rien au bout de la ligne.", "Fish are scarce: nothing on the line."),
    "hiver_convoi_sans_bete": ("Pour le convoi, venez avec une mule, un âne ou un lama apprivoisé.",
                               "For the convoy, come with a tamed mule, donkey or llama."),
    "hiver_convoi_echange": ("Convoi : échange %s sur %s", "Convoy: %s trades of %s"),
    "hiver_convoi_charge": ("Le convoi est chargé : rentrez avec votre bête de bât.", "The convoy is loaded: go home with your pack animal."),
    "hiver_bete_de_loin": ("Bête prise à %s blocs de chez vous : ramenez-la vivante.", "Animal taken %s blocks from home: bring it back alive."),
    # Le grand hiver.
    "hiver_gel_recule": ("Le grand froid recule : l'air se radoucit en deux jours.", "The great cold recedes: the air will soften within two days."),
    "hiver_bucher_petit": ("Un bûcher demande plus de bois : %s sur %s bûches accolées (posées par vous).",
                           "A bonfire needs more wood: %s logs placed by you and touching each other, of %s."),
    "hiver_bucher_dresse": ("Le bûcher est dressé (%s bûches). Il tiendra jusqu'à l'aube, sous la pluie comme sous la neige : restez à moins "
                            "de 128 blocs. L'eau, ou des bûches retirées, l'éteindraient.",
                            "The bonfire is built (%s logs). It will hold until dawn, through rain and snow: stay within 128 blocks. "
                            "Water, or logs taken away, would put it out."),
    "hiver_bucher_nuit": ("La nuit tombe : le bûcher brûle jusqu'à l'aube. Vous pouvez dormir à côté.",
                          "Night falls: the bonfire burns until dawn. You may sleep beside it."),
    "hiver_bucher_noye": ("L'eau a éteint le bûcher. Retirez-la, puis rallumez-le : il doit brûler du soir à l'aube.",
                          "Water has put the bonfire out. Remove it, then light it again: it must burn from dusk to dawn."),
    "hiver_bucher_court": ("C'est l'aube, et le bûcher n'a pas brûlé toute la nuit auprès de vous : allumé trop tard, ou laissé seul. Il brûle "
                           "encore : restez ce soir à moins de 128 blocs.",
                           "It is dawn, and the bonfire did not burn all night with you beside it: lit too late, or left alone. It is still "
                           "burning: stay within 128 blocks tonight."),
    "hiver_bucher_defait": ("Le bûcher est défait, il s'éteint : %s sur %s bûches. Complétez-le, puis rallumez-le.",
                            "The bonfire has come apart and goes out: %s logs of %s. Complete it, then light it again."),
    "hiver_bucher_brule": ("Le bûcher a brûlé toute la nuit.", "The bonfire burned all night."),
    "hiver_braise_conseil": ("Le grand hiver craint le feu d'ici : utilisez un pot de fleurs vide sur du "
                             "magma ou du feu pour prendre une braise.",
                             "The great winter fears the fire of this place: use an empty flower pot on magma or fire to take an ember."),
    "hiver_braise_prise": ("Une braise dans le pot : dix minutes pour allumer votre cheminée ou votre poêle.",
                           "An ember in the pot: ten minutes to light your fireplace or stove with it."),
    "hiver_braise_reste": ("Braise : %s min", "Ember: %s min"),
    "hiver_braise_eteinte": ("La braise est éteinte.", "The ember has gone out."),
    "hiver_braise_foyer": ("La braise va dans une cheminée ou un poêle.", "The ember goes in a fireplace or a stove."),
    "hiver_braise_sans_bois": ("Le foyer est vide : mettez-y du bois, puis la braise.", "The hearth is empty: add wood, then the ember."),
    # Le colporteur.
    "hiver_colporteur": ("Le colporteur est là, %s : vivres et fourrures. Il repart ce soir.",
                         "The peddler is here, to the %s: food and furs. He leaves this evening."),
    "hiver_colporteur_double": ("Le colporteur est là, %s : vivres, fourrures, et il reprend les reliques. Il repart ce soir.",
                                "The peddler is here, to the %s: food, furs, and he buys back relics. He leaves this evening."),
}


def objets(c):
    """Écrit les objets et rend leurs langues, comme `c.objets_animaux()`, ou un dictionnaire vide."""
    return {}


def onglets(c):
    """[(identifiant du bloc, onglet du mode créatif)]."""
    return []


def textes(c):
    return c.textes_de(MESSAGES)


def blocs(c):
    pass


def recettes(c):
    pass
