#!/usr/bin/env python3
"""Exporte en JSON (stdout) les fixtures des tests du validateur Python et ses verdicts.

Usage : python3 -I -B scripts/exporte-corpus-referentiel.py

Rejoue `scripts/tests/test_verifie_referentiel.py` en enregistrant, pour chaque appel au validateur,
les fichiers fournis, le nombre d'erreurs et les statuts dérivés. Le test différentiel de la crate
`paie-referentiel` rejoue le même corpus avec l'implémentation Rust et compare les verdicts.
"""
import importlib.util
import json
import sys
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[1]


def charge(chemin, nom):
    spec = importlib.util.spec_from_file_location(nom, chemin)
    module = importlib.util.module_from_spec(spec)
    sys.modules[nom] = module
    spec.loader.exec_module(module)
    return module


def main():
    tests = charge(RACINE / "scripts" / "tests" / "test_verifie_referentiel.py", "test_verifie_referentiel")
    cas = []
    original = tests.Base.verifie

    def enregistre(self, fichiers):
        erreurs, statuts = original(self, fichiers)
        cas.append({"nom": f"{self.id()}#{len(cas)}", "fichiers": fichiers, "nb_erreurs": len(erreurs),
                    "statuts": statuts})
        return erreurs, statuts

    tests.Base.verifie = enregistre
    suite = unittest.defaultTestLoader.loadTestsFromModule(tests)
    resultat = unittest.TextTestRunner(stream=sys.stderr, verbosity=0).run(suite)
    if not resultat.wasSuccessful():
        return 1
    json.dump(cas, sys.stdout, ensure_ascii=False, sort_keys=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
