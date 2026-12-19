#!/usr/bin/env python3
"""Génère le document d'explication ligne à ligne d'une DSN synthétique.

Usage : python3 -I expliquer_dsn.py <fichier.dsn> <rubriques.toml> <types.toml> <commentaires.toml> <sortie.md>

Le libellé et le type viennent du catalogue ; le commentaire est écrit à la main dans commentaires.toml
(clé = rubrique, ou rubrique@n pour la n-ième occurrence dans le fichier).
"""
import re
import sys
import tomllib


def main(dsn, rub, typ, com, sortie):
    R = {r["id"]: r for r in tomllib.load(open(rub, "rb"))["rubrique"]}
    C = tomllib.load(open(com, "rb"))
    occ = {}
    lignes = []
    bloc_prec = None
    for n, l in enumerate(open(dsn, encoding="latin-1").read().splitlines(), 1):
        m = re.match(r"^(S\d\d\.G00\.\d\d\.\d{3}),'(.*)'$", l)
        rid, val = m.groups()
        occ[rid] = occ.get(rid, 0) + 1
        c = C["commentaire"].get(f"{rid}@{occ[rid]}") or C["commentaire"].get(rid, "")
        bloc = rid[:10]
        if bloc != bloc_prec:
            lignes.append(f"| | **{bloc}** | | |")
            bloc_prec = bloc
        lignes.append(f"| {n} | `{rid}` | `{val}` | {c} |")
    entete = C["entete"]["texte"]
    open(sortie, "w", encoding="utf-8").write(
        entete + "\n\n| Ligne | Rubrique | Valeur | Explication |\n|---|---|---|---|\n" + "\n".join(lignes) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:6])
