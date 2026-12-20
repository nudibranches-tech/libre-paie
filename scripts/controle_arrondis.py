#!/usr/bin/env python3
"""Contrôle « pas d'arrondi implicite de Catala » (ADR-0008).

Dans `regles/`, Catala arrondit implicitement au centime tout produit `argent × décimal`,
toute division `argent / décimal` ou `argent / entier`, et toute conversion `argent de <décimal>`.
L'ADR-0008 exige que chaque arrondi soit nommé et sourcé : on calcule en décimal, puis on passe
à l'argent par une fonction du module `Arrondis`.

Périmètre de la RÈGLE D'ARRONDI : TOUT `regles/**` suivi par git, quelles que soient la casse et la profondeur
(`regles/Legal/`, `regles/legal/sous/`…), plus ce qui est atteignable par import depuis `regles/` (`> Usage de X`,
`> Inclusion: f`). Un import qui résout hors de `regles/` (par exemple un module de `catala-rust/`) est REFUSÉ.
`catala-rust/` est un projet Catala distinct, dont le corpus doit contenir des arrondis implicites : il n'est pas
atteignable, donc pas soumis à la règle d'arrondi.
Refusés dans TOUT le dépôt : tout `clerk.toml` (à la casse près) hors de la liste fermée CLERK_ADMIS, les liens symboliques suivis, les chemins qui ne diffèrent que par la casse, les
fichiers suivis sous `_build`, `_target`, `_targets`, et le contenu de `regles/clerk.toml` hors liste blanche (clés, valeurs, noms
de `modules`). La liste vient de `git ls-files` (jamais d'un parcours du disque) ; en CI, de la liste que
`internal-ci.sh` monte (CI_FICHIERS_SUIVIS). Les fixtures volontairement fautives portent le suffixe `.fixture`.
Les options de ligne de commande de clerk (`--build-dir`, `CLERK_BUILD_DIR`) ne sont pas vues : la CI ne les passe pas.

Méthode : une analyse lexicale ne voit pas les types (`a * b` peut être un produit d'entiers).
Le contrôle demande donc au compilateur lui-même (`catala dcalc -d`, Catala 1.3.2) la forme
typée de chaque fichier de `regles/` : en mode débogage, les opérateurs y portent leur type.
Sont refusés, hors du module `Arrondis`, par deux couches :
  1. une liste noire explicite (messages précis) :
     `*$.` argent × décimal ; `/$.` argent / décimal ; `/$!` argent / entier ;
     `to_mon_rat`, `to_mon_int`, `to_mon` : argent produit à partir d'un non-argent (`argent de …`) ;
     `round_mon` (`arrondi de <argent>`), `to_int_mon` (`entier de <argent>`) ;
     les fonctions d'arrondi de la bibliothèque standard (`Money_fr.troncature`, `arrondi_par_excès`,
     `arrondi_par_défaut`, `arrondi_à_la_décimale`, leurs équivalents `Money_en.*`, tout `Money_internal.*`) ;
     `*` ou `/` non typés (le compilateur n'a pas pu les résoudre) ;
  2. une **liste blanche** qui rattrape tout oubli : tout opérateur sur argent absent de ARGENT_SUR
     (`+$`, `-$`, `*$!`, `/$`, `to_rat_mon`) et toute fonction `Money_*` absente de STDLIB_ARGENT_SURE
     (`min`, `max`, `plafond`, `plancher`, `positif`, `somme`, `en_excès`, `en_défaut`, et leurs noms anglais)
     est refusé.
Restent donc permis, car exacts : argent ± argent, argent × entier, argent / argent (un décimal),
`argent` vers `décimal`, min, max, somme.

Liste blanche (LISTE_BLANCHE) : le fichier `legal/arrondis.catala_fr` s'il déclare `> Module Arrondis`.
C'est le seul endroit où l'arrondi est écrit, nommé et sourcé ; tout le reste de `regles/` doit
l'appeler. Ajouter une entrée exige une revue (ADR-0008).

Chaîne Catala (échec fermé : sans chaîne, le contrôle ÉCHOUE, il ne passe jamais en silence) :
  - CI : `CATALA_TOOLCHAIN` (chemin d'un OPAMROOT figé, voir docs/dev/ci-interne.md) et
    `CATALA_SWITCH` (défaut : `default`) ;
  - développement : `OPAMROOT` local (et `OPAMSWITCH`, défaut `default`).

LIMITES :
  - le corps de la bibliothèque standard n'est pas inspecté : seuls les appels y sont vus (STDLIB_ARGENT_SURE) ;
  - un arrondi écrit dans `Arrondis` lui-même (liste blanche) n'est vérifié que par la revue ;
  - un opérateur n'apparaît que dans le code typé : un fichier qui ne compile pas fait échouer le contrôle ;
  - la localisation (fichier:ligne) est approchée : le compilateur n'imprime pas les positions en
    mode débogage ; on donne le champ d'application, la variable et les lignes de sa définition ;
  - un arrondi implicite par une autre voie que ces opérateurs (par exemple une durée) n'est pas couvert.
La revue (checklist-revue.d/arrondi-catala.md) reste le contrôle de fond.

Usage : python3 -I -B controle_arrondis.py [racine]     (racine : le dépôt)
Codes de sortie : 0 conforme, 1 violation, 2 chaîne Catala absente ou compilation en échec.
"""
from __future__ import annotations

import os
import posixpath
import re
import subprocess
import sys
import tomllib
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "lib"))
import suivis  # noqa: E402

# Fichier (relatif à la racine du dépôt) -> module qu'il doit déclarer pour être exempté.
LISTE_BLANCHE = {"regles/legal/arrondis.catala_fr": "Arrondis"}

# (motif, explication). L'ordre ne compte pas.
OPERATEURS_INTERDITS = [
    (re.compile(r"\*\$\."), "produit argent × décimal (arrondi implicite)"),
    (re.compile(r"/\$\."), "division argent / décimal (arrondi implicite)"),
    (re.compile(r"/\$!"), "division argent / entier (arrondi implicite)"),
    (re.compile(r"(?<![\w$])to_mon_rat(?![\w$])"), "conversion décimal → argent (`argent de …`, arrondi implicite)"),
    (re.compile(r"(?<![\w$])to_mon_int(?![\w$])"), "argent produit à partir d'un entier (`argent de …`), y compris après `entier de`"),
    (re.compile(r"(?<![\w$])to_mon(?![\w$])"), "conversion vers argent non typée"),
    (re.compile(r"(?<![\w$])round_mon(?![\w$])"), "arrondi d'un montant à l'euro (`arrondi de <argent>`)"),
    (re.compile(r"(?<![\w$])to_int_mon(?![\w$])"), "argent converti en entier (`entier de <argent>`, arrondi implicite)"),
    (re.compile(r"\bMoney_(?:fr|en)\.(?:troncature|arrondi_par_excès|arrondi_par_défaut|arrondi_à_la_décimale"
                r"|truncate|round_by_excess|round_by_default|round_to_decimal)(?![\w'])"),
     "fonction d'arrondi de la bibliothèque standard sur l'argent"),
    (re.compile(r"\bMoney_internal\.[^\s()\[\],]+"), "fonction interne d'arrondi de l'argent"),
    (re.compile(r"(?<=[\s(])[*/](?=[\s)])"), "opérateur * ou / non typé"),
]

# Couche 2 : liste blanche. Opérateurs sur argent permis hors d'`Arrondis` (tous exacts).
ARGENT_SUR = frozenset({"+$", "-$", "*$!", "/$", "to_rat_mon"})
RE_OPERATEUR_ARGENT = re.compile(r"(?<![\w$.!*/+\-<>=])(?:[-+*/<>]=?\$[^\s()]*|to_mon\w*|to_int_mon|to_rat_mon|round_mon)(?![\w$])")
# Fonctions de la bibliothèque standard sur l'argent permises (aucune n'arrondit).
STDLIB_ARGENT_SURE = frozenset({"min", "max", "plafond", "plancher", "positif", "somme", "en_excès", "en_défaut",
                                "ceiling", "floor", "positive", "sum", "in_excess", "in_default"})
RE_STDLIB_ARGENT = re.compile(r"\bMoney_(?:fr|en|internal)\.([^\s()\[\],]+)")
# Couche 1 + 2 : un opérateur est refusé hors d'Arrondis, sauf s'il est dans les listes blanches.
# Toutes les extensions de Catala 1.3.2 (Languages.file_lang : `<nom>.catala_<code>` ou `<nom>.catala_<code>.md`,
# codes en, fr, pl). On accepte tout `.catala_<lettres>[.md]` : un code de plus serait contrôlé, pas ignoré.
RE_FICHIER = re.compile(r"\.catala_[a-z]+(?:\.md)?$")
# Liste FERMÉE des clerk.toml admis dans le dépôt (chemins exacts, casse comprise). Tout autre fichier nommé
# clerk.toml (à la casse près), n'importe où, est refusé. Si `catala-rust/` a un jour un clerk.toml, il faudra
# ajouter ici son chemin et son contenu figé : ce changement du script se voit en revue.
CLERK_ADMIS = ("regles/clerk.toml",)
# clerk.toml : liste blanche EXACTE de clés et de valeurs (celle de regles/clerk.toml relue avec les règles Catala). Tout le reste
# est refusé : c'est ce fichier qui décide de ce que clerk compile. Une nouvelle valeur légitime exige une revue.
CLERK_PROJET = {"name": "libre-paie-regles", "include_dirs": ["legal", "syntec", "conges", "tests"]}
CLERK_CIBLE_FIXE = {"name": "regles", "backends": ["ocaml"], "tests": ["tests/"]}
# Noms de modules autorisés dans `modules` (ceux de regles/clerk.toml) : liste blanche, pas un motif.
CLERK_MODULES = frozenset({"Arrondis", "Assiettes", "Cotisations", "Nets", "Rgdu", "Pas", "Heures_supplementaires",
                           "Syntec_minima", "Syntec_modalites", "Syntec_prime_vacances", "Syntec_maintien_maladie",
                           "Conges_payes", "Protection_sociale", "Versement_sante"})
RE_CHAINE = re.compile(r'"(?:[^"\\\n]|\\.)*"')
RE_USAGE = re.compile(r"^>\s*(?:Usage de|Using)\s+([A-Z]\w*)", re.MULTILINE)
RE_INCLUSION = re.compile(r"^>\s*(?:Inclusion|Include)\s*:\s*(\S+)", re.MULTILINE)
RE_MODULE = re.compile(r"^>\s*Module\s+(\w+)", re.MULTILINE)
RE_ITEM = re.compile(r"^let (?:scope|topval) (\S+)")
RE_VAR = re.compile(r"^\s+let set (\S+)")
RE_SUFFIXE = re.compile(r"_\d+$")
DELAI = 180


class ChaineAbsente(Exception):
    pass


@dataclass(frozen=True)
class Violation:
    fichier: str
    item: str
    variable: str
    operateur: str
    explication: str
    lignes: tuple[int, ...]

    def __str__(self) -> str:
        ou = f"{self.fichier}:{self.lignes[0]}" if self.lignes else self.fichier
        autres = f" (autres lignes possibles : {', '.join(map(str, self.lignes[1:4]))})" if len(self.lignes) > 1 else ""
        var = f", variable `{self.variable}`" if self.variable else ""
        dans = f" dans `{self.item}`{var}" if self.item else ""
        return f"{ou}: `{self.operateur}` {self.explication}{dans}{autres}"


def chaine_catala(env: dict[str, str]) -> tuple[Path, Path, dict[str, str]]:
    """Retourne (catala, dossier stdlib, environnement d'exécution) ou lève ChaineAbsente."""
    if env.get("CATALA_TOOLCHAIN"):
        racine, switch = env["CATALA_TOOLCHAIN"], env.get("CATALA_SWITCH", "default")
    elif env.get("OPAMROOT"):
        racine, switch = env["OPAMROOT"], env.get("OPAMSWITCH", "default")
    else:
        raise ChaineAbsente("ni CATALA_TOOLCHAIN (CI) ni OPAMROOT (développement) n'est défini")
    if not re.fullmatch(r"[A-Za-z0-9_.+\-]+", switch):
        raise ChaineAbsente(f"nom de switch invalide : {switch!r}")
    sw = Path(racine) / switch
    catala, stdlib = sw / "bin" / "catala", sw / "lib" / "catala" / "runtime"
    if not os.access(catala, os.X_OK):
        raise ChaineAbsente(f"compilateur introuvable ou non exécutable : {catala}")
    if not stdlib.is_dir():
        raise ChaineAbsente(f"bibliothèque standard introuvable : {stdlib}")
    run_env = {"PATH": f"{sw / 'bin'}:/usr/bin:/bin", "OPAMROOT": str(racine), "OPAMSWITCH": switch,
               "OPAMNOSELFUPGRADE": "1", "OPAMCOLOR": "never", "HOME": env.get("HOME", "/nonexistent")}
    return catala, stdlib, run_env


def fichiers_catala(racine: Path) -> list[str]:
    """Tout fichier Catala suivi, quel que soit son dossier (`_calc/`, `.x/`, `.catala_fr.md`…)."""
    return [n for n in fichiers_du_depot(racine) if RE_FICHIER.search(n.rsplit("/", 1)[-1])]


def fichiers_du_depot(racine: Path) -> list[str]:
    try:
        return suivis.fichiers_suivis(racine)
    except suivis.DepotIllisible as e:
        raise ChaineAbsente(str(e)) from None


def controle_clerk_toml(racine: Path) -> list[Violation]:
    """Refuse tout clerk.toml suivi qui n'est pas exactement la configuration autorisée."""
    out = []
    for n in fichiers_du_depot(racine):
        if n.rsplit("/", 1)[-1].casefold() != "clerk.toml":
            continue
        if n not in CLERK_ADMIS:
            out.append(Violation(n, "", "", "clerk.toml:chemin", f"clerk.toml hors de la liste fermée {list(CLERK_ADMIS)}", ()))
            continue

        def refus(cle: str, pourquoi: str, n=n):
            out.append(Violation(n, "", "", f"clerk.toml:{cle}", pourquoi, ()))

        try:
            conf = tomllib.loads((racine / n).read_text(encoding="utf-8"))
        except (OSError, ValueError) as e:
            refus("*", f"illisible ({e}) : périmètre de compilation invérifiable")
            continue
        for cle in conf:
            if cle not in ("project", "target"):
                refus(cle, "table absente de la liste blanche (variables, règle perso, doc, options de backend…)")
        projet = conf.get("project", {})
        for cle in sorted(set(projet) | set(CLERK_PROJET)):
            if projet.get(cle) != CLERK_PROJET.get(cle):
                refus(f"project.{cle}", f"valeur {projet.get(cle)!r} différente de la liste blanche {CLERK_PROJET.get(cle)!r}")
        cibles = conf.get("target", [])
        if not isinstance(cibles, list):
            refus("target", "forme inattendue")
            continue
        for cible in cibles:
            for cle in sorted(set(cible) | set(CLERK_CIBLE_FIXE) | {"modules"}):
                if cle == "modules":
                    mods = cible.get("modules")
                    if not (isinstance(mods, list) and mods and all(m in CLERK_MODULES for m in mods)):
                        refus("target.modules", f"modules absents de la liste blanche : {sorted(set(map(str, mods or [])) - CLERK_MODULES)}")
                elif cible.get(cle) != CLERK_CIBLE_FIXE.get(cle):
                    refus(f"target.{cle}", f"valeur {cible.get(cle)!r} différente de la liste blanche {CLERK_CIBLE_FIXE.get(cle)!r}")
    return out


def _stem_module(chemin: str) -> str:
    nom = chemin.rsplit("/", 1)[-1].split(".catala_")[0]
    return nom[:1].upper() + nom[1:]


def dans_regles(chemin: str) -> bool:
    return chemin.split("/")[0].casefold() == "regles"


def perimetre_paie(racine: Path, fichiers: list[str]) -> tuple[dict[str, tuple[str, ...]], list[Violation]]:
    """Fichiers Catala soumis à la règle d'arrondi -> (fichier : dossiers `-I`), et les imports qui sortent de regles/.
    Périmètre : tout `regles/**` (casse et profondeur quelconques), plus la fermeture par imports (qui ne peut sortir
    de regles/ qu'en étant refusée)."""
    racines = sorted({posixpath.dirname(f) for f in fichiers if dans_regles(f)})
    dossiers = tuple(racines)
    portee: dict[str, tuple[str, ...]] = {f: dossiers for f in fichiers if dans_regles(f)}
    violations: list[Violation] = []
    for f in sorted(portee):
        texte = (racine / f).read_text(encoding="utf-8")
        for nom in RE_USAGE.findall(texte):
            candidats = [c for c in fichiers if _stem_module(c) == nom]
            if candidats and not any(dans_regles(c) for c in candidats):
                violations.append(Violation(f, "", "", "import_hors_projet",
                                            f"importe le module {nom}, défini hors de regles/ ({candidats[0]})", ()))
        for chemin in RE_INCLUSION.findall(texte):
            c = posixpath.normpath(posixpath.join(posixpath.dirname(f), chemin))
            if c in set(fichiers) and not dans_regles(c):
                violations.append(Violation(f, "", "", "import_hors_projet", f"inclut {c}, hors de regles/", ()))
    return portee, violations


def controle_liens_et_casse(racine: Path) -> list[Violation]:
    try:
        out = [Violation(n, "", "", "lien_symbolique", "lien symbolique suivi par git : clerk le suit hors de tout contrôle", ())
               for n in suivis.liens_symboliques(racine)]
        noms = [n for _, n in suivis.entrees(racine)]
    except suivis.DepotIllisible as e:
        raise ChaineAbsente(str(e)) from None
    out += [Violation(b, "", "", "casse_ambigue", f"ne diffère de {a} que par la casse", ()) for a, b in suivis.collisions_de_casse(noms)]
    return out


def controle_build_suivi(racine: Path) -> list[Violation]:
    return [Violation(n, "", "", "repertoire_build", "fichier suivi sous un répertoire de build de clerk (_build, _target, _targets)", ())
            for n in suivis.sous_repertoire_de_build(fichiers_du_depot(racine))]


def code_type(catala: Path, stdlib: Path, env: dict[str, str], racine: Path, fichier: str, dossiers: list[str]) -> str:
    cmd = [str(catala), "dcalc", "-d", "--color=never", "--disable-warnings", f"--stdlib={stdlib}"]
    for d in dossiers:
        cmd += ["-I", d]
    cmd.append(fichier)
    try:
        r = subprocess.run(cmd, cwd=racine, env=env, capture_output=True, text=True, timeout=DELAI, check=False)
    except subprocess.TimeoutExpired:
        raise ChaineAbsente(f"{fichier} : délai de {DELAI} s dépassé") from None
    except OSError as e:
        raise ChaineAbsente(f"{fichier} : lancement impossible ({e})") from None
    if r.returncode != 0 or not r.stdout.strip():
        brut = (r.stderr or r.stdout).strip().splitlines()
        debut = next((i for i, l in enumerate(brut) if "[ERROR]" in l), max(0, len(brut) - 8))
        fin = "\n".join(brut[debut:debut + 9])
        raise ChaineAbsente(f"{fichier} : `catala dcalc` a échoué (code {r.returncode})\n{fin}")
    return r.stdout


def detecter(sortie: str) -> list[tuple[str, str, str, str]]:
    """(item, variable, opérateur, explication) pour chaque opérateur interdit de la sortie typée."""
    trouves, item, var = [], "", ""
    for ligne in sortie.splitlines():
        if ligne.startswith(("type ", "enum ")):
            item = var = ""
        m = RE_ITEM.match(ligne)
        if m:
            item, var = RE_SUFFIXE.sub("", m.group(1)), ""
        m = RE_VAR.match(ligne)
        if m:
            var = RE_SUFFIXE.sub("", m.group(1))
        sans_chaines = RE_CHAINE.sub('""', ligne)
        for motif, expl in OPERATEURS_INTERDITS:
            for t in motif.finditer(sans_chaines):
                trouves.append((item, var, t.group(0), expl))
        for t in RE_OPERATEUR_ARGENT.finditer(sans_chaines):
            if t.group(0) not in ARGENT_SUR:
                trouves.append((item, var, t.group(0), "opération sur argent absente de la liste blanche"))
        for t in RE_STDLIB_ARGENT.finditer(sans_chaines):
            if t.group(1) not in STDLIB_ARGENT_SURE:
                trouves.append((item, var, t.group(0), "fonction de la bibliothèque standard sur l'argent absente de la liste blanche"))
    vus, uniques = set(), []  # un même opérateur signalé par les deux couches ne compte qu'une fois
    for t in trouves:
        if t[:3] not in vus:
            vus.add(t[:3])
            uniques.append(t)
    return uniques


def localiser(texte: str, item: str, var: str) -> tuple[int, ...]:
    lignes = texte.splitlines()
    ni = re.escape(item)
    decl = next((i for i, l in enumerate(lignes) if re.search(rf"(?:champ d'application|déclaration|scope|declaration)\s+(?:champ d'application\s+|scope\s+)?{ni}\b", l)), None)
    if decl is None:
        return ()
    if var:
        nv = re.escape(var.split(".")[0])
        cand = [i + 1 for i in range(decl, len(lignes))
                if re.search(rf"(?:définition|règle|definition|rule)\s+{nv}\b", lignes[i])]
        if cand:
            return tuple(cand)
    return (decl + 1,)


def controler(racine: Path, env: dict[str, str] | None = None, detecteur=detecter) -> list[Violation]:
    """Violations de tout le dépôt `racine`. Lève ChaineAbsente si la chaîne manque ou si un fichier ne compile pas."""
    catala, stdlib, run_env = chaine_catala(os.environ.copy() if env is None else env)
    portee, violations = perimetre_paie(racine, fichiers_catala(racine))
    refuses = {v.fichier for v in violations}  # un import hors projet ne compile pas : déjà signalé, pas recompilé
    fichiers = sorted(f for f in portee if f not in refuses)
    with ThreadPoolExecutor(max_workers=min(4, os.cpu_count() or 1)) as ex:
        sorties = list(ex.map(lambda f: code_type(catala, stdlib, run_env, racine, f, sorted(portee[f])), fichiers))
    violations = violations + controle_clerk_toml(racine) + controle_build_suivi(racine) + controle_liens_et_casse(racine)
    for rel, sortie in zip(fichiers, sorties):
        texte = (racine / rel).read_text(encoding="utf-8")
        m = RE_MODULE.search(texte)
        if LISTE_BLANCHE.get(rel) and m and m.group(1) == LISTE_BLANCHE[rel]:
            continue
        for item, var, op, expl in detecteur(sortie):
            violations.append(Violation(rel, item, var, op, expl, localiser(texte, item, var)))
    return violations


def main(argv: list[str]) -> int:
    racine = Path(argv[1]) if len(argv) > 1 else Path(__file__).resolve().parent.parent
    try:
        violations = controler(racine)
    except ChaineAbsente as e:
        print(f"ÉCHEC : contrôle des arrondis impossible : {e}", file=sys.stderr)
        return 2
    if violations:
        print("ARRONDI IMPLICITE interdit (ADR-0008) : calculer en décimal puis passer par une fonction de `Arrondis`.")
        for v in violations:
            print(f"  {v}")
        return 1
    n = len(perimetre_paie(racine, fichiers_catala(racine))[0])
    print(f"contrôle des arrondis : OK ({n} fichier(s) Catala typé(s), aucun arrondi implicite)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
