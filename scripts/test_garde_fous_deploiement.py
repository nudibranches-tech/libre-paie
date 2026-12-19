#!/usr/bin/env python3
"""Teste le contrôle des garde-fous de déploiement : le module du dépôt passe, chaque mutation qui
retire un garde-fou est refusée (contrôles positifs)."""
from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import garde_fous_deploiement as g  # noqa: E402

racine = Path(__file__).resolve().parent.parent
m = racine / g.MODULE
variables = (m / "variables.tf").read_text(encoding="utf-8")
main = (m / "main.tf").read_text(encoding="utf-8")
assert g.controler(variables, main, {}) == [], g.controler(variables, main, {})

mutations = {
    "deploy_app vrai par défaut": (
        variables.replace('variable "deploy_app" {', 'variable "deploy_app" {', 1).replace(
            "default     = false", "default     = true", 1
        ),
        main,
        {},
    ),
    "exposition par défaut": (
        variables.replace(
            'expose_to_internet" {\n  description',
            'expose_to_internet" {\n  description',
        )[: variables.index('variable "expose_to_internet"')]
        + variables[variables.index('variable "expose_to_internet"') :].replace("default     = false", "default     = true", 1),
        main,
        {},
    ),
    "count retiré": (variables, main.replace("count = var.deploy_app ? 1 : 0", ""), {}),
    "précondition retirée": (
        variables,
        main.replace("condition     = var.oidc != null", "condition     = true"),
        {},
    ),
    "précondition d'un seul réplica retirée": (
        variables,
        main.replace("condition     = var.oidc == null || var.max_replicas == 1", "condition     = true"),
        {},
    ),
    "précondition d'un seul réplica affaiblie": (
        variables,
        main.replace("var.oidc == null || var.max_replicas == 1", "var.oidc == null || var.max_replicas <= 5"),
        {},
    ),
    "oidc fourni par défaut dans le module": (
        variables.replace("  default = null\n", '  default = { url_publique = "https://x" }\n', 1),
        main,
        {},
    ),
    "déploiement forcé dans un environnement": (
        variables,
        main,
        {"deploy/terraform/envs/recette/main.tf": "  deploy_app = true\n"},
    ),
    "déploiement par défaut dans un environnement": (
        variables,
        main,
        {
            "deploy/terraform/envs/recette/variables.tf": 'variable "deploy_app" {\n  type    = bool\n  default = true\n}\n'
        },
    ),
    "mode démonstration lancé": (
        variables,
        main,
        {"deploy/Dockerfile": 'CMD ["libre-paie", "serveur", "--demonstration-sans-authentification"]\n'},
    ),
}
for nom, (v, mn, autres) in mutations.items():
    assert (v, mn) != (variables, main) or autres, nom
    assert g.controler(v, mn, autres), f"mutation acceptée à tort : {nom}"
print(f"test du contrôle des garde-fous de déploiement : OK ({len(mutations)} mutations refusées)")
