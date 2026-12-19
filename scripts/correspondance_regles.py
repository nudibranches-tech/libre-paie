#!/usr/bin/env python3
"""Contrôle exhaustif des entrées des règles Catala (ADR-0009 ; revue des paramètres d'entrée).

Chaque entrée (`entrée`) de chaque champ d'application non test de `regles/` est extraite de
la forme typée que produit le compilateur (`catala dcalc`, Catala 1.3.2) : les structures
`<Scope>_in`. Une entrée dont le type est une structure déclarée dans `regles/` est remplacée
par les champs de cette structure, récursivement (par exemple `Cotisations.TauxCotisations.*`).
Une liste n'est pas dépliée.

Chaque entrée ainsi obtenue, notée `Module.Scope_ou_structure.champ`, doit figurer dans
**exactement une** des quatre tables de `regles/README.md`, délimitées par des marqueurs :
  (a) `parametre`  : paramètre du référentiel ; l'identifiant `domaine/identifiant` doit avoir
                     un fichier `referentiel/<domaine>/<identifiant>.toml` ;
  (b) `dossier`    : donnée du salarié, du contrat ou de l'établissement (liste explicite) ;
  (c) `mois`       : variable du mois ou cumul (liste explicite) ;
  (d) `sortie`     : valeur fournie par un autre champ d'application, citée sous la forme
                     `Module.Scope.sortie` (une sortie qui existe dans la forme typée) ou
                     `Module.Scope` (valeurs fixées par ce champ d'application quand il appelle
                     celui-ci ; le champ d'application doit exister).
Catégories typées supplémentaires :
  `compteur` : quantité constatée pour le salarié (entier ou décimal), colonnes unité (jours,
               heures, mois, années), justification, donnée réelle préfixée par « saisie de paie »,
               « événement » ou « cumul » ;
  `contrat`  : valeur individuelle (entier ou décimal) de la fiche contrat, de la fiche salarié
               ou d'un accord d'entreprise.
Ces deux catégories refusent un nom `<unité>_par_<unité>` (un taux) et un nom égal à celui d'un
identifiant du référentiel.

Garde-fou des catégories (b) et (c) : chaque ligne porte une justification et la donnée réelle
qui l'alimente (PREFIXES_DONNEE). Une entrée est refusée si son nom ou ses textes contiennent un
mot de MOTS_INTERDITS (sauf booléen ou date), citent un identifiant du référentiel, si c'est un
décimal nommé comme un rapport (MOTS_RAPPORT), ou, pour un entier, un décimal ou une durée, si
son nom évoque une durée (MOTS_DUREE) ou si son type est une durée. Seules les clés de
EXCEPTIONS_ADMISES peuvent y échapper, par une ligne de la table `exception`. Sans exception
possible : tout champ d'une structure de paramètres (structure dont un champ est en (a)) et tout
champ qu'un commentaire Catala relie à un identifiant du référentiel doivent être en (a), et
chaque ligne (a) doit porter ce commentaire au-dessus de sa déclaration Catala (verrou).

Le contrôle échoue si une entrée n'est classée nulle part, est classée deux fois, ou si une
ligne d'une table ne correspond à aucune entrée (ligne périmée), ou si une ligne est mal formée.

Chaîne Catala : celle du contrôle des arrondis (`CATALA_TOOLCHAIN` en CI, `OPAMROOT` et
`OPAMSWITCH` en développement). Sans chaîne, le contrôle ÉCHOUE (échec fermé).

Usage : python3 -I -B correspondance_regles.py [racine]
Codes : 0 conforme, 1 non conforme, 2 chaîne Catala absente ou compilation en échec.
"""
from __future__ import annotations

import os
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import controle_arrondis as ca  # noqa: E402

CATEGORIES = ("parametre", "dossier", "mois", "compteur", "contrat", "sortie")
TABLES = CATEGORIES + ("exception",)
PREFIXES_DONNEE = ("fiche salarié", "fiche contrat", "fiche établissement", "fiche entreprise",
                   "saisie de paie", "événement", "cumul", "calendrier de paie", "calcul du moteur")
PREFIXES_COMPTEUR = ("saisie de paie", "événement", "cumul")
PREFIXES_CONTRAT = ("fiche contrat", "fiche salarié", "accord d'entreprise")
UNITES_COMPTEUR = ("jours", "heures", "mois", "années")
TYPES_QUANTITE = {"integer", "decimal"}
TYPES_HORS_MOTS = {"bool", "date"}
TYPES_HORS_DUREE = {"bool", "date", "money"}
# Seules exceptions nominatives admises (revue des paramètres d'entrée, groupe E). Ajouter une clé ici
# est une modification du contrôle lui-même, donc visible en revue.
EXCEPTIONS_ADMISES = frozenset({
    "Assiettes.AssietteCumulee.cumul_plafond_anterieur",
    "Cotisations.CumulsAnnuels.plafond",
    "Rgdu.RgduMois.cumul_smic_anterieur",
    "Pas.PrelevementSource.taux_personnalise",
    "Pas.PrelevementSource.coefficient_periode",
    "Syntec_maintien_maladie.MaintienSalaire.plafond_net_convention",
})
MOTS_INTERDITS = {"taux", "plafond", "plafonds", "seuil", "seuils", "smic", "pass", "pmss", "minimum",
                  "minima", "minimums", "coefficient", "coefficients", "abattement", "abattements",
                  "franchise", "franchises", "tmin", "tdelta"}
MOTS_RAPPORT = {"rapport", "fraction", "pourcentage", "ratio", "part"}
MOTS_DUREE = {"jour", "jours", "mois", "annee", "annees", "duree", "durees", "delai", "delais",
              "carence", "palier", "paliers", "heure", "heures"}
TYPES_DUREE = {"duration"}
RE_COMMENTAIRE_ID = re.compile(r"#.*?\b([a-z0-9-]+/[a-z0-9-]+)\b")
RE_DECL_SOURCE = re.compile(r"^déclaration\s+(?:champ d'application|structure)\s+(\w+)\s*:\s*$")
RE_CHAMP_SOURCE = re.compile(r"^\s+(?:entrée|donnée)\s+(\w+)\s+contenu\b")
RE_MOT = re.compile(r"[a-z0-9àâäçéèêëîïôöûùüÿœ]+")
RE_CLE = r"[A-Za-z_]\w*\.[A-Za-z_]\w*\.[a-z_]\w*"
RE_LIGNE = re.compile(rf"^\|\s*`(?P<cle>{RE_CLE})`\s*\|(?P<reste>(?:[^|]*\|)+)\s*$")
COLONNES = {"parametre": 1, "sortie": 1, "dossier": 2, "mois": 2, "contrat": 2, "compteur": 3, "exception": 1}
RE_ID = re.compile(r"^`(?P<id>[a-z0-9-]+/[a-z0-9-]+)`$")
# « absent : <motif> » : un motif d'au moins trois mots dit pourquoi le paramètre manque.
RE_ABSENT = re.compile(r"^absent : \S+(?:\s+\S+){2,}$")
RE_SOURCE = re.compile(r"^`(?P<src>[A-Za-z_]\w*\.[A-Za-z_]\w*(?:\.[a-z_]\w*)?)`(?:\s.*)?$")
RE_MODULE = re.compile(r"^>\s*Module\s+(\w+)\s*$", re.M)
RE_TYPE = re.compile(r"^type (\w+) = \{(.*?)\}", re.M | re.S)


class Erreur(Exception):
    pass


def tables(readme: str) -> tuple[dict[str, dict[str, list[str]]], list[str]]:
    """{table: {clé: [colonnes après la clé]}} et erreurs de forme."""
    res: dict[str, dict[str, list[str]]] = {}
    erreurs: list[str] = []
    for cat in TABLES:
        debut, fin = f"<!-- {cat}:debut -->", f"<!-- {cat}:fin -->"
        if readme.count(debut) != 1 or readme.count(fin) != 1:
            erreurs.append(f"regles/README.md : marqueurs {debut} / {fin} absents ou en double")
            res[cat] = {}
            continue
        bloc = readme.split(debut, 1)[1].split(fin, 1)[0]
        lignes: dict[str, list[str]] = {}
        for l in bloc.splitlines():
            if not l.startswith("|") or l.startswith("| Entrée") or l.startswith("|---"):
                continue
            m = RE_LIGNE.match(l)
            if not m:
                erreurs.append(f"[{cat}] ligne mal formée : {l}")
                continue
            if m["cle"] in lignes:
                erreurs.append(f"[{cat}] entrée en double : {m['cle']}")
            cols = [x.strip() for x in m["reste"].split("|")[:-1]]
            if len(cols) != COLONNES[cat]:
                erreurs.append(f"[{cat}] {m['cle']} : {COLONNES[cat] + 1} colonnes attendues, {len(cols) + 1} lues")
                continue
            lignes[m["cle"]] = cols
        res[cat] = lignes
    return res, erreurs


def modules(regles: Path) -> dict[str, Path]:
    res = {}
    for f in sorted(regles.rglob("*.catala_fr")):
        rel = f.relative_to(regles)
        if rel.parts[0] in ("tests", "_build", "_targets", "_target"):
            continue
        m = RE_MODULE.search(f.read_text(encoding="utf-8"))
        if m:
            res[m.group(1)] = rel
    return res


def forme_typee(racine: Path, env: dict[str, str] | None = None):
    """(entrées {scope: [(champ, type)]}, sorties {scope: {champs}}, structures {struct: [(champ, type)]})."""
    regles = racine / "regles"
    catala, stdlib, run_env = ca.chaine_catala(os.environ.copy() if env is None else env)
    mods = modules(regles)
    dossiers = sorted({str(p.parent) for p in mods.values()})
    entrees, sorties, structs = {}, {}, {}
    for mod, rel in mods.items():
        sortie = ca.code_type(catala, stdlib, run_env, regles, str(rel), dossiers)
        types = {}
        for m in RE_TYPE.finditer(sortie):
            champs = []
            for x in m.group(2).split(";"):
                if x.strip():
                    nom, _, ty = x.partition(":")
                    champs.append((nom.strip(), ty.strip()))
            types[m.group(1)] = champs
        for nom, champs in types.items():
            if nom.endswith("_in"):
                scope = nom[:-3]
                entrees[(mod, scope)] = [(c[:-3] if c.endswith("_in") else c, t) for c, t in champs]
                sorties[(mod, scope)] = {c for c, _ in types.get(scope, [])}
        for nom, champs in types.items():
            if not nom.endswith("_in") and (mod, nom) not in entrees:
                structs[(mod, nom)] = champs
    return entrees, sorties, structs


def cles_entrees(entrees, structs) -> dict[str, str]:
    """{clé: type} de toutes les entrées des champs d'application non test."""
    cles: dict[str, str] = {}

    def deplier(mod: str, ty: str, vus: frozenset) -> bool:
        tm, _, t = ty.rpartition(".")
        tm = tm or mod
        if (tm, t) in structs and (tm, t) not in vus:
            for c, sty in structs[(tm, t)]:
                if not deplier(tm, sty, vus | {(tm, t)}):
                    cles[f"{tm}.{t}.{c}"] = sty
            return True
        return False

    for (mod, scope), champs in entrees.items():
        if scope.startswith("Test"):
            continue
        for c, ty in champs:
            if not deplier(mod, ty, frozenset()):
                cles[f"{mod}.{scope}.{c}"] = ty
    return cles


def entrees_scopes(entrees) -> set[str]:
    return {f"{m}.{sc}" for (m, sc) in entrees}


def mots(texte: str) -> set[str]:
    return set(RE_MOT.findall(texte.lower()))


def evoque_un_parametre(cle: str, ty: str, textes: list[str], ids: set[str], durees_admises: bool = False) -> list[str]:
    """Raisons pour lesquelles une entrée (b), (c), compteur ou contrat ressemble à un paramètre."""
    raisons = []
    nom = cle.rsplit(".", 1)[1]
    mots_nom = mots(nom.replace("_", " "))
    if ty not in TYPES_HORS_MOTS:
        interdits = sorted((mots_nom | set().union(*(mots(t) for t in textes))) & MOTS_INTERDITS)
        if interdits:
            raisons.append(f"mot(s) {', '.join(interdits)}")
    cites = sorted(i for i in ids if any(i in t for t in textes))
    if cites:
        raisons.append(f"cite l'identifiant {', '.join(cites)}")
    if ty == "decimal" and mots_nom & MOTS_RAPPORT:
        raisons.append("décimal nommé comme un rapport")
    if not durees_admises and ty not in TYPES_HORS_DUREE:
        durees = sorted(mots_nom & MOTS_DUREE)
        if durees:
            raisons.append(f"nom de durée ({', '.join(durees)}) : catégorie compteur ou contrat, ou (a)")
        if ty in TYPES_DUREE:
            raisons.append("type durée")
    return raisons


def regle_de_quantite(cle: str, ty: str, ids: set[str]) -> list[str]:
    """Refus communs aux catégories compteur et contrat."""
    raisons = []
    nom = cle.rsplit(".", 1)[1]
    if ty not in TYPES_QUANTITE:
        raisons.append(f"type {ty} : une quantité entière ou décimale est attendue")
    if re.search(r"(^|_)[a-z]+_par_[a-z]+($|_)", nom):
        raisons.append("nom de la forme <unité>_par_<unité> : c'est un taux, à classer en (a)")
    if nom in {i.split("/", 1)[1].replace("-", "_") for i in ids}:
        raisons.append("nom égal à celui d'un identifiant du référentiel")
    return raisons


def champs_relies_au_referentiel(regles: Path, ids: set[str]) -> dict[str, str]:
    """{clé: identifiant} des champs qu'un commentaire Catala, juste au-dessus, relie au référentiel."""
    res: dict[str, str] = {}
    for mod, rel in modules(regles).items():
        decl, ident = None, None
        for l in (regles / rel).read_text(encoding="utf-8").splitlines():
            d = RE_DECL_SOURCE.match(l)
            if d:
                decl, ident = d.group(1), None
                continue
            if decl and l and not l[0].isspace():
                decl = None
            if not decl:
                continue
            m = RE_COMMENTAIRE_ID.search(l) if l.strip().startswith("#") else None
            if m:
                ident = m.group(1) if m.group(1) in ids else ident
                continue
            c = RE_CHAMP_SOURCE.match(l)
            if c:
                if ident:
                    res[f"{mod}.{decl}.{c.group(1)}"] = ident
                ident = None
            elif l.strip():
                ident = None
    return res


def controler(racine: Path, env: dict[str, str] | None = None) -> list[str]:
    tabs, erreurs = tables((racine / "regles" / "README.md").read_text(encoding="utf-8"))
    entrees, sorties, structs = forme_typee(racine, env)
    cles = cles_entrees(entrees, structs)
    ids = {f"{f.parent.name}/{f.stem}" for f in (racine / "referentiel").glob("*/*.toml")}
    exceptions = tabs.get("exception", {})
    relies = champs_relies_au_referentiel(racine / "regles", ids)
    classement: dict[str, list[str]] = {}
    for cat in CATEGORIES:
        for cle, cols in tabs.get(cat, {}).items():
            classement.setdefault(cle, []).append(cat)
            if cle not in cles:
                erreurs.append(f"[{cat}] {cle} : ne correspond à aucune entrée des règles (ligne périmée)")
            ty = cles.get(cle, "")
            if cat == "parametre":
                cible = cols[0]
                m = RE_ID.match(cible)
                if m:
                    if m["id"] not in ids:
                        erreurs.append(f"[parametre] {cle} : referentiel/{m['id']}.toml introuvable")
                    elif relies.get(cle) != m["id"]:
                        erreurs.append(f"[parametre] {cle} : le commentaire `# {m['id']}` doit précéder sa déclaration Catala (verrou)")
                elif not RE_ABSENT.match(cible):
                    erreurs.append(f"[parametre] {cle} : `domaine/identifiant`, ou « absent : <motif d'au moins trois mots> », attendu ; lu « {cible} »")
            elif cat == "sortie":
                m = RE_SOURCE.match(cols[0])
                if not m:
                    erreurs.append(f"[sortie] {cle} : source `Module.Scope` ou `Module.Scope.sortie` attendue, lu « {cols[0]} »")
                    continue
                parts = m["src"].split(".")
                scope = (parts[0], parts[1])
                if scope not in entrees:
                    erreurs.append(f"[sortie] {cle} : champ d'application {parts[0]}.{parts[1]} introuvable")
                elif len(parts) == 3 and parts[2] not in sorties.get(scope, set()):
                    erreurs.append(f"[sortie] {cle} : {m['src']} n'est pas une sortie de {parts[0]}.{parts[1]}")
            else:
                if cat == "compteur":
                    unite, justif, source = cols
                    prefixes = PREFIXES_COMPTEUR
                    if unite not in UNITES_COMPTEUR:
                        erreurs.append(f"[compteur] {cle} : unité parmi {', '.join(UNITES_COMPTEUR)} attendue, lu « {unite} »")
                else:
                    justif, source = cols
                    prefixes = PREFIXES_CONTRAT if cat == "contrat" else PREFIXES_DONNEE
                if not justif:
                    erreurs.append(f"[{cat}] {cle} : justification manquante")
                if not source.startswith(prefixes):
                    erreurs.append(f"[{cat}] {cle} : donnée réelle manquante ou hors de ({', '.join(prefixes)})")
                if cat in ("compteur", "contrat"):
                    for r in regle_de_quantite(cle, ty, ids):
                        erreurs.append(f"[{cat}] {cle} : {r}")
                raisons = evoque_un_parametre(cle, ty, [justif, source], ids, durees_admises=cat in ("compteur", "contrat"))
                if raisons and not (cle in exceptions and cle in EXCEPTIONS_ADMISES and cat in ("dossier", "mois")):
                    erreurs.append(f"[{cat}] {cle} : évoque un paramètre réglementaire ({' ; '.join(raisons)}) ; à classer en (a)")
    parametres = {cle for cle, cats in classement.items() if "parametre" in cats}
    structures_de_parametres = {cle.rsplit(".", 1)[0] for cle in parametres}
    for cle, cats in sorted(classement.items()):
        if any(c in ("dossier", "mois", "compteur", "contrat") for c in cats):
            if cle.rsplit(".", 1)[0] in structures_de_parametres and cle.rsplit(".", 1)[0] not in entrees_scopes(entrees):
                erreurs.append(f"{cle} : champ d'une structure de paramètres ; doit être en (a)")
    for cle, ident in sorted(relies.items()):
        cats = classement.get(cle, [])
        if cats and "parametre" not in cats:
            erreurs.append(f"{cle} : un commentaire Catala le relie à {ident} ; doit être en (a)")
    for cle, (justif,) in exceptions.items():
        cats = classement.get(cle, [])
        if cle not in EXCEPTIONS_ADMISES:
            erreurs.append(f"[exception] {cle} : exception nominative non admise (liste EXCEPTIONS_ADMISES du contrôle)")
        if not any(c in ("dossier", "mois") for c in cats):
            erreurs.append(f"[exception] {cle} : ne correspond à aucune entrée (b) ou (c)")
        if not justif:
            erreurs.append(f"[exception] {cle} : justification manquante")
    for cle in sorted(cles):
        cats = classement.get(cle, [])
        if not cats:
            erreurs.append(f"{cle} : entrée non classée (ni paramètre, ni dossier, ni mois, ni compteur, ni contrat, ni sortie)")
        elif len(cats) > 1:
            erreurs.append(f"{cle} : entrée classée plusieurs fois ({', '.join(cats)})")
    return erreurs


def main(argv: list[str]) -> int:
    racine = Path(argv[1]) if len(argv) > 1 else Path(__file__).resolve().parent.parent
    try:
        erreurs = controler(racine)
    except ca.ChaineAbsente as e:
        print(f"correspondance : chaîne Catala indisponible ou compilation en échec : {e}")
        return 2
    for e in erreurs:
        print(f"correspondance : {e}")
    if erreurs:
        print("Correspondance règles ↔ référentiel : ÉCHEC.")
        return 1
    print("Correspondance règles ↔ référentiel : OK (toutes les entrées des règles sont classées).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
