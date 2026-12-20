#!/usr/bin/env python3
"""Dérive les fixtures invalides du signalement DPAE depuis le cas de référence généré.

Usage : python3 -I deriver_invalides.py <dpae_cdi.dsn> <dpae_cdd_ntt_etranger.dsn> <dossier_sortie>
Chaque fixture part du cas CDI (ou du cas CDD pour celles de DERIVEES_CDD), applique ses
altérations (remplacer, retirer ou insérer une rubrique) puis recalcule le total des rubriques
(S90.G00.90.001). Sortie déterministe.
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

# Borne des six mois de S21.G00.40.082/CCH-12 (CDD sans période d'essai), des deux côtés, pour le
# différentiel avec DSN-Val. Les CDD du 01/03/2027 sont déclarés le 25/02/2027 (délai légal).
def _cdd(debut, fin, constitution=None):
    alts = [("remplacer", "S21.G00.40.001", debut), ("remplacer", "S21.G00.40.010", fin)]
    if constitution:
        alts.append(("remplacer", "S20.G00.05.007", constitution))
    return alts


DERIVEES_CDD = {
    "limite_cdd_sans_essai_1101_1007": _cdd("11012027", "10072027"),
    "limite_cdd_sans_essai_1101_1107": _cdd("11012027", "11072027"),
    "invalide_cdd_sans_essai_1101_1407": _cdd("11012027", "14072027"),
    "limite_cdd_sans_essai_0103_3108": _cdd("01032027", "31082027", "25022027"),
    "invalide_cdd_sans_essai_0103_0109": _cdd("01032027", "01092027", "25022027"),
}


def deriver(lignes, alterations, sortie):
    for nom, alts in sorted(alterations.items()):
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


def main(source_cdi, source_cdd, sortie):
    deriver(open(source_cdi, encoding="latin-1").read().splitlines(), ALTERATIONS, sortie)
    deriver(open(source_cdd, encoding="latin-1").read().splitlines(), DERIVEES_CDD, sortie)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])
