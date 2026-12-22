"""Convertit les 26 musiques d'ambiance du mod en OGG Vorbis et met à jour `sounds.json`.

Sources (dossier `communication/son/musiques-ambiance/`, lecture seule) :
- les 26 fichiers MP3 validés par Kolann (16–17/12/2026) ;
- `originaux/`, `ecartees/` et `archives-elevenlabs/` ne sont jamais embarqués.

Sorties (dans le dépôt du mod) :
- `assets/realistic_survival/sounds/music/<morceau>.ogg` (Vorbis qualité 4 (~128 kb/s), `titre.ogg` préservé) ;
- `assets/realistic_survival/sounds.json` : `music.titre` conservé, un événement par situation
  (`music.<situation>`) listant tous ses morceaux (`"stream": true`), et un événement par morceau
  (`music.piste.<identifiant>`) pour permettre la rotation sans répétition et l'observabilité.

Usage :
  python outils/musiques.py                      # utilise imageio_ffmpeg (saute les OGG déjà à jour)
  python outils/musiques.py --forcer             # réencode les 26 morceaux
  python outils/musiques.py --ffmpeg <chemin>    # utilise un exécutable ffmpeg précis
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import re
import subprocess

MOD = pathlib.Path(__file__).resolve().parent.parent
COM_MUSIQUES = MOD.parent.parent / "communication" / "son" / "musiques-ambiance"
SONS = MOD / "assets" / "realistic_survival" / "sounds" / "music"
SOUNDS_JSON = MOD / "assets" / "realistic_survival" / "sounds.json"

QUALITE_VORBIS = "4"
TIMEOUT_CONVERSION_S = 120
TIMEOUT_SONDE_S = 30

# Les 16 situations et leurs 26 morceaux (ordre canonique).
SITUATIONS: list[tuple[str, list[str]]] = [
    ("mort", ["mort-a", "mort-b"]),
    ("hypothermie", ["hypothermie"]),
    ("hyperthermie", ["hyperthermie"]),
    ("combat", ["combat-a", "combat-b"]),
    ("apres_combat", ["apres-combat"]),
    ("blizzard", ["blizzard"]),
    ("grand_froid", ["grand-froid-a", "grand-froid-b"]),
    ("pays_chauds", ["pays-chauds-a", "pays-chauds-b"]),
    (
        "jardinage",
        [
            "jardinage-flow-1-houe-lente",
            "jardinage-flow-2-bourdon",
            "jardinage-flow-3-voix-seule",
            "jardinage-flow-4-equipe",
        ],
    ),
    ("bucheronnage", ["bucheronnage"]),
    ("veillee_au_feu", ["veillee-au-feu"]),
    ("grotte", ["grotte", "grotte-longue-a", "grotte-longue-b"]),
    ("aube", ["aube"]),
    ("crepuscule", ["crepuscule"]),
    ("nuit_dehors", ["nuit-dehors"]),
    ("balade", ["balade-a", "balade-b"]),
]

RE_SLUG = re.compile(r"^[a-z0-9-]+$")
RE_DUREE = re.compile(r"Duration:\s*(\d+):(\d+):(\d+(?:\.\d+)?)")


def analyser_arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Convertit les 26 musiques d'ambiance en OGG Vorbis et met à jour sounds.json."
    )
    parser.add_argument(
        "--ffmpeg",
        default=None,
        help="Chemin d'un exécutable ffmpeg (par défaut : imageio_ffmpeg).",
    )
    parser.add_argument(
        "--forcer",
        action="store_true",
        help="Réencode tous les morceaux même si le fichier OGG est déjà plus récent que le MP3.",
    )
    return parser.parse_args()


def trouver_ffmpeg(chemin_demande: str | None) -> str:
    if chemin_demande:
        p = pathlib.Path(chemin_demande)
        if not p.is_file():
            raise SystemExit(f"Exécutable ffmpeg introuvable : {p}")
        return str(p)
    try:
        import imageio_ffmpeg

        return imageio_ffmpeg.get_ffmpeg_exe()
    except ImportError as exc:
        raise SystemExit(
            "imageio_ffmpeg introuvable : passez --ffmpeg <chemin> ou installez imageio-ffmpeg."
        ) from exc


def mesurer_duree(ffmpeg: str, chemin: pathlib.Path) -> float:
    try:
        res = subprocess.run(
            [ffmpeg, "-nostdin", "-hide_banner", "-i", str(chemin)],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=TIMEOUT_SONDE_S,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise SystemExit(f"Impossible de lire la durée de {chemin.name} : {exc}") from exc
    m = RE_DUREE.search(res.stderr)
    if not m:
        raise SystemExit(f"Durée introuvable dans la sortie ffmpeg pour {chemin.name}.")
    h, mn, s = int(m.group(1)), int(m.group(2)), float(m.group(3))
    return h * 3600.0 + mn * 60.0 + s


def convertir(ffmpeg: str, source: pathlib.Path, cible: pathlib.Path) -> None:
    tmp = cible.with_suffix(".ogg.tmp")
    try:
        res = subprocess.run(
            [
                ffmpeg,
                "-nostdin",
                "-y",
                "-loglevel",
                "error",
                "-i",
                str(source),
                "-map_metadata",
                "-1",
                "-vn",
                "-c:a",
                "libvorbis",
                "-q:a",
                QUALITE_VORBIS,
                "-f",
                "ogg",
                str(tmp),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=TIMEOUT_CONVERSION_S,
            check=False,
        )
        if res.returncode != 0:
            detail = (res.stderr or "").strip() or f"code {res.returncode}"
            raise SystemExit(f"Échec de conversion de {source.name} : {detail}")
        os.replace(tmp, cible)
    except subprocess.TimeoutExpired as exc:
        raise SystemExit(
            f"Conversion de {source.name} interrompue après {TIMEOUT_CONVERSION_S} s."
        ) from exc
    except OSError as exc:
        raise SystemExit(f"Erreur système pendant la conversion de {source.name} : {exc}") from exc
    except BaseException:
        if tmp.exists():
            tmp.unlink()
        raise
    finally:
        if tmp.exists():
            tmp.unlink()


def evenement_piste(slug: str) -> str:
    return "music.piste." + slug.replace("-", "_")


def construire_sounds_json() -> dict[str, dict[str, list[dict[str, object]]]]:
    donnees: dict[str, dict[str, list[dict[str, object]]]] = {
        "music.titre": {
            "sounds": [
                {"name": "realistic_survival:music/titre", "stream": True},
            ]
        }
    }
    for situation, morceaux in SITUATIONS:
        donnees[f"music.{situation}"] = {
            "sounds": [
                {"name": f"realistic_survival:music/{slug}", "stream": True}
                for slug in morceaux
            ]
        }
    for _, morceaux in SITUATIONS:
        for slug in morceaux:
            donnees[evenement_piste(slug)] = {
                "sounds": [
                    {"name": f"realistic_survival:music/{slug}", "stream": True}
                ]
            }
    # La respiration dans un air vicié : des bruitages, hors des musiques.
    for palier in ("lourd", "vicie", "asphyxie"):
        donnees[f"air.souffle_{palier}"] = {"sounds": [{"name": f"realistic_survival:air/souffle-{palier}"}],
                                           "subtitle": "subtitles.realistic_survival.souffle"}
    return donnees


def main() -> None:
    args = analyser_arguments()
    ffmpeg = trouver_ffmpeg(args.ffmpeg)
    if not COM_MUSIQUES.is_dir():
        raise SystemExit(f"Dossier source introuvable : {COM_MUSIQUES}")

    SONS.mkdir(parents=True, exist_ok=True)

    attendus = [slug for _, morceaux in SITUATIONS for slug in morceaux]
    if len(attendus) != 26 or len(set(attendus)) != 26:
        raise SystemExit(f"Liste incohérente : {len(attendus)} morceaux.")
    for slug in attendus:
        if not RE_SLUG.match(slug):
            raise SystemExit(f"Identifiant de morceau invalide : {slug!r}")

    # Validation préalable : toutes les sources existent et aucun fichier ou sous-dossier parasite
    # (originaux/, archives-elevenlabs/, .tmp...) n'est présent dans `sounds/music/`.
    manquants = [slug for slug in attendus if not (COM_MUSIQUES / f"{slug}.mp3").is_file()]
    if manquants:
        raise SystemExit(
            f"Morceau(x) source manquant(s) dans {COM_MUSIQUES} : {', '.join(manquants)}"
        )

    gardes = {f"{slug}.ogg" for slug in attendus} | {"titre.ogg"}
    en_trop = sorted(p.name for p in SONS.iterdir() if p.name not in gardes)
    if en_trop:
        raise SystemExit(f"Entrées inattendues dans {SONS} : {', '.join(en_trop)}")

    total_octets = 0
    convertis = 0
    for i, slug in enumerate(attendus, start=1):
        src = COM_MUSIQUES / f"{slug}.mp3"
        dst = SONS / f"{slug}.ogg"
        a_jour = (
            not args.forcer
            and dst.is_file()
            and dst.stat().st_size > 0
            and dst.stat().st_mtime >= src.stat().st_mtime
        )
        if not a_jour:
            convertir(ffmpeg, src, dst)
            convertis += 1
            etat = "converti"
        else:
            etat = "à jour"
        taille = dst.stat().st_size
        total_octets += taille
        duree = mesurer_duree(ffmpeg, dst)
        print(
            f"  [{i:2d}/{len(attendus)}] {slug:34s} {duree:6.1f} s  {taille / 1024:7.1f} Kio  ({etat})",
            flush=True,
        )

    sounds_data = construire_sounds_json()
    tmp_json = SOUNDS_JSON.with_suffix(".json.tmp")
    try:
        tmp_json.write_text(
            json.dumps(sounds_data, indent=2, ensure_ascii=False) + "\n",
            encoding="utf-8",
        )
        os.replace(tmp_json, SOUNDS_JSON)
    except BaseException:
        if tmp_json.exists():
            tmp_json.unlink()
        raise

    print(
        f"\nOK : {len(attendus)} morceaux ({convertis} converti(s), {total_octets / (1024 * 1024):.2f} Mio), "
        f"{len(sounds_data)} événements écrits dans {SOUNDS_JSON}.",
        flush=True,
    )


if __name__ == "__main__":
    main()
