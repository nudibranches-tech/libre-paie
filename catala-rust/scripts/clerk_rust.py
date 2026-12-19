#!/usr/bin/env python3
"""Rejoue les tests Catala (`#[test]`) avec le backend Rust et les compare à
l'interpréteur Catala.

`clerk` 1.3.2 ne sait pas charger de backend externe (ses backends sont codés
en dur). Ce script fait donc ce que fait `clerk test --backend <b>` :

1. pour chaque fichier qui contient des champs d'application `#[test]`, il
   compile le fichier avec `catala rust --autotest` : l'option `--autotest`
   exécute l'interpréteur pendant la compilation et ajoute au code engendré
   une assertion par valeur de sortie (« inconsistency between interpreter and
   runtime ») ;
2. il compile les modules dont dépend le fichier, puis un exécutable Rust par
   fichier ;
3. il exécute chaque test et compte les lignes `[RESULT] … executed
   successfully.`, comme clerk ;
4. il exécute aussi chaque test avec l'interpréteur (`catala interpret`) et
   compare les deux issues : succès des deux côtés, ou échec des deux côtés
   avec la même erreur.

Usage : clerk_rust.py [--travail DIR] [--jobs N] [--rapport FICHIER] CHEMIN...

Les commandes `catala` et `clerk` se règlent avec les variables
d'environnement CATALA et CLERK (voir env.sh).
"""

import argparse
import concurrent.futures
import os
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
GREFFON = RACINE / "plugin" / "_build" / "default"
CATALA = shlex.split(os.environ.get("CATALA", "catala"))
CLERK = shlex.split(os.environ.get("CLERK", "clerk"))
DUNE = shlex.split(os.environ.get("DUNE", "dune"))

EXTENSIONS = (".catala_en", ".catala_fr", ".catala_pl")

# Classes d'erreurs : message du runtime OCaml (et du nôtre) → nom court.
ERREURS = [
    ("assertion failed", "AssertionFailed"),
    ("an assertion doesn't hold", "AssertionFailed"),
    ("no applicable rule to define this variable", "NoValue"),
    ("conflict between multiple valid consequences", "Conflict"),
    ("denominator in a division", "DivisionByZero"),
    ("the list was empty", "ListEmpty"),
    ("different lengths", "NotSameLength"),
    ("uncomparable types", "UncomparableValues"),
    ("impossible", "Impossible"),
    ("ambiguous", "DateError"),
    ("not a valid date", "DateError"),
    ("dividing durations", "DateError"),
    ("overflow", "Overflow"),
]


def classe_erreur(texte):
    t = texte.lower()
    for motif, nom in ERREURS:
        if motif.lower() in t:
            return nom
    return "Autre"


def lancer(cmd, cwd, timeout=600):
    try:
        p = subprocess.run(
            cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout
        )
        return p.returncode, p.stdout + p.stderr
    except subprocess.TimeoutExpired:
        return 124, "délai dépassé"


def scopes_de_test(source):
    noms = []
    lignes = source.splitlines()
    attente = False
    for ligne in lignes:
        s = ligne.strip()
        if s.startswith("#[test]"):
            attente = True
            s = s[len("#[test]"):].strip()
            if not s:
                continue
        if attente and s:
            m = re.match(
                r"(?:declaration\s+scope|déclaration\s+champ\s+d'application)\s+([\w']+)",
                s,
            )
            if m:
                noms.append(m.group(1))
            attente = False
    return noms


def scopes_test_scope(source):
    """Champs d'application rejoués par `catala test-scope X` dans les blocs
    `catala-test-cli` : ce sont les tests de non-régression historiques de
    Catala, dont beaucoup attendent une erreur à l'exécution."""
    return list(dict.fromkeys(re.findall(r"^\$ catala test-scope\s+([\w']+)", source, re.M)))


def marquer_tests(source, noms):
    """Ajoute `#[test]` devant la déclaration des champs d'application `noms`."""
    lignes = source.splitlines(keepends=True)
    sortie = []
    for i, ligne in enumerate(lignes):
        m = re.match(
            r"\s*(?:declaration\s+scope|déclaration\s+champ\s+d'application)\s+([\w']+)",
            ligne,
        )
        if m and m.group(1) in noms:
            prec = next((l.strip() for l in reversed(lignes[:i]) if l.strip()), "")
            if not prec.endswith("#[test]"):
                sortie.append("#[test]\n")
        sortie.append(ligne)
    return "".join(sortie)


def nom_module(source):
    m = re.search(r"^>\s*(?:Module|Module)\s+([\w]+)", source, re.M)
    return m.group(1) if m else None


def dependances(fichier, inclus):
    """Fichiers des modules utilisés (transitivement), dans l'ordre."""
    vus = []
    a_voir = [fichier]
    while a_voir:
        f = a_voir.pop()
        src = f.read_text(encoding="utf-8", errors="replace")
        for m in re.finditer(r"^>\s*(?:Using|Usage de|Usage)\s+([\w]+)", src, re.M):
            nom = m.group(1).lower()
            trouve = None
            for d in [f.parent] + inclus:
                for ext in EXTENSIONS:
                    c = d / (nom + ext)
                    if c.exists():
                        trouve = c
                        break
                if trouve:
                    break
            if trouve and trouve not in vus and trouve != fichier:
                vus.append(trouve)
                a_voir.append(trouve)
    return vus


def preparer(travail):
    travail.mkdir(parents=True, exist_ok=True)
    if not (travail / "_build" / "libcatala").exists():
        (travail / "clerk.toml").write_text('[project]\ninclude_dirs = ["."]\n')
        code, out = lancer(CLERK + ["start"], travail)
        if code != 0:
            sys.exit("clerk start a échoué :\n" + out)
    code, out = lancer(DUNE + ["build", "--root", ".", "./rust.cmxs"], RACINE / "plugin")
    if code != 0:
        sys.exit("construction du greffon impossible :\n" + out)
    crate = travail / "banc"
    (crate / "src" / "bin").mkdir(parents=True, exist_ok=True)
    (crate / "Cargo.toml").write_text(
        f"""[package]
name = "banc"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]

[dependencies]
catala-runtime = {{ path = "{RACINE / 'runtime'}" }}
catala-stdlib = {{ path = "{RACINE / 'stdlib'}" }}
"""
    )
    (crate / "src" / "lib.rs").write_text("")
    for f in (crate / "src" / "bin").glob("*.rs"):
        f.unlink()
    gen = travail / "gen"
    if gen.exists():
        shutil.rmtree(gen)
    gen.mkdir()
    return crate


def generer(travail, proj, ident, fichier, inclus):
    """Engendre le Rust d'un fichier de test et de ses dépendances.

    `fichier` est relatif au projet clerk `proj`, où s'exécute catala."""
    dossier = travail / "gen" / ident
    dossier.mkdir(parents=True, exist_ok=True)
    flags = ["--plugin-dir", str(GREFFON)]
    for d in [fichier.parent] + inclus:
        flags += ["-I", str(d)]
    mods = []
    for dep in dependances(proj / fichier, inclus):
        dep = dep.relative_to(proj)
        src = (proj / dep).read_text(encoding="utf-8", errors="replace")
        nom = nom_module(src)
        if nom is None:
            return None, f"dépendance sans module : {dep}"
        if re.search(r"^>\s*Module\s+\w+\s+external", src, re.M):
            return None, f"Backend Rust : construction non prise en charge : module externe {nom} (implémentation OCaml/C/Python seulement)"
        sortie = dossier / (nom.lower() + ".rs")
        code, out = lancer(CATALA + ["rust"] + flags + [str(dep), "-o", str(sortie)], proj)
        if code != 0:
            return None, out
        mods.append(nom.lower())
    sortie = dossier / "principal.rs"
    code, out = lancer(
        CATALA + ["rust", "--autotest"] + flags + [str(fichier), "-o", str(sortie)], proj
    )
    if code != 0:
        return None, out
    texte = sortie.read_text()
    if "pub fn run_tests" not in texte:
        return None, "aucun test engendré"
    principal = nom_module((proj / fichier).read_text(encoding="utf-8", errors="replace"))
    lignes = []
    for m in mods:
        lignes.append(f'#[path = "{dossier / (m + ".rs")}"]\nmod {m};')
    nom_principal = principal.lower() if principal else "principal_"
    if nom_principal in mods:
        nom_principal = "principal_"
    lignes.append(f'#[path = "{sortie}"]\nmod {nom_principal};')
    lignes.append(
        "fn main() {\n"
        "    let args: Vec<String> = std::env::args().skip(1).collect();\n"
        f"    std::process::exit({nom_principal}::run_tests(&args));\n"
        "}\n"
    )
    return "\n".join(lignes), ""


def interpreter(travail, fichier, inclus, scope):
    flags = []
    for d in [fichier.parent] + inclus:
        flags += ["-I", str(d)]
    code, out = lancer(
        CATALA + ["interpret", str(fichier), "--scope=" + scope] + flags, travail
    )
    return code == 0, out


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("chemins", nargs="+", type=Path)
    ap.add_argument("--travail", type=Path, default=Path("_build_rust"))
    ap.add_argument("--jobs", type=int, default=os.cpu_count() or 4)
    ap.add_argument("--rapport", type=Path)
    ap.add_argument(
        "--test-scope",
        action="store_true",
        help="rejoue aussi les champs d'application des commandes `catala test-scope`",
    )
    ap.add_argument("-I", dest="inclus", action="append", type=Path, default=[])
    args = ap.parse_args()
    travail = args.travail.resolve()
    inclus = [d.resolve() for d in args.inclus]

    fichiers = []
    for c in args.chemins:
        c = c.resolve()
        if c.is_dir():
            fichiers += sorted(p for p in c.rglob("*") if p.suffix in EXTENSIONS)
        else:
            fichiers.append(c)
    tests = []
    for f in fichiers:
        if "_build" in f.parts:
            continue
        src = f.read_text(encoding="utf-8", errors="replace")
        noms = scopes_de_test(src)
        cli = [n for n in scopes_test_scope(src) if n not in noms] if args.test_scope else []
        if noms or cli:
            tests.append((f, noms + cli, cli))

    crate = preparer(travail)
    resultats = {}

    # Chaque répertoire de test devient un projet clerk distinct dans
    # travail/cas/ (deux répertoires peuvent définir le même module) ; la
    # bibliothèque standard déjà compilée y est partagée par lien symbolique.
    copies = {}
    cas = travail / "cas"
    if cas.exists():
        shutil.rmtree(cas)
    cas.mkdir()
    tests_copies = []
    for f, noms, cli in tests:
        d = f.parent
        if d not in copies:
            cle = f"d{len(copies):03d}"
            proj = cas / cle
            shutil.copytree(d, proj, ignore=shutil.ignore_patterns("_build*", "_targets", "clerk.toml"))
            (proj / "clerk.toml").write_text('[project]\ninclude_dirs = ["."]\n')
            (proj / "_build").mkdir(exist_ok=True)
            (proj / "_build" / "libcatala").symlink_to(travail / "_build" / "libcatala")
            copies[d] = proj
        if cli:
            c = copies[d] / f.name
            c.write_text(marquer_tests(c.read_text(encoding="utf-8", errors="replace"), cli))
        tests_copies.append((f, copies[d], noms, cli))
    # Modules utilisés : compilés en OCaml par clerk pour l'interpréteur.
    cibles = []
    for f, proj, noms, _ in tests_copies:
        for dep in dependances(proj / f.name, []):
            nom = nom_module(dep.read_text(encoding="utf-8", errors="replace"))
            if nom:
                c = (proj, str(dep.parent.relative_to(proj) / "ocaml" / (nom + ".cmxs")))
                if c not in cibles:
                    cibles.append(c)
    for proj, c in cibles:
        lancer(CLERK + ["build", c], proj)

    def etape_generation(i_f):
        i, (f, proj, noms, cli) = i_f
        ident = f"t{i:03d}"
        src, err = generer(travail, proj, ident, Path(f.name), inclus)
        return ident, f, proj, noms, cli, src, err

    with concurrent.futures.ThreadPoolExecutor(args.jobs) as ex:
        gens = list(ex.map(etape_generation, enumerate(tests_copies)))
    for ident, f, proj, noms, cli, src, err in gens:
        if src is not None:
            (crate / "src" / "bin" / f"{ident}.rs").write_text(src)
        resultats[ident] = {"fichier": f, "proj": proj, "scopes": noms, "cli": cli, "generation": err}

    cible = Path(os.environ.get("CARGO_TARGET_DIR", crate / "target")) / "debug"
    # Un exécutable laissé par un passage précédent ferait passer pour réussi
    # un test dont la compilation échoue maintenant : on les supprime tous
    # avant de compiler. Un exécutable absent après la compilation est un
    # échec du test.
    if cible.is_dir():
        for f in cible.iterdir():
            if re.fullmatch(r"t\d{3}(\.d)?", f.name) and f.is_file():
                f.unlink()
    lancer(["cargo", "build", "--keep-going", "--bins"], crate, timeout=7200)

    def etape_execution(ident):
        r = resultats[ident]
        f = r["fichier"]
        bin_ = cible / ident
        rust = {}
        if r["generation"]:
            r["etat"] = "génération"
        elif not bin_.exists():
            r["etat"] = "compilation"
            _, out = lancer(["cargo", "build", "--bin", ident], crate)
            r["compilation"] = "\n".join(
                l for l in out.splitlines() if l.startswith("error")
            )[:2000]
        else:
            r["etat"] = "exécuté"
            _, out = lancer([str(bin_), "--test"], travail, timeout=300)
            for ligne in out.splitlines():
                m = re.search(r"Scope (\S+) executed successfully", ligne)
                if m:
                    rust[m.group(1)] = (True, "")
                m = re.search(r"\[ERROR\]\S* Scope (\S+): (.*)", ligne)
                if m:
                    rust[m.group(1)] = (False, m.group(2))
        r["rust"] = rust
        interp = {}
        for s in r["scopes"]:
            ok, out = interpreter(r["proj"], Path(f.name), inclus, s)
            interp[s] = (ok, out)
        r["interp"] = interp
        return ident

    with concurrent.futures.ThreadPoolExecutor(args.jobs) as ex:
        list(ex.map(etape_execution, resultats.keys()))

    # Bilan par champ d'application de test.
    bilan = {"accord": 0, "accord_echec": 0, "desaccord": 0, "non_compile": 0, "rejete": 0}
    lignes = []
    for ident, r in sorted(resultats.items()):
        rel = r["fichier"].name
        for c in args.chemins:
            c = c.resolve()
            base = c.parent if c.is_dir() else c.parent
            if base in r["fichier"].parents:
                rel = str(r["fichier"].relative_to(base))
                break
        for s in r["scopes"]:
            origine = "test-scope" if s in r["cli"] else "#[test]"
            i_ok, i_out = r["interp"][s]
            if r["etat"] == "génération" and not i_ok and "Backend Rust" not in (r.get("generation") or ""):
                bilan["rejete"] += 1
                detail = next((l.strip("│ ") for l in i_out.splitlines() if l.strip("│ ") and "ERROR" not in l), "")
                lignes.append(f"| {rel} | {s} | {origine} | erreur | - | REJETÉ PAR CATALA | {detail[:160]} |")
                continue
            if r["etat"] != "exécuté":
                bilan["non_compile"] += 1
                detail = r.get("generation") or r.get("compilation") or ""
                detail = detail.strip().splitlines()
                detail = next((l for l in detail if "rror" in l or "non prise" in l), detail[0] if detail else "")
                lignes.append(f"| {rel} | {s} | {origine} | {'ok' if i_ok else 'erreur'} | {r['etat']} | ÉCHEC | {detail[:160]} |")
                continue
            r_ok, r_msg = r["rust"].get(s, (False, "absent de la sortie"))
            if i_ok and r_ok:
                bilan["accord"] += 1
                verdict, detail = "OK", ""
            elif not i_ok and not r_ok and classe_erreur(i_out) == classe_erreur(r_msg):
                bilan["accord_echec"] += 1
                verdict, detail = "OK", f"échec attendu ({classe_erreur(r_msg)})"
            else:
                bilan["desaccord"] += 1
                verdict = "ÉCHEC"
                detail = f"interp={classe_erreur(i_out) if not i_ok else 'ok'} rust={r_msg[:120] if not r_ok else 'ok'}"
            lignes.append(
                f"| {rel} | {s} | {origine} | {'ok' if i_ok else 'erreur'} | {'ok' if r_ok else 'erreur'} | {verdict} | {detail} |"
            )
    total = sum(bilan.values())
    rapport = [
        f"Fichiers avec des tests : {len(resultats)} ; champs d'application de test : {total}",
        f"- accord, succès des deux côtés : {bilan['accord']}",
        f"- accord, même erreur des deux côtés : {bilan['accord_echec']}",
        f"- désaccord : {bilan['desaccord']}",
        f"- non engendré ou non compilé en Rust : {bilan['non_compile']}",
        f"- fichier refusé par l'interpréteur Catala 1.3.2 lui-même (hors périmètre du backend) : {bilan['rejete']}",
        "",
        "| Fichier | Test | Origine | Interpréteur | Rust | Verdict | Détail |",
        "|---|---|---|---|---|---|---|",
    ] + lignes
    texte = "\n".join(rapport) + "\n"
    if args.rapport:
        args.rapport.write_text(texte)
    print("\n".join(rapport[:6]))
    sys.exit(0 if bilan["desaccord"] == 0 and bilan["non_compile"] == 0 else 1)


if __name__ == "__main__":
    main()
