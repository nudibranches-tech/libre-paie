#!/usr/bin/env python3
"""Tests du contrôle de confidentialité, sur un dépôt git jetable et une liste de motifs fictive."""
from __future__ import annotations

import shutil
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


HOOK = Path(__file__).resolve().parent / "hooks" / "pre-push"
ZERO = "0" * 40


def sortie(d: Path, *a: str) -> str:
    return subprocess.run(["git", "-C", str(d), *a], check=True, capture_output=True, text=True, env=ENV).stdout.strip()


def lancer_hook(d: Path, motifs: Path, entree: str, url: Path | str, chemin: str = ENV["PATH"]) -> int:
    """Lance le hook comme `git push` : nom et URL du dépôt cible en arguments, lignes de refs en entrée."""
    return subprocess.run(["bash", str(d / "scripts" / "hooks" / "pre-push"), "origin", str(url)], cwd=d, input=entree,
                          text=True, capture_output=True,
                          env={**ENV, "PATH": chemin, "LP_MOTIFS_CONFIDENTIALITE": str(motifs)}).returncode


def test_hook(t: Path, motifs: Path, echecs: list[str]) -> None:
    """Fusionner `main` (déjà public) dans une branche poussée ne doit pas faire refuser le push."""
    distant = t / "distant.git"
    subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(distant)], check=True, env=ENV)
    w = t / "travail"
    subprocess.run(["git", "clone", "-q", str(distant), str(w)], check=True, capture_output=True, env=ENV)
    git(w, "checkout", "-q", "-b", "main")
    (w / "scripts" / "hooks").mkdir(parents=True)
    shutil.copy(SCRIPT, w / "scripts" / "controle_confidentialite.py")
    shutil.copy(HOOK, w / "scripts" / "hooks" / "pre-push")
    (w / "a.txt").write_text("rien\n", encoding="utf-8")
    git(w, "add", "-A")
    git(w, "commit", "-qm", "base")
    git(w, "push", "-q", "origin", "main")
    git(w, "checkout", "-q", "-b", "branche")
    (w / "b.txt").write_text("branche\n", encoding="utf-8")
    git(w, "add", "-A")
    git(w, "commit", "-qm", "travail propre")
    git(w, "push", "-q", "origin", "branche")
    autre = t / "autre"
    subprocess.run(["git", "clone", "-q", str(distant), str(autre)], check=True, capture_output=True, env=ENV)
    (autre / "c.txt").write_text("main\n", encoding="utf-8")
    git(autre, "add", "-A")
    git(autre, "commit", "-qm", "fusion publique mot-interdit")
    git(autre, "push", "-q", "origin", "main")
    git(w, "fetch", "-q", "origin")
    git(w, "merge", "-q", "--no-edit", "origin/main")
    ancien = sortie(w, "rev-parse", "origin/branche")
    local = sortie(w, "rev-parse", "HEAD")
    propre = local
    entree = f"refs/heads/branche {propre} refs/heads/branche {ancien}\n"
    if lancer_hook(w, motifs, entree, distant) != 0:
        echecs.append("hook : la fusion d'un commit déjà public de main est refusée à tort")
    if lancer_hook(w, motifs, f"(delete) {ZERO} refs/heads/vieille {ancien}\n{entree}", distant) != 0:
        echecs.append("hook : la suppression d'une branche distante est refusée à tort")
    (w / "d.txt").write_text("nouveau\n", encoding="utf-8")
    git(w, "add", "-A")
    git(w, "commit", "-qm", "commit local avec mot-interdit")
    local = sortie(w, "rev-parse", "HEAD")
    pousse = f"refs/heads/branche {local} refs/heads/branche {ancien}\n"
    if lancer_hook(w, motifs, pousse, distant) == 0:
        echecs.append("hook : un commit local non poussé contenant un motif n'est pas refusé")
    if lancer_hook(w, motifs, f"refs/heads/neuve {local} refs/heads/neuve {ZERO}\n", distant) == 0:
        echecs.append("hook : une nouvelle branche avec un commit local à motif n'est pas refusée")
    if lancer_hook(w, t / "absente.txt", pousse, distant) == 0:
        echecs.append("hook : sans liste de motifs, le push doit être refusé")
    if lancer_hook(w, motifs, f"refs/heads/branche {ancien} refs/heads/branche {ancien}\n", t / "inexistant.git") == 0:
        echecs.append("hook : un dépôt cible illisible (ls-remote en échec) doit faire refuser le push")
    if lancer_hook(w, motifs, f"refs/heads/branche {ancien} refs/heads/branche {ancien}\n", "") == 0:
        echecs.append("hook : sans URL du dépôt cible, le push doit être refusé")
    test_hook_annonces(t, w, motifs, entree, distant, echecs)
    (autre / "e.txt").write_text("suite\n", encoding="utf-8")
    git(autre, "add", "-A")
    git(autre, "commit", "-qm", "commit public inconnu du clone")
    git(autre, "push", "-q", "origin", "HEAD:refs/heads/autre-branche")
    if lancer_hook(w, motifs, entree, distant) != 0:
        echecs.append("hook : un commit publié par le dépôt cible mais absent du clone fait refuser le push à tort")
    test_hook_refs_de_suivi(t, w, autre, motifs, pousse, distant, local, echecs)


def test_hook_annonces(t: Path, w: Path, motifs: Path, entree: str, distant: Path, echecs: list[str]) -> None:
    """Une annonce du dépôt cible qui n'est pas un identifiant de commit fait refuser le push (pas d'injection)."""
    faux = t / "faux-git"
    faux.mkdir()
    vrai = shutil.which("git", path=ENV["PATH"])
    if vrai is None:
        echecs.append("hook : git introuvable")
        return
    script = faux / "git"
    script.write_text("#!/bin/sh\n"
                      "if [ \"$1\" = ls-remote ]; then\n"
                      f"  {vrai} \"$@\" || exit 1\n"
                      "  printf '%s\\trefs/heads/piege\\n' --all\n"
                      "  exit 0\n"
                      "fi\n"
                      f"exec {vrai} \"$@\"\n", encoding="utf-8")
    script.chmod(0o755)
    if lancer_hook(w, motifs, entree, distant, f"{faux}:{ENV['PATH']}") == 0:
        echecs.append("hook : une annonce invalide du dépôt cible (« --all ») doit faire refuser le push")


def test_hook_refs_de_suivi(t: Path, w: Path, autre: Path, motifs: Path, pousse: str, distant: Path, local: str,
                            echecs: list[str]) -> None:
    """Seul ce que le dépôt cible publie est exclu : ni un autre dépôt distant, ni une ref de suivi périmée."""
    miroir = t / "miroir.git"
    subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(miroir)], check=True, env=ENV)
    git(w, "remote", "add", "miroir", str(miroir))
    git(w, "push", "-q", "miroir", "HEAD:refs/heads/branche")
    git(w, "fetch", "-q", "miroir")
    if lancer_hook(w, motifs, pousse, distant) == 0:
        echecs.append("hook : un commit à motif déjà présent dans un autre dépôt distant n'est pas refusé")
    if lancer_hook(w, motifs, pousse, miroir) != 0:
        echecs.append("hook : un commit déjà publié par le dépôt cible lui-même est refusé à tort")
    git(w, "remote", "remove", "miroir")
    git(w, "push", "-q", "origin", f"{local}:refs/heads/ephemere")
    git(w, "fetch", "-q", "origin")
    git(autre, "push", "-q", "origin", "--delete", "ephemere")
    git(w, "fetch", "-q", "origin")
    if sortie(w, "rev-parse", "refs/remotes/origin/ephemere") != local:
        echecs.append("hook : la ref de suivi périmée n'a pas été fabriquée")
    if lancer_hook(w, motifs, pousse, distant) == 0:
        echecs.append("hook : un commit à motif présent seulement dans une ref de suivi périmée n'est pas refusé")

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
        test_hook(Path(t), motifs, echecs)
    for e in echecs:
        print(f"ÉCHEC : {e}", file=sys.stderr)
    if echecs:
        return 1
    print("test du contrôle de confidentialité : OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
