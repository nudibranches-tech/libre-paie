#!/usr/bin/env python3
"""Teste le contrôle « pas de taux en dur » : chaque fixture positive DOIT être refusée,
chaque fixture négative DOIT être acceptée, et une exception justifiée DOIT être honorée."""
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import controle_taux as c  # noqa: E402

FIXTURES = Path(__file__).resolve().parent / "fixtures-taux"


def place(racine: Path, fixture: Path) -> None:
    if fixture.suffix == ".rs":
        cible = racine / "crates" / "exemple" / "src" / "lib.rs"
    elif fixture.name.startswith("catala_rec_"):
        cible = racine / "regles" / "a" / "b" / "exemple.catala_fr"
    else:
        cible = racine / "regles" / "exemple.catala_fr"
    cible.parent.mkdir(parents=True, exist_ok=True)
    cible.write_text(fixture.read_text(encoding="utf-8"), encoding="utf-8")


def suivre(racine: Path) -> None:
    """Le contrôle ne lit que les fichiers suivis par git : on crée un dépôt et on indexe tout."""
    env = {"PATH": "/usr/bin:/bin", "HOME": str(racine), "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}
    subprocess.run(["git", "init", "-q", str(racine)], check=True, env=env)
    subprocess.run(["git", "-C", str(racine), "add", "-A", "-f"], check=True, env=env)


def resultat(fixture: Path, exceptions=()):
    with tempfile.TemporaryDirectory() as t:
        place(Path(t), fixture)
        suivre(Path(t))
        return c.controler(Path(t), list(exceptions))


class Fixtures(unittest.TestCase):
    def test_positives_refusees(self):
        fichiers = sorted((FIXTURES / "positive").iterdir())
        self.assertGreaterEqual(len(fichiers), 10)
        for f in fichiers:
            with self.subTest(f.name):
                self.assertTrue(resultat(f), f"{f.name} aurait dû être refusée")

    def test_negatives_acceptees(self):
        fichiers = sorted((FIXTURES / "negative").iterdir())
        self.assertGreaterEqual(len(fichiers), 4)
        for f in fichiers:
            with self.subTest(f.name):
                self.assertEqual(resultat(f), [])

    def test_exception_justifiee_honoree(self):
        f = FIXTURES / "positive" / "rust_entier_souligne.rs"
        exc = [("crates/exemple/src/lib.rs", re.compile(r"15_167"))]
        self.assertTrue(resultat(f))
        self.assertEqual(resultat(f, exc), [])

    def test_fichier_non_suivi_est_ignore_et_suivi_sous_build_est_refuse(self):
        with tempfile.TemporaryDirectory() as t:
            r = Path(t)
            place(r, FIXTURES / "negative" / "rust_propre.rs")
            suivre(r)
            # non suivi : ignoré, même fautif
            place2 = r / "regles" / "x.catala_fr"
            place2.parent.mkdir(parents=True)
            place2.write_text("```catala\ndéfinition t égal à 6,9 %\n```\n", encoding="utf-8")
            self.assertEqual(c.controler(r, []), [])
            # suivi sous un répertoire de build : anomalie
            b = r / "regles" / "_build" / "sub" / "y.txt"
            b.parent.mkdir(parents=True)
            b.write_text("x", encoding="utf-8")
            subprocess.run(["git", "-C", t, "add", "-f", "regles/_build/sub/y.txt"], check=True,
                           env={"PATH": "/usr/bin:/bin", "HOME": t, "GIT_CONFIG_GLOBAL": "/dev/null"})
            self.assertEqual([x[0] for x in c.controler(r, [])], ["regles/_build/sub/y.txt"])

    def test_code_engendre_exclu_et_seulement_lui(self):
        fautif = (FIXTURES / "positive" / "rust_entier_souligne.rs").read_text(encoding="utf-8")
        for rel, refuse in [("crates/paie-regles/src/gen/cotisations.rs", False),
                            ("crates/paie-regles/src/lib.rs", True),
                            ("crates/paie-regles/src/gen/sous/x.rs", True),
                            ("crates/paie-moteur/src/gen/x.rs", True)]:
            with self.subTest(rel), tempfile.TemporaryDirectory() as t:
                cible = Path(t) / rel
                cible.parent.mkdir(parents=True)
                cible.write_text(fautif, encoding="utf-8")
                suivre(Path(t))
                self.assertEqual(bool(c.controler(Path(t), [])), refuse)

    def test_depot_sans_git_est_un_echec(self):
        with tempfile.TemporaryDirectory() as t:
            with self.assertRaises(c.suivis.DepotIllisible):
                c.controler(Path(t), [])

    def test_exception_sans_justification_refusee(self):
        with self.assertRaises(SystemExit):
            c.charger_exceptions("crates/a/src/lib.rs:100")


if __name__ == "__main__":
    sys.exit(unittest.main(verbosity=1))
