#!/usr/bin/env python3
"""Dérive les fixtures invalides du signalement DPAE depuis le cas de référence généré.

Usage : python3 -I deriver_invalides.py <dpae_cdi.dsn> <dossier_sortie>
Chaque fixture applique une seule altération (remplacer, retirer ou insérer une rubrique) puis
recalcule le total des rubriques (S90.G00.90.001). Sortie déterministe.
"""
import sys

ALTERATIONS = {
    "invalide_nature_contrat_interim": [("remplacer", "S21.G00.40.007", "03")],
    "invalide_essai_cdi_absent": [("retirer", "S21.G00.40.082", None)],
    "invalide_siren_cle": [("remplacer", "S21.G00.06.001", "999999981")],
    "invalide_fraction": [("remplacer", "S20.G00.05.003", "12")],
    "invalide_depot_msa": [("remplacer", "S10.G00.00.007", "02")],
    "invalide_dispositif_non_concerne": [("inserer_apres", "S21.G00.40.007", ("S21.G00.40.008", "99"))],
    "invalide_nir_annee": [("remplacer", "S21.G00.30.001", "1860375999001")],
    "invalide_cdd_sans_fin": [("remplacer", "S21.G00.40.007", "02"), ("retirer", "S21.G00.40.082", None)],
    "invalide_mois_principal_interdit": [("inserer_apres", "S20.G00.05.004", ("S20.G00.05.005", "01012027"))],
    "invalide_heure_absente": [("retirer", "S21.G00.40.083", None)],
    "invalide_debut_avant_naissance": [("remplacer", "S21.G00.40.001", "14031985")],
    "invalide_sans_nir_ni_ntt": [("retirer", "S21.G00.30.001", None)],
}


def main(source, sortie):
    lignes = open(source, encoding="latin-1").read().splitlines()
    for nom, alts in sorted(ALTERATIONS.items()):
        l = list(lignes)
        for op, rub, val in alts:
            i = next(k for k, x in enumerate(l) if x.startswith(rub + ","))
            if op == "remplacer":
                l[i] = f"{rub},'{val}'"
            elif op == "retirer":
                del l[i]
            else:
                l.insert(i + 1, f"{val[0]},'{val[1]}'")
        l = [x for x in l if not x.startswith("S90.G00.90.001")]
        k = next(k for k, x in enumerate(l) if x.startswith("S90.G00.90.002"))
        l.insert(k, f"S90.G00.90.001,'{len(l) + 1}'")
        with open(f"{sortie}/{nom}.dsn", "wb") as f:
            f.write(("\n".join(l) + "\n").encode("latin-1"))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
