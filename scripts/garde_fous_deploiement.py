#!/usr/bin/env python3
"""Garde-fous du déploiement : pas d'application sans authentification OIDC.

Le module `deploy/terraform/modules/libre-paie` doit, par construction :
  - ne déployer aucune application par défaut (`deploy_app` faux par défaut, `count` sur le
    conteneur) ;
  - refuser `deploy_app = true` tant que `oidc` est nul (précondition sur le conteneur ; `oidc`
    nul par défaut) ;
  - refuser plus d'un réplica avec `oidc` (précondition sur le conteneur) : sessions et clé des
    flux de connexion vivent en mémoire du processus ;
  - ne pas exposer à Internet par défaut (`expose_to_internet` faux par défaut).
Les environnements du dépôt gardent `deploy_app` faux et `oidc` nul par défaut : l'opérateur les
règle hors du dépôt. Aucun fichier de `deploy/` ne lance l'ancien mode
`--demonstration-sans-authentification` (supprimé du binaire).

Contrôle statique du texte HCL : la CI est hors ligne et le provider Hyperfluid n'est pas
téléchargeable, donc `tofu test` n'y tourne pas. LIMITE : ce contrôle lit le texte, il ne
l'évalue pas ; la revue reste le contrôle de fond.

Usage : python3 -I -B garde_fous_deploiement.py [racine]
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

MODULE = "deploy/terraform/modules/libre-paie"
DRAPEAU = "--demonstration-sans-authentification"


def bloc(texte: str, entete: str) -> str | None:
    """Contenu entre accolades du bloc qui commence par `entete` (accolades équilibrées)."""
    i = texte.find(entete)
    if i < 0:
        return None
    j = texte.index("{", i)
    prof, k = 1, j + 1
    while k < len(texte) and prof:
        prof += {"{": 1, "}": -1}.get(texte[k], 0)
        k += 1
    return texte[j + 1 : k - 1]


def defaut(variables: str, nom: str) -> str | None:
    b = bloc(variables, f'variable "{nom}"')
    if b is None:
        return None
    m = re.search(r"^\s*default\s*=\s*(\S+)\s*$", b, re.M)
    return m.group(1) if m else None


def controler(variables: str, main: str, autres: dict[str, str]) -> list[str]:
    erreurs = []
    for nom, attendu in (("deploy_app", "false"), ("oidc", "null"), ("expose_to_internet", "false")):
        if defaut(variables, nom) != attendu:
            erreurs.append(f"variable {nom} : défaut attendu {attendu}, lu {defaut(variables, nom)!r}")
    app = bloc(main, 'resource "hyperfluid_container_app" "app"')
    if app is None:
        erreurs.append("ressource hyperfluid_container_app.app introuvable")
    else:
        if not re.search(r"^\s*count\s*=\s*var\.deploy_app\s*\?\s*1\s*:\s*0\s*$", app, re.M):
            erreurs.append("hyperfluid_container_app.app : `count = var.deploy_app ? 1 : 0` absent")
        preconditions = []
        cycle = bloc(app, "lifecycle")
        reste = cycle or ""
        while (p := bloc(reste, "precondition")) is not None:
            preconditions.append(p)
            reste = reste[reste.find("precondition") + len("precondition") + len(p) :]
        if not any(re.search(r"^\s*condition\s*=\s*var\.oidc\s*!=\s*null\s*$", p, re.M) for p in preconditions):
            erreurs.append("hyperfluid_container_app.app : précondition `condition = var.oidc != null` absente")
        if not any(
            re.search(r"^\s*condition\s*=\s*var\.oidc\s*==\s*null\s*\|\|\s*var\.max_replicas\s*==\s*1\s*$", p, re.M)
            for p in preconditions
        ):
            erreurs.append(
                "hyperfluid_container_app.app : précondition `condition = var.oidc == null || var.max_replicas == 1` absente"
            )
    for chemin, texte in autres.items():
        if chemin.startswith("deploy/terraform/envs/") and chemin.endswith("variables.tf"):
            for nom, attendu in (("deploy_app", "false"), ("oidc", "null")):
                if f'variable "{nom}"' in texte and defaut(texte, nom) != attendu:
                    erreurs.append(f"{chemin} : {nom} par défaut {defaut(texte, nom)!r}, attendu {attendu}")
        if re.search(r"^\s*deploy_app\s*=\s*true", texte, re.M):
            erreurs.append(f"{chemin} : deploy_app = true")
        if DRAPEAU in texte:
            erreurs.append(f"{chemin} : lance {DRAPEAU}")
    return erreurs


def main() -> int:
    racine = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    m = racine / MODULE
    autres = {
        str(p.relative_to(racine)): p.read_text(encoding="utf-8")
        for p in sorted((racine / "deploy").rglob("*"))
        if p.is_file() and p.suffix in {".tf", ".tfvars", ".hcl", ".example", ".sh", ".json", ".yaml", ".yml"}
        or p.name == "Dockerfile"
    }
    erreurs = controler(
        (m / "variables.tf").read_text(encoding="utf-8"), (m / "main.tf").read_text(encoding="utf-8"), autres
    )
    for e in erreurs:
        print(f"garde-fou de déploiement : {e}")
    if erreurs:
        print("Garde-fous de déploiement : ÉCHEC.")
        return 1
    print("Garde-fous de déploiement : OK.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
