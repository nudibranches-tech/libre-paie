//! Bordure de la DPAE **d'essai** (ADR-0019, ADR-0022) : assemble l'embauche de `paie-dpae` à
//! partir des données saisies (dossier, fiche de paie, données déclaratives, identité chiffrée),
//! puis appelle le générateur, qui relit son fichier avec le validateur natif.
//!
//! - **Essai seulement** : `paie-dpae` n'a pas de variante réelle ; ce serveur n'a aucun client de
//!   dépôt et ne transmet rien. Le service DPAE en DSN n'ouvre qu'à la fin du premier semestre 2027
//!   (fiche n° 3300 de net-entreprises, modifiée le 15/10/2026) : d'ici là, la DPAE se fait à la
//!   main auprès de l'Urssaf.
//! - **Date et heure de la déclaration** : l'instant de l'horloge de la bordure, converti en heure
//!   légale de la France métropolitaine (le délai légal se compte en jours et, le jour même, à
//!   l'heure prévisible d'embauche). Un établissement hors de la métropole est refusé : son heure
//!   légale n'est pas prise en charge.
//! - Échec fermé : une donnée manquante, une nature de contrat que le signalement n'admet pas, un
//!   paramètre absent du référentiel ou une anomalie bloquante empêchent le fichier, avec un motif
//!   en français.

use paie_dpae::entree::{
    AdresseEntreprise, AdresseSalarie, ContactDeclare, Contacts, Contrat, Coordonnees,
    DateNaissance, Declaration, DonneePersonnelle, Embauche, Emetteur, Entreprise, Etablissement,
    Heure, IdentifiantSalarie, LieuNaissance, Logiciel, NatureContrat, ObjetContact,
    Salarie as SalarieDpae, ServiceSanteTravail, Sexe,
};
use paie_dpae::{Anomalie, Catalogue, Delai, DpaeEssai, ErreurGeneration, ParametresDpae};
use paie_moteur::nombre::lire_date;
use paie_referentiel::Referentiel;
use paie_referentiel::time::{
    Date, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset, Weekday,
};

use super::declaratif::{
    DonneesDeclaratives, EDITEUR, LOGICIEL, PAYS_FRANCE, SalarieDeclare, VERSION, lire_heure,
};
use super::depot::{Dossier, ParametresDsn, Salarie};

/// Catalogue de la nature 10, chargé une fois au démarrage.
#[derive(Debug)]
pub(crate) struct OutilsDpae {
    catalogue: Catalogue,
}

impl OutilsDpae {
    /// Charge le catalogue P27V01 de la DPAE embarqué.
    ///
    /// # Errors
    /// Catalogue incohérent : le serveur refuse de démarrer.
    pub(crate) fn p27v01() -> Result<Self, String> {
        Catalogue::p27v01()
            .map(|catalogue| Self { catalogue })
            .map_err(|e| format!("catalogue DPAE : {e}"))
    }

    /// Le catalogue.
    pub(crate) fn catalogue(&self) -> &Catalogue {
        &self.catalogue
    }
}

/// Territoire dont l'heure légale est prise en charge.
const METROPOLE: &str = "metropole";
/// Code du service de santé au travail interne (`S21.G00.30.030`) : il exige un second contact
/// (objet 17) que l'écran ne saisit pas.
const MEDECINE_INTERNE: &str = "MT01";

/// Heure légale de la France métropolitaine à l'instant `t` : UTC+1, et UTC+2 pendant l'heure
/// d'été, du dernier dimanche de mars au dernier dimanche d'octobre, à 1 h UTC (directive
/// 2000/84/CE du 19 janvier 2001, articles 2 et 3).
pub(crate) fn heure_legale_metropole(t: OffsetDateTime) -> Option<PrimitiveDateTime> {
    let t = t.to_offset(UtcOffset::UTC);
    let bascule = |mois: Month| -> Option<OffsetDateTime> {
        let mut d = Date::from_calendar_date(t.year(), mois, 1)
            .ok()?
            .replace_day(mois.length(t.year()))
            .ok()?;
        while d.weekday() != Weekday::Sunday {
            d = d.previous_day()?;
        }
        Some(PrimitiveDateTime::new(d, Time::from_hms(1, 0, 0).ok()?).assume_utc())
    };
    let ete = t >= bascule(Month::March)? && t < bascule(Month::October)?;
    let decalage = UtcOffset::from_hms(if ete { 2 } else { 1 }, 0, 0).ok()?;
    let local = t.to_offset(decalage);
    Some(PrimitiveDateTime::new(local.date(), local.time()))
}

/// Ce qui est connu de l'embauche, même quand le fichier ne peut pas être produit.
#[derive(Debug, Clone)]
pub(crate) struct Calendrier {
    /// Date et heure de la déclaration (heure légale de métropole).
    pub(crate) declaree_le: PrimitiveDateTime,
    /// Date prévisible d'embauche (début du contrat de paie).
    pub(crate) embauche_le: Date,
    /// Paramètre du délai lu dans le référentiel, s'il est connu.
    pub(crate) parametres: Option<ParametresDpae>,
    /// Classement de la déclaration selon ce délai.
    pub(crate) delai: Option<Delai>,
}

/// Issue de la DPAE d'essai d'un salarié.
#[derive(Debug)]
pub(crate) enum IssueDpae {
    /// Données à saisir avant de produire le fichier (liste en français).
    DonneesManquantes(Vec<String>),
    /// Refus avant la génération, motif en français.
    Refusee(String),
    /// Le générateur a refusé : anomalies bloquantes (identifiants, sans valeur).
    Anomalies(Vec<Anomalie>),
    /// Fichier d'essai produit et relu sans anomalie bloquante.
    Generee(Box<DpaeEssai>),
}

/// DPAE d'essai d'un salarié.
#[derive(Debug)]
pub(crate) struct PreparationDpae {
    /// Dates de la déclaration et de l'embauche, délai.
    pub(crate) calendrier: Option<Calendrier>,
    /// Issue.
    pub(crate) issue: IssueDpae,
}

fn refus(calendrier: Option<Calendrier>, motif: impl Into<String>) -> PreparationDpae {
    PreparationDpae {
        calendrier,
        issue: IssueDpae::Refusee(motif.into()),
    }
}

/// Nom du fichier téléchargé : « ESSAI », le SIRET de l'établissement et la date de constitution
/// du fichier. Aucune donnée personnelle (ni nom, ni NIR, ni date d'embauche : avec le SIRET d'une
/// petite entreprise, elle pourrait désigner une personne).
pub(crate) fn nom_fichier(d: &Dossier, s: &Salarie, constitue_le: Date) -> String {
    let siret = d
        .etablissement(&s.etablissement)
        .map_or("", |e| e.siret.as_str());
    format!(
        "DPAE-ESSAI-{siret}-{:04}{:02}{:02}.dsn",
        constitue_le.year(),
        u8::from(constitue_le.month()),
        constitue_le.day()
    )
}

fn personnelle(v: &str) -> DonneePersonnelle {
    DonneePersonnelle::nouvelle(v)
}

/// Nature du contrat de la DPAE. La date de fin prévisionnelle d'un CDD est celle des données
/// déclaratives du contrat, la même que celle de la DSN mensuelle (`S21.G00.40.010`) : jamais la
/// date de fin de la fiche de paie, ni une valeur par défaut.
fn nature(code: &str, fin: Option<Date>) -> Result<NatureContrat, String> {
    let fin_exigee = || {
        fin.ok_or_else(|| {
            "contrat à durée déterminée sans date de fin prévisionnelle dans les données \
             déclaratives du contrat"
                .to_owned()
        })
    };
    Ok(match code {
        "01" => NatureContrat::CdiPrive,
        "02" => NatureContrat::CddPrive {
            fin_previsionnelle: fin_exigee()?,
        },
        "09" => NatureContrat::CdiPublic,
        "10" => NatureContrat::CddPublic {
            fin_previsionnelle: fin_exigee()?,
        },
        autre => {
            return Err(format!(
                "nature de contrat {autre} : le signalement DPAE n'admet que les codes 01, 02, 09 et 10"
            ));
        }
    })
}

/// Dispositif de politique publique de la DPAE : le code `99` de la DSN mensuelle (aucun
/// dispositif) n'est pas admis en nature 10 (`S21.G00.40.008/CCH-17`) ; la rubrique, facultative,
/// est alors omise. Tout autre code est transmis tel quel et contrôlé par le validateur.
fn dispositif(code: &str) -> Option<String> {
    (code != AUCUN_DISPOSITIF).then(|| code.to_owned())
}

/// Code « aucun dispositif » de la DSN mensuelle (`S21.G00.40.008`).
const AUCUN_DISPOSITIF: &str = "99";

fn objet_contact(code: &str) -> Option<ObjetContact> {
    match code {
        "06" => Some(ObjetContact::IdentificationSalaries),
        "07" => Some(ObjetContact::IdentificationEtablissement),
        "08" => Some(ObjetContact::TousOrganismes),
        _ => None,
    }
}

/// Assemble l'embauche. Les données personnelles ne sortent d'ici que dans le fichier.
fn embauche(
    d: &Dossier,
    s: &Salarie,
    p: &ParametresDsn,
    x: &DonneesDeclaratives,
    decl: &SalarieDeclare,
    declaree_le: PrimitiveDateTime,
) -> Result<Embauche, String> {
    let dec = x
        .declarant
        .as_ref()
        .ok_or_else(|| "déclarant non saisi".to_owned())?;
    let etab = d
        .etablissement(&s.etablissement)
        .ok_or_else(|| "établissement d'affectation inconnu".to_owned())?;
    let etab_dsn = p
        .etablissements
        .get(&etab.code)
        .ok_or_else(|| "données déclaratives de l'établissement non saisies".to_owned())?;
    let entree = p
        .salaries
        .get(&s.code)
        .ok_or_else(|| "données déclaratives du salarié non saisies".to_owned())?;
    let contrat_paie = &s
        .saisie
        .as_ref()
        .ok_or_else(|| "salarié de démonstration : aucune fiche saisie".to_owned())?
        .contrat;
    let (h, m) =
        lire_heure(&decl.heure_embauche).ok_or_else(|| "heure d'embauche illisible".to_owned())?;
    let naissance =
        lire_date(&decl.date_naissance).ok_or_else(|| "date de naissance illisible".to_owned())?;
    let lieu = if decl.pays_naissance == PAYS_FRANCE {
        LieuNaissance::France {
            departement: personnelle(&decl.departement_naissance),
            commune: personnelle(&decl.lieu_naissance),
        }
    } else {
        LieuNaissance::Etranger {
            code_pays: personnelle(&decl.pays_naissance),
            libelle_pays: personnelle(decl.libelle_pays_naissance.as_deref().ok_or_else(|| {
                "libellé du pays de naissance non saisi (naissance hors de France)".to_owned()
            })?),
            localite: personnelle(&decl.lieu_naissance),
        }
    };
    let sexe = match decl.sexe.as_str() {
        "01" => Sexe::Masculin,
        "02" => Sexe::Feminin,
        _ => return Err("sexe : code inconnu".to_owned()),
    };
    if decl.sante_travail == MEDECINE_INTERNE {
        return Err(
            "médecine du travail interne : le second contact qu'elle exige (objet 17) ne se saisit pas encore à l'écran"
                .to_owned(),
        );
    }
    let coordonnees = Coordonnees {
        nom: personnelle(&p.contact.nom),
        courriel: personnelle(&p.contact.mel),
        telephone: personnelle(&p.contact.telephone),
    };
    let adresse_entreprise = |a: &paie_dsn::generateur::AdresseEntree| AdresseEntreprise {
        voie: a.voie.clone(),
        code_postal: a.code_postal.clone(),
        localite: a.localite.clone(),
    };
    let numero_ordre: u64 = dec
        .numero_ordre
        .parse()
        .map_err(|_| "numéro d'ordre illisible".to_owned())?;
    Ok(Embauche {
        logiciel: Logiciel {
            nom: LOGICIEL.to_owned(),
            editeur: EDITEUR.to_owned(),
            version: VERSION.to_owned(),
        },
        declaration: Declaration {
            numero_ordre,
            date_constitution: declaree_le.date(),
            heure_constitution: Heure {
                heure: declaree_le.hour(),
                minute: declaree_le.minute(),
            },
        },
        emetteur: Emetteur {
            siren: p.emetteur.siren.clone(),
            nic: p.emetteur.nic.clone(),
            raison_sociale: p.emetteur.raison_sociale.clone(),
            adresse: adresse_entreprise(&p.emetteur.adresse),
            contact: coordonnees.clone(),
        },
        entreprise: Entreprise {
            siren: p.entreprise.siren.clone(),
            code_postal: p.entreprise.adresse.code_postal.clone(),
            localite: p.entreprise.adresse.localite.clone(),
        },
        etablissement: Etablissement {
            nic: etab_dsn.entree.nic.clone(),
            adresse: adresse_entreprise(&etab_dsn.entree.adresse),
        },
        contacts: Contacts {
            premier: ContactDeclare {
                coordonnees,
                objet: objet_contact(&dec.contact_objet_dpae)
                    .ok_or_else(|| "objet du contact de la DPAE inconnu".to_owned())?,
            },
            autres: Vec::new(),
        },
        salarie: SalarieDpae {
            identifiant: IdentifiantSalarie::Nir(personnelle(&entree.identite.nir)),
            nom_famille: personnelle(&entree.identite.nom),
            nom_usage: decl.nom_usage.as_deref().map(personnelle),
            prenoms: personnelle(&entree.identite.prenoms),
            sexe,
            date_naissance: DateNaissance::nouvelle(naissance),
            lieu_naissance: lieu,
            adresse: AdresseSalarie::France {
                voie: personnelle(&entree.identite.adresse.voie),
                code_postal: personnelle(&entree.identite.adresse.code_postal),
                localite: personnelle(&entree.identite.adresse.localite),
            },
            sante_travail: ServiceSanteTravail::Externe(decl.sante_travail.clone()),
        },
        contrat: Contrat {
            date_embauche: contrat_paie.date_debut,
            heure_embauche: Heure {
                heure: h,
                minute: m,
            },
            nature: nature(&entree.contrat.nature, entree.contrat.fin_previsionnelle)?,
            periode_essai_jours: decl.periode_essai_jours,
            dispositif_politique_publique: dispositif(&entree.contrat.dispositif),
            libelle_emploi: Some(entree.contrat.libelle_emploi.clone()),
        },
    })
}

/// Prépare la DPAE d'essai du salarié `s` du dossier `d`, déclarée à l'instant `maintenant`.
///
/// `p` : données déclaratives DSN assemblées (identité comprise) ; `x` : données saisies (qui
/// portent les données d'embauche propres à la DPAE).
pub(crate) fn preparer(
    outils: &OutilsDpae,
    referentiel: &Referentiel,
    d: &Dossier,
    s: &Salarie,
    p: Option<&ParametresDsn>,
    x: &DonneesDeclaratives,
    maintenant: OffsetDateTime,
) -> PreparationDpae {
    let Some(contrat) = s.saisie.as_ref().map(|f| &f.contrat) else {
        return refus(
            None,
            "salarié de démonstration : ses entrées sont celles d'un bulletin de référence, sans fiche ni données d'embauche saisies",
        );
    };
    let territoire = d
        .etablissement(&s.etablissement)
        .and_then(|e| e.paie.as_ref())
        .map(|e| e.territoire.as_str());
    if territoire != Some(METROPOLE) {
        return refus(
            None,
            "établissement hors de la métropole : son heure légale n'est pas prise en charge, la date et l'heure de la déclaration ne peuvent pas être établies",
        );
    }
    let Some(declaree_le) = heure_legale_metropole(maintenant) else {
        return refus(None, "heure légale de la déclaration impossible à établir");
    };
    let parametres =
        ParametresDpae::depuis_referentiel(referentiel, contrat.date_debut, maintenant).ok();
    let calendrier = Calendrier {
        declaree_le,
        embauche_le: contrat.date_debut,
        delai: parametres.as_ref().map(|q| {
            paie_dpae::delai(
                declaree_le.date(),
                contrat.date_debut,
                q.delai_anticipation_max_jours,
            )
        }),
        parametres: parametres.clone(),
    };
    let mut manquants = Vec::new();
    if x.declarant.is_none() {
        manquants.push("déclarant du dossier (émetteur, contact, siège)".to_owned());
    }
    if !x.etablissements.contains_key(&s.etablissement) {
        manquants.push("données déclaratives de l'établissement d'affectation".to_owned());
    }
    let decl = x.salaries.get(&s.code);
    if decl.is_none() {
        manquants.push("données déclaratives et d'embauche du salarié".to_owned());
    }
    let (Some(p), Some(decl), true) = (p, decl, manquants.is_empty()) else {
        if manquants.is_empty() {
            manquants.push("identité du salarié".to_owned());
        }
        return PreparationDpae {
            calendrier: Some(calendrier),
            issue: IssueDpae::DonneesManquantes(manquants),
        };
    };
    let Some(parametres) = parametres else {
        return refus(
            Some(calendrier),
            "le délai légal de la DPAE n'est pas connu du référentiel à la date d'embauche : rien n'est produit",
        );
    };
    let e = match embauche(d, s, p, x, decl, declaree_le) {
        Ok(e) => e,
        Err(m) => return refus(Some(calendrier), m),
    };
    let issue = match paie_dpae::generer(&outils.catalogue, &e, &parametres) {
        Ok(g) => IssueDpae::Generee(Box::new(g)),
        Err(ErreurGeneration::Refusee { anomalies }) => IssueDpae::Anomalies(anomalies),
        Err(ErreurGeneration::Ecriture { rubrique }) => IssueDpae::Refusee(format!(
            "une valeur ne s'écrit pas au format de la norme (rubrique {rubrique}) : caractère hors de l'alphabet latin, valeur vide ou trop longue"
        )),
    };
    PreparationDpae {
        calendrier: Some(calendrier),
        issue,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use paie_referentiel::instant_exact;

    fn local(t: &str) -> String {
        let x = heure_legale_metropole(instant_exact(t).unwrap()).unwrap();
        format!("{} {:02}:{:02}", x.date(), x.hour(), x.minute())
    }

    /// Heure d'été 2027 : du dimanche 28 mars au dimanche 31 octobre, à 1 h UTC (derniers
    /// dimanches lus au calendrier) ; heure normale UTC+1 sinon.
    #[test]
    fn heure_legale_bascules_2027() {
        assert_eq!(local("2026-12-20T10:00:00Z"), "2026-12-20 11:00");
        assert_eq!(local("2026-12-31T23:30:00Z"), "2027-01-01 00:30");
        assert_eq!(local("2027-03-28T00:59:00Z"), "2027-03-28 01:59");
        assert_eq!(local("2027-03-28T01:00:00Z"), "2027-03-28 03:00");
        assert_eq!(local("2027-10-31T00:59:00Z"), "2027-10-31 02:59");
        assert_eq!(local("2027-10-31T01:00:00Z"), "2027-10-31 02:00");
        assert_eq!(local("2027-07-14T22:30:00Z"), "2027-07-15 00:30");
    }

    #[test]
    fn natures_admises_par_le_signalement() {
        let fin = Date::from_calendar_date(2027, Month::June, 30).unwrap();
        assert!(matches!(nature("01", None), Ok(NatureContrat::CdiPrive)));
        assert!(nature("02", None).is_err(), "CDD sans fin");
        assert!(matches!(
            nature("02", Some(fin)),
            Ok(NatureContrat::CddPrive { .. })
        ));
        assert!(nature("03", None).is_err(), "nature non admise");
    }
}
