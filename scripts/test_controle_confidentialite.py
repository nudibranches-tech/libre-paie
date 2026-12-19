#!/usr/bin/env python3
"""Tests du contrôle de confidentialité, sur un dépôt git jetable et une liste de motifs fictive."""
from __future__ import annotations

import subprocess
import sys
import tempfile
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "controle_confidentialite.py"
ENV = {"PATH": "/usr/bin:/bin", "HOME": "/nonexistent", "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
       "GIT_AUTHOR_NAME": "essai", "GIT_AUTHOR_EMAIL": "essai@example.invalid",
       "GIT_COMMITTER_NAME": "essai", "GIT_COMMITTER_EMAIL": "essai@example.invalid"}


def git(d: Path, *a: str) -> None:
    subprocess.run(["git", "-C", str(d), *a], check=True, capture_output=True, env=ENV)


def lancer(d: Path, *a: str, env: dict[str, str] | None = None) -> int:
    return subprocess.run([sys.executable, "-I", "-B", str(SCRIPT), "--racine", str(d), *a],
                          capture_output=True, env=env or ENV).returncode


def main() -> int:
    echecs = []
    with tempfile.TemporaryDirectory() as t:
        d = Path(t) / "depot"
        d.mkdir()
        motifs = Path(t) / "motifs.txt"
        motifs.write_text("# fictif\nfictif\\tmot-interdit\n!^exception admise : mot-interdit$\n".replace("\\t", "\t"),
                          encoding="utf-8")
        git(d, "init", "-q")
        (d / "a.txt").write_text("rien\nexception admise : mot-interdit\n", encoding="utf-8")
        git(d, "add", "-A")
        git(d, "commit", "-qm", "propre")
        if lancer(d, "--motifs", str(motifs), "--arbre", "HEAD", "--messages", "HEAD") != 0:
            echecs.append("un arbre propre (avec une exception) est refusé")
        if lancer(d, "--arbre", "HEAD") != 2:
            echecs.append("sans liste de motifs, le contrôle doit échouer (code 2)")
        vide = Path(t) / "vide.txt"
        vide.write_text("# rien\n", encoding="utf-8")
        if lancer(d, "--motifs", str(vide), "--arbre", "HEAD") != 2:
            echecs.append("une liste vide doit être refusée (code 2)")
        (d / "b.txt").write_text("du MOT-INTERDIT ici\n", encoding="utf-8")
        git(d, "add", "-A")
        git(d, "commit", "-qm", "contenu")
        if lancer(d, "--motifs", str(motifs), "--arbre", "HEAD") != 1:
            echecs.append("un motif dans un fichier (casse différente) n'est pas refusé")
        git(d, "rm", "-q", "b.txt")
        git(d, "commit", "-qm", "message avec mot-interdit")
        if lancer(d, "--motifs", str(motifs), "--arbre", "HEAD") != 0:
            echecs.append("l'arbre nettoyé devrait passer")
        if lancer(d, "--motifs", str(motifs), "--arbre", "HEAD", "--messages", "HEAD~1..HEAD") != 1:
            echecs.append("un motif dans un message de commit n'est pas refusé")
        (d / "mot-interdit.txt").write_text("rien\n", encoding="utf-8")
        git(d, "add", "-A")
        git(d, "commit", "-qm", "nom")
        if lancer(d, "--motifs", str(motifs), "--arbre", "HEAD") != 1:
            echecs.append("un motif dans un nom de fichier n'est pas refusé")
    for e in echecs:
        print(f"ÉCHEC : {e}", file=sys.stderr)
    if echecs:
        return 1
    print("test du contrôle de confidentialité : OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
