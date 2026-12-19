#!/usr/bin/env python3
"""Teste le contrôle des arrondis implicites : chaque fixture positive DOIT être refusée (avec le bon
opérateur), chaque fixture négative DOIT être acceptée, l'absence de chaîne Catala DOIT échouer, et
retirer le détecteur DOIT faire échouer ces tests (test de mutation).
Ces tests exigent la chaîne Catala (CATALA_TOOLCHAIN ou OPAMROOT) : sans elle, ils échouent."""
import contextlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import controle_arrondis as c  # noqa: E402

DOSSIER = Path(__file__).resolve().parent
FIXTURES = DOSSIER / "fixtures-arrondis"
# fixture positive -> opérateurs typés qui doivent tous être signalés
ATTENDUS = {
    "produit_argent_decimal": ("*$.",),
    "division_argent_decimal": ("/$.",),
    "division_argent_entier": ("/$!",),
    "conversion_argent_de_decimal": ("to_mon_rat",),
    "fonction_hors_arrondis": ("*$.",),
    "module_arrondis_ailleurs": ("*$.",),
    "arrondi_de_argent": ("round_mon",),
    "entier_de_argent": ("to_int_mon", "to_mon_int"),
    "entier_de_decimal_puis_argent": ("to_mon_int",),
    "argent_de_entier": ("to_mon_int",),
    "stdlib_troncature": ("Money_fr.troncature",),
    "stdlib_arrondi_par_exces": ("Money_fr.arrondi_par_excès",),
    "stdlib_arrondi_par_defaut": ("Money_fr.arrondi_par_défaut",),
    "stdlib_arrondi_a_la_decimale": ("Money_fr.arrondi_à_la_décimale",),
    "stdlib_anglaise": ("Money_en.truncate",),
    # `clerk` compile ces fichiers (dossiers préfixés, double extension) : tous sont contrôlés
    "fichier_markdown": ("*$.",),
    "repertoire_souligne": ("*$.",),
    "repertoire_cache": ("*$.",),
    "repertoire_target": ("repertoire_build",),
    "repertoire_targets": ("repertoire_build",),
    "build_sous_dossier_suivi": ("repertoire_build",),
    "build_suivi_non_catala": ("repertoire_build",),
    # clerk.toml qui n'est pas exactement la liste blanche
    "clerk_build_dir_redefini": ("clerk.toml:project.build_dir",),
    "clerk_target_dir_redefini": ("clerk.toml:project.target_dir",),
    "clerk_exclude_dirs": ("clerk.toml:project.exclude_dirs",),
    "clerk_catala_exe": ("clerk.toml:project.catala_exe",),
    "clerk_catala_opts": ("clerk.toml:project.catala_opts",),
    "clerk_regle_perso": ("clerk.toml:rule",),
    "clerk_racine_fixtures_taux": ("clerk.toml:chemin",),
    "clerk_racine_conforme": ("clerk.toml:chemin",),
    "clerk_casse_majuscule": ("clerk.toml:chemin",),
    "clerk_dans_catala_rust": ("clerk.toml:chemin",),
    # le projet de paie n'importe rien de catala-rust, ne l'inclut pas, et une copie de son exemple dans regles/ est refusée
    "catala_rust_copie_dans_regles": ("*$.",),
    "clerk_include_catala_rust": ("clerk.toml:project.include_dirs",),
    "import_depuis_catala_rust": ("import_hors_projet",),
    # `clerk` compile ces chemins : tout regles/** est soumis à la règle, quelles que soient casse et profondeur
    "sous_dossier_profond": ("*$.",),
    "casse_dossier_majuscule": ("*$.", "clerk.toml:target.modules"),
    "clerk_modules_hors_liste": ("clerk.toml:target.modules",),
    "collision_de_casse": ("*$.", "casse_ambigue"),
    "lien_symbolique_dossier": ("lien_symbolique",),
    "lien_symbolique_fichier": ("lien_symbolique",),
    "lien_symbolique_hors_regles": ("lien_symbolique",),
    "clerk_cle_inconnue": ("clerk.toml:project.extra",),
    "clerk_include_dirs_elargi": ("clerk.toml:project.include_dirs",),
    "clerk_variables": ("clerk.toml:variables",),
    "clerk_backends": ("clerk.toml:target.backends",),
}
# Sorties typées synthétiques : (ligne, opérateur attendu). Chaque motif explicite doit être exercé.
SYNTHETIQUES = [
    ("x *$. y", "*$."), ("x /$. y", "/$."), ("x /$! y", "/$!"), ("to_mon_rat x", "to_mon_rat"),
    ("to_mon_int x", "to_mon_int"), ("to_mon x", "to_mon"), ("round_mon x", "round_mon"),
    ("to_int_mon x", "to_int_mon"), ("Money_fr.troncature x", "Money_fr.troncature"),
    ("Money_en.round_to_decimal x", "Money_en.round_to_decimal"),
    ("Money_internal.round_to_decimal x", "Money_internal.round_to_decimal"),
    ("(a * b)", "*"), ("(a / b)", "/"),
]
SURES = ["a +$ b", "a -$ b", "a *$! b", "a /$ b", "to_rat_mon a", "Money_fr.min a b", "Money_fr.somme l",
         "a /^ b", "a *. b", "a /. b", "to_int_rat a", "to_rat_int a"]
JAMAIS = re.compile(r"(?!x)x")


CLERK_PAIE = """[project]
name = "libre-paie-regles"
include_dirs = ["legal", "syntec", "conges", "tests"]

[[target]]
name = "regles"
modules = ["Arrondis"]
backends = ["ocaml"]
tests = ["tests/"]
"""


def git(racine: Path, *args: str) -> None:
    env = {"PATH": "/usr/bin:/bin", "HOME": str(racine), "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}
    subprocess.run(["git", "-C", str(racine), *args], check=True, env=env, capture_output=True)


@contextlib.contextmanager
def materialiser(fixture: Path):
    """Copie la fixture dans un dépôt git temporaire : retire le suffixe `.fixture` et remplace le préfixe `@` des
    dossiers par `_` (`@build` -> `_build`) et retire le préfixe `%` (`%Legal` -> `Legal`, pour stocker deux dossiers qui ne
    diffèrent que par la casse sans collision dans le dépôt). Stockées ainsi, elles ne sont jamais vues comme du Catala, du
    clerk.toml ou un répertoire de build par les contrôles lancés sur le dépôt."""
    with tempfile.TemporaryDirectory() as t:
        for f in fixture.rglob("*.fixture"):
            rel = f.relative_to(fixture).with_suffix("")
            lien = rel.suffix == ".lien"  # `x.lien.fixture` : contenu = cible d'un lien symbolique `x`
            if lien:
                rel = rel.with_suffix("")
            cible = Path(t).joinpath(*[("_" + x[1:]) if x.startswith("@") else x[1:] if x.startswith("%") else x for x in rel.parts])
            cible.parent.mkdir(parents=True, exist_ok=True)
            if lien:
                cible.symlink_to(f.read_text(encoding="utf-8").strip())
            else:
                shutil.copyfile(f, cible)
        defaut = Path(t) / "regles" / "clerk.toml"
        if not defaut.exists():  # le projet de paie existe toujours : son clerk.toml (liste blanche) définit le périmètre
            defaut.parent.mkdir(parents=True, exist_ok=True)
            defaut.write_text(CLERK_PAIE, encoding="utf-8")
        git(Path(t), "init", "-q")
        git(Path(t), "add", "-A", "-f")
        yield Path(t)


def verifier(fixture: Path, detecteur=c.detecter):
    with materialiser(fixture) as racine:
        return c.controler(racine, detecteur=detecteur)


def positives_non_refusees(detecteur) -> list[str]:
    """Noms des fixtures positives que le contrôle n'a PAS refusées avec le bon opérateur."""
    ratees = []
    for d in sorted((FIXTURES / "positive").iterdir()):
        ops = {v.operateur for v in verifier(d, detecteur)}
        if not set(ATTENDUS[d.name]) <= ops:
            ratees.append(d.name)
    return ratees


def detecteur_retire(_sortie):
    return []


class Fixtures(unittest.TestCase):
    def test_toutes_les_positives_sont_attendues(self):
        self.assertEqual(sorted(p.name for p in (FIXTURES / "positive").iterdir()), sorted(ATTENDUS))

    def test_positives_refusees(self):
        self.assertEqual(positives_non_refusees(c.detecter), [])

    def test_negatives_acceptees(self):
        negatives = sorted((FIXTURES / "negative").iterdir())
        self.assertGreaterEqual(len(negatives), 6)
        for d in negatives:
            with self.subTest(d.name):
                self.assertEqual([str(v) for v in verifier(d)], [])

    def test_localisation(self):
        (v,) = verifier(FIXTURES / "positive" / "fonction_hors_arrondis")
        self.assertEqual((v.fichier, v.item, v.lignes), ("regles/legal/exemple.catala_fr", "prorata", (8,)))


class Mutation(unittest.TestCase):
    def test_sans_detecteur_les_positives_passent_donc_le_test_echoue(self):
        # Mutant : on retire le détecteur. Les fixtures positives ne sont plus refusées : c'est ce que
        # `test_positives_refusees` détecte. Si ce test échoue, le contrôle ne protège plus rien.
        attendu = sorted(n for n, ops in ATTENDUS.items() if any(not o.startswith("clerk.toml:") and o not in ("repertoire_build", "import_hors_projet", "lien_symbolique", "casse_ambigue") for o in ops))
        self.assertEqual(sorted(positives_non_refusees(detecteur_retire)), attendu)

    def _sans_couche(self, nom: str, motif):
        saved = getattr(c, nom)
        setattr(c, nom, lambda racine: [])
        try:
            ratees = positives_non_refusees(c.detecter)
        finally:
            setattr(c, nom, saved)
        self.assertEqual(sorted(ratees), sorted(n for n, ops in ATTENDUS.items() if any(motif(o) for o in ops)))

    def test_sans_controle_clerk_toml_les_fixtures_clerk_passent(self):
        self._sans_couche("controle_clerk_toml", lambda o: o.startswith("clerk.toml:"))

    def test_sans_controle_build_suivi_les_fixtures_build_passent(self):
        self._sans_couche("controle_build_suivi", lambda o: o == "repertoire_build")

    def test_chaque_motif_explicite_est_exerce(self):
        # Mutation d'un motif : couche 2 coupée, on garde un seul motif explicite à la fois ; chacun doit
        # détecter au moins une sortie synthétique, sinon sa suppression passerait inaperçue.
        c0 = (c.OPERATEURS_INTERDITS, c.RE_OPERATEUR_ARGENT, c.RE_STDLIB_ARGENT)
        try:
            c.RE_OPERATEUR_ARGENT = c.RE_STDLIB_ARGENT = JAMAIS
            for motif in c0[0]:
                c.OPERATEURS_INTERDITS = [motif]
                with self.subTest(motif[0].pattern):
                    vus = {t[2] for ligne, _ in SYNTHETIQUES for t in c.detecter(ligne)}
                    self.assertTrue(vus, "motif jamais exercé")
        finally:
            c.OPERATEURS_INTERDITS, c.RE_OPERATEUR_ARGENT, c.RE_STDLIB_ARGENT = c0

    def test_liste_blanche_rattrape_un_operateur_inconnu(self):
        c0 = c.OPERATEURS_INTERDITS
        try:
            c.OPERATEURS_INTERDITS = []  # couche 1 coupée : seule la liste blanche travaille
            for ligne, op in [("x *$? y", "*$?"), ("to_mon_futur x", "to_mon_futur"), ("round_mon x", "round_mon"),
                              ("Money_fr.inconnue x", "Money_fr.inconnue"), ("Money_en.round_to_decimal x", "Money_en.round_to_decimal")]:
                with self.subTest(ligne):
                    self.assertIn(op, [t[2] for t in c.detecter(ligne)])
            for ligne in SURES:
                with self.subTest(ligne):
                    self.assertEqual(c.detecter(ligne), [])
        finally:
            c.OPERATEURS_INTERDITS = c0

    def test_detecter_sur_sortie_synthetique(self):
        for ligne, op in SYNTHETIQUES:
            with self.subTest(ligne):
                self.assertIn(op, [t[2] for t in c.detecter(ligne)])
        for ligne in SURES:
            with self.subTest(ligne):
                self.assertEqual(c.detecter(ligne), [])


class ChaineEtErreurs(unittest.TestCase):
    def test_chaine_absente_est_un_echec(self):
        r = subprocess.run([sys.executable, "-I", "-B", str(DOSSIER / "controle_arrondis.py"), str(FIXTURES / "negative" / "appel_arrondis")],
                           env={"PATH": "/usr/bin:/bin"}, capture_output=True, text=True, check=False)
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertIn("ÉCHEC", r.stderr)

    def test_chaine_invalide_est_un_echec(self):
        with self.assertRaises(c.ChaineAbsente):
            c.chaine_catala({"CATALA_TOOLCHAIN": "/nexiste/pas"})
        with self.assertRaises(c.ChaineAbsente):
            c.chaine_catala({})

    def test_fichier_qui_ne_compile_pas_est_un_echec(self):
        with tempfile.TemporaryDirectory() as t:
            f = Path(t) / "regles" / "legal" / "casse.catala_fr"
            f.parent.mkdir(parents=True)
            (Path(t) / "regles" / "clerk.toml").write_text(CLERK_PAIE, encoding="utf-8")
            f.write_text("> Module Casse\n\n```catala-metadata\ndéclaration x contenu argent égal à y\n```\n", encoding="utf-8")
            git(Path(t), "init", "-q")
            git(Path(t), "add", "-A")
            with self.assertRaises(c.ChaineAbsente):
                c.controler(Path(t))

    def test_perimetre_tout_fichier_catala_suivi_sans_exclusion_de_chemin(self):
        with tempfile.TemporaryDirectory() as t:
            r = Path(t)
            suivis = ["regles/_target/a.catala_fr", "regles/_targets/a.catala_fr", "regles/_prive/a.catala_fr",
                      "regles/.cache/a.catala_fr", "regles/x/b.catala_fr.md", "regles/x/c.catala_en", "autre/d.catala_pl",
                      "_build/a.catala_fr", "regles/_build/sub/a.catala_fr", "scripts/fixtures-taux/z.catala_fr"]
            ignores = ["regles/x/f.catala_fr@test", "regles/x/g.txt", "regles/x/h.catala_fr.bak"]
            non_suivis = ["regles/x/non_suivi.catala_fr"]
            for n in suivis + ignores + non_suivis:
                (r / n).parent.mkdir(parents=True, exist_ok=True)
                (r / n).write_text("> Module M\n", encoding="utf-8")
            git(r, "init", "-q")
            git(r, "add", "-f", *(suivis + ignores))
            self.assertEqual(c.fichiers_catala(r), sorted(suivis))

    def test_perimetre_tout_regles_et_imports(self):
        with tempfile.TemporaryDirectory() as t:
            r = Path(t)
            dessin = {
                "regles/clerk.toml": CLERK_PAIE,
                "regles/legal/a.catala_fr": "> Module A\n\n> Usage de B\n",
                "regles/syntec/b.catala_fr": "> Module B\n",
                "regles/legal/sous/c.catala_fr": "> Module C\n",       # profondeur quelconque
                "regles/Legal/d.catala_fr": "> Module D\n",            # casse quelconque
                "regles/_calc/e.catala_fr": "> Module E\n",
                "catala-rust/ex/paie.catala_fr": "> Module Paie\n",   # autre projet
                "regles/syntec/f.catala_fr": "> Module F\n\n> Usage de Paie\n",
                "regles/legal/g.catala_fr": "> Module G\n\n> Inclusion: ../../catala-rust/ex/paie.catala_fr\n",
            }
            for n, texte in dessin.items():
                (r / n).parent.mkdir(parents=True, exist_ok=True)
                (r / n).write_text(texte, encoding="utf-8")
            git(r, "init", "-q")
            git(r, "add", "-A", "-f")
            portee, violations = c.perimetre_paie(r, c.fichiers_catala(r))
            self.assertEqual(sorted(portee), sorted(n for n in dessin if n.startswith("regles/") and n.endswith(".catala_fr")))
            self.assertEqual(sorted((v.fichier, v.operateur) for v in violations),
                             [("regles/legal/g.catala_fr", "import_hors_projet"), ("regles/syntec/f.catala_fr", "import_hors_projet")])

    def test_collisions_de_casse_et_liens(self):
        self.assertEqual(c.suivis.collisions_de_casse(["a/B/x", "a/b/y"]), [("a/B", "a/b")])
        self.assertEqual(c.suivis.collisions_de_casse(["a/b/x", "a/b/y"]), [])

    def test_exemple_catala_rust_reel_du_depot_est_hors_perimetre(self):
        racine = DOSSIER.parent
        if not (racine / "catala-rust" / "exemples" / "paie" / "paie.catala_fr").exists():
            self.skipTest("catala-rust absent de cette arborescence")
        portee, _ = c.perimetre_paie(racine, c.fichiers_catala(racine))
        self.assertFalse([f for f in portee if f.startswith("catala-rust/")])

    def test_liste_des_fichiers_suivis_fournie_par_la_ci(self):
        # Dans le bac à sable, git ne marche pas : internal-ci.sh monte la liste (CI_FICHIERS_SUIVIS).
        with tempfile.TemporaryDirectory() as t:
            r = Path(t)
            (r / "regles").mkdir()
            (r / "regles" / "a.catala_fr").write_text("> Module A\n", encoding="utf-8")
            (r / "regles" / "b.catala_fr").write_text("> Module B\n", encoding="utf-8")
            liste = r / "liste.lst"
            liste.write_bytes(b"100644 blob 0123456789abcdef0123456789abcdef01234567\tregles/a.catala_fr\x00120000 blob 0123456789abcdef0123456789abcdef01234567\tregles/lien\x00")
            sv = c.suivis.fichiers_suivis(r, {"CI_FICHIERS_SUIVIS": str(liste)})
            self.assertEqual(sv, ["regles/a.catala_fr"])
            self.assertEqual(c.suivis.liens_symboliques(r, {"CI_FICHIERS_SUIVIS": str(liste)}), ["regles/lien"])

    def test_depot_sans_git_est_un_echec(self):
        with tempfile.TemporaryDirectory() as t:
            with self.assertRaises(c.ChaineAbsente):
                c.controler(Path(t))

    def test_sans_dossier_regles_rien_a_controler(self):
        with tempfile.TemporaryDirectory() as t:
            git(Path(t), "init", "-q")
            self.assertEqual(c.controler(Path(t)), [])


if __name__ == "__main__":
    unittest.main()
