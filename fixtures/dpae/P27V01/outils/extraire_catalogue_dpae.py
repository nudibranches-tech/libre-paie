#!/usr/bin/env python3
"""Extrait le catalogue du signalement DPAE (nature de déclaration 10, norme DSN P27V01) depuis
les tableurs officiels du GIP-MDS, sans les redistribuer.

Usage : python3 -I extraire_catalogue_dpae.py <datatypes.xlsx> <usages.xlsx> <dossier_sortie>

Les tableurs se téléchargent à la main depuis net-entreprises.fr dans un dossier local NON
versionné (voir ../README.md). Dépendance : openpyxl (outil de développement, hors chaîne de build).
Sortie déterministe : deux exécutions sur les mêmes entrées donnent les mêmes octets.
Aucun texte du cahier n'est recopié : codes, types, longueurs, formats, cardinalités et usages.
"""
import hashlib
import re
import sys
from collections import OrderedDict

import openpyxl

# Arborescence du modèle « Signalement Évènementiel Déclaration préalable à l'embauche »
# (cahier technique CT2027.1.3, §8 « Arborescences », page 125/370) : parent, min, max.
# Le parent est recoupé avec la feuille « Blocks » du tableur ; les cardinalités du modèle
# DPAE (plus strictes que celles de la feuille) viennent du cahier.
ARBORESCENCE = OrderedDict([
    ("S10.G00.00", ("DSN", 1, "1")),
    ("S10.G00.01", ("S10.G00.00", 1, "1")),
    ("S10.G00.02", ("S10.G00.00", 1, "1")),
    ("S20.G00.05", ("DSN", 1, "1")),
    ("S20.G00.07", ("S20.G00.05", 1, "*")),
    ("S21.G00.06", ("S20.G00.05", 1, "1")),
    ("S21.G00.11", ("S21.G00.06", 1, "1")),
    ("S21.G00.30", ("S21.G00.11", 1, "1")),
    ("S21.G00.40", ("S21.G00.30", 1, "1")),
    ("S90.G00.90", ("DSN", 1, "1")),
])

LIBELLES = {
    "S10.G00.00": "Envoi", "S10.G00.01": "Émetteur de l'envoi", "S10.G00.02": "Contact de l'émetteur",
    "S20.G00.05": "Déclaration", "S20.G00.07": "Contact chez le déclaré", "S21.G00.06": "Entreprise",
    "S21.G00.11": "Établissement", "S21.G00.30": "Salarié", "S21.G00.40": "Contrat",
    "S90.G00.90": "Totaux de l'envoi",
}

COLONNE_NATURE_10 = 10  # tableau des usages : colonne « 10 - Signalement Déclaration préalable à l'embauche »
RE_CONTROLE = re.compile(r"^(S\d\d\.G00\.\d\d)\.(\d{3})\s*/\s*([A-Z]+)\s*-?\s*(\d+)$")


def toml_str(s):
    s = str(s).replace("\r", "").replace("\\", "\\\\").replace('"', '\\"')
    return '"' + s.replace("\n", "\\n").replace("\t", " ") + '"'


def sha(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def lignes(wb, nom):
    return list(wb[nom].iter_rows(values_only=True))


def main(datatypes, usages, sortie):
    wb = openpyxl.load_workbook(datatypes, read_only=True)
    std = {r[0]: r[1] for r in lignes(wb, "Standard") if r[0] and r[1]}
    types = OrderedDict((r[0], r) for r in lignes(wb, "Data Types")[1:] if r[0])
    blocs = OrderedDict((r[0], r) for r in lignes(wb, "Blocks")[1:] if r[0])
    champs = [r for r in lignes(wb, "Fields")[1:] if r[0]]
    messages = [r for r in lignes(wb, "Messages")[1:] if r[0]]

    wu = openpyxl.load_workbook(usages, read_only=True).worksheets[0]
    entete_usages = next(wu.iter_rows(min_row=1, max_row=1, values_only=True))
    if not str(entete_usages[COLONNE_NATURE_10]).startswith("10 - "):
        sys.exit("colonne de la nature 10 introuvable dans le tableau des usages")
    usage = {}
    for r in wu.iter_rows(min_row=3, values_only=True):
        if r[2]:
            usage[r[2]] = (r[COLONNE_NATURE_10] or "").strip()

    for bid, (parent, _, _) in ARBORESCENCE.items():
        if parent != "DSN" and blocs[bid][3] != parent:
            sys.exit(f"{bid} : parent {blocs[bid][3]} dans le tableur, {parent} dans l'arborescence DPAE")

    entete = [
        "# Catalogue du signalement DPAE (nature de déclaration 10, norme DSN P27V01) : données factuelles",
        "# (codes, types, longueurs, formats, cardinalités, usages) relevées dans les tableurs du GIP-MDS, sans texte recopié.",
        "# Référence : cahier technique NEODeS CT2027.1.3 du 06/11/2026, §5.7 et §8 (arborescence DPAE, page 125/370).",
        f"# Tableur datatypes : dsn-datatypes-CT2027.xlsx, norme {std.get('Version')}, révision {std.get('Revision')}, description {std.get('Description')}, sha256 {sha(datatypes)}",
        f"# Tableau des usages : dsn-tableau-des-usages-CT2027.1.xlsx, colonne « 10 », sha256 {sha(usages)}",
        "# Capturé le 2026-12-20. Fichier généré par outils/extraire_catalogue_dpae.py : ne pas modifier à la main.",
    ]

    out = list(entete) + ["# Cardinalités du modèle DPAE : min/max ('*' = non borné) du bloc dans son parent.", ""]
    for bid, (parent, mn, mx) in ARBORESCENCE.items():
        out += ["[[bloc]]", f"id = {toml_str(bid)}", f"libelle = {toml_str(LIBELLES[bid])}",
                f"parent = {toml_str(parent)}", f"min = {mn}", f"max = {toml_str(mx)}", ""]
    with open(f"{sortie}/blocs.toml", "w", encoding="utf-8") as f:
        f.write("\n".join(out))

    types_utilises = OrderedDict()
    rubriques = []
    out = list(entete) + [
        "# usage_dpae : O obligatoire, C conditionnel, F facultatif, I interdit (tableau des usages, colonne de la nature 10).",
        "# type : identifiant dans types.toml.", "",
    ]
    for bid in ARBORESCENCE:
        for r in champs:
            if r[0] != bid:
                continue
            rid = f"{bid}.{r[1]}"
            t = types[r[4]]
            types_utilises[r[4]] = t
            u = usage.get(rid, "")
            if u not in ("O", "C", "F", "I"):
                sys.exit(f"{rid} : usage {u!r} inattendu pour la nature 10")
            rubriques.append(rid)
            out += ["[[rubrique]]", f"id = {toml_str(rid)}", f"bloc = {toml_str(bid)}", f"type = {toml_str(r[4])}",
                    f"usage_dpae = {toml_str(u)}", ""]
    with open(f"{sortie}/rubriques.toml", "w", encoding="utf-8") as f:
        f.write("\n".join(out))

    out = list(entete) + [
        "# nature : Alphanumeric | Numeric | Date | Enumeration | ExternalReferential.",
        "# format : expression régulière du tableur (ancrée sur toute la valeur). Énumérations : codes seulement, sans libellé.", "",
    ]
    for tid, t in types_utilises.items():
        out += ["[[type]]", f"id = {toml_str(tid)}", f"nature = {toml_str(t[3])}",
                f"longueur_min = {t[5] if t[5] else 0}", f"longueur_max = {t[6] if t[6] else 0}"]
        if t[4]:
            out.append(f"format = {toml_str(t[4])}")
        if t[7] and t[3] == "Enumeration":
            out.append("valeurs = [")
            for v in [v for v in str(t[7]).split(";") if v.strip()]:
                out.append(f"  {toml_str(v.partition('=')[0].strip())},")
            out.append("]")
        out.append("")
    with open(f"{sortie}/types.toml", "w", encoding="utf-8") as f:
        f.write("\n".join(out))

    actives = {rid for rid in rubriques if usage.get(rid) in ("O", "C", "F")}
    out = list(entete) + [
        "# Contrôles du cahier portés par une rubrique admise (usage O, C ou F) dans le signalement DPAE :",
        "# identifiant, rubrique, type et caractère bloquant (SIG : non bloquant). Le texte des contrôles n'est pas recopié.",
        "# Leur traitement par le validateur natif (évalué ou non évalué, avec motif) est dans crates/paie-dpae/donnees/.", "",
    ]
    n = 0
    for r in sorted(messages, key=lambda r: r[0]):
        m = RE_CONTROLE.match(r[0].strip())
        if not m:
            continue
        bloc, num, ctype, k = m.groups()
        rid = f"{bloc}.{num}"
        if rid not in actives:
            continue
        out += ["[[controle]]", f'id = "{rid}/{ctype}-{k}"', f'rubrique = "{rid}"', f'type = "{ctype}"',
                f'bloquant = {"false" if ctype == "SIG" else "true"}', ""]
        n += 1
    with open(f"{sortie}/controles.toml", "w", encoding="utf-8") as f:
        f.write("\n".join(out))
    return len(rubriques), len(types_utilises), n


if __name__ == "__main__":
    nr, nt, nc = main(*sys.argv[1:4])
    print(f"rubriques={nr} types={nt} controles={nc}")
