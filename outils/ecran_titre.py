"""Écrit les images et la musique de l'écran titre du mod, à partir du prototype validé.

Sources (dossier `communication`, lecture seule) :
- `reseaux/sources/cle-16x9.jpg` : le fond, coupé en tuiles ;
- `logo/logo-empile-couleur.png` : le logo ;
- `ecran-titre/polices/` : Archivo Black (libellés du menu) et Rubik (aides et version) ;
- `son/ecran-titre-acoustique.mp3` : la musique, convertie en OGG Vorbis (le jeu ne lit pas le MP3).

Les libellés sont tirés en images, blancs avec une ombre : le jeu n'a pas les polices de la charte, et le code les
teinte (parchemin, ou blanc pour l'entrée choisie). Le code lit leur taille dans `TAILLES` de `src/jeu/ecran_titre.rs` :
relancer ce script, puis recopier les tailles qu'il affiche si un texte change.

Usage :  python outils/ecran_titre.py <chemin de ffmpeg.exe>
"""
import pathlib

import numpy as np
import subprocess
import sys

from PIL import Image, ImageDraw, ImageFilter, ImageFont

MOD = pathlib.Path(__file__).resolve().parent.parent
COM = MOD.parent.parent / "communication"
POLICES = COM / "ecran-titre" / "polices"
GUI = MOD / "assets" / "realistic_survival" / "textures" / "gui" / "titre"
SONS = MOD / "assets" / "realistic_survival" / "sounds" / "music"

# Le texte de chaque image : (fichier, police, taille en px, texte).
TEXTES = [
    ("solo", "ArchivoBlack-Regular.ttf", 96, "SOLO"),
    ("multijoueur", "ArchivoBlack-Regular.ttf", 96, "MULTIJOUEUR"),
    ("mods", "ArchivoBlack-Regular.ttf", 96, "MODS"),
    ("options", "ArchivoBlack-Regular.ttf", 96, "OPTIONS"),
    ("quitter", "ArchivoBlack-Regular.ttf", 64, "QUITTER"),
    ("aide_solo", "Rubik-Regular.ttf", 40, "Créer un monde ou reprendre une partie"),
    ("aide_multijoueur", "Rubik-Regular.ttf", 40, "Rejoindre un serveur ou inviter des amis"),
    ("aide_mods", "Rubik-Regular.ttf", 40, "Voir et régler les mods installés"),
    ("aide_options", "Rubik-Regular.ttf", 40, "Image, son, commandes, langue"),
    ("aide_quitter", "Rubik-Regular.ttf", 40, "Fermer le jeu"),
    ("version", "Rubik-Bold.ttf", 36, "Realistic Survival 0.1.0  ·  pour Horizon"),
    # Version anglaise (F-B1 : MODS et OPTIONS sont communs aux deux langues).
    ("solo_en", "ArchivoBlack-Regular.ttf", 96, "SINGLEPLAYER"),
    ("multijoueur_en", "ArchivoBlack-Regular.ttf", 96, "MULTIPLAYER"),
    ("quitter_en", "ArchivoBlack-Regular.ttf", 64, "QUIT"),
    ("aide_solo_en", "Rubik-Regular.ttf", 40, "Create a world or resume a game"),
    ("aide_multijoueur_en", "Rubik-Regular.ttf", 40, "Join a server or invite friends"),
    ("aide_mods_en", "Rubik-Regular.ttf", 40, "Browse and configure installed mods"),
    ("aide_options_en", "Rubik-Regular.ttf", 40, "Video, sound, controls, language"),
    ("aide_quitter_en", "Rubik-Regular.ttf", 40, "Close the game"),
    ("version_en", "Rubik-Bold.ttf", 36, "Realistic Survival 0.1.0  ·  for Horizon"),
]


def texte(nom, police, taille, chaine):
    f = ImageFont.truetype(str(POLICES / police), taille)
    g, h, d, b = f.getbbox(chaine)
    marge = max(4, taille // 10)
    w, hh = d - g + 2 * marge, b - h + 2 * marge
    ombre = Image.new("L", (w, hh), 0)
    ImageDraw.Draw(ombre).text((marge - g + 2, marge - h + 3), chaine, font=f, fill=200)
    ombre = ombre.filter(ImageFilter.GaussianBlur(taille / 24))
    img = Image.new("RGBA", (w, hh), (28, 38, 48, 0))
    img.putalpha(ombre)
    ImageDraw.Draw(img).text((marge - g, marge - h), chaine, font=f, fill=(255, 255, 255, 255))
    img.save(GUI / f"{nom}.png")
    return w, hh


# --------------------------------------------------------------------------------------------- animations
# Toutes les coordonnées sont en pixels du fond de 1920 × 1080. Le code les recopie dans `src/jeu/ecran_titre.rs`
# (constantes LUEUR, FLAMME, EAU, HERBES) : les changer ici, c'est les changer là.
FEU = (1665, 722)                       # le cœur du feu
LUEUR = (1230, 300, 230, 195, 3, 4)     # x, y, largeur et hauteur d'une tuile, colonnes, rangées
FLAMME = (1620, 630, 100, 160)          # x, y, largeur, hauteur
EAU = (600, 540, 500, 360)              # la rivière ; ses reflets sont tirés à mi-résolution
EAU_IMAGES = 8
HERBES = [(1085, 890, 85, 70), (1785, 695, 60, 50), (1110, 950, 55, 40)]   # x, y, largeur, hauteur de chaque touffe
# Le tracé de la rivière dans le cadre EAU : points et demi-largeurs.
RIVIERE = [(185, 28, 5), (160, 38, 6), (110, 60, 8), (85, 78, 9), (110, 90, 10), (190, 96, 11), (262, 112, 12),
           (275, 130, 12), (240, 150, 13), (150, 166, 14), (70, 182, 15), (36, 210, 16), (60, 226, 17), (150, 242, 18),
           (250, 262, 19), (330, 288, 20), (392, 318, 21), (425, 346, 22), (445, 360, 22)]


def _sauve_lumiere(a, nom, force=1.0):
    """Une lumière (image à ajouter) rendue en image transparente : le jeu ne montre rien en mode additif.
    L'opacité suit la clarté, la couleur est celle de la lumière à pleine force : posée par-dessus le fond,
    elle l'éclaire presque comme l'ajout, et l'écran titre règle son intensité par l'opacité."""
    a = np.clip(np.asarray(a, float) * force, 0, None)
    haut = a.max(axis=-1)
    alpha = np.clip(haut / 255.0, 0, 1)
    couleur = a / np.maximum(haut, 1e-3)[..., None] * 255.0
    _sauve(couleur, nom, alpha)


def _sauve(a, nom, alpha=None):
    a = np.clip(a, 0, 255).astype("uint8")
    if alpha is not None:
        a = np.dstack([a, np.clip(alpha * 255, 0, 255).astype("uint8")])
    Image.fromarray(a).save(GUI / f"{nom}.png", optimize=True)


def _bruit_periodique(w, h, cellule, graine):
    """Bruit lisse qui se raccorde à droite comme à gauche (pour que les reflets bouclent)."""
    rng = np.random.default_rng(graine)
    gw, gh = w // cellule, h // cellule + 2
    g = rng.random((gh, gw))
    ys, xs = np.mgrid[0:h, 0:w] / cellule
    x0, y0 = np.floor(xs).astype(int), np.floor(ys).astype(int)
    fx, fy = xs - x0, ys - y0
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    x1 = (x0 + 1) % gw
    x0 %= gw
    a, b = g[y0, x0], g[y0, x1]
    c, d = g[y0 + 1, x0], g[y0 + 1, x1]
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def animations(fond):
    """Les images que l'écran titre anime par-dessus le fond, lumières rendues transparentes (le jeu ignore le mode additif)."""
    for vieux in list(GUI.glob("lueur_*.png")) + list(GUI.glob("eau_*.png")) + list(GUI.glob("herbe*.png")):
        vieux.unlink()
    im = np.asarray(fond).astype(float)
    chaud = np.array([1.0, 0.55, 0.22])

    # La lueur du feu : la couleur propre de chaque surface (personnage, pierres), éclairée en orangé et d'autant
    # plus qu'elle est près du feu. Ajoutée à l'écran avec une intensité qui vacille, elle fait danser la lumière
    # du feu sur le manteau et sur la roche.
    x, y, tw, th, nc, nr = LUEUR
    ys, xs = np.mgrid[y:y + th * nr, x:x + tw * nc]
    d = np.hypot(xs - FEU[0], (ys - FEU[1]) * 1.25)
    attenuation = np.exp(-(d / 320.0) ** 2) * 0.95
    lueur = im[y:y + th * nr, x:x + tw * nc] * chaud * attenuation[..., None]
    for r in range(nr):
        for c in range(nc):
            _sauve_lumiere(lueur[r * th:(r + 1) * th, c * tw:(c + 1) * tw], f"lueur_{c}_{r}", 1.6)

    # Les flammes : seulement ce qui brûle (rouge vif, peu de bleu). Le code les étire et les fait trembler.
    x, y, w, h = FLAMME
    f = im[y:y + h, x:x + w]
    masque = np.clip((f[..., 0] - f[..., 2] - 90) / 60, 0, 1) * np.clip((f[..., 0] - 170) / 50, 0, 1)
    _sauve_lumiere(f * masque[..., None], "flamme")

    # Les reflets de la rivière : des éclats qui glissent dans le sens du courant, en EAU_IMAGES images qui bouclent.
    x, y, w, h = EAU
    lit = Image.new("L", (w, h), 0)
    dessin = ImageDraw.Draw(lit)
    for (ax, ay, aw), (bx, by, bw) in zip(RIVIERE, RIVIERE[1:]):
        dessin.line([(ax, ay), (bx, by)], fill=255, width=aw + bw)
        dessin.ellipse([ax - aw, ay - aw, ax + aw, ay + aw], fill=255)
    lit = np.asarray(lit.filter(ImageFilter.GaussianBlur(2))) / 255.0
    e = im[y:y + h, x:x + w]
    clair = np.clip((e.mean(2) - 130) / 40, 0, 1) * np.clip((e[..., 2] / np.maximum(e[..., 0], 1) - 0.72) / 0.12, 0, 1)
    eau = lit * clair
    eau = np.asarray(Image.fromarray((eau * 255).astype("uint8")).resize((w // 2, h // 2), Image.LANCZOS)) / 255.0
    hw, hh = w // 2, h // 2
    n1 = _bruit_periodique(hw, hh, 5, 1)
    n2 = _bruit_periodique(hw, hh, 10, 2)
    blanc = np.array([255.0, 238.0, 205.0])
    for i in range(EAU_IMAGES):
        # Les petits éclats font un tour complet de l'image en EAU_IMAGES pas ; la houle lente reste en place.
        b = np.roll(n1, round(i * hw / EAU_IMAGES), axis=1) * 0.6 + n2 * 0.4
        eclats = np.clip((b - 0.56) / 0.14, 0, 1) ** 2
        _sauve_lumiere(blanc * (eclats * eau * 0.55)[..., None], f"eau_{i}", 1.6)

    # Les touffes d'herbe : la touffe seule (détourée), et le fond sous elle sans la touffe, pour qu'elle puisse
    # ployer sans laisser son double en place.
    for i, (x, y, w, h) in enumerate(HERBES):
        g = im[y:y + h, x:x + w]
        m = np.clip((g[..., 1] - g[..., 2] - 35) / 25, 0, 1) * (g[..., 1] > 0.72 * g[..., 0])
        m = np.asarray(Image.fromarray((m * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(0.6))) / 255.0
        _sauve(g, f"herbe_{i}", np.clip(m * 1.6, 0, 1) ** 0.7)
        # Le fond sans la touffe : bouché par le remplissage selon le contenu de PhotoCraft (sources/herbe_bouche_*.png,
        # le cadre de la touffe avec 40 px de marge autour ; refaire avec PhotoCraft si une touffe change).
        bouche = np.asarray(Image.open(MOD / "outils" / "sources" / f"herbe_bouche_{i}.png").convert("RGB")).astype(float)
        bouche = bouche[40:40 + h, 40:40 + w]
        # Bords fondus : la pièce se pose sur le fond sans couture.
        bord = np.minimum.reduce([np.arange(w)[None, :].repeat(h, 0), np.arange(w)[::-1][None, :].repeat(h, 0),
                                  np.arange(h)[:, None].repeat(w, 1), np.arange(h)[::-1][:, None].repeat(w, 1)])
        _sauve(bouche, f"herbe_fond_{i}", np.clip(bord / 6.0, 0, 1))
    print("animations écrites")


def main():
    GUI.mkdir(parents=True, exist_ok=True)
    SONS.mkdir(parents=True, exist_ok=True)

    if "--textes" in sys.argv[1:]:
        for nom, police, taille, chaine in TEXTES:
            w, h = texte(nom, police, taille, chaine)
            print(f'("{nom}", {w}.0, {h}.0),')
        return

    # Le fond en 8 × 5 tuiles de 240 × 216 : un atlas d'interface n'est pas fait pour une image de 1920 × 1080.
    for vieux in GUI.glob("fond*.png"):
        vieux.unlink()
    fond = Image.open(COM / "reseaux" / "sources" / "cle-16x9.jpg").convert("RGB").resize((1920, 1080), Image.LANCZOS)
    for r in range(5):
        for c in range(8):
            fond.crop((c * 240, r * 216, (c + 1) * 240, (r + 1) * 216)).save(GUI / f"fond_{c}_{r}.png", optimize=True)

    logo = Image.open(COM / "logo" / "logo-empile-couleur.png").convert("RGBA")
    logo = logo.resize((960, round(960 * logo.height / logo.width)), Image.LANCZOS)
    logo.save(GUI / "logo.png", optimize=True)
    print(f"logo {logo.width}x{logo.height}")

    for nom, police, taille, chaine in TEXTES:
        w, h = texte(nom, police, taille, chaine)
        print(f'("{nom}", {w}.0, {h}.0),')

    animations(fond)

    if len(sys.argv) > 1:
        subprocess.run([sys.argv[1], "-y", "-loglevel", "error", "-i", str(COM / "son" / "ecran-titre-acoustique.mp3"),
                        "-c:a", "libvorbis", "-q:a", "4", str(SONS / "titre.ogg")], check=True)
        print("musique", (SONS / "titre.ogg").stat().st_size, "octets")


if __name__ == "__main__":
    main()
