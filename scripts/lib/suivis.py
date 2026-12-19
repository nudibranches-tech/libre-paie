"""Fichiers suivis par git : la seule source de vérité des contrôles qui parcourent le dépôt.

Jamais de parcours du disque (`os.walk`, `glob`) : un fichier non suivi n'est pas dans la PR. La liste vient de
`git ls-files --cached`, ou, dans le bac à sable de la CI interne (où le gitfile du worktree ne pointe vers rien),
du fichier de noms séparés par NUL que `internal-ci.sh` écrit côté hôte avec `git ls-tree -r -z <sha>`
et monte en lecture seule (variable `CI_FICHIERS_SUIVIS`). Sans l'un ni l'autre : échec, jamais un passage silencieux.
"""
from __future__ import annotations

import os
import subprocess
import unicodedata
from pathlib import Path

# Répertoires de sortie de clerk : rien de ce qui est suivi par git ne doit s'y trouver.
REPERTOIRES_BUILD = frozenset({"_build", "_target", "_targets"})


class DepotIllisible(Exception):
    pass


def entrees(racine: Path, env: dict[str, str] | None = None) -> list[tuple[str, str]]:
    """(mode, chemin posix) de chaque entrée suivie, triées. Lève DepotIllisible.
    Format de la liste de la CI : sortie de `git ls-tree -r -z <sha>` ; sinon `git ls-files -s -z` ;
    dans les deux cas `<mode> <...>\t<chemin>` séparé par NUL."""
    env = os.environ if env is None else env
    liste = env.get("CI_FICHIERS_SUIVIS")
    try:
        if liste:
            brut = Path(liste).read_bytes().decode("utf-8")
        else:
            r = subprocess.run(["git", "-C", str(racine), "ls-files", "-s", "-z"], capture_output=True, timeout=60,
                               check=False, env={"PATH": "/usr/bin:/bin", "GIT_CONFIG_NOSYSTEM": "1",
                                                 "GIT_CONFIG_GLOBAL": "/dev/null", "HOME": "/nonexistent"})
            if r.returncode != 0:
                raise DepotIllisible(f"git ls-files a échoué (code {r.returncode}) : {r.stderr.decode('utf-8', 'replace').strip()[:200]}")
            brut = r.stdout.decode("utf-8")
    except (OSError, subprocess.TimeoutExpired, UnicodeDecodeError) as e:
        raise DepotIllisible(f"liste des fichiers suivis illisible ({e})") from None
    res = set()
    for ligne in brut.split("\0"):
        if not ligne:
            continue
        meta, tab, chemin = ligne.partition("\t")
        if not tab or not meta.split():
            raise DepotIllisible(f"ligne de la liste des fichiers suivis illisible : {ligne[:80]!r}")
        res.add((meta.split()[0], chemin))
    return sorted(res, key=lambda e: e[1])


def fichiers_suivis(racine: Path, env: dict[str, str] | None = None) -> list[str]:
    """Chemins des fichiers ordinaires suivis (ni lien symbolique ni sous-module), présents sur le disque."""
    return [n for mode, n in entrees(racine, env) if mode in ("100644", "100755") and (racine / n).is_file()]


def liens_symboliques(racine: Path, env: dict[str, str] | None = None) -> list[str]:
    """Liens symboliques suivis (mode 120000), dans tout le dépôt."""
    return [n for mode, n in entrees(racine, env) if mode == "120000"]


def collisions_de_casse(noms: list[str]) -> list[tuple[str, str]]:
    """Paires de chemins (fichiers ou répertoires parents) qui ne diffèrent que par la casse ou la normalisation Unicode."""
    vus: dict[str, str] = {}
    out: list[tuple[str, str]] = []
    prefixes = set()
    for n in noms:
        parts = n.split("/")
        prefixes.update("/".join(parts[:i]) for i in range(1, len(parts) + 1))
    for p in sorted(prefixes):
        cle = unicodedata.normalize("NFC", p).casefold()
        if cle in vus and vus[cle] != p:
            out.append((vus[cle], p))
        else:
            vus.setdefault(cle, p)
    return out


def sous_repertoire_de_build(noms: list[str]) -> list[str]:
    """Fichiers suivis placés sous un répertoire `_build`, `_target` ou `_targets`, à n'importe quelle profondeur."""
    return [n for n in noms if REPERTOIRES_BUILD & set(n.split("/")[:-1])]
