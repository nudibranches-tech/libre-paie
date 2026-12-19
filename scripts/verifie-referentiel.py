#!/usr/bin/env python3
"""Validateur du référentiel de paramètres (ADR-0009, révision 1).

Usage : python3 -I scripts/verifie-referentiel.py [racine] [--statuts]

Bibliothèque standard uniquement. Code de sortie 0 si le référentiel est
conforme, 1 sinon. Oracle différentiel de la crate `paie-referentiel` (`libre-paie referentiel verifier`), qui l'a
remplacé dans `just ci`.
"""
import datetime
import re
import sys
import tomllib
from fractions import Fraction
from pathlib import Path

DOMAINES = {
    "securite-sociale", "retraite", "chomage", "csg-crds", "allegements",
    "pas", "smic", "syntec", "prevoyance-sante", "conges", "avantages",
    "saisies", "divers",
}
TYPES = {"decimal", "entier", "booleen", "texte", "bareme"}
UNITES = {
    "euro", "euro_par_heure", "euro_par_jour", "euro_par_mois", "euro_par_an",
    "taux", "heures", "jours", "nombre", "coefficient", "sans",
}
PORTEES = {"national", "conventionnel", "tenant", "etablissement"}
RE_ID = re.compile(r"[a-z0-9]+(-[a-z0-9]+)*")
RE_DIM = re.compile(r"[a-z0-9]+(_[a-z0-9]+)*")
RE_DECIMAL = re.compile(r"-?(0|[1-9][0-9]*)(\.[0-9]{1,12})?")
RE_FRACTION = re.compile(r"-?(0|[1-9][0-9]*)/[1-9][0-9]*")
RE_ENTIER = re.compile(r"-?(0|[1-9][0-9]*)")

CLES_FICHIER = {"identifiant", "libelle", "type", "unite", "unite_borne", "portee",
                "surchargeable_par", "dimensions", "valeur", "validation"}
CLES_VALEUR = {"id", "cle", "effet_debut", "effet_fin", "publie_le", "saisi_le",
               "saisi_par", "valeur", "source", "tranche"}
CLES_ANNULATION = {"id", "annule", "saisi_le", "saisi_par", "source"}
CLES_SOURCE = {"reference", "url", "consulte_le"}
CLES_TRANCHE = {"borne_inf", "borne_sup", "valeur"}
CLES_VALIDATION = {"valeur_id", "relu_par", "relu_le", "primaire", "avis"}


def est_date(x):
    return isinstance(x, datetime.date) and not isinstance(x, datetime.datetime)


def est_horodatage(x):
    return isinstance(x, datetime.datetime) and x.tzinfo is not None


TAILLE_MAX = 64


def decimal_ok(x, forme="rationnel"):
    """Chaîne numérique (ADR-0009 révision 2), 64 caractères au plus, `fullmatch` (pas de saut de ligne
    final). `forme` : « entier », « decimal » (bornes de barème) ou « rationnel » (décimal ou fraction)."""
    if not isinstance(x, str) or len(x) > TAILLE_MAX:
        return False
    if forme == "entier":
        return RE_ENTIER.fullmatch(x) is not None
    if RE_DECIMAL.fullmatch(x) is not None:
        return True
    return forme == "rationnel" and RE_FRACTION.fullmatch(x) is not None


def verifie_source(src, ou, err):
    if not isinstance(src, dict):
        err(f"{ou} : source absente")
        return
    inconnues = set(src) - CLES_SOURCE
    if inconnues:
        err(f"{ou} : clés de source inconnues {sorted(inconnues)}")
    for k in ("reference", "url"):
        v = src.get(k)
        if not isinstance(v, str) or not v.strip():
            err(f"{ou} : source.{k} manquante ou vide")
    if not est_date(src.get("consulte_le")):
        err(f"{ou} : source.consulte_le doit être une date TOML")


def verifie_bareme(tranches, ou, err):
    if not isinstance(tranches, list) or not tranches:
        err(f"{ou} : un barème exige au moins une [[valeur.tranche]]")
        return
    sup_precedente = None
    for i, t in enumerate(tranches):
        o = f"{ou} tranche {i}"
        if not isinstance(t, dict):
            err(f"{o} : table attendue")
            return
        inconnues = set(t) - CLES_TRANCHE
        if inconnues:
            err(f"{o} : clés inconnues {sorted(inconnues)}")
        inf_ok = decimal_ok(t.get("borne_inf"), "decimal")
        if not inf_ok:
            err(f"{o} : borne_inf invalide {t.get('borne_inf')!r}")
        if not decimal_ok(t.get("valeur")):
            err(f"{o} : valeur invalide {t.get('valeur')!r}")
        derniere = i == len(tranches) - 1
        sup_ok = False
        if "borne_sup" in t:
            if derniere:
                err(f"{o} : la dernière tranche n'a pas de borne_sup")
            sup_ok = decimal_ok(t["borne_sup"], "decimal")
            if not sup_ok:
                err(f"{o} : borne_sup invalide {t['borne_sup']!r}")
            elif inf_ok and Fraction(t["borne_inf"]) >= Fraction(t["borne_sup"]):
                err(f"{o} : borne_inf doit être strictement inférieure à borne_sup")
        elif not derniere:
            err(f"{o} : borne_sup obligatoire (seule la dernière tranche est ouverte)")
        if i > 0 and inf_ok and sup_precedente is not None and Fraction(t["borne_inf"]) != sup_precedente:
            err(f"{o} : tranches non contiguës (borne_inf différente de la borne_sup précédente)")
        sup_precedente = Fraction(t["borne_sup"]) if sup_ok else None


def verifie_entete(d, rel, err):
    """Valide l'en-tête du fichier ; retourne (type, portee, dimensions)."""
    if len(rel.parts) != 2:
        err("chemin attendu : referentiel/<domaine>/<identifiant>.toml")
    else:
        if rel.parts[0] not in DOMAINES:
            err(f"domaine inconnu {rel.parts[0]!r}")
        if rel.stem != d.get("identifiant"):
            err("le nom du fichier doit être égal à `identifiant`")
    inconnues = set(d) - CLES_FICHIER
    if inconnues:
        err(f"clés inconnues {sorted(inconnues)}")
    ident = d.get("identifiant")
    if not isinstance(ident, str) or not RE_ID.fullmatch(ident):
        err("identifiant absent ou non kebab-case")
    if not isinstance(d.get("libelle"), str) or not d["libelle"].strip():
        err("libelle absent")
    type_ = d.get("type")
    if type_ not in TYPES:
        err(f"type invalide {type_!r}")
    if d.get("unite") not in UNITES:
        err(f"unite invalide {d.get('unite')!r}")
    if type_ == "bareme":
        if d.get("unite_borne") not in UNITES:
            err("unite_borne obligatoire et valide pour un barème")
    elif "unite_borne" in d:
        err("unite_borne n'est admise que pour un barème")
    portee = d.get("portee")
    if portee not in PORTEES:
        err(f"portee invalide {portee!r}")
    sur = d.get("surchargeable_par")
    if not isinstance(sur, list) or any(p not in PORTEES for p in sur):
        err("surchargeable_par doit être une liste de portées")
    dims = d.get("dimensions")
    if not isinstance(dims, list) or any(not isinstance(x, str) or not RE_DIM.fullmatch(x) for x in dims) \
            or len(set(map(str, dims))) != len(dims):
        err("dimensions doit être une liste de noms uniques (snake_case)")
        dims = []
    return type_, portee, dims


def statut_derive(vid, saisi_par, validations):
    """Validation la plus récente (relu_le, puis dernière du fichier)."""
    candidates = [(v["relu_le"], i, v) for i, v in enumerate(validations) if v.get("valeur_id") == vid]
    if not candidates:
        return "non_validee"
    v = max(candidates, key=lambda x: (x[0], x[1]))[2]
    if v.get("primaire") is True and v.get("avis") == "conforme" and v.get("relu_par") != saisi_par:
        return "validee"
    return "non_validee"


def verifie_valeur(v, i, ids, nom, type_, dims, err):
    vid = v.get("id")
    ou = f"{nom} valeur[{i}] ({vid})"
    if not isinstance(vid, str) or not vid.strip():
        err(f"{ou} : id manquant")
    elif vid in ids:
        err(f"{ou} : id non unique (déjà utilisé dans {ids[vid]})")
    else:
        ids[vid] = nom
    if not isinstance(v.get("saisi_par"), str) or not v["saisi_par"].strip():
        err(f"{ou} : saisi_par manquant")
    if not est_horodatage(v.get("saisi_le")):
        err(f"{ou} : saisi_le doit être un horodatage TOML avec fuseau (2026-12-18T20:00:00Z)")
    if "annule" in v:
        inconnues = set(v) - CLES_ANNULATION
        if inconnues:
            err(f"{ou} : annulation, clés interdites {sorted(inconnues)}")
        verifie_source(v.get("source"), ou, err)
        return "annulation"
    inconnues = set(v) - CLES_VALEUR
    if inconnues:
        err(f"{ou} : clés inconnues {sorted(inconnues)}")
    cle = v.get("cle")
    if not isinstance(cle, dict) or set(cle) != set(dims) \
            or any(not isinstance(x, str) or not x for x in cle.values()):
        err(f"{ou} : cle doit renseigner exactement les dimensions {dims}")
    for k in ("effet_debut", "publie_le"):
        if not est_date(v.get(k)):
            err(f"{ou} : {k} doit être une date TOML")
    if "effet_fin" in v:
        if not est_date(v["effet_fin"]):
            err(f"{ou} : effet_fin doit être une date TOML")
        elif est_date(v.get("effet_debut")) and v["effet_fin"] < v["effet_debut"]:
            err(f"{ou} : effet_fin antérieure à effet_debut")
    verifie_source(v.get("source"), ou, err)
    val = v.get("valeur")
    if type_ == "bareme":
        if "valeur" in v:
            err(f"{ou} : un barème n'a pas de valeur propre, seulement des [[valeur.tranche]]")
        verifie_bareme(v.get("tranche"), ou, err)
    elif "tranche" in v:
        err(f"{ou} : [[valeur.tranche]] n'est admis que pour un barème")
    elif type_ in ("decimal", "entier"):
        if not decimal_ok(val, "entier" if type_ == "entier" else "rationnel"):
            err(f"{ou} : valeur invalide {val!r} (chaîne décimale, grammaire ADR-0009)")
    elif type_ == "booleen":
        if val not in ("vrai", "faux"):
            err(f"{ou} : booléen attendu, « vrai » ou « faux »")
    elif type_ == "texte":
        if not isinstance(val, str):
            err(f"{ou} : texte attendu")
    return "valeur"


def verifie_fichier(chemin, racine, ids, err, identifiants=None):
    """Valide un fichier ; retourne {id: statut} pour ses valeurs."""
    rel = chemin.relative_to(racine)
    nom = str(rel)
    e = lambda m: err(f"{nom} : {m}")
    try:
        d = tomllib.loads(chemin.read_text(encoding="utf-8"))
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as ex:
        e(f"TOML invalide ({ex})")
        return {}
    type_, portee, dims = verifie_entete(d, rel, e)
    ident = d.get("identifiant")
    if identifiants is not None and isinstance(ident, str):
        if ident in identifiants:
            e(f"identifiant {ident!r} déjà déclaré dans {identifiants[ident]}")
        else:
            identifiants[ident] = nom
    valeurs = d.get("valeur", [])
    if not isinstance(valeurs, list):
        e("[[valeur]] attendu")
        return {}
    if not valeurs and portee not in ("tenant", "etablissement"):
        e("aucune valeur : seule une portée tenant ou etablissement peut être déclarée sans valeur")
    reels, annulations = {}, []
    for i, v in enumerate(valeurs):
        if not isinstance(v, dict):
            e(f"valeur[{i}] : table attendue")
            continue
        genre = verifie_valeur(v, i, ids, nom, type_, dims, err)
        if genre == "annulation":
            annulations.append(v)
        elif isinstance(v.get("id"), str):
            reels[v["id"]] = v
    ids_annulations = {a.get("id") for a in annulations}
    for a in annulations:
        cible = a.get("annule")
        if cible in ids_annulations:
            e(f"({a.get('id')}) : on n'annule pas une annulation")
        elif cible not in reels:
            e(f"({a.get('id')}) : annule {cible!r}, introuvable dans ce fichier")
    verifie_chevauchements(reels, nom, err)
    validations = d.get("validation", [])
    if not isinstance(validations, list):
        e("[[validation]] attendu")
        return {}
    ok_dates = True
    for k, val in enumerate(validations):
        o = f"{nom} validation[{k}]"
        inconnues = set(val) - CLES_VALIDATION
        if inconnues:
            err(f"{o} : clés inconnues {sorted(inconnues)}")
        if val.get("valeur_id") not in reels:
            err(f"{o} : valeur_id {val.get('valeur_id')!r} introuvable")
        if not est_date(val.get("relu_le")):
            err(f"{o} : relu_le doit être une date")
            ok_dates = False
        if not isinstance(val.get("primaire"), bool):
            err(f"{o} : primaire doit être un booléen")
        if val.get("avis") not in ("conforme", "non_conforme"):
            err(f"{o} : avis doit être conforme ou non_conforme")
        if not isinstance(val.get("relu_par"), str) or not val["relu_par"]:
            err(f"{o} : relu_par manquant")
    if not ok_dates:
        return {}
    return {vid: statut_derive(vid, v.get("saisi_par"), validations) for vid, v in reels.items()}


def verifie_chevauchements(reels, nom, err):
    groupes = {}
    for vid, v in reels.items():
        if isinstance(v.get("cle"), dict) and est_date(v.get("effet_debut")) and est_horodatage(v.get("saisi_le")):
            groupes.setdefault((tuple(sorted(v["cle"].items())), v["saisi_le"]), []).append((vid, v))
    for liste in groupes.values():
        for i in range(len(liste)):
            for j in range(i + 1, len(liste)):
                (ida, a), (idb, b) = liste[i], liste[j]
                fin_a = a.get("effet_fin") if est_date(a.get("effet_fin")) else datetime.date.max
                fin_b = b.get("effet_fin") if est_date(b.get("effet_fin")) else datetime.date.max
                if a["effet_debut"] <= fin_b and b["effet_debut"] <= fin_a:
                    err(f"{nom} : {ida} et {idb} se chevauchent (même cle, même saisi_le)")


def verifie(racine):
    """Retourne (erreurs, statuts) pour tout le référentiel sous `racine`."""
    racine = Path(racine)
    erreurs, ids, statuts, identifiants = [], {}, {}, {}
    fichiers = sorted(racine.rglob("*.toml"))
    if not fichiers:
        erreurs.append(f"{racine} : aucun fichier .toml")
    for f in fichiers:
        statuts.update(verifie_fichier(f, racine, ids, erreurs.append, identifiants))
    return erreurs, statuts


def main(argv):
    args = [a for a in argv[1:] if not a.startswith("--")]
    racine = Path(args[0]) if args else Path("referentiel")
    erreurs, statuts = verifie(racine)
    if "--statuts" in argv:
        for vid, s in sorted(statuts.items()):
            print(f"{vid}\t{s}")
    for m in erreurs:
        print(f"ERREUR {m}", file=sys.stderr)
    if erreurs:
        print(f"{len(erreurs)} erreur(s).", file=sys.stderr)
        return 1
    validees = sum(1 for s in statuts.values() if s == "validee")
    print(f"Référentiel conforme : {len(statuts)} valeur(s), {validees} validée(s).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
