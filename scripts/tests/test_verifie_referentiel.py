"""Tests du validateur : pour chaque règle, un cas positif et un cas négatif.

Lancer : python3 -I scripts/tests/test_verifie_referentiel.py
"""
import importlib.util
import tempfile
import unittest
from pathlib import Path

RACINE_DEPOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("verifie", RACINE_DEPOT / "scripts" / "verifie-referentiel.py")
V = importlib.util.module_from_spec(spec)
spec.loader.exec_module(V)

SOURCE = '''[valeur.source]
reference = "Source de test"
url = "https://exemple.invalid/"
consulte_le = 2026-12-18
'''

def entete(ident="essai", type_="decimal", unite="taux", dims='[]', portee="national", extra=""):
    return f'''identifiant = "{ident}"
libelle = "Paramètre de test"
type = "{type_}"
unite = "{unite}"
{extra}portee = "{portee}"
surchargeable_par = []
dimensions = {dims}
'''

def valeur(id_="essai-0001", cle="{}", debut="2027-01-01", fin=None, saisi="2026-12-18T20:00:00Z",
           val='valeur = "0.069"', par="agent:test"):
    f = f'effet_fin = {fin}\n' if fin else ""
    return f'''
[[valeur]]
id = "{id_}"
cle = {cle}
effet_debut = {debut}
{f}publie_le = 2026-11-28
saisi_le = {saisi}
saisi_par = "{par}"
{val}
''' + SOURCE

BON = entete() + valeur()


class Base(unittest.TestCase):
    def verifie(self, fichiers):
        """fichiers : {chemin relatif: contenu}. Retourne (erreurs, statuts)."""
        with tempfile.TemporaryDirectory() as t:
            for rel, contenu in fichiers.items():
                p = Path(t) / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(contenu, encoding="utf-8")
            return V.verifie(t)

    def ok(self, fichiers):
        erreurs, statuts = self.verifie(fichiers)
        self.assertEqual(erreurs, [])
        return statuts

    def ko(self, fichiers, fragment):
        erreurs, _ = self.verifie(fichiers)
        self.assertTrue(any(fragment in e for e in erreurs), f"{fragment!r} absent de {erreurs}")


class TestSchema(Base):
    def test_fichier_minimal_positif(self):
        self.ok({"securite-sociale/essai.toml": BON})

    def test_domaine_inconnu_negatif(self):
        self.ko({"inconnu/essai.toml": BON}, "domaine inconnu")

    def test_nom_fichier_different_identifiant_negatif(self):
        self.ko({"securite-sociale/autre.toml": BON}, "nom du fichier")

    def test_identifiant_non_kebab_negatif(self):
        self.ko({"securite-sociale/Essai_X.toml": BON.replace('"essai"', '"Essai_X"')}, "kebab-case")

    def test_unite_composee_positif_et_inconnue_negative(self):
        self.ok({"securite-sociale/essai.toml": BON.replace('unite = "taux"', 'unite = "euro_par_mois"')})
        self.ko({"securite-sociale/essai.toml": BON.replace('unite = "taux"', 'unite = "euros"')}, "unite invalide")

    def test_cle_inconnue_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON.replace('portee = "national"', 'portee = "national"\nbidon = 1')},
                "clés inconnues")

    def test_type_booleen(self):
        b = entete(type_="booleen") + valeur(val='valeur = "vrai"')
        self.ok({"divers/essai.toml": b})
        self.ko({"divers/essai.toml": b.replace('"vrai"', '"oui"')}, "booléen")


class TestDecimaux(Base):
    def valeur(self, texte):
        return {"securite-sociale/essai.toml": entete() + valeur(val=f"valeur = {texte}")}

    def test_decimaux_valides(self):
        for t in ('"0"', '"4075.00"', '"4075"', '"-1.5"', '"0.069"', '"0.123456789012"'):
            self.ok(self.valeur(t))

    def test_decimaux_invalides(self):
        for t in ('"01.5"', '".5"', '"1."', '"1,5"', '"0.1234567890123"', '"+1"', '"1e3"', '""'):
            self.ko(self.valeur(t), "valeur invalide")

    def test_saut_de_ligne_final_refuse(self):
        self.ko(self.valeur('"1\\n"'), "valeur invalide")

    def test_taille_maximale_64_caracteres(self):
        self.ok(self.valeur('"' + "9" * 64 + '"'))
        self.ko(self.valeur('"' + "9" * 65 + '"'), "valeur invalide")
        self.ko(self.valeur('"' + "9" * 32 + "/" + "7" * 32 + '"'), "valeur invalide")
        b = entete(type_="entier", unite="nombre")
        self.ok({"securite-sociale/essai.toml": b + valeur(val='valeur = "' + "9" * 64 + '"')})
        self.ko({"securite-sociale/essai.toml": b + valeur(val='valeur = "' + "9" * 65 + '"')}, "valeur invalide")

    def test_fractions_valides(self):
        for t in ('"2/3"', '"-2/3"', '"8150/2"', '"0/5"'):
            self.ok(self.valeur(t))

    def test_fractions_invalides(self):
        for t in ('"1/0"', '"1/"', '"/2"', '"01/2"', '"1/02"', '"1/2/3"', '"1.5/2"', '"1/2.5"', '"2 /3"', '"1/2\\n"'):
            self.ko(self.valeur(t), "valeur invalide")

    def test_entier_refuse_la_fraction(self):
        b = entete(type_="entier", unite="nombre") + valeur(val='valeur = "4/2"')
        self.ko({"securite-sociale/essai.toml": b}, "valeur invalide")

    def test_flottant_toml_refuse(self):
        self.ko(self.valeur("0.069"), "valeur invalide")

    def test_entier(self):
        b = entete(type_="entier", unite="nombre") + valeur(val='valeur = "4"')
        self.ok({"securite-sociale/essai.toml": b})
        self.ko({"securite-sociale/essai.toml": b.replace('"4"', '"4.5"')}, "valeur invalide")


class TestDimensions(Base):
    def fichier(self, cle):
        return {"securite-sociale/essai.toml": entete(dims='["categorie_effectif"]') + valeur(cle=cle)}

    def test_cle_conforme_positif(self):
        self.ok(self.fichier('{ categorie_effectif = "moins_de_50" }'))

    def test_cle_manquante_negatif(self):
        self.ko(self.fichier("{}"), "dimensions")

    def test_cle_en_trop_negatif(self):
        self.ko(self.fichier('{ categorie_effectif = "x", autre = "y" }'), "dimensions")


class TestBareme(Base):
    def bareme(self, tranches, unite_borne='unite_borne = "euro_par_mois"\n'):
        entree = valeur(val="").replace("\n\n", "\n") + tranches
        return {"pas/essai.toml": entete(type_="bareme", extra=unite_borne) + entree}

    OK = '''[[valeur.tranche]]
borne_inf = "0"
borne_sup = "1000"
valeur = "0"
[[valeur.tranche]]
borne_inf = "1000"
borne_sup = "2000"
valeur = "0.01"
[[valeur.tranche]]
borne_inf = "2000"
valeur = "0.05"
'''

    def test_bareme_valide(self):
        self.ok(self.bareme(self.OK))

    def test_unite_borne_obligatoire(self):
        self.ko(self.bareme(self.OK, unite_borne=""), "unite_borne")

    def test_fractions_refusees_pour_les_bornes(self):
        self.ok(self.bareme(self.OK.replace('borne_sup = "1000"', 'borne_sup = "1000.00"')))
        self.ko(self.bareme(self.OK.replace('borne_sup = "1000"', 'borne_sup = "2000/2"')), "borne_sup invalide")
        self.ko(self.bareme(self.OK.replace('borne_inf = "1000"', 'borne_inf = "2000/2"')), "borne_inf invalide")

    def test_fraction_admise_pour_la_valeur_d_une_tranche(self):
        self.ok(self.bareme(self.OK.replace('valeur = "0.01"', 'valeur = "1/3"')))

    def test_trou_entre_tranches(self):
        self.ko(self.bareme(self.OK.replace('borne_inf = "1000"', 'borne_inf = "1100"')), "non contiguës")

    def test_chevauchement_de_tranches(self):
        self.ko(self.bareme(self.OK.replace('borne_inf = "1000"', 'borne_inf = "900"')), "non contiguës")

    def test_derniere_tranche_ouverte(self):
        self.ko(self.bareme(self.OK + 'borne_sup = "9999"\n'), "dernière tranche")

    def test_tranche_intermediaire_fermee(self):
        self.ko(self.bareme(self.OK.replace('borne_sup = "1000"\n', "", 1)), "borne_sup obligatoire")

    def test_valeur_propre_interdite(self):
        t = self.bareme(self.OK)
        t["pas/essai.toml"] = t["pas/essai.toml"].replace("saisi_par", 'valeur = "1"\nsaisi_par', 1)
        self.ko(t, "pas de valeur propre")

    def test_tranches_hors_bareme(self):
        self.ko({"securite-sociale/essai.toml": BON + self.OK}, "n'est admis que pour un barème")

    def test_unite_borne_hors_bareme(self):
        self.ko({"securite-sociale/essai.toml": entete(extra='unite_borne = "euro"\n') + valeur()}, "unite_borne")


class TestSource(Base):
    def test_source_presente_positif(self):
        self.ok({"securite-sociale/essai.toml": BON})

    def test_source_absente_negatif(self):
        sans = BON.split("[valeur.source]")[0]
        self.ko({"securite-sociale/essai.toml": sans}, "source absente")

    def test_url_vide_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON.replace('url = "https://exemple.invalid/"', 'url = ""')}, "source.url")

    def test_consulte_le_obligatoire(self):
        self.ko({"securite-sociale/essai.toml": BON.replace("consulte_le = 2026-12-18", "")}, "consulte_le")


class TestChevauchement(Base):
    def deux(self, d1, d2, s1="2026-12-18T20:00:00Z", s2="2026-12-18T20:00:00Z", cle2="{}"):
        return {"securite-sociale/essai.toml": entete()
                + valeur("essai-0001", debut=d1[0], fin=d1[1], saisi=s1)
                + valeur("essai-0002", cle=cle2, debut=d2[0], fin=d2[1], saisi=s2)}

    def test_periodes_contigues_positif(self):
        self.ok(self.deux(("2026-01-01", "2026-12-31"), ("2027-01-01", None)))

    def test_chevauchement_meme_saisi_le_negatif(self):
        self.ko(self.deux(("2026-01-01", None), ("2027-01-01", None)), "se chevauchent")

    def test_chevauchement_saisi_le_different_positif(self):
        self.ok(self.deux(("2026-01-01", None), ("2027-01-01", None), s2="2026-12-19T08:00:00Z"))

    def test_cles_differentes_positif(self):
        f = {"securite-sociale/essai.toml": entete(dims='["territoire"]')
             + valeur("essai-0001", cle='{ territoire = "a" }')
             + valeur("essai-0002", cle='{ territoire = "b" }')}
        self.ok(f)

    def test_effet_fin_avant_debut_negatif(self):
        self.ko({"securite-sociale/essai.toml": entete() + valeur(debut="2027-01-01", fin="2026-01-01")}, "antérieure")


class TestIdentifiants(Base):
    def test_id_unique_positif(self):
        self.ok({"securite-sociale/essai.toml": BON,
                 "securite-sociale/autre.toml": entete("autre") + valeur("autre-0001")})

    def test_id_duplique_entre_fichiers_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON, "securite-sociale/autre.toml": entete("autre") + valeur("essai-0001")},
                "id non unique")

    def test_identifiant_duplique_entre_domaines_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON, "divers/essai.toml": BON.replace("essai-0001", "essai-0002")},
                "déjà déclaré")

    def test_id_duplique_dans_fichier_negatif(self):
        self.ko({"securite-sociale/essai.toml": entete() + valeur("x-1") + valeur("x-1", debut="2028-01-01")},
                "id non unique")


class TestAnnulation(Base):
    ANN = '''
[[valeur]]
id = "essai-0009"
annule = "essai-0001"
saisi_le = 2026-12-19T08:00:00Z
saisi_par = "agent:test"
[valeur.source]
reference = "Motif : saisie erronée"
url = "https://exemple.invalid/"
consulte_le = 2026-12-19
'''

    def test_annulation_valide(self):
        self.ok({"securite-sociale/essai.toml": BON + self.ANN})

    def test_annulation_cible_inconnue(self):
        self.ko({"securite-sociale/essai.toml": BON + self.ANN.replace('"essai-0001"', '"inconnu"')}, "introuvable")

    def test_annulation_avec_valeur_interdite(self):
        self.ko({"securite-sociale/essai.toml": BON + self.ANN.replace("saisi_par", 'valeur = "1"\nsaisi_par', 1)},
                "clés interdites")

    def test_annulation_sans_source(self):
        sans = self.ANN.split("[valeur.source]")[0]
        self.ko({"securite-sociale/essai.toml": BON + sans}, "source absente")

    def test_on_n_annule_pas_une_annulation(self):
        deuxieme = self.ANN.replace("essai-0009", "essai-0010").replace('annule = "essai-0001"', 'annule = "essai-0009"')
        self.ko({"securite-sociale/essai.toml": BON + self.ANN + deuxieme}, "annule pas une annulation")


class TestPortee(Base):
    def test_declaration_sans_valeur_tenant_positif(self):
        self.ok({"securite-sociale/at.toml": entete("at", portee="etablissement")})

    def test_declaration_sans_valeur_national_negatif(self):
        self.ko({"securite-sociale/at.toml": entete("at", portee="national")}, "aucune valeur")

    def test_portee_inconnue_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON.replace('"national"', '"planete"')}, "portee invalide")

    def test_surchargeable_par_invalide_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON.replace("surchargeable_par = []", 'surchargeable_par = ["x"]')},
                "surchargeable_par")


class TestStatut(Base):
    def val(self, par="agent:relecteur", date="2026-12-19", primaire="true", avis="conforme", vid="essai-0001"):
        return f'''
[[validation]]
valeur_id = "{vid}"
relu_par = "{par}"
relu_le = {date}
primaire = {primaire}
avis = "{avis}"
'''

    def statut(self, *validations):
        s = self.ok({"securite-sociale/essai.toml": BON + "".join(validations)})
        return s["essai-0001"]

    def test_sans_validation_non_validee(self):
        self.assertEqual(self.statut(), "non_validee")

    def test_validation_primaire_conforme_validee(self):
        self.assertEqual(self.statut(self.val()), "validee")

    def test_meme_personne_non_validee(self):
        self.assertEqual(self.statut(self.val(par="agent:test")), "non_validee")

    def test_non_primaire_non_validee(self):
        self.assertEqual(self.statut(self.val(primaire="false")), "non_validee")

    def test_avis_non_conforme_posterieur_non_validee(self):
        self.assertEqual(self.statut(self.val(), self.val(date="2026-12-20", avis="non_conforme")), "non_validee")

    def test_conforme_posterieur_a_non_conforme_validee(self):
        self.assertEqual(self.statut(self.val(avis="non_conforme"), self.val(date="2026-12-21")), "validee")

    def test_egalite_de_date_derniere_du_fichier(self):
        self.assertEqual(self.statut(self.val(), self.val(avis="non_conforme")), "non_validee")

    def test_derniere_par_date_et_non_par_ordre_du_fichier(self):
        # La plus récente par `relu_le` est écrite en premier : elle l'emporte quand même.
        self.assertEqual(self.statut(self.val(date="2026-12-21"), self.val(avis="non_conforme", date="2026-12-19")),
                         "validee")
        self.assertEqual(self.statut(self.val(avis="non_conforme", date="2026-12-21"), self.val(date="2026-12-19")),
                         "non_validee")

    def test_validation_cible_inconnue_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON + self.val(vid="fantome")}, "introuvable")

    def test_avis_invalide_negatif(self):
        self.ko({"securite-sociale/essai.toml": BON + self.val(avis="peut-etre")}, "avis")


class TestDepot(unittest.TestCase):
    def test_referentiel_du_depot_conforme(self):
        erreurs, statuts = V.verifie(RACINE_DEPOT / "referentiel")
        self.assertEqual(erreurs, [])
        self.assertTrue(statuts)
        import tomllib
        for f in (RACINE_DEPOT / "referentiel").rglob("*.toml"):
            doc = tomllib.loads(f.read_text(encoding="utf-8"))
            auteurs = {v.get("id"): v.get("saisi_par") for v in doc.get("valeur", [])}
            for val in doc.get("validation", []):
                self.assertNotEqual(val.get("relu_par"), auteurs.get(val.get("valeur_id")),
                                    f"{f.name} : une valeur est relue par son propre auteur")


if __name__ == "__main__":
    unittest.main(verbosity=1)
