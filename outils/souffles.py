"""Sons de respiration PROVISOIRES de l'air vicié : synthétisés (bruit filtré et sifflement), en
attendant de vrais bruitages. Écrit `assets/realistic_survival/sounds/air/souffle-*.ogg`.

Usage : python outils/souffles.py [--ffmpeg CHEMIN]
"""

import argparse
import subprocess
import wave
from pathlib import Path

import numpy as np

from musiques import trouver_ffmpeg

TAUX = 44100
SORTIE = Path(__file__).resolve().parent.parent / "assets" / "realistic_survival" / "sounds" / "air"


def bande(bruit, bas, haut):
    spectre = np.fft.rfft(bruit)
    f = np.fft.rfftfreq(len(bruit), 1 / TAUX)
    spectre *= 1 / (1 + (bas / np.maximum(f, 1)) ** 4) / (1 + (f / haut) ** 4)
    x = np.fft.irfft(spectre, len(bruit))
    return x / np.abs(x).max()


def geste(rng, duree, bas, haut, sifflet=0.0, hauteur=900.0):
    """Une inspiration ou une expiration : souffle filtré, et un sifflement qui descend."""
    n = int(duree * TAUX)
    t = np.arange(n) / TAUX
    enveloppe = np.sin(np.pi * t / duree) ** 1.5
    x = bande(rng.standard_normal(n), bas, haut)
    if sifflet:
        f = hauteur * (1 - 0.15 * t / duree) + 12 * np.sin(2 * np.pi * 7 * t)
        phase = 2 * np.pi * np.cumsum(f) / TAUX
        x += sifflet * (np.sin(phase) + 0.4 * np.sin(1.5 * phase)) * (0.7 + 0.3 * bande(rng.standard_normal(n), 2, 30))
    return x * enveloppe


def silence(duree):
    return np.zeros(int(duree * TAUX))


def toux(rng):
    n = int(0.22 * TAUX)
    return bande(rng.standard_normal(n), 250, 2500) * np.exp(-np.arange(n) / TAUX * 18) * 1.6


def sons(rng):
    yield "lourd", [geste(rng, 1.1, 300, 2500), silence(0.15), geste(rng, 1.5, 250, 1800, 0.10)]
    vicie = [geste(rng, 0.9, 400, 3500, 0.12, 1100), silence(0.1), geste(rng, 1.4, 250, 2200, 0.35)]
    yield "vicie", vicie + [silence(0.25)] + vicie
    rale = [geste(rng, 0.7, 500, 4500, 0.30, 1300), silence(0.05), geste(rng, 1.1, 200, 2500, 0.55, 800)]
    yield "asphyxie", rale + [silence(0.1), toux(rng), silence(0.08), toux(rng), silence(0.3)] + rale


def main():
    a = argparse.ArgumentParser(description=__doc__)
    a.add_argument("--ffmpeg")
    ffmpeg = trouver_ffmpeg(a.parse_args().ffmpeg)
    SORTIE.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(2212)
    for nom, morceaux in sons(rng):
        x = np.concatenate(morceaux)
        x = (x / np.abs(x).max() * 0.8 * 32767).astype("<i2")
        brut = SORTIE / f"souffle-{nom}.wav"
        with wave.open(str(brut), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(TAUX)
            w.writeframes(x.tobytes())
        ogg = brut.with_suffix(".ogg")
        subprocess.run([str(ffmpeg), "-y", "-v", "error", "-i", str(brut), "-c:a", "libvorbis", "-q:a", "4", str(ogg)],
                       check=True)
        brut.unlink()
        print(f"{ogg.name} : {len(x) / TAUX:.1f} s, {ogg.stat().st_size // 1024} Kio")


if __name__ == "__main__":
    main()
