//! Modèle typé de la DSN mensuelle : un type par bloc émis, écrit à partir du catalogue P27V01.
//!
//! - Les **cardinalités** sont portées par les types : un bloc `1..1` est un champ, `0..*` un
//!   `Vec`, `1..*` un [`UnOuPlus`]. La table [`CARDINALITES`] les récapitule ; un test la compare
//!   à `blocs.toml`.
//! - Les **rubriques** sont nommées par leur numéro dans le bloc ; une rubrique `O` (obligatoire en
//!   DSN mensuelle) est un champ non optionnel, une rubrique `C` un `Option`. Un test vérifie que
//!   chaque rubrique `O` d'un bloc émis est bien écrite.
//! - Les **valeurs** (formats, longueurs, énumérations) sont vérifiées à la construction du message
//!   par le validateur natif : [`crate::generateur`] refuse tout message qui lève une anomalie
//!   bloquante.

use paie_referentiel::time::Date;
use paie_types::Montant;

use crate::message::{Message, Noeud};
use crate::physique::Ligne;
use crate::validation::outils::ecrire_date;

/// Un ou plusieurs éléments : cardinalité `1..*` garantie par le type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnOuPlus<T> {
    /// Premier élément.
    pub(crate) premier: T,
    /// Éléments suivants.
    pub(crate) suivants: Vec<T>,
}

impl<T> UnOuPlus<T> {
    /// Depuis un vecteur ; `None` s'il est vide.
    #[must_use]
    pub(crate) fn depuis(v: Vec<T>) -> Option<Self> {
        let mut it = v.into_iter();
        let premier = it.next()?;
        Some(Self {
            premier,
            suivants: it.collect(),
        })
    }

    /// Itère sur tous les éléments.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::once(&self.premier).chain(self.suivants.iter())
    }
}

#[cfg_attr(not(test), allow(dead_code))] // vérifiée par un test contre le catalogue
/// Cardinalités des blocs émis par le modèle : (bloc, min, max ; `None` = non borné).
pub(crate) const CARDINALITES: &[(&str, u32, Option<u32>)] = &[
    ("S10.G00.00", 1, Some(1)),
    ("S10.G00.01", 1, Some(1)),
    ("S10.G00.02", 1, Some(1)),
    ("S20.G00.05", 1, None),
    ("S21.G00.06", 1, Some(1)),
    ("S21.G00.11", 1, Some(1)),
    ("S21.G00.15", 0, None),
    ("S21.G00.20", 0, None),
    ("S21.G00.22", 0, None),
    ("S21.G00.23", 0, None),
    ("S21.G00.30", 0, None),
    ("S21.G00.40", 1, None),
    ("S21.G00.70", 0, None),
    ("S21.G00.71", 1, None),
    ("S21.G00.50", 1, None),
    ("S21.G00.51", 1, None),
    ("S21.G00.53", 0, None),
    ("S21.G00.58", 0, None),
    ("S21.G00.78", 0, None),
    ("S21.G00.79", 0, None),
    ("S21.G00.81", 0, None),
    ("S21.G00.86", 0, None),
    ("S90.G00.90", 1, Some(1)),
];

/// Constructeur de nœud : rubriques ajoutées dans l'ordre des numéros.
struct B(Noeud);

impl B {
    fn new(bloc: &str) -> Self {
        Self(Noeud::nouveau(bloc))
    }

    fn r(mut self, numero: &str, valeur: impl Into<String>) -> Self {
        let rubrique = format!("{}.{numero}", self.0.bloc);
        self.0.rubriques.push(Ligne {
            numero: 0,
            rubrique,
            valeur: valeur.into(),
        });
        self
    }

    fn o(self, numero: &str, valeur: Option<impl Into<String>>) -> Self {
        match valeur {
            Some(v) => self.r(numero, v),
            None => self,
        }
    }

    fn d(self, numero: &str, d: Date) -> Self {
        self.r(numero, ecrire_date(d))
    }

    fn m(self, numero: &str, m: Montant) -> Self {
        self.r(numero, montant(m))
    }

    fn e(mut self, enfants: impl IntoIterator<Item = Noeud>) -> Self {
        self.0.enfants.extend(enfants);
        self
    }

    fn fin(self) -> Noeud {
        self.0
    }
}

/// Montant au format DSN : point décimal, deux décimales, signe `-` éventuel.
#[must_use]
pub(crate) fn montant(m: Montant) -> String {
    m.to_string().replace(',', ".")
}

/// Adresse (voie, code postal, localité) : coordonnée, masquée dans un `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Adresse {
    /// Numéro, extension, nature et libellé de la voie.
    pub(crate) voie: String,
    /// Code postal.
    pub(crate) code_postal: String,
    /// Localité.
    pub(crate) localite: String,
}

/// S10.G00.00 : envoi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Envoi {
    /// .001 nom du logiciel.
    pub(crate) logiciel: String,
    /// .002 éditeur.
    pub(crate) editeur: String,
    /// .003 version du logiciel.
    pub(crate) version_logiciel: Option<String>,
    /// .005 code essai ou réel.
    pub(crate) essai_ou_reel: String,
    /// .006 version de la norme.
    pub(crate) norme: String,
    /// .007 point de dépôt.
    pub(crate) point_depot: String,
    /// .008 type d'envoi.
    pub(crate) type_envoi: String,
    /// S10.G00.01.
    pub(crate) emetteur: Emetteur,
    /// S10.G00.02.
    pub(crate) contact: Contact,
}

/// S10.G00.01 : émetteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Emetteur {
    /// .001 SIREN.
    pub(crate) siren: String,
    /// .002 NIC.
    pub(crate) nic: String,
    /// .003 raison sociale.
    pub(crate) raison_sociale: String,
    /// .004 à .006 adresse.
    pub(crate) adresse: Adresse,
}

/// S10.G00.02 : contact de l'émetteur.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Contact {
    /// .002 nom et prénom.
    pub(crate) nom: String,
    /// .004 adresse mél.
    pub(crate) mel: String,
    /// .005 téléphone.
    pub(crate) telephone: String,
}

/// S20.G00.05 : déclaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Declaration {
    /// .001 nature.
    pub(crate) nature: String,
    /// .002 type.
    pub(crate) type_declaration: String,
    /// .003 fraction.
    pub(crate) fraction: String,
    /// .004 numéro d'ordre.
    pub(crate) numero_ordre: String,
    /// .005 premier jour du mois principal déclaré.
    pub(crate) mois: Date,
    /// .007 date de constitution du fichier.
    pub(crate) date_constitution: Date,
    /// .008 champ.
    pub(crate) champ: String,
    /// .010 devise.
    pub(crate) devise: String,
    /// S21.G00.06.
    pub(crate) entreprise: Entreprise,
}

/// S21.G00.06 : entreprise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entreprise {
    /// .001 SIREN.
    pub(crate) siren: String,
    /// .002 NIC du siège.
    pub(crate) nic_siege: String,
    /// .004 à .006 adresse.
    pub(crate) adresse: Adresse,
    /// .015 code IDCC.
    pub(crate) idcc: Option<String>,
    /// S21.G00.11.
    pub(crate) etablissement: Etablissement,
}

/// S21.G00.11 : établissement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Etablissement {
    /// .001 NIC.
    pub(crate) nic: String,
    /// .003 à .005 adresse.
    pub(crate) adresse: Adresse,
    /// .022 code IDCC principal.
    pub(crate) idcc: String,
    /// S21.G00.15.
    pub(crate) adhesions: Vec<Adhesion>,
    /// S21.G00.20.
    pub(crate) versements: Vec<VersementOrganisme>,
    /// S21.G00.22.
    pub(crate) bordereaux: Vec<Bordereau>,
    /// S21.G00.30.
    pub(crate) individus: Vec<Individu>,
}

/// S21.G00.15 : adhésion à un contrat collectif de protection sociale complémentaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Adhesion {
    /// .001 référence du contrat.
    pub(crate) reference: String,
    /// .002 code de l'organisme.
    pub(crate) organisme: String,
    /// .003 code du délégataire de gestion.
    pub(crate) delegataire: Option<String>,
    /// .004 personnel couvert.
    pub(crate) personnel_couvert: String,
    /// .005 identifiant technique de l'adhésion.
    pub(crate) identifiant: String,
}

/// S21.G00.20 : versement à un organisme.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct VersementOrganisme {
    /// .001 identifiant de l'organisme.
    pub(crate) organisme: String,
    /// .002 entité d'affectation.
    pub(crate) entite_affectation: Option<String>,
    /// .005 montant.
    pub(crate) montant: Montant,
    /// .006 début de période.
    pub(crate) debut: Date,
    /// .007 fin de période.
    pub(crate) fin: Date,
    /// .003 BIC.
    pub(crate) bic: Option<String>,
    /// .004 IBAN.
    pub(crate) iban: Option<String>,
    /// .010 mode de paiement.
    pub(crate) mode_paiement: String,
}

/// S21.G00.22 : bordereau de cotisation due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Bordereau {
    /// .001 identifiant de l'organisme.
    pub(crate) organisme: String,
    /// .003 début de période.
    pub(crate) debut: Date,
    /// .004 fin de période.
    pub(crate) fin: Date,
    /// .005 montant total.
    pub(crate) montant: Montant,
    /// S21.G00.23.
    pub(crate) cotisations: Vec<CotisationAgregee>,
}

/// S21.G00.23 : cotisation agrégée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CotisationAgregee {
    /// .001 code de cotisation (CTP).
    pub(crate) code: String,
    /// .002 qualifiant d'assiette.
    pub(crate) qualifiant: String,
    /// .003 taux.
    pub(crate) taux: Option<String>,
    /// .004 assiette.
    pub(crate) assiette: Option<Montant>,
    /// .005 montant (réductions seulement, arrondi à l'euro).
    pub(crate) montant: Option<Montant>,
    /// .006 code INSEE commune.
    pub(crate) commune: Option<String>,
    /// Montant exact (au centime, signé) cumulé sur les salariés : non écrit, sert à la
    /// réconciliation avec les cotisations individuelles.
    pub(crate) montant_calcule: Montant,
}

/// S21.G00.30 : individu.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Individu {
    /// .001 NIR.
    pub(crate) nir: String,
    /// .002 nom de famille.
    pub(crate) nom: String,
    /// .004 prénoms.
    pub(crate) prenoms: String,
    /// .006 date de naissance (`JJMMAAAA`, jour ou mois `99` admis par la norme).
    pub(crate) date_naissance: String,
    /// .007 lieu de naissance.
    pub(crate) lieu_naissance: Option<String>,
    /// .008 à .010 adresse.
    pub(crate) adresse: Adresse,
    /// .013 codification UE.
    pub(crate) codification_ue: String,
    /// .014 département de naissance.
    pub(crate) departement_naissance: String,
    /// .015 pays de naissance.
    pub(crate) pays_naissance: String,
    /// S21.G00.40.
    pub(crate) contrats: UnOuPlus<Contrat>,
    /// S21.G00.50.
    pub(crate) versements: UnOuPlus<VersementIndividu>,
    /// S21.G00.86.
    pub(crate) anciennetes: Vec<Anciennete>,
}

/// Valeur personnelle remplacée dans un `Debug` (NIR, nom, coordonnées, IBAN, BIC, identifiant
/// du taux PAS).
pub(crate) const MASQUE: &str = "<masqué>";

/// Présence d'une valeur personnelle facultative, sans la valeur.
pub(crate) fn masque_option(v: Option<&String>) -> &'static str {
    if v.is_some() { MASQUE } else { "absent" }
}

impl std::fmt::Debug for Contact {
    /// Ni nom, ni adresse mél, ni téléphone.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Contact(<masqué>)")
    }
}

impl std::fmt::Debug for VersementOrganisme {
    /// Ni BIC ni IBAN.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VersementOrganisme")
            .field("organisme", &self.organisme)
            .field("entite_affectation", &self.entite_affectation)
            .field("montant", &self.montant)
            .field("debut", &self.debut)
            .field("fin", &self.fin)
            .field("bic", &masque_option(self.bic.as_ref()))
            .field("iban", &masque_option(self.iban.as_ref()))
            .field("mode_paiement", &self.mode_paiement)
            .finish()
    }
}

impl std::fmt::Debug for Adresse {
    /// Ni voie, ni code postal, ni localité.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Adresse(<masquée>)")
    }
}

impl std::fmt::Debug for VersementIndividu {
    /// Identifiant du taux PAS (donnée fiscale individuelle) masqué.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VersementIndividu")
            .field("date", &self.date)
            .field("net_fiscal", &self.net_fiscal)
            .field("net_verse", &self.net_verse)
            .field("taux_pas", &self.taux_pas)
            .field("type_taux_pas", &self.type_taux_pas)
            .field(
                "identifiant_taux_pas",
                &masque_option(self.identifiant_taux_pas.as_ref()),
            )
            .field("montant_pas", &self.montant_pas)
            .field("soumis_pas", &self.soumis_pas)
            .field("remunerations", &self.remunerations)
            .field("elements_nets", &self.elements_nets)
            .field("bases", &self.bases)
            .finish()
    }
}

impl std::fmt::Debug for Individu {
    /// Ni NIR, ni nom, ni prénoms, ni naissance, ni adresse.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Individu")
            .field("identite", &MASQUE)
            .field("contrats", &self.contrats)
            .field("versements", &self.versements)
            .field("anciennetes", &self.anciennetes)
            .finish()
    }
}

/// S21.G00.40 : contrat (rubriques obligatoires en DSN mensuelle, et taux AT).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Contrat {
    /// .001 date de début.
    pub(crate) date_debut: Date,
    /// .002 statut conventionnel.
    pub(crate) statut_conventionnel: String,
    /// .003 statut catégoriel de retraite complémentaire.
    pub(crate) statut_categoriel: String,
    /// .004 PCS-ESE.
    pub(crate) pcs_ese: String,
    /// .006 libellé de l'emploi.
    pub(crate) libelle_emploi: String,
    /// .007 nature du contrat.
    pub(crate) nature: String,
    /// .008 dispositif de politique publique.
    pub(crate) dispositif: String,
    /// .009 numéro du contrat.
    pub(crate) numero: String,
    /// .011 unité de mesure de la quotité.
    pub(crate) unite_mesure: String,
    /// .012 quotité de référence.
    pub(crate) quotite_reference: String,
    /// .013 quotité du contrat.
    pub(crate) quotite: String,
    /// .014 modalité d'exercice du temps de travail.
    pub(crate) modalite_temps: String,
    /// .016 complément de base au régime obligatoire.
    pub(crate) complement_regime: String,
    /// .017 code IDCC.
    pub(crate) idcc: String,
    /// .018 régime maladie.
    pub(crate) regime_maladie: String,
    /// .019 lieu de travail (SIRET).
    pub(crate) lieu_travail: String,
    /// .020 régime vieillesse.
    pub(crate) regime_vieillesse: String,
    /// .024 travailleur à l'étranger.
    pub(crate) travailleur_etranger: String,
    /// .026 statut d'emploi.
    pub(crate) statut_emploi: String,
    /// .036 emplois multiples.
    pub(crate) emplois_multiples: String,
    /// .037 employeurs multiples.
    pub(crate) employeurs_multiples: String,
    /// .039 régime AT.
    pub(crate) regime_at: String,
    /// .040 code risque AT.
    pub(crate) code_risque_at: String,
    /// .043 taux AT.
    pub(crate) taux_at: Option<String>,
    /// S21.G00.70.
    pub(crate) affiliations: Vec<Affiliation>,
    /// S21.G00.71.
    pub(crate) retraites: UnOuPlus<RetraiteComplementaire>,
}

/// S21.G00.70 : affiliation du salarié à un contrat de protection sociale complémentaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Affiliation {
    /// .004 option retenue (fournie par l'organisme, sur sa demande).
    pub(crate) option: Option<String>,
    /// .005 population de rattachement (fournie par l'organisme, sur sa demande).
    pub(crate) population: Option<String>,
    /// .012 identifiant technique de l'affiliation.
    pub(crate) identifiant: String,
    /// .013 identifiant technique de l'adhésion.
    pub(crate) adhesion: String,
}

/// S21.G00.71 : retraite complémentaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RetraiteComplementaire {
    /// .002 code régime.
    pub(crate) code_regime: String,
}

/// S21.G00.50 : versement individu.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct VersementIndividu {
    /// .001 date de versement.
    pub(crate) date: Date,
    /// .002 rémunération nette fiscale.
    pub(crate) net_fiscal: Montant,
    /// .004 montant net versé.
    pub(crate) net_verse: Montant,
    /// .006 taux PAS (pourcentage).
    pub(crate) taux_pas: String,
    /// .007 type du taux PAS.
    pub(crate) type_taux_pas: String,
    /// .008 identifiant du taux PAS.
    pub(crate) identifiant_taux_pas: Option<String>,
    /// .009 montant du PAS.
    pub(crate) montant_pas: Montant,
    /// .013 montant soumis au PAS.
    pub(crate) soumis_pas: Montant,
    /// S21.G00.51.
    pub(crate) remunerations: UnOuPlus<Remuneration>,
    /// S21.G00.58.
    pub(crate) elements_nets: Vec<ElementNet>,
    /// S21.G00.78.
    pub(crate) bases: Vec<BaseAssujettie>,
}

/// S21.G00.51 : rémunération.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Remuneration {
    /// .001 début de période de paie.
    pub(crate) debut: Date,
    /// .002 fin de période de paie.
    pub(crate) fin: Date,
    /// .010 numéro du contrat.
    pub(crate) contrat: String,
    /// .011 type.
    pub(crate) type_remuneration: String,
    /// .013 montant.
    pub(crate) montant: Montant,
    /// S21.G00.53.
    pub(crate) activites: Vec<Activite>,
}

/// S21.G00.53 : activité.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Activite {
    /// .001 type.
    pub(crate) type_activite: String,
    /// .002 mesure.
    pub(crate) mesure: String,
}

/// S21.G00.58 : élément de revenu calculé en net.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ElementNet {
    /// .003 type.
    pub(crate) type_element: String,
    /// .004 montant.
    pub(crate) montant: Montant,
}

/// S21.G00.78 : base assujettie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BaseAssujettie {
    /// .001 code.
    pub(crate) code: String,
    /// .002 début de période.
    pub(crate) debut: Date,
    /// .003 fin de période.
    pub(crate) fin: Date,
    /// .004 montant.
    pub(crate) montant: Montant,
    /// .005 identifiant technique de l'affiliation (base 31 seulement).
    pub(crate) affiliation: Option<String>,
    /// S21.G00.79.
    pub(crate) composants: Vec<Composant>,
    /// S21.G00.81.
    pub(crate) cotisations: Vec<CotisationIndividuelle>,
}

/// S21.G00.79 : composant de base assujettie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Composant {
    /// .001 type.
    pub(crate) type_composant: String,
    /// .004 montant.
    pub(crate) montant: Montant,
}

/// S21.G00.81 : cotisation individuelle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CotisationIndividuelle {
    /// .001 code.
    pub(crate) code: String,
    /// .002 identifiant de l'organisme.
    pub(crate) organisme: Option<String>,
    /// .003 assiette.
    pub(crate) assiette: Option<Montant>,
    /// .004 montant.
    pub(crate) montant: Option<Montant>,
    /// .005 code INSEE commune.
    pub(crate) commune: Option<String>,
    /// .007 taux.
    pub(crate) taux: Option<String>,
}

/// S21.G00.86 : ancienneté.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Anciennete {
    /// .001 type.
    pub(crate) type_anciennete: String,
    /// .002 unité.
    pub(crate) unite: String,
    /// .003 valeur.
    pub(crate) valeur: String,
    /// .005 numéro du contrat.
    pub(crate) contrat: String,
}

/// Message DSN mensuelle complet (un envoi, une déclaration).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DsnMensuelle {
    /// S10.G00.00 (avec S10.G00.01 et S10.G00.02).
    pub(crate) envoi: Envoi,
    /// S20.G00.05 (avec S21).
    pub(crate) declaration: Declaration,
}

fn adresse(b: B, numeros: [&str; 3], a: &Adresse) -> B {
    b.r(numeros[0], a.voie.clone())
        .r(numeros[1], a.code_postal.clone())
        .r(numeros[2], a.localite.clone())
}

impl Individu {
    fn noeud(&self) -> Noeud {
        let b = B::new("S21.G00.30")
            .r("001", self.nir.clone())
            .r("002", self.nom.clone())
            .r("004", self.prenoms.clone())
            .r("006", self.date_naissance.clone())
            .o("007", self.lieu_naissance.clone());
        let b = adresse(b, ["008", "009", "010"], &self.adresse)
            .r("013", self.codification_ue.clone())
            .r("014", self.departement_naissance.clone())
            .r("015", self.pays_naissance.clone());
        b.e(self.contrats.iter().map(Contrat::noeud))
            .e(self.versements.iter().map(VersementIndividu::noeud))
            .e(self.anciennetes.iter().map(|a| {
                B::new("S21.G00.86")
                    .r("001", a.type_anciennete.clone())
                    .r("002", a.unite.clone())
                    .r("003", a.valeur.clone())
                    .r("005", a.contrat.clone())
                    .fin()
            }))
            .fin()
    }
}

impl Contrat {
    fn noeud(&self) -> Noeud {
        B::new("S21.G00.40")
            .d("001", self.date_debut)
            .r("002", self.statut_conventionnel.clone())
            .r("003", self.statut_categoriel.clone())
            .r("004", self.pcs_ese.clone())
            .r("006", self.libelle_emploi.clone())
            .r("007", self.nature.clone())
            .r("008", self.dispositif.clone())
            .r("009", self.numero.clone())
            .r("011", self.unite_mesure.clone())
            .r("012", self.quotite_reference.clone())
            .r("013", self.quotite.clone())
            .r("014", self.modalite_temps.clone())
            .r("016", self.complement_regime.clone())
            .r("017", self.idcc.clone())
            .r("018", self.regime_maladie.clone())
            .r("019", self.lieu_travail.clone())
            .r("020", self.regime_vieillesse.clone())
            .r("024", self.travailleur_etranger.clone())
            .r("026", self.statut_emploi.clone())
            .r("036", self.emplois_multiples.clone())
            .r("037", self.employeurs_multiples.clone())
            .r("039", self.regime_at.clone())
            .r("040", self.code_risque_at.clone())
            .o("043", self.taux_at.clone())
            .e(self.affiliations.iter().map(|a| {
                B::new("S21.G00.70")
                    .o("004", a.option.clone())
                    .o("005", a.population.clone())
                    .r("012", a.identifiant.clone())
                    .r("013", a.adhesion.clone())
                    .fin()
            }))
            .e(self
                .retraites
                .iter()
                .map(|r| B::new("S21.G00.71").r("002", r.code_regime.clone()).fin()))
            .fin()
    }
}

impl VersementIndividu {
    fn noeud(&self) -> Noeud {
        B::new("S21.G00.50")
            .d("001", self.date)
            .m("002", self.net_fiscal)
            .m("004", self.net_verse)
            .r("006", self.taux_pas.clone())
            .r("007", self.type_taux_pas.clone())
            .o("008", self.identifiant_taux_pas.clone())
            .m("009", self.montant_pas)
            .m("013", self.soumis_pas)
            .e(self.remunerations.iter().map(|r| {
                B::new("S21.G00.51")
                    .d("001", r.debut)
                    .d("002", r.fin)
                    .r("010", r.contrat.clone())
                    .r("011", r.type_remuneration.clone())
                    .m("013", r.montant)
                    .e(r.activites.iter().map(|a| {
                        B::new("S21.G00.53")
                            .r("001", a.type_activite.clone())
                            .r("002", a.mesure.clone())
                            .fin()
                    }))
                    .fin()
            }))
            .e(self.elements_nets.iter().map(|n| {
                B::new("S21.G00.58")
                    .r("003", n.type_element.clone())
                    .m("004", n.montant)
                    .fin()
            }))
            .e(self.bases.iter().map(|b| {
                B::new("S21.G00.78")
                    .r("001", b.code.clone())
                    .d("002", b.debut)
                    .d("003", b.fin)
                    .m("004", b.montant)
                    .o("005", b.affiliation.clone())
                    .e(b.composants.iter().map(|c| {
                        B::new("S21.G00.79")
                            .r("001", c.type_composant.clone())
                            .m("004", c.montant)
                            .fin()
                    }))
                    .e(b.cotisations.iter().map(|c| {
                        B::new("S21.G00.81")
                            .r("001", c.code.clone())
                            .o("002", c.organisme.clone())
                            .o("003", c.assiette.map(montant))
                            .o("004", c.montant.map(montant))
                            .o("005", c.commune.clone())
                            .o("007", c.taux.clone())
                            .fin()
                    }))
                    .fin()
            }))
            .fin()
    }
}

impl DsnMensuelle {
    /// Arbre du message, pied (S90) compris : le total de rubriques est compté sur l'arbre.
    #[must_use]
    pub(crate) fn message(&self) -> Message {
        let e = &self.envoi;
        let emetteur = adresse(
            B::new("S10.G00.01")
                .r("001", e.emetteur.siren.clone())
                .r("002", e.emetteur.nic.clone())
                .r("003", e.emetteur.raison_sociale.clone()),
            ["004", "005", "006"],
            &e.emetteur.adresse,
        )
        .fin();
        let contact = B::new("S10.G00.02")
            .r("002", e.contact.nom.clone())
            .r("004", e.contact.mel.clone())
            .r("005", e.contact.telephone.clone())
            .fin();
        let envoi = B::new("S10.G00.00")
            .r("001", e.logiciel.clone())
            .r("002", e.editeur.clone())
            .o("003", e.version_logiciel.clone())
            .r("005", e.essai_ou_reel.clone())
            .r("006", e.norme.clone())
            .r("007", e.point_depot.clone())
            .r("008", e.type_envoi.clone())
            .e([emetteur, contact])
            .fin();

        let d = &self.declaration;
        let ent = &d.entreprise;
        let et = &ent.etablissement;
        let etablissement = adresse(
            B::new("S21.G00.11").r("001", et.nic.clone()),
            ["003", "004", "005"],
            &et.adresse,
        )
        .r("022", et.idcc.clone())
        .e(et.adhesions.iter().map(|a| {
            B::new("S21.G00.15")
                .r("001", a.reference.clone())
                .r("002", a.organisme.clone())
                .o("003", a.delegataire.clone())
                .r("004", a.personnel_couvert.clone())
                .r("005", a.identifiant.clone())
                .fin()
        }))
        .e(et.versements.iter().map(|v| {
            B::new("S21.G00.20")
                .r("001", v.organisme.clone())
                .o("002", v.entite_affectation.clone())
                .o("003", v.bic.clone())
                .o("004", v.iban.clone())
                .m("005", v.montant)
                .d("006", v.debut)
                .d("007", v.fin)
                .r("010", v.mode_paiement.clone())
                .fin()
        }))
        .e(et.bordereaux.iter().map(|b| {
            B::new("S21.G00.22")
                .r("001", b.organisme.clone())
                .d("003", b.debut)
                .d("004", b.fin)
                .m("005", b.montant)
                .e(b.cotisations.iter().map(|c| {
                    B::new("S21.G00.23")
                        .r("001", c.code.clone())
                        .r("002", c.qualifiant.clone())
                        .o("003", c.taux.clone())
                        .o("004", c.assiette.map(montant))
                        .o("005", c.montant.map(montant))
                        .o("006", c.commune.clone())
                        .fin()
                }))
                .fin()
        }))
        .e(et.individus.iter().map(Individu::noeud))
        .fin();
        let entreprise = adresse(
            B::new("S21.G00.06")
                .r("001", ent.siren.clone())
                .r("002", ent.nic_siege.clone()),
            ["004", "005", "006"],
            &ent.adresse,
        )
        .o("015", ent.idcc.clone())
        .e([etablissement])
        .fin();
        let declaration = B::new("S20.G00.05")
            .r("001", d.nature.clone())
            .r("002", d.type_declaration.clone())
            .r("003", d.fraction.clone())
            .r("004", d.numero_ordre.clone())
            .d("005", d.mois)
            .d("007", d.date_constitution)
            .r("008", d.champ.clone())
            .r("010", d.devise.clone())
            .e([entreprise])
            .fin();

        let mut m = Message {
            racines: vec![envoi, declaration],
        };
        // Pied : deux rubriques de plus que l'arbre.
        let total = m.lignes().len().saturating_add(2);
        m.racines.push(
            B::new("S90.G00.90")
                .r("001", total.to_string())
                .r("002", "1")
                .fin(),
        );
        m
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::norme::{Maximum, Norme};

    #[test]
    fn dsn_modele_cardinalites_conformes_au_catalogue() {
        let n = Norme::p27v01().unwrap();
        for (bloc, min, max) in CARDINALITES {
            let def = n.bloc(bloc).unwrap_or_else(|| panic!("{bloc} absent"));
            assert_eq!(def.min, *min, "{bloc} : minimum");
            let attendu = match def.max {
                Maximum::Borne(b) => Some(b),
                Maximum::NonBorne => None,
            };
            assert_eq!(attendu, *max, "{bloc} : maximum");
        }
    }
}
