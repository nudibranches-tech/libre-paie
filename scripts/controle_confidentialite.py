#!/usr/bin/env python3
"""Contrôle de confidentialité : refuse tout motif d'une liste fournie hors du dépôt.

La liste des motifs n'est jamais dans ce dépôt : elle nommerait ce qu'elle protège. Son chemin
vient de `--motifs` ou de la variable `LP_MOTIFS_CONFIDENTIALITE`. Sans liste lisible, le
contrôle ÉCHOUE (code 2) : jamais un passage silencieux.

Format de la liste (UTF-8, une entrée par ligne) :
    # commentaire
    <catégorie><TAB><expression régulière Python>      motif refusé (casse ignorée)
    !<expression régulière Python>                       exception : une correspondance dont la
                                                         ligne correspond aussi à l'exception est admise

Ce qui est lu :
- `--arbre REV` : chaque fichier de l'arbre de REV (chemin et contenu texte) ;
  sans `--arbre`, les fichiers suivis de l'arbre de travail (`git ls-files`) ;
- `--messages PLAGE` : les messages, auteurs et committers des commits de PLAGE
  (arguments de `git rev-list` séparés par des espaces, par exemple `origin/main..HEAD`
  ou `<sha> --not <sha publié par la cible> ...`, comme le fait le hook `pre-push`,
  qui n'exclut que les commits annoncés par `git ls-remote` du dépôt cible).

Codes de sortie : 0 rien trouvé, 1 motif trouvé, 2 liste absente ou dépôt illisible.
"""
from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

ENV_GIT = {"PATH": "/usr/bin:/bin", "GIT_CONFIG_NOSYSTEM": "1", "LC_ALL": "C.UTF-8"}


@dataclass(frozen=True)
class Motif:
    categorie: str
    regex: re.Pattern[str]


@dataclass(frozen=True)
class Trouvaille:
    categorie: str
    ou: str
    ligne: int
    extrait: str


class Erreur(Exception):
    pass


def lire_motifs(chemin: Path) -> tuple[list[Motif], list[re.Pattern[str]]]:
    try:
        texte = chemin.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        raise Erreur(f"liste de motifs illisible : {e}") from None
    motifs: list[Motif] = []
    exceptions: list[re.Pattern[str]] = []
    for n, brut in enumerate(texte.splitlines(), 1):
        ligne = brut.rstrip("\n")
        if not ligne.strip() or ligne.lstrip().startswith("#"):
            continue
        try:
            if ligne.startswith("!"):
                exceptions.append(re.compile(ligne[1:], re.IGNORECASE))
                continue
            categorie, tab, expr = ligne.partition("\t")
            if not tab or not expr:
                raise Erreur(f"ligne {n} de la liste : `catégorie<TAB>expression` attendu")
            motifs.append(Motif(categorie.strip(), re.compile(expr, re.IGNORECASE)))
        except re.error as e:
            raise Erreur(f"ligne {n} de la liste : expression invalide ({e})") from None
    if not motifs:
        raise Erreur("liste de motifs vide : refus")
    return motifs, exceptions


def git(racine: Path, *args: str) -> bytes:
    r = subprocess.run(["git", "-C", str(racine), *args], capture_output=True, timeout=300, check=False,
                       env={**ENV_GIT, "HOME": os.environ.get("HOME", "/nonexistent")})
    if r.returncode != 0:
        raise Erreur(f"git {' '.join(args[:2])} a échoué : {r.stderr.decode('utf-8', 'replace').strip()[:200]}")
    return r.stdout


def fichiers(racine: Path, arbre: str | None) -> list[tuple[str, bytes]]:
    if arbre is None:
        noms = [n for n in git(racine, "ls-files", "-z").decode("utf-8").split("\0") if n]
        res = []
        for n in noms:
            p = racine / n
            if p.is_file() and not p.is_symlink():
                res.append((n, p.read_bytes()))
            else:
                res.append((n, b""))
        return res
    res = []
    for entree in git(racine, "ls-tree", "-r", "-z", arbre).decode("utf-8").split("\0"):
        if not entree:
            continue
        meta, _, nom = entree.partition("\t")
        mode, typ, sha = meta.split()
        res.append((nom, git(racine, "cat-file", "blob", sha) if typ == "blob" else b""))
    return res


def messages(racine: Path, plage: str) -> list[tuple[str, str]]:
    brut = git(racine, "log", "--format=%H%x00%an <%ae>%n%cn <%ce>%n%B%x01", *plage.split(), "--").decode("utf-8", "replace")
    res = []
    for bloc in brut.split("\x01"):
        bloc = bloc.strip("\n")
        if bloc:
            sha, _, texte = bloc.partition("\0")
            res.append((sha[:12], texte))
    return res


def chercher(ou: str, texte: str, motifs: list[Motif], exceptions: list[re.Pattern[str]]) -> list[Trouvaille]:
    res = []
    for n, ligne in enumerate(texte.splitlines(), 1):
        for m in motifs:
            for c in m.regex.finditer(ligne):
                if any(e.search(ligne) for e in exceptions):
                    continue
                debut = max(0, c.start() - 60)
                res.append(Trouvaille(m.categorie, ou, n, ligne[debut:c.end() + 60].strip()))
                break
    return res


def analyser(racine: Path, motifs, exceptions, arbre: str | None, plage: str | None) -> list[Trouvaille]:
    res: list[Trouvaille] = []
    for nom, contenu in fichiers(racine, arbre):
        res += chercher(nom, nom, motifs, exceptions)
        if b"\0" in contenu[:8192]:
            continue
        res += chercher(nom, contenu.decode("utf-8", "replace"), motifs, exceptions)
    if plage:
        for sha, texte in messages(racine, plage):
            res += chercher(f"commit {sha}", texte, motifs, exceptions)
    return res


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--motifs", type=Path, default=None)
    p.add_argument("--racine", type=Path, default=Path("."))
    p.add_argument("--arbre", default=None)
    p.add_argument("--messages", default=None)
    p.add_argument("--markdown", action="store_true", help="sortie en tableau Markdown, par catégorie")
    a = p.parse_args(argv)
    chemin = a.motifs or (Path(os.environ["LP_MOTIFS_CONFIDENTIALITE"]) if os.environ.get("LP_MOTIFS_CONFIDENTIALITE") else None)
    if chemin is None:
        print("confidentialité : aucune liste de motifs (--motifs ou LP_MOTIFS_CONFIDENTIALITE) : refus", file=sys.stderr)
        return 2
    try:
        motifs, exceptions = lire_motifs(chemin)
        res = analyser(a.racine, motifs, exceptions, a.arbre, a.messages)
    except Erreur as e:
        print(f"confidentialité : {e}", file=sys.stderr)
        return 2
    if a.markdown:
        cats: dict[str, list[Trouvaille]] = {}
        for t in res:
            cats.setdefault(t.categorie, []).append(t)
        print("| Catégorie | Nombre |\n|---|---|")
        for c, ts in sorted(cats.items()):
            print(f"| {c} | {len(ts)} |")
        for c, ts in sorted(cats.items()):
            print(f"\n### {c} ({len(ts)})\n\n| Où | Ligne | Extrait |\n|---|---|---|")
            for t in ts:
                ext = t.extrait.replace("|", "\\|").replace("`", "'")
                print(f"| `{t.ou}` | {t.ligne} | {ext} |")
    else:
        for t in res:
            print(f"{t.ou}:{t.ligne}: [{t.categorie}] {t.extrait}")
    if res:
        print(f"confidentialité : {len(res)} correspondance(s) : refus", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
