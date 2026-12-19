#!/usr/bin/env python3
"""Extrait le catalogue DSN P27V01 (blocs, rubriques, types, contrôles) depuis
les tableurs officiels du GIP-MDS, sans les redistribuer.

Usage : python3 -I extraire_catalogue.py <datatypes.xlsx> <usages.xlsx> <dossier_sortie>

Les tableurs sont téléchargés à la main depuis net-entreprises.fr dans un dossier local NON versionné (voir README.md).
Dépendance : openpyxl (outil de développement uniquement, hors chaîne de build Rust).
La sortie est déterministe : deux exécutions sur les mêmes entrées donnent les mêmes octets.
"""
import hashlib
import re
import sys
from collections import OrderedDict

import openpyxl

PORTEE_DEMANDEE = [
    "S10.G00.00", "S10.G00.01", "S10.G00.02", "S20.G00.05",
    "S21.G00.06", "S21.G00.11", "S21.G00.30", "S21.G00.40",
    "S21.G00.50", "S21.G00.51", "S21.G00.54", "S21.G00.58",
    "S21.G00.60", "S21.G00.65", "S21.G00.70", "S21.G00.71",
    "S21.G00.78", "S21.G00.79", "S21.G00.81", "S21.G00.85", "S21.G00.86",
    "S90.G00.90",
]
# Blocs ajoutés : une DSN mensuelle sans eux est rejetée ou ne porte aucune cotisation.
PORTEE_AJOUTEE = {
    "S21.G00.15": "adhésion prévoyance de l'établissement (référencée par S21.G00.70.013)",
    "S21.G00.20": "versement organisme de protection sociale (paiement des cotisations)",
    "S21.G00.22": "bordereau de cotisation due (cotisations agrégées Urssaf)",
    "S21.G00.23": "cotisation agrégée (cotisations agrégées Urssaf)",
    "S21.G00.52": "prime, gratification et indemnité",
    "S21.G00.53": "activité (mesures d'activité rattachées à la rémunération)",
    "S21.G00.55": "composant de versement",
}
PORTEE = PORTEE_DEMANDEE + list(PORTEE_AJOUTEE)


LIBELLES_BLOCS = {
    "S10.G00.00": "Envoi", "S10.G00.01": "Émetteur de l'envoi", "S10.G00.02": "Contact de l'émetteur",
    "S20.G00.05": "Déclaration", "S21.G00.06": "Entreprise", "S21.G00.11": "Établissement",
    "S21.G00.15": "Adhésion prévoyance de l'établissement", "S21.G00.20": "Versement à un organisme",
    "S21.G00.22": "Bordereau de cotisations", "S21.G00.23": "Cotisation agrégée",
    "S21.G00.30": "Salarié", "S21.G00.40": "Contrat", "S21.G00.50": "Versement au salarié",
    "S21.G00.51": "Rémunération", "S21.G00.52": "Prime ou indemnité", "S21.G00.53": "Mesure d'activité",
    "S21.G00.54": "Autre élément de revenu brut", "S21.G00.55": "Part de versement",
    "S21.G00.58": "Élément de revenu calculé en net", "S21.G00.60": "Arrêt de travail",
    "S21.G00.65": "Autre suspension du contrat", "S21.G00.70": "Affiliation prévoyance du salarié",
    "S21.G00.71": "Retraite complémentaire", "S21.G00.78": "Base de cotisation", "S21.G00.79": "Composant de base",
    "S21.G00.81": "Cotisation individuelle", "S21.G00.85": "Lieu de travail", "S21.G00.86": "Ancienneté",
    "S90.G00.90": "Totaux de l'envoi",
}


def toml_str(s):
    if s is None:
        return '""'
    s = str(s).replace("\r", "").replace("\\", "\\\\").replace('"', '\\"')
    s = s.replace("\n", "\\n").replace("\t", " ")
    return '"' + s + '"'


def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def lire(wb, nom):
    return [r for r in wb[nom].iter_rows(values_only=True)]


def main(datatypes, usages, sortie):
    wb = openpyxl.load_workbook(datatypes, read_only=True)
    std = {r[0]: r[1] for r in lire(wb, "Standard") if r[0] and r[1]}
    header = {r[1]: r for r in lire(wb, "Header")[1:] if r[1]}
    types = OrderedDict((r[0], r) for r in lire(wb, "Data Types")[1:] if r[0])
    blocs = OrderedDict((r[0], r) for r in lire(wb, "Blocks")[1:] if r[0])
    champs = [r for r in lire(wb, "Fields")[1:] if r[0]]
    messages = [r for r in lire(wb, "Messages")[1:] if r[0]]

    wu = openpyxl.load_workbook(usages, read_only=True).worksheets[0]
    usage = {}
    for r in wu.iter_rows(min_row=3, values_only=True):
        if r[2]:
            usage[r[2]] = (r[4] or "").strip()

    entete = [
        "# Catalogue DSN P27V01 : données factuelles (codes, types, longueurs, formats, cardinalités) relevées dans les tableurs du GIP-MDS, sans texte recopié",
        "# Référence : cahier technique NEODeS CT2027.1.3 du 06/11/2026 (page net-entreprises.fr « norme et documentation DSN »)",
        f"# Tableur datatypes : dsn-datatypes-CT2027.xlsx, norme {std.get('Version')}, révision {std.get('Revision')}, description {std.get('Description')}, sha256 {sha(datatypes)}",
        f"# Tableau des usages : dsn-tableau-des-usages-CT2027.1.xlsx, sha256 {sha(usages)}",
        "# Capturé le 2026-12-18. Fichier généré par outils/extraire_catalogue.py : ne pas modifier à la main.",
    ]

    # ---- blocs ----
    out = list(entete) + ["# Cardinalités : min/max ('*' = non borné) du bloc dans son parent.", ""]
    racines = {"S10.G00.00": ("DSN", "1", "1"), "S90.G00.90": ("DSN", "1", "1"), "S20.G00.05": ("DSN", "1", "*")}
    for bid in PORTEE:
        if bid in racines:
            parent, mn, mx = racines[bid]
            src = "entête/pied du message (cardinalité de la déclaration : à confirmer, voir README)" if bid == "S20.G00.05" else "entête/pied du message"
        else:
            b = blocs[bid]
            parent, mn, mx = b[3], b[4], b[5]
            src = "feuille Blocks"
        out += [
            "[[bloc]]",
            f"id = {toml_str(bid)}",
            f"libelle = {toml_str(LIBELLES_BLOCS[bid])}",
            f"parent = {toml_str(parent)}",
            f"min = {mn}",
            f"max = {toml_str(mx)}",
            f"perimetre = {toml_str('ajout' if bid in PORTEE_AJOUTEE else 'demande')}",
        ]
        if bid in PORTEE_AJOUTEE:
            out.append(f"justification_ajout = {toml_str(PORTEE_AJOUTEE[bid])}")
        out += [f"source = {toml_str(src)}", ""]
    open(f"{sortie}/blocs.toml", "w", encoding="utf-8").write("\n".join(out))

    # ---- rubriques ----
    par_bloc = {}
    for r in champs:
        par_bloc.setdefault(r[0], []).append(r)
    types_utilises = OrderedDict()
    out = list(entete) + [
        "# Aucun texte du cahier n'est recopié : codes, types, longueurs, formats, cardinalités et usages seulement.",
        "# usage_dsn_mensuelle : O obligatoire, C conditionnel (voir contrôles CCH), F facultatif, vide = non applicable (tableau des usages, colonne « 01 - DSN mensuelle »).",
        "# type : identifiant dans types.toml. longueur_min/max : tirées du type.", "",
    ]
    nb = 0
    for bid in PORTEE:
        for r in par_bloc.get(bid, []):
            rid = f"{bid}.{r[1]}"
            t = types[r[4]]
            types_utilises[r[4]] = t
            out += [
                "[[rubrique]]",
                f"id = {toml_str(rid)}",
                f"bloc = {toml_str(bid)}",
                f"type = {toml_str(r[4])}",
                f"nature = {toml_str(t[3])}",
                f"longueur_min = {t[5] if t[5] else 0}",
                f"longueur_max = {t[6] if t[6] else 0}",
                f"usage_dsn_mensuelle = {toml_str(usage.get(rid, ''))}",
                "",
            ]
            nb += 1
    open(f"{sortie}/rubriques.toml", "w", encoding="utf-8").write("\n".join(out))

    # ---- types ----
    out = list(entete) + [
        "# nature : Alphanumeric | Numeric | Date | Enumeration | ExternalReferential.",
        "# format : expression régulière du cahier (ancrée sur toute la valeur). Les énumérations listent les codes seulement.",
        "# ExternalReferential : valeurs dans une table de référence externe publiée par le GIP-MDS (à capturer en fixture).", "",
    ]
    for tid, t in types_utilises.items():
        out += ["[[type]]", f"id = {toml_str(tid)}", f"nature = {toml_str(t[3])}",
                f"longueur_min = {t[5] if t[5] else 0}", f"longueur_max = {t[6] if t[6] else 0}"]
        if t[4]:
            out.append(f"format = {toml_str(t[4])}")
        if t[7] and t[3] == "Enumeration":
            vals = [v for v in str(t[7]).split(";") if v.strip()]
            out.append("valeurs = [")
            for v in vals:
                code, _, _ = v.partition("=")
                out.append(f"  {toml_str(code.strip())},")
            out.append("]")
        out.append("")
    open(f"{sortie}/types.toml", "w", encoding="utf-8").write("\n".join(out))
    return nb, len(types_utilises), messages


if __name__ == "__main__":
    nb, nt, msgs = main(*sys.argv[1:4])
    print(f"rubriques={nb} types={nt} messages_total={len(msgs)}")
