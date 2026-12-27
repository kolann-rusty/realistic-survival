"""Objets, blocs, textes et recettes de la partie « printemps » des cartes. Appelé par `contenu.py`, dont `c` est le module.
Même organisation que `contenu_retour.py`."""

# clé : (français, anglais)
MESSAGES = {}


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
