#!/usr/bin/env python3
"""Contrôle « pas de taux en dur » (CLAUDE.md principe 2 ; ADR-0007).

Échoue si le code de production contient un littéral qui ressemble à un paramètre
réglementaire. Fichiers contrôlés (SUIVIS par git : `git ls-files`, jamais le disque ; fichiers suivis sous `_build`, `_target`,
`_targets` : refusés) :
  - `crates/*/src/**/*.rs`, hors blocs `#[cfg(test)] mod ... { }`, hors `tests.rs` et `tests/` ;
  - `regles/**/*.catala_*` (récursif), dans les blocs de code, hors scopes dont le nom commence par `Test`.
Neutralisés : les numéros de version `a.b.c` et les identifiants DSN exacts (`S21.G00.40`, `S21.G00.40.001`).
Exclu : UNIQUEMENT les fichiers `crates/paie-regles/src/gen/<module>.rs` (chemin exact, sans sous-dossier), le
code Rust ENGENDRÉ depuis `regles/` (ADR-0003). Cette exclusion n'est acceptable QUE parce que `just regles-derive`
(dans `just ci`, échec sans chaîne Catala) garantit que ce code est exactement la compilation de `regles/`, que ce
contrôle vérifie à la source ; un littéral ajouté à la main dans `src/gen/` fait échouer `regles-derive`
(`scripts/test_regles_rust.sh`). Si `regles-derive` quitte `just ci`, cette exclusion doit être retirée. Tout autre
fichier de `crates/paie-regles/src/`, un sous-dossier de `gen/` ou un `gen/` d'une autre crate reste contrôlé.
Motifs refusés :
  - littéral décimal (`0.069`, `1_0.5`, `69e-3`) ;
  - `Decimal::new(`, `dec!(` ;
  - chaîne contenant un décimal (`"0,069"`, `Decimal::from_str("0.069")`) ou un pourcentage (`"6,9 %"`) ;
  - entier d'au moins 3 chiffres (`1188`, `15_167`, `1000u32`) ;
  - Catala : `€`, `%`, décimal, entier d'au moins 3 chiffres.
Les exceptions justifiées sont dans `scripts/taux-exceptions.txt`.

LIMITES (le contrôle ne prouve PAS l'absence de taux en dur) :
  - il ne voit pas un paramètre calculé (`69 / 1000`, `3 * 23`), ni un petit entier de moins de
    3 chiffres, ni un littéral construit à l'exécution ;
  - il ne parcourt pas `build.rs`, `benches/`, `examples/`, `catala-rust/` ;
  - un littéral coupé sur deux lignes lui échappe ;
  - il ignore les chaînes brutes `r#"..."#` multi-lignes dans le calcul des blocs.
La revue (checklist-revue.d/pas-de-taux-en-dur.md) reste le contrôle de fond.

Usage : python3 -I -B controle_taux.py [racine]
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "lib"))
import suivis  # noqa: E402

RE_DECIMAL = re.compile(r"(?<![\w.])\d[\d_]*\.\d|(?<![\w.])\d[\d_]*[eE]-?\d")
RE_ENTIER = re.compile(r"(?<![\w.])\d(?:_?\d){2,}(?:[iu](?:8|16|32|64|128|size)|usize|isize)?(?![\w.])")
RE_CONSTRUCTEUR = re.compile(r"Decimal::new\s*\(|\bdec!\s*\(")
RE_CHAINE_VIRGULE = re.compile(r'"[^"\n]*\d,\d[^"\n]*"')
RE_CHAINE_POINT = re.compile(r'"[^"\n]*\d\.\d[^"\n]*"')
RE_CHAINE_POURCENT = re.compile(r'"[^"\n]*\d ?%[^"\n]*"')
RE_SRC_RUST = re.compile(r"crates/[^/]+/src/(?:.+/)?[^/]+\.rs")
# Exclusion justifiée en tête de fichier : valable seulement tant que `just regles-derive` est dans `just ci`.
RE_ENGENDRE = re.compile(r"crates/paie-regles/src/gen/[a-z0-9_]+\.rs")
RE_REGLES = re.compile(r"regles/(?:.+/)?[^/]+\.catala_[^/]*")
RE_VERSION = re.compile(r"\d+\.\d+\.\d+")
# Identifiant de bloc ou de rubrique DSN (`S21.G00.40`, `S21.G00.40.001`) : un nom de la norme, pas un
# nombre. Exact : un chiffre ou un point de plus (`S21.G00.40.5`) n'est pas un identifiant.
RE_ID_DSN = re.compile(r"(?<![\w.])S\d{2}\.G\d{2}\.\d{2}(?:\.\d{3})?(?![\w.])")
RE_CFG_TEST = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{")


def vues_rust(src: str) -> tuple[str, str]:
    """Retourne (sans commentaires, sans commentaires ni contenu de chaînes), même longueur."""
    a, b = list(src), list(src)
    i, n = 0, len(src)

    def blanc(k: int, v: int) -> None:
        for j in range(k, v):
            if src[j] != "\n":
                a[j] = " "
                b[j] = " "

    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            blanc(i, j)
            i = j
        elif src.startswith("/*", i):
            prof, j = 1, i + 2
            while j < n and prof:
                if src.startswith("/*", j):
                    prof, j = prof + 1, j + 2
                elif src.startswith("*/", j):
                    prof, j = prof - 1, j + 2
                else:
                    j += 1
            blanc(i, j)
            i = j
        elif c == "r" and re.match(r'r#*"', src[i : i + 8]) and not (i and (src[i - 1].isalnum() or src[i - 1] == "_")):
            m = re.match(r'r(#*)"', src[i:])
            fin = '"' + m.group(1)
            j = src.find(fin, i + len(m.group(0)))
            j = n if j < 0 else j + len(fin)
            for k in range(i + len(m.group(0)), max(i + len(m.group(0)), j - len(fin))):
                if src[k] != "\n":
                    b[k] = " "
            i = j
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            for k in range(i + 1, min(j, n)):
                if src[k] != "\n":
                    b[k] = " "
            i = j + 1
        elif c == "'":
            m = re.match(r"'(?:\\.[^']*|[^\\'])'", src[i:])
            if m:
                for k in range(i + 1, i + len(m.group(0)) - 1):
                    b[k] = " "
                i += len(m.group(0))
            else:
                i += 1
        else:
            i += 1
    return "".join(a), "".join(b)


def blocs_cfg_test(sans: str) -> list[tuple[int, int]]:
    blocs = []
    for m in RE_CFG_TEST.finditer(sans):
        prof, j = 1, m.end()
        while j < len(sans) and prof:
            prof += {"{": 1, "}": -1}.get(sans[j], 0)
            j += 1
        blocs.append((m.start(), j))
    return blocs


def controler_rust(rel: str, src: str) -> list[tuple[str, int, str]]:
    avec_chaines, sans = vues_rust(src)
    a, b = list(avec_chaines), list(sans)
    for d, f in blocs_cfg_test(sans):
        for k in range(d, f):
            if a[k] != "\n":
                a[k] = b[k] = " "
    avec_chaines, sans = "".join(a), "".join(b)
    trouvailles = []
    for n, (la, lb) in enumerate(zip(avec_chaines.split("\n"), sans.split("\n")), 1):
        la_v = RE_ID_DSN.sub("", RE_VERSION.sub("", la))
        lb_v = RE_ID_DSN.sub("", RE_VERSION.sub("", lb))
        if (
            RE_DECIMAL.search(lb_v)
            or RE_ENTIER.search(lb_v)
            or RE_CONSTRUCTEUR.search(lb_v)
            or RE_CHAINE_VIRGULE.search(la_v)
            or RE_CHAINE_POINT.search(la_v)
            or RE_CHAINE_POURCENT.search(la_v)
        ):
            trouvailles.append((rel, n, src.split("\n")[n - 1].strip()))
    return trouvailles


def controler_catala(rel: str, src: str) -> list[tuple[str, int, str]]:
    trouvailles, dans_code, scope_test = [], False, False
    for n, ligne in enumerate(src.split("\n"), 1):
        if ligne.lstrip().startswith("```"):
            dans_code = not dans_code and "catala" in ligne
            continue
        if not dans_code:
            continue
        code = ligne.split("#", 1)[0]
        m = re.match(r"\s*(?:déclaration\s+)?champ d'application\s+(\w+)", code)
        if m:
            scope_test = m.group(1).startswith("Test")
        if scope_test:
            continue
        if "€" in code or "%" in code or RE_DECIMAL.search(code) or re.search(r"\d[.,]\d", code) or RE_ENTIER.search(code):
            trouvailles.append((rel, n, ligne.strip()))
    return trouvailles


def charger_exceptions(texte: str) -> list[tuple[str, re.Pattern[str]]]:
    res = []
    for brut in texte.split("\n"):
        brut = brut.strip()
        if not brut or brut.startswith("#"):
            continue
        corps, sep, justification = brut.partition(" # ")
        if not sep or not justification.strip():
            raise SystemExit(f"exception sans justification : {brut!r}")
        chemin, _, motif = corps.partition(":")
        res.append((chemin, re.compile(motif)))
    return res


def controler(racine: Path, exceptions: list[tuple[str, re.Pattern[str]]]) -> list[tuple[str, int, str]]:
    trouvailles = []
    # Fichiers SUIVIS par git uniquement (jamais un parcours du disque) ; un fichier suivi sous un répertoire de
    # build de clerk est une anomalie signalée.
    noms = suivis.fichiers_suivis(racine)
    trouvailles += [(n, 0, "fichier suivi sous un répertoire de build (_build, _target, _targets)")
                    for n in suivis.sous_repertoire_de_build(noms)]
    for rel in noms:
        if RE_SRC_RUST.fullmatch(rel):
            if rel.rsplit("/", 1)[-1] == "tests.rs" or "/tests/" in rel or RE_ENGENDRE.fullmatch(rel):
                continue
            trouvailles += controler_rust(rel, (racine / rel).read_text(encoding="utf-8"))
        elif RE_REGLES.fullmatch(rel):
            trouvailles += controler_catala(rel, (racine / rel).read_text(encoding="utf-8"))
    return [t for t in trouvailles if not any(c == t[0] and m.search(t[2]) for c, m in exceptions)]


def main() -> int:
    ici = Path(__file__).resolve().parent
    racine = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ici.parent
    exc = charger_exceptions((ici / "taux-exceptions.txt").read_text(encoding="utf-8"))
    try:
        trouvailles = controler(racine, exc)
    except suivis.DepotIllisible as e:
        print(f"Contrôle « pas de taux en dur » : ÉCHEC, dépôt illisible : {e}", file=sys.stderr)
        return 2
    for rel, n, ligne in trouvailles:
        print(f"taux en dur : {rel}:{n}: {ligne}", file=sys.stderr)
    if trouvailles:
        print("Contrôle « pas de taux en dur » : ÉCHEC. Les paramètres vivent dans referentiel/.", file=sys.stderr)
        return 1
    print("Contrôle « pas de taux en dur » : OK.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
