#!/usr/bin/env python3
"""Tests du contrôle exhaustif des entrées des règles Catala (correspondance_regles.py).

Fixtures synthétiques compilées par le vrai compilateur Catala (échec fermé sans chaîne),
une fixture positive et une négative par catégorie, puis des mutations du dépôt réel :
les cas T2, T3 et T4 de la revue des paramètres d'entrée.
"""
from __future__ import annotations

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import correspondance_regles as c  # noqa: E402

DEPOT = Path(__file__).resolve().parent.parent

CATALA = """> Module Essai

```catala-metadata
déclaration structure Parametres:
  # dom/taux-a
  donnée taux_a contenu décimal

déclaration champ d'application Amont:
  entrée x contenu argent
  résultat r contenu argent

déclaration champ d'application Calcul:
  entrée parametres contenu Parametres
  entrée donnee_salarie contenu booléen
  entrée montant_courant contenu argent
  entrée valeur_amont contenu argent
  résultat sortie contenu argent
```

```catala
champ d'application Amont:
  définition r égal à x

champ d'application Calcul:
  définition sortie égal à
    si donnee_salarie et parametres.taux_a > décimal de 0
    alors montant_courant + valeur_amont
    sinon valeur_amont
```
"""

TABLES = {
    "parametre": {"Essai.Parametres.taux_a": "`dom/taux-a`"},
    "dossier": {"Essai.Calcul.donnee_salarie": "donnée du contrat | fiche contrat : indicateur"},
    "mois": {"Essai.Calcul.montant_courant": "montant du mois | saisie de paie : montant",
             "Essai.Amont.x": "montant du mois | saisie de paie : montant"},
    "sortie": {"Essai.Calcul.valeur_amont": "`Essai.Amont.r`"},
    "compteur": {},
    "contrat": {},
    "exception": {},
}


def readme(tables: dict[str, dict[str, str]]) -> str:
    t = "# Essai\n\n"
    for cat in c.TABLES:
        t += f"<!-- {cat}:debut -->\n| Entrée Catala | Cible |\n|---|---|\n"
        for k, v in tables.get(cat, {}).items():
            t += f"| `{k}` | {v} |\n"
        t += f"<!-- {cat}:fin -->\n\n"
    return t


def avec_entree(nom: str, ty: str = "argent") -> tuple[str, dict[str, dict[str, str]]]:
    """Fixture où le champ d'application Calcul a une entrée de plus, et tables sans elle."""
    catala = CATALA.replace("  entrée valeur_amont contenu argent\n",
                            f"  entrée valeur_amont contenu argent\n  entrée {nom} contenu {ty}\n", 1)
    return catala, {k: dict(v) for k, v in TABLES.items()}


def fixture(tables=None, catala: str = CATALA, ids=("dom/taux-a",)) -> Path:
    racine = Path(tempfile.mkdtemp())
    (racine / "regles" / "legal").mkdir(parents=True)
    (racine / "regles" / "legal" / "essai.catala_fr").write_text(catala, encoding="utf-8")
    (racine / "regles" / "README.md").write_text(readme(TABLES if tables is None else tables), encoding="utf-8")
    for i in ids:
        d, n = i.split("/")
        (racine / "referentiel" / d).mkdir(parents=True, exist_ok=True)
        (racine / "referentiel" / d / f"{n}.toml").write_text("", encoding="utf-8")
    return racine


def deplace(cle: str, de: str, vers: str, cible: str) -> dict[str, dict[str, str]]:
    t = {k: dict(v) for k, v in TABLES.items()}
    del t[de][cle]
    t[vers][cle] = cible
    return t


def copie_du_depot() -> Path:
    racine = Path(tempfile.mkdtemp())
    ignore = shutil.ignore_patterns("_build", "_targets", "_target")
    shutil.copytree(DEPOT / "regles", racine / "regles", ignore=ignore)
    shutil.copytree(DEPOT / "referentiel", racine / "referentiel")
    return racine


def erreurs(racine: Path) -> list[str]:
    return c.controler(racine)


class Fixtures(unittest.TestCase):
    def test_fixture_complete_acceptee(self) -> None:
        self.assertEqual(erreurs(fixture()), [])

    # (a) paramètre du référentiel
    def test_a_positif_parametre_existant(self) -> None:
        catala = CATALA.replace("  entrée montant_courant contenu argent\n", "  # dom/montant\n  entrée montant_courant contenu argent\n", 1)
        t = deplace("Essai.Calcul.montant_courant", "mois", "parametre", "`dom/montant`")
        self.assertEqual(erreurs(fixture(t, catala=catala, ids=("dom/taux-a", "dom/montant"))), [])

    def test_a_negatif_verrou_absent(self) -> None:
        t = deplace("Essai.Calcul.montant_courant", "mois", "parametre", "`dom/montant`")
        err = erreurs(fixture(t, ids=("dom/taux-a", "dom/montant")))
        self.assertTrue(any("Essai.Calcul.montant_courant" in e and "verrou" in e for e in err), err)

    def test_a_negatif_identifiant_sans_fichier(self) -> None:
        err = erreurs(fixture(ids=()))
        self.assertTrue(any("referentiel/dom/taux-a.toml introuvable" in e for e in err), err)

    # (b) donnée du dossier
    def test_b_positif_donnee_du_dossier(self) -> None:
        t = deplace("Essai.Calcul.montant_courant", "mois", "dossier", "donnée du contrat | fiche contrat : montant")
        self.assertEqual(erreurs(fixture(t)), [])

    def test_b_negatif_ligne_perimee(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["dossier"]["Essai.Calcul.supprimee"] = "donnée disparue | fiche contrat : champ"
        err = erreurs(fixture(t))
        self.assertTrue(any("Essai.Calcul.supprimee" in e and "périmée" in e for e in err), err)

    # (c) variable du mois ou cumul
    def test_c_positif_variable_du_mois(self) -> None:
        t = deplace("Essai.Calcul.donnee_salarie", "dossier", "mois", "indicateur du mois | saisie de paie : case")
        self.assertEqual(erreurs(fixture(t)), [])

    def test_c_negatif_entree_non_classee(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        del t["mois"]["Essai.Calcul.montant_courant"]
        err = erreurs(fixture(t))
        self.assertTrue(any("Essai.Calcul.montant_courant" in e and "non classée" in e for e in err), err)

    # (d) sortie d'un autre champ d'application
    def test_d_positif_appelant(self) -> None:
        t = deplace("Essai.Amont.x", "mois", "sortie", "`Essai.Calcul` (valeur transmise)")
        self.assertEqual(erreurs(fixture(t)), [])

    def test_d_negatif_sortie_inexistante(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["sortie"]["Essai.Calcul.valeur_amont"] = "`Essai.Amont.inexistante`"
        err = erreurs(fixture(t))
        self.assertTrue(any("n'est pas une sortie" in e for e in err), err)

    def test_d_negatif_champ_application_inexistant(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["sortie"]["Essai.Calcul.valeur_amont"] = "`Essai.Fantome.r`"
        err = erreurs(fixture(t))
        self.assertTrue(any("Essai.Fantome introuvable" in e for e in err), err)

    def test_double_classement_refuse(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["dossier"]["Essai.Calcul.montant_courant"] = "classée deux fois | fiche contrat : montant"
        err = erreurs(fixture(t))
        self.assertTrue(any("plusieurs fois" in e for e in err), err)

    def test_marqueurs_absents_refuses(self) -> None:
        racine = fixture()
        (racine / "regles" / "README.md").write_text("# sans tables\n", encoding="utf-8")
        err = erreurs(racine)
        self.assertTrue(any("marqueurs" in e for e in err), err)


    # Garde-fou des catégories (b) et (c)
    def test_t5_taux_reclasse_en_mois_refuse(self) -> None:
        t = deplace("Essai.Parametres.taux_a", "parametre", "mois", "variable du mois | saisie de paie : valeur")
        err = erreurs(fixture(t, ids=()))
        self.assertTrue(any("Essai.Parametres.taux_a" in e and "évoque un paramètre" in e for e in err), err)

    def test_mot_interdit_dans_le_nom_refuse(self) -> None:
        for mot in sorted(c.MOTS_INTERDITS):
            with self.subTest(mot=mot):
                nom = f"valeur_{mot}_du_mois"
                catala, t = avec_entree(nom)
                t["mois"][f"Essai.Calcul.{nom}"] = "montant du mois | saisie de paie : montant"
                err = erreurs(fixture(t, catala=catala))
                self.assertTrue(any(nom in e and "évoque un paramètre" in e for e in err), err)

    def test_mot_interdit_dans_la_justification_refuse(self) -> None:
        for mot in sorted(c.MOTS_INTERDITS):
            with self.subTest(mot=mot):
                t = {k: dict(v) for k, v in TABLES.items()}
                t["mois"]["Essai.Calcul.montant_courant"] = f"montant du mois issu du {mot} | saisie de paie : montant"
                err = erreurs(fixture(t))
                self.assertTrue(any("montant_courant" in e and "évoque un paramètre" in e for e in err), err)

    def test_identifiant_du_referentiel_cite_refuse(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["dossier"]["Essai.Calcul.donnee_salarie"] = "donnée du contrat | calcul du moteur : depuis dom/taux-a"
        err = erreurs(fixture(t))
        self.assertTrue(any("cite l'identifiant dom/taux-a" in e for e in err), err)

    def test_decimal_nomme_comme_un_rapport_refuse(self) -> None:
        for mot in sorted(c.MOTS_RAPPORT):
            with self.subTest(mot=mot):
                nom = f"{mot}_du_contrat"
                catala, t = avec_entree(nom, "décimal")
                t["dossier"][f"Essai.Calcul.{nom}"] = "donnée du contrat | fiche contrat : valeur"
                err = erreurs(fixture(t, catala=catala))
                self.assertTrue(any(nom in e and "rapport" in e for e in err), err)

    def test_meme_nom_en_argent_accepte(self) -> None:
        catala, t = avec_entree("rapport_du_contrat", "argent")
        t["dossier"]["Essai.Calcul.rapport_du_contrat"] = "donnée du contrat | fiche contrat : valeur"
        self.assertEqual(erreurs(fixture(t, catala=catala)), [])

    def test_exception_non_admise_refusee(self) -> None:
        catala, t = avec_entree("taux_individuel")
        t["dossier"]["Essai.Calcul.taux_individuel"] = "taux propre au salarié | fiche salarié : taux transmis"
        t["exception"]["Essai.Calcul.taux_individuel"] = "taux individuel transmis par un tiers, propre au salarié"
        err = erreurs(fixture(t, catala=catala))
        self.assertTrue(any("non admise" in e for e in err), err)
        self.assertTrue(any("taux_individuel" in e and "évoque un paramètre" in e for e in err), err)

    # Règles de type (groupes C et D de la revue 5)
    def test_booleen_ou_date_ou_argent_avec_mot_de_duree_acceptes(self) -> None:
        for nom, ty, cat in (("premier_jour_x", "booléen", "dossier"), ("dernier_jour_x", "date", "mois"),
                             ("montant_heures_x", "argent", "mois"), ("option_taux_x", "booléen", "dossier")):
            with self.subTest(nom=nom):
                catala, t = avec_entree(nom, ty)
                t[cat][f"Essai.Calcul.{nom}"] = "valeur | saisie de paie : valeur"
                self.assertEqual(erreurs(fixture(t, catala=catala)), [])

    def test_argent_avec_mot_interdit_refuse(self) -> None:
        catala, t = avec_entree("montant_smic_x", "argent")
        t["mois"]["Essai.Calcul.montant_smic_x"] = "valeur | saisie de paie : valeur"
        err = erreurs(fixture(t, catala=catala))
        self.assertTrue(any("montant_smic_x" in e and "smic" in e for e in err), err)

    # Catégorie compteur
    def compteur(self, nom: str, ty: str, unite: str = "jours", source: str = "saisie de paie : jours", ids=("dom/taux-a",)):
        catala, t = avec_entree(nom, ty)
        t["compteur"] = {f"Essai.Calcul.{nom}": f"{unite} | quantité constatée | {source}"}
        return erreurs(fixture(t, catala=catala, ids=ids))

    def test_compteur_positif(self) -> None:
        self.assertEqual(self.compteur("jours_arret_x", "entier"), [])
        self.assertEqual(self.compteur("heures_faites_x", "décimal", "heures", "cumul : heures"), [])

    def test_compteur_negatif_unite(self) -> None:
        self.assertTrue(any("unité" in e for e in self.compteur("jours_arret_x", "entier", "semaines")))

    def test_compteur_negatif_source(self) -> None:
        self.assertTrue(any("donnée réelle" in e for e in self.compteur("jours_arret_x", "entier", source="fiche contrat : jours")))

    def test_compteur_negatif_type(self) -> None:
        self.assertTrue(any("type money" in e for e in self.compteur("jours_arret_x", "argent")))

    def test_compteur_negatif_unite_par_unite(self) -> None:
        self.assertTrue(any("_par_" in e for e in self.compteur("jours_par_mois_x", "décimal")))

    def test_compteur_negatif_nom_d_identifiant(self) -> None:
        err = self.compteur("jours_reference", "décimal", ids=("dom/taux-a", "dom/jours-reference"))
        self.assertTrue(any("identifiant du référentiel" in e for e in err), err)

    def test_compteur_negatif_mot_interdit(self) -> None:
        self.assertTrue(any("plafond" in e for e in self.compteur("jours_plafond_x", "entier")))

    # Catégorie contrat
    def contrat(self, nom: str, ty: str, source: str):
        catala, t = avec_entree(nom, ty)
        t["contrat"] = {f"Essai.Calcul.{nom}": f"valeur du contrat | {source}"}
        return erreurs(fixture(t, catala=catala))

    def test_contrat_positif(self) -> None:
        self.assertEqual(self.contrat("heures_contrat_x", "décimal", "fiche contrat : horaire"), [])
        self.assertEqual(self.contrat("annees_x", "entier", "fiche salarié : ancienneté"), [])
        self.assertEqual(self.contrat("jours_forfait_x", "décimal", "accord d'entreprise : forfait"), [])

    def test_contrat_negatif_source(self) -> None:
        self.assertTrue(any("donnée réelle" in e for e in self.contrat("heures_contrat_x", "décimal", "saisie de paie : heures")))

    def test_contrat_negatif_type(self) -> None:
        self.assertTrue(any("type bool" in e for e in self.contrat("heures_contrat_x", "booléen", "fiche contrat : horaire")))

    def test_exception_perimee_refusee(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["exception"]["Essai.Calcul.inconnue"] = "justification"
        err = erreurs(fixture(t))
        self.assertTrue(any("[exception] Essai.Calcul.inconnue" in e for e in err), err)

    def test_donnee_reelle_manquante_refusee(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["mois"]["Essai.Calcul.montant_courant"] = "montant du mois | "
        err = erreurs(fixture(t))
        self.assertTrue(any("donnée réelle manquante" in e for e in err), err)

    def test_colonne_manquante_refusee(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["mois"]["Essai.Calcul.montant_courant"] = "montant du mois"
        err = erreurs(fixture(t))
        self.assertTrue(any("colonnes attendues" in e for e in err), err)

    def test_donnee_reelle_sans_prefixe_refusee(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["mois"]["Essai.Calcul.montant_courant"] = "montant du mois | quelque part"
        err = erreurs(fixture(t))
        self.assertTrue(any("donnée réelle manquante ou hors de" in e for e in err), err)

    def test_absent_sans_motif_refuse(self) -> None:
        for cible in ("absent", "absent :", "absent : à voir", "absent: arrêté à paraître"):
            t = {k: dict(v) for k, v in TABLES.items()}
            t["parametre"]["Essai.Parametres.taux_a"] = cible
            err = erreurs(fixture(t, ids=()))
            self.assertTrue(any("absent" in e and "motif" in e for e in err), (cible, err))

    def test_absent_avec_motif_accepte(self) -> None:
        t = {k: dict(v) for k, v in TABLES.items()}
        t["parametre"]["Essai.Parametres.taux_a"] = "absent : arrêté annuel à paraître"
        self.assertEqual(erreurs(fixture(t, ids=())), [])


    def test_nom_de_duree_refuse(self) -> None:
        for mot in sorted(c.MOTS_DUREE):
            with self.subTest(mot=mot):
                nom = f"nombre_{mot}_x"
                catala, t = avec_entree(nom, "entier")
                t["mois"][f"Essai.Calcul.{nom}"] = "valeur du mois | saisie de paie : valeur"
                err = erreurs(fixture(t, catala=catala))
                self.assertTrue(any(nom in e and "durée" in e for e in err), err)

    def test_type_duree_refuse(self) -> None:
        catala, t = avec_entree("ecart_x", "durée")
        t["dossier"]["Essai.Calcul.ecart_x"] = "valeur du contrat | fiche contrat : valeur"
        err = erreurs(fixture(t, catala=catala))
        self.assertTrue(any("ecart_x" in e and "type durée" in e for e in err), err)

    def test_champ_de_structure_de_parametres_refuse_meme_avec_exception(self) -> None:
        catala = CATALA.replace("  donnée taux_a contenu décimal\n", "  donnée taux_a contenu décimal\n  donnée nombre_b contenu entier\n", 1)
        t = {k: dict(v) for k, v in TABLES.items()}
        t["mois"]["Essai.Parametres.nombre_b"] = "valeur du mois | saisie de paie : valeur"
        t["exception"]["Essai.Parametres.nombre_b"] = "tentative de contournement"
        err = erreurs(fixture(t, catala=catala))
        self.assertTrue(any("Essai.Parametres.nombre_b" in e and "structure de paramètres" in e for e in err), err)

    def test_champ_relie_par_commentaire_refuse_meme_avec_exception(self) -> None:
        catala = CATALA.replace("  entrée valeur_amont contenu argent\n",
                                "  entrée valeur_amont contenu argent\n  # dom/taux-a\n  entrée valeur_c contenu argent\n", 1)
        t = {k: dict(v) for k, v in TABLES.items()}
        t["dossier"]["Essai.Calcul.valeur_c"] = "valeur du contrat | fiche contrat : valeur"
        t["exception"]["Essai.Calcul.valeur_c"] = "tentative de contournement"
        err = erreurs(fixture(t, catala=catala))
        self.assertTrue(any("Essai.Calcul.valeur_c" in e and "commentaire Catala" in e for e in err), err)


class MutationsDuDepot(unittest.TestCase):
    def test_depot_reel_conforme(self) -> None:
        self.assertEqual(erreurs(copie_du_depot()), [])

    def test_t2_parametre_et_ligne_supprimes(self) -> None:
        racine = copie_du_depot()
        (racine / "referentiel" / "divers" / "maintien-legal-taux-seconde-periode.toml").unlink()
        rd = racine / "regles" / "README.md"
        lignes = [l for l in rd.read_text(encoding="utf-8").splitlines(keepends=True)
                  if "ParametresLoi.taux_seconde_periode" not in l]
        rd.write_text("".join(lignes), encoding="utf-8")
        err = erreurs(racine)
        self.assertTrue(any("ParametresLoi.taux_seconde_periode" in e and "non classée" in e for e in err), err)

    def test_t3_donnee_ajoutee_a_une_structure(self) -> None:
        racine = copie_du_depot()
        f = racine / "regles" / "syntec" / "syntec_maintien_maladie.catala_fr"
        src = f.read_text(encoding="utf-8")
        ancre = "  donnée taux_seconde_periode contenu décimal\n"
        self.assertIn(ancre, src)
        f.write_text(src.replace(ancre, ancre + "  donnée taux_troisieme_periode contenu décimal\n", 1), encoding="utf-8")
        err = erreurs(racine)
        self.assertTrue(any("ParametresLoi.taux_troisieme_periode" in e for e in err), err)

    def test_t4_entree_ajoutee_a_un_champ_d_application(self) -> None:
        racine = copie_du_depot()
        f = racine / "regles" / "legal" / "rgdu.catala_fr"
        src = f.read_text(encoding="utf-8")
        ancre = "  entrée heures_contractuelles_mensuelles contenu décimal\n"
        self.assertIn(ancre, src)
        f.write_text(src.replace(ancre, ancre + "  entrée seuil_nouveau contenu décimal\n", 1), encoding="utf-8")
        err = erreurs(racine)
        self.assertTrue(any("SmicReferenceMois.seuil_nouveau" in e for e in err), err)

    def reclasser(self, cle: str, vers: str) -> list[str]:
        racine = copie_du_depot()
        rd = racine / "regles" / "README.md"
        texte = rd.read_text(encoding="utf-8")
        lignes = [l for l in texte.splitlines(keepends=True) if f"`{cle}`" not in l]
        texte = "".join(lignes).replace(f"<!-- {vers}:fin -->",
                                        f"| `{cle}` | valeur | saisie de paie : valeur |\n<!-- {vers}:fin -->", 1)
        rd.write_text(texte, encoding="utf-8")
        return erreurs(racine)

    def test_t5b_carence_reclassee_en_mois(self) -> None:
        cle = "Syntec_maintien_maladie.ParametresLoi.jours_de_carence"
        err = self.reclasser(cle, "mois")
        self.assertTrue(any(cle in e for e in err), err)

    def test_t5c_jours_ic_reclasses_en_dossier(self) -> None:
        cle = "Syntec_maintien_maladie.ParametresSyntec.ic_jours_plein"
        err = self.reclasser(cle, "dossier")
        self.assertTrue(any(cle in e for e in err), err)

    def test_t5d_jours_par_mois_reclasses_en_mois(self) -> None:
        cle = "Conges_payes.AcquisitionConges.jours_par_mois"
        err = self.reclasser(cle, "mois")
        self.assertTrue(any(cle in e for e in err), err)

    def test_jours_par_mois_en_mois_avec_exception(self) -> None:
        cle = "Conges_payes.AcquisitionConges.jours_par_mois"
        racine = copie_du_depot()
        rd = racine / "regles" / "README.md"
        texte = "".join(l for l in rd.read_text(encoding="utf-8").splitlines(keepends=True) if f"`{cle}`" not in l)
        texte = texte.replace("<!-- mois:fin -->", f"| `{cle}` | jours constatés de ce salarié | cumul : jours |\n<!-- mois:fin -->", 1)
        texte = texte.replace("<!-- exception:fin -->", f"| `{cle}` | jours constatés de ce salarié |\n<!-- exception:fin -->", 1)
        rd.write_text(texte, encoding="utf-8")
        err = erreurs(racine)
        self.assertTrue(any(cle in e and "commentaire Catala" in e for e in err), err)
        self.assertTrue(any(cle in e and "non admise" in e for e in err), err)

    def test_jours_par_mois_en_compteur(self) -> None:
        cle = "Conges_payes.AcquisitionConges.jours_par_mois"
        racine = copie_du_depot()
        rd = racine / "regles" / "README.md"
        texte = "".join(l for l in rd.read_text(encoding="utf-8").splitlines(keepends=True) if f"`{cle}`" not in l)
        texte = texte.replace("<!-- compteur:fin -->", f"| `{cle}` | jours | jours constatés | cumul : jours |\n<!-- compteur:fin -->", 1)
        rd.write_text(texte, encoding="utf-8")
        err = erreurs(racine)
        self.assertTrue(any(cle in e and "_par_" in e for e in err), err)
        self.assertTrue(any(cle in e and "commentaire Catala" in e for e in err), err)

    def test_t5_taux_legal_reclasse_en_mois(self) -> None:
        racine = copie_du_depot()
        (racine / "referentiel" / "divers" / "maintien-legal-taux-seconde-periode.toml").unlink()
        rd = racine / "regles" / "README.md"
        texte = rd.read_text(encoding="utf-8")
        lignes = [l for l in texte.splitlines(keepends=True) if "ParametresLoi.taux_seconde_periode" not in l]
        texte = "".join(lignes).replace(
            "<!-- mois:fin -->",
            "| `Syntec_maintien_maladie.ParametresLoi.taux_seconde_periode` | variable du mois | saisie de paie : valeur |\n<!-- mois:fin -->", 1)
        rd.write_text(texte, encoding="utf-8")
        err = erreurs(racine)
        self.assertTrue(any("taux_seconde_periode" in e and "évoque un paramètre" in e for e in err), err)

    def test_mutation_ligne_supprimee_de_chaque_table(self) -> None:
        for cle in ("Assiettes.PlafondPeriode.pmss", "Cotisations.CotisationsLegales.cadre",
                    "Cotisations.CumulsAnnuels.tranche_1", "Nets.Nets.crds"):
            with self.subTest(cle=cle):
                racine = copie_du_depot()
                rd = racine / "regles" / "README.md"
                lignes = [l for l in rd.read_text(encoding="utf-8").splitlines(keepends=True) if f"`{cle}`" not in l]
                rd.write_text("".join(lignes), encoding="utf-8")
                err = erreurs(racine)
                self.assertTrue(any(cle in e and "non classée" in e for e in err), err)


if __name__ == "__main__":
    unittest.main()
