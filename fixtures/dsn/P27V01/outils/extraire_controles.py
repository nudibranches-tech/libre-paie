#!/usr/bin/env python3
"""Extrait et classe les contrôles du cahier DSN P27V01 pour le périmètre de libre-paie.

Usage : python3 -I extraire_controles.py <datatypes.xlsx> <rubriques.toml> <types.toml> <sortie.toml>

Le classement est une première passe par mots-clés : il est relu et corrigé à la main
(champ `classement_relu = false` tant qu'un relecteur ne l'a pas validé).
"""
import hashlib
import re
import sys
import tomllib

import openpyxl

PORTEE_BLOCS = None  # déduit de rubriques.toml

RE_HISTORIQUE = re.compile(
    r"précédemment|antérieur(?:e|es)? (?:reçue|déclar|déposée)|déclaration précédente|mois précédent|"
    r"dernière déclaration|déjà (?:déclaré|reçu)|"
    r"déclaration(?:s)? déposée(?:s)? (?:au cours|antérieurement)|N-1|d'un mois sur l'autre", re.I)
RE_TABLE = re.compile(r"table|nomenclature|référentiel|répertoire SIRENE|\bSIRENE\b|FPOC|\bBAR\b|code officiel géographique", re.I)
RE_EDITO = re.compile(r"Se reporter au paragraphe|se reporter (?:à|au) |consigne|voir la base de connaissances", re.I)
RE_HORS_NATURE = re.compile(r"Signalement|substitution|préalable à l'embauche|amorçage|fin de contrat de travail unique|FCTU", re.I)
RE_HORS_SYNTEC = re.compile(
    r"\bMSA\b|fonction publique|CNRACL|IRCANTEC|\bENIM\b|marin|intermittent|CIBTP|caisse de congés|RATP|SNCF|"
    r"portage|expatri|frontalier|pigiste|\bVRP\b|apprenti|stagiaire|mandataire|saisonnier|CESU|Pajemploi|"
    r"avantage[s]? en nature|sportif|artiste|journaliste|particulier employeur|intérimaire|travail temporaire|"
    r"mise à disposition|groupement d'employeurs|spectacle|agricole|dock|régime spécial|BTP", re.I)


def main(datatypes, rubriques, types, sortie):
    rub = {r["id"]: r for r in tomllib.load(open(rubriques, "rb"))["rubrique"]}
    typ = {t["id"]: t for t in tomllib.load(open(types, "rb"))["type"]}
    blocs = {r["bloc"] for r in rub.values()}
    wb = openpyxl.load_workbook(datatypes, read_only=True)
    msgs = [r for r in list(wb["Messages"].iter_rows(values_only=True))[1:] if r[0]]
    data = open(datatypes, "rb").read()

    sortie_l = [
        "# Contrôles du cahier DSN P27V01 applicables au périmètre libre-paie : identifiants et classement uniquement, texte du cahier non recopié",
        "# Référence : cahier technique NEODeS CT2027.1.3 du 06/11/2026, §4 « Contrôles » ; tableur datatypes révision 20261203 (sha256 " + hashlib.sha256(data).hexdigest() + ")",
        "# Capturé le 2026-12-18. Fichier généré par outils/extraire_controles.py ; le classement est une première passe par mots-clés (classement_relu = false).",
        "#",
        "# type : CSL syntaxe, CCH cohérence (bloquant), CRE référentiel externe (bloquant), CME existence SIREN/SIRET dans SIRENE (bloquant),",
        "#        CID inter-déclarations (bloquant), CST contrôle de structure/transport, SIG signalement (NON bloquant, mais à implémenter : cahier §4.4.6).",
        "# classement :",
        "#   deterministe     : décidable à partir du seul fichier DSN, sans table ni historique : implémentable dans le validateur natif.",
        "#   table_externe    : exige une table de référence publiée (communes, PCS-ESE, IDCC, OC…) ou le répertoire SIRENE : implémentable avec une fixture de table datée, sinon non.",
        "#   historique       : exige les déclarations ou retours antérieurs (CID, CRM, DSN annulée) : hors validateur de fichier.",
        "#   non_automatisable: renvoie à un paragraphe éditorial ou à une règle non formalisée : à lire et trancher à la main.",
        "# priorite : p1 = s'applique au socle DSN mensuelle Syntec ; p2 = cas hors socle (autres natures de déclaration, régimes spéciaux).",
        "",
    ]
    stats = {}
    n = 0
    for r in sorted(msgs, key=lambda r: r[0]):
        mid = r[0].strip()
        m = re.match(r"^(S\d\d\.G00\.\d\d)\.(\d{3})\s*/\s*([A-Z]+)\s*-?\s*(\d+)$", mid)
        if not m:
            continue
        bloc, num, ctype, k = m.groups()
        rid = f"{bloc}.{num}"
        if bloc not in blocs:
            continue
        desc = (r[1] or "").strip()
        msg = (r[2] or "").strip()
        rinfo = rub.get(rid)
        nature_type = typ.get(rinfo["type"], {}).get("nature") if rinfo else None
        # classement
        if ctype == "CID" or RE_HISTORIQUE.search(desc):
            cl = "historique"
        elif ctype == "CME":
            cl = "table_externe"
        elif ctype == "CRE":
            cl = "deterministe" if nature_type == "Enumeration" else "table_externe"
        elif RE_EDITO.search(desc) and len(desc) < 160:
            cl = "non_automatisable"
        elif RE_TABLE.search(desc) and ctype != "CSL":
            cl = "table_externe"
        elif ctype == "CST":
            cl = "non_automatisable"
        else:
            cl = "deterministe"
        prio = "p2" if (RE_HORS_NATURE.search(desc) and "01 - DSN mensuelle" not in desc) or RE_HORS_SYNTEC.search(desc) else "p1"
        stats[(cl, prio)] = stats.get((cl, prio), 0) + 1
        n += 1
        esc = lambda s: s.replace("\\", "\\\\").replace('"', '\\"').replace("\r", "").replace("\n", " ").replace("\t", " ")
        sortie_l += [
            "[[controle]]",
            f'id = "{bloc}.{num}/{ctype}-{k}"',
            f'rubrique = "{rid}"',
            f'bloc = "{bloc}"',
            f'type = "{ctype}"',
            f'bloquant = {"false" if ctype == "SIG" else "true"}',
            f'classement = "{cl}"',
            f'priorite = "{prio}"',
            "classement_relu = false",
            "",
        ]
    open(sortie, "w", encoding="utf-8").write("\n".join(sortie_l))
    print(n, "contrôles")
    for k in sorted(stats):
        print(k, stats[k])


if __name__ == "__main__":
    main(*sys.argv[1:5])
