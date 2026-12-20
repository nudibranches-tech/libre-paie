//! Dépôt en mémoire : l'implémentation de démonstration du trait [`Depot`].
//!
//! Les données sont rangées **par cabinet** ; chaque méthode commence par sélectionner le cabinet
//! du tenant, et ne voit rien d'autre.

use std::collections::BTreeMap;
use std::future::{Future, ready};
use std::sync::RwLock;

use paie_types::CabinetId;

use super::declaratif::{DonneesDeclaratives, assembler_dsn, change_la_tenue};
use super::depot::{
    Cabinet, Cloture, CompteConges, Cycle, Depot, Dossier, ErreurDepot, Etablissement,
    IdentiteSaisie, ParametrageConges, ParametresDsn, ResultatDepot, SaisieDossier,
    SaisieEtablissement, SaisieSalarie, Salarie, Tenant,
};

/// Données d'un cabinet.
#[derive(Debug, Clone)]
pub(crate) struct DonneesCabinet {
    /// Le cabinet.
    pub(crate) cabinet: Cabinet,
    /// Ses dossiers, chacun avec ses salariés.
    pub(crate) dossiers: Vec<(Dossier, Vec<Salarie>)>,
    /// Données déclaratives DSN, par code de dossier.
    pub(crate) dsn: BTreeMap<String, ParametresDsn>,
    /// Paramétrage des congés, par code de dossier.
    pub(crate) conges: BTreeMap<String, ParametrageConges>,
    /// Comptes de congés, par (dossier, salarié).
    pub(crate) comptes: BTreeMap<(String, String), CompteConges>,
    /// Clôtures, par code de dossier, de la plus ancienne à la plus récente.
    pub(crate) clotures: BTreeMap<String, Vec<Cloture>>,
    /// Identités saisies à la création des salariés, par (dossier, salarié) : la mémoire du
    /// processus seulement (le dépôt PostgreSQL les chiffre).
    pub(crate) identites: BTreeMap<(String, String), IdentiteSaisie>,
    /// Données déclaratives saisies, par code de dossier.
    pub(crate) declaratifs: BTreeMap<String, DonneesDeclaratives>,
}

/// Dépôt en mémoire, cloisonné par cabinet.
#[derive(Debug, Default)]
pub(crate) struct DepotMemoire {
    cabinets: RwLock<BTreeMap<CabinetId, DonneesCabinet>>,
}

fn introuvable(quoi: impl Into<String>) -> ErreurDepot {
    ErreurDepot::Introuvable { quoi: quoi.into() }
}

fn refuse(motif: impl Into<String>) -> ErreurDepot {
    ErreurDepot::Refuse {
        motif: motif.into(),
    }
}

/// Refus d'un paramétrage des congés qui changerait la tenue d'un compteur existant.
pub(crate) const TENUE: &str = "des comptes de congés existent : l'unité, la période de référence et les jours décomptés ne se modifient plus (le compteur est tenu avec eux)";

const DEMONSTRATION: &str = "dossier de démonstration en lecture seule : ses entrées sont celles des bulletins de référence";

fn indisponible() -> ErreurDepot {
    ErreurDepot::Indisponible {
        raison: "verrou du dépôt en mémoire empoisonné".to_owned(),
    }
}

impl DepotMemoire {
    /// Dépôt contenant ces cabinets.
    pub(crate) fn avec(cabinets: Vec<DonneesCabinet>) -> Self {
        Self {
            cabinets: RwLock::new(cabinets.into_iter().map(|d| (d.cabinet.id, d)).collect()),
        }
    }

    fn lire<T>(
        &self,
        t: &Tenant,
        f: impl FnOnce(&DonneesCabinet) -> ResultatDepot<T>,
    ) -> ResultatDepot<T> {
        let cabinets = self.cabinets.read().map_err(|_| indisponible())?;
        let donnees = cabinets
            .get(&t.cabinet())
            .ok_or_else(|| introuvable("cabinet"))?;
        f(donnees)
    }

    fn ecrire<T>(
        &self,
        t: &Tenant,
        f: impl FnOnce(&mut DonneesCabinet) -> ResultatDepot<T>,
    ) -> ResultatDepot<T> {
        let mut cabinets = self.cabinets.write().map_err(|_| indisponible())?;
        let donnees = cabinets
            .get_mut(&t.cabinet())
            .ok_or_else(|| introuvable("cabinet"))?;
        f(donnees)
    }
}

fn trouver<'a>(d: &'a DonneesCabinet, dossier: &str) -> ResultatDepot<&'a (Dossier, Vec<Salarie>)> {
    d.dossiers
        .iter()
        .find(|(x, _)| x.code == dossier)
        .ok_or_else(|| introuvable(format!("dossier {dossier}")))
}

fn trouver_salarie<'a>(
    d: &'a DonneesCabinet,
    dossier: &str,
    salarie: &str,
) -> ResultatDepot<&'a Salarie> {
    trouver(d, dossier)?
        .1
        .iter()
        .find(|s| s.code == salarie)
        .ok_or_else(|| introuvable(format!("salarié {salarie}")))
}

fn trouver_mut<'a>(
    d: &'a mut DonneesCabinet,
    dossier: &str,
) -> ResultatDepot<&'a mut (Dossier, Vec<Salarie>)> {
    d.dossiers
        .iter_mut()
        .find(|(x, _)| x.code == dossier)
        .ok_or_else(|| introuvable(format!("dossier {dossier}")))
}

impl Depot for DepotMemoire {
    fn demonstration(&self) -> bool {
        true
    }

    fn cabinet(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Cabinet>> + Send {
        ready(self.lire(t, |d| Ok(d.cabinet.clone())))
    }

    fn dossiers(&self, t: &Tenant) -> impl Future<Output = ResultatDepot<Vec<Dossier>>> + Send {
        ready(self.lire(t, |d| {
            Ok(d.dossiers.iter().map(|(x, _)| x.clone()).collect())
        }))
    }

    fn dossier(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Dossier>> + Send {
        ready(self.lire(t, |d| trouver(d, dossier).map(|(x, _)| x.clone())))
    }

    fn salaries(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Vec<Salarie>>> + Send {
        ready(self.lire(t, |d| trouver(d, dossier).map(|(_, s)| s.clone())))
    }

    fn salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
    ) -> impl Future<Output = ResultatDepot<Salarie>> + Send {
        ready(self.lire(t, |d| {
            trouver(d, dossier)?
                .1
                .iter()
                .find(|s| s.code == salarie)
                .cloned()
                .ok_or_else(|| introuvable(format!("salarié {salarie}")))
        }))
    }

    fn confirmer_variables(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.ecrire(t, |d| {
            let s = trouver_mut(d, dossier)?
                .1
                .iter_mut()
                .find(|s| s.code == salarie)
                .ok_or_else(|| introuvable(format!("salarié {salarie}")))?;
            s.variables_confirmees = true;
            Ok(())
        }))
    }

    fn changer_cycle(
        &self,
        t: &Tenant,
        dossier: &str,
        cycle: Cycle,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.ecrire(t, |d| {
            trouver_mut(d, dossier)?.0.cycle = cycle;
            Ok(())
        }))
    }

    fn creer_dossier(
        &self,
        t: &Tenant,
        saisie: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        ready(self.creer_dossier_sync(t, saisie))
    }

    fn modifier_dossier(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieDossier,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.modifier_dossier_sync(t, dossier, saisie))
    }

    fn creer_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        ready(self.creer_etablissement_sync(t, dossier, saisie))
    }

    fn modifier_etablissement(
        &self,
        t: &Tenant,
        dossier: &str,
        etablissement: &str,
        saisie: &SaisieEtablissement,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.modifier_etablissement_sync(t, dossier, etablissement, saisie))
    }

    fn creer_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        identite: &IdentiteSaisie,
        saisie: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<String>> + Send {
        ready(self.creer_salarie_sync(t, dossier, identite, saisie))
    }

    fn enregistrer_contrats_psc(
        &self,
        t: &Tenant,
        dossier: &str,
        contrats: &paie_moteur::ContratsPsc,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.enregistrer_contrats_psc_sync(t, dossier, contrats))
    }

    fn modifier_salarie(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
        saisie: &SaisieSalarie,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.modifier_salarie_sync(t, dossier, salarie, saisie))
    }

    fn parametres_dsn(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Option<ParametresDsn>>> + Send {
        ready(self.lire(t, |d| {
            let (dos, _) = trouver(d, dossier)?;
            if let Some(p) = d.dsn.get(dossier) {
                return Ok(Some(p.clone()));
            }
            let Some(x) = d.declaratifs.get(dossier) else {
                return Ok(None);
            };
            let identites: BTreeMap<String, IdentiteSaisie> = d
                .identites
                .iter()
                .filter(|((dd, _), _)| dd == dossier)
                .map(|((_, s), i)| (s.clone(), i.clone()))
                .collect();
            Ok(assembler_dsn(dos, x, &identites))
        }))
    }

    fn donnees_declaratives(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<DonneesDeclaratives>> + Send {
        ready(self.lire(t, |d| {
            trouver(d, dossier)?;
            Ok(d.declaratifs.get(dossier).cloned().unwrap_or_default())
        }))
    }

    fn enregistrer_donnees_declaratives(
        &self,
        t: &Tenant,
        dossier: &str,
        donnees: DonneesDeclaratives,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.ecrire(t, |c| {
            let (d, salaries) = trouver(c, dossier)?;
            saisissable(d)?;
            if donnees
                .etablissements
                .keys()
                .any(|e| d.etablissement(e).is_none())
            {
                return Err(introuvable("établissement"));
            }
            if donnees
                .salaries
                .keys()
                .any(|s| !salaries.iter().any(|x| &x.code == s))
            {
                return Err(introuvable("salarié"));
            }
            let stockee = c.declaratifs.get(dossier).map_or(0, |x| x.version);
            if stockee != donnees.version {
                return Err(ErreurDepot::Concurrence {
                    quoi: "données déclaratives du dossier".to_owned(),
                });
            }
            let version =
                donnees
                    .version
                    .checked_add(1)
                    .ok_or_else(|| ErreurDepot::Concurrence {
                        quoi: "version des données déclaratives".to_owned(),
                    })?;
            c.declaratifs.insert(
                dossier.to_owned(),
                DonneesDeclaratives { version, ..donnees },
            );
            Ok(())
        }))
    }

    fn enregistrer_parametrage_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        parametrage: &ParametrageConges,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.ecrire(t, |c| {
            let (d, _) = trouver(c, dossier)?;
            saisissable(d)?;
            let comptes = c.comptes.keys().any(|(x, _)| x == dossier);
            if let Some(avant) = c.conges.get(dossier)
                && comptes
                && change_la_tenue(avant, parametrage)
            {
                return Err(refuse(TENUE));
            }
            c.conges.insert(dossier.to_owned(), parametrage.clone());
            trouver_mut(c, dossier)?.0.cycle = Cycle::Saisie;
            Ok(())
        }))
    }

    fn parametrage_conges(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Option<ParametrageConges>>> + Send {
        ready(self.lire(t, |d| {
            trouver(d, dossier)?;
            Ok(d.conges.get(dossier).cloned())
        }))
    }

    fn compte_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
    ) -> impl Future<Output = ResultatDepot<Option<CompteConges>>> + Send {
        ready(self.lire(t, |d| {
            trouver_salarie(d, dossier, salarie)?;
            Ok(d.comptes
                .get(&(dossier.to_owned(), salarie.to_owned()))
                .cloned())
        }))
    }

    fn clotures(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Vec<Cloture>>> + Send {
        ready(self.lire(t, |d| {
            trouver(d, dossier)?;
            Ok(d.clotures.get(dossier).cloned().unwrap_or_default())
        }))
    }

    fn cloturer(
        &self,
        t: &Tenant,
        dossier: &str,
        cloture: Cloture,
        comptes: Vec<(String, CompteConges)>,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.ecrire(t, |d| {
            let (dos, _) = trouver(d, dossier)?;
            if dos.periode != cloture.periode {
                return Err(ErreurDepot::Concurrence {
                    quoi: format!(
                        "la période close ({}) n'est pas la période en cours du dossier ({})",
                        cloture.periode, dos.periode
                    ),
                });
            }
            if d.clotures
                .get(dossier)
                .is_some_and(|v| v.iter().any(|c| c.periode == cloture.periode))
            {
                return Err(ErreurDepot::Concurrence {
                    quoi: format!("la période {} est déjà close", cloture.periode),
                });
            }
            let mut nouveaux = Vec::with_capacity(comptes.len());
            for (salarie, compte) in comptes {
                trouver_salarie(d, dossier, &salarie)?;
                let cle = (dossier.to_owned(), salarie.clone());
                let stockee = d.comptes.get(&cle).map_or(0, |c| c.version);
                if stockee != compte.version {
                    return Err(ErreurDepot::Concurrence {
                        quoi: format!("compte de congés du salarié {salarie}"),
                    });
                }
                let version =
                    compte
                        .version
                        .checked_add(1)
                        .ok_or_else(|| ErreurDepot::Concurrence {
                            quoi: "version du compte de congés".to_owned(),
                        })?;
                nouveaux.push((cle, CompteConges { version, ..compte }));
            }
            d.comptes.extend(nouveaux);
            d.clotures
                .entry(dossier.to_owned())
                .or_default()
                .push(cloture);
            Ok(())
        }))
    }

    fn enregistrer_compte_conges(
        &self,
        t: &Tenant,
        dossier: &str,
        salarie: &str,
        compte: CompteConges,
    ) -> impl Future<Output = ResultatDepot<()>> + Send {
        ready(self.ecrire(t, |d| {
            trouver_salarie(d, dossier, salarie)?;
            let cle = (dossier.to_owned(), salarie.to_owned());
            let stockee = d.comptes.get(&cle).map_or(0, |c| c.version);
            if stockee != compte.version {
                return Err(ErreurDepot::Concurrence {
                    quoi: format!("compte de congés du salarié {salarie}"),
                });
            }
            let version =
                compte
                    .version
                    .checked_add(1)
                    .ok_or_else(|| ErreurDepot::Concurrence {
                        quoi: "version du compte de congés".to_owned(),
                    })?;
            d.comptes.insert(cle, CompteConges { version, ..compte });
            Ok(())
        }))
    }
}

/// Le dossier `(d, salaries)` accepte-t-il la saisie ? Non pour un dossier de démonstration.
fn saisissable(d: &Dossier) -> ResultatDepot<()> {
    if d.paie.is_some() {
        Ok(())
    } else {
        Err(refuse(DEMONSTRATION))
    }
}

/// Réassemble les entrées des salariés saisis après une modification du dossier ou d'un
/// établissement. Échec fermé : une entrée qui ne s'assemble plus refuse toute l'écriture.
fn reassembler(d: &Dossier, salaries: &mut [Salarie]) -> ResultatDepot<()> {
    for s in salaries.iter_mut() {
        if let Some(saisie) = &s.saisie {
            s.entrees = saisie
                .entrees(d)
                .ok_or_else(|| refuse("entrées du salarié incomplètes"))?;
            s.classification = Some(saisie.classification());
            s.etablissement.clone_from(&saisie.etablissement);
            s.matricule.clone_from(&saisie.matricule);
            s.emploi.clone_from(&saisie.emploi);
            s.connu_a = saisie.connu_a;
        }
    }
    Ok(())
}

fn etablissement(saisie: &SaisieEtablissement) -> Etablissement {
    Etablissement {
        code: saisie.siret.clone(),
        nom: saisie.nom.clone(),
        siret: saisie.siret.clone(),
        naf: saisie.naf.clone(),
        commune: saisie.commune.clone(),
        at_mp: saisie.at_mp.clone(),
        at_mp_source: saisie.at_mp_source.clone(),
        paie: Some(saisie.paie.clone()),
    }
}

/// Vérifie que le matricule est libre (sans distinction de casse), hors du salarié `sauf`.
fn matricule_libre(salaries: &[Salarie], matricule: &str, sauf: Option<&str>) -> ResultatDepot<()> {
    let pris = salaries
        .iter()
        .any(|s| s.matricule.eq_ignore_ascii_case(matricule) && Some(s.code.as_str()) != sauf);
    if pris {
        Err(refuse("matricule déjà présent dans le dossier"))
    } else {
        Ok(())
    }
}

/// L'établissement d'affectation existe et a ses entrées saisies.
fn affectation(d: &Dossier, saisie: &SaisieSalarie) -> ResultatDepot<()> {
    match d.etablissement(&saisie.etablissement) {
        Some(e) if e.paie.is_some() => Ok(()),
        _ => Err(refuse("établissement d'affectation inconnu")),
    }
}

impl DepotMemoire {
    fn enregistrer_contrats_psc_sync(
        &self,
        t: &Tenant,
        dossier: &str,
        contrats: &paie_moteur::ContratsPsc,
    ) -> ResultatDepot<()> {
        let saisi_le = paie_referentiel::instant_exact(&contrats.saisi_le)
            .map_err(|_| refuse("instant de saisie des contrats illisible"))?;
        self.ecrire(t, |c| {
            let (d, salaries) = trouver_mut(c, dossier)?;
            saisissable(d)?;
            d.contrats_psc = Some(contrats.clone());
            d.cycle = Cycle::Saisie;
            for s in salaries.iter_mut() {
                if let Some(saisie) = &mut s.saisie {
                    saisie.connu_a = saisi_le;
                    s.connu_a = saisi_le;
                    s.variables_confirmees = false;
                }
            }
            Ok(())
        })
    }

    fn creer_dossier_sync(&self, t: &Tenant, saisie: &SaisieDossier) -> ResultatDepot<String> {
        self.ecrire(t, |c| {
            if c.dossiers.iter().any(|(d, _)| d.siren == saisie.siren) {
                return Err(refuse("SIREN déjà enregistré"));
            }
            let code = saisie.siren.clone();
            c.dossiers.push((
                Dossier {
                    code: code.clone(),
                    raison_sociale: saisie.raison_sociale.clone(),
                    siren: saisie.siren.clone(),
                    adresse: saisie.adresse.clone(),
                    convention: saisie.convention.clone(),
                    periode: saisie.periode,
                    cycle: Cycle::Saisie,
                    etablissements: Vec::new(),
                    paie: Some(saisie.paie.clone()),
                    contrats_psc: None,
                },
                Vec::new(),
            ));
            Ok(code)
        })
    }

    fn modifier_dossier_sync(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieDossier,
    ) -> ResultatDepot<()> {
        self.ecrire(t, |c| {
            let (d, salaries) = trouver_mut(c, dossier)?;
            saisissable(d)?;
            if saisie.siren != d.siren {
                return Err(refuse("le SIREN d'un dossier ne se modifie pas"));
            }
            let mut nouveau = d.clone();
            nouveau.raison_sociale.clone_from(&saisie.raison_sociale);
            nouveau.adresse.clone_from(&saisie.adresse);
            nouveau.convention.clone_from(&saisie.convention);
            nouveau.paie = Some(saisie.paie.clone());
            let change_de_periode = nouveau.periode != saisie.periode;
            nouveau.periode = saisie.periode;
            let mut copie = salaries.clone();
            reassembler(&nouveau, &mut copie)?;
            if change_de_periode {
                for s in &mut copie {
                    s.variables_confirmees = false;
                }
            }
            nouveau.cycle = Cycle::Saisie;
            *d = nouveau;
            *salaries = copie;
            Ok(())
        })
    }

    fn creer_etablissement_sync(
        &self,
        t: &Tenant,
        dossier: &str,
        saisie: &SaisieEtablissement,
    ) -> ResultatDepot<String> {
        self.ecrire(t, |c| {
            let (d, _) = trouver_mut(c, dossier)?;
            saisissable(d)?;
            if d.etablissements.iter().any(|e| e.siret == saisie.siret) {
                return Err(refuse("SIRET déjà présent dans le dossier"));
            }
            let e = etablissement(saisie);
            let code = e.code.clone();
            d.etablissements.push(e);
            d.cycle = Cycle::Saisie;
            Ok(code)
        })
    }

    fn modifier_etablissement_sync(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
        saisie: &SaisieEtablissement,
    ) -> ResultatDepot<()> {
        self.ecrire(t, |c| {
            let (d, salaries) = trouver_mut(c, dossier)?;
            saisissable(d)?;
            let mut nouveau = d.clone();
            let e = nouveau
                .etablissements
                .iter_mut()
                .find(|e| e.code == code)
                .ok_or_else(|| introuvable(format!("établissement {code}")))?;
            if e.paie.is_none() {
                return Err(refuse(DEMONSTRATION));
            }
            if e.siret != saisie.siret {
                return Err(refuse("le SIRET d'un établissement ne se modifie pas"));
            }
            let mut remplacant = etablissement(saisie);
            remplacant.code = code.to_owned();
            *e = remplacant;
            let mut copie = salaries.clone();
            reassembler(&nouveau, &mut copie)?;
            nouveau.cycle = Cycle::Saisie;
            *d = nouveau;
            *salaries = copie;
            Ok(())
        })
    }

    fn creer_salarie_sync(
        &self,
        t: &Tenant,
        dossier: &str,
        identite: &IdentiteSaisie,
        saisie: &SaisieSalarie,
    ) -> ResultatDepot<String> {
        self.ecrire(t, |c| {
            let (d, salaries) = trouver_mut(c, dossier)?;
            saisissable(d)?;
            affectation(d, saisie)?;
            matricule_libre(salaries, &saisie.matricule, None)?;
            let mut rang = salaries.len().saturating_add(1);
            let code = loop {
                let candidat = format!("s-{rang}");
                if !salaries.iter().any(|s| s.code == candidat) {
                    break candidat;
                }
                rang = rang.saturating_add(1);
            };
            let entrees = saisie
                .entrees(d)
                .ok_or_else(|| refuse("entrées du salarié incomplètes"))?;
            salaries.push(Salarie {
                code: code.clone(),
                nom: identite.nom_affiche(),
                matricule: saisie.matricule.clone(),
                emploi: saisie.emploi.clone(),
                classification: Some(saisie.classification()),
                etablissement: saisie.etablissement.clone(),
                entrees,
                connu_a: saisie.connu_a,
                conge: None,
                variables_confirmees: false,
                cas_reference: None,
                saisie: Some(saisie.clone()),
            });
            d.cycle = Cycle::Saisie;
            c.identites
                .insert((dossier.to_owned(), code.clone()), identite.clone());
            Ok(code)
        })
    }

    fn modifier_salarie_sync(
        &self,
        t: &Tenant,
        dossier: &str,
        code: &str,
        saisie: &SaisieSalarie,
    ) -> ResultatDepot<()> {
        self.ecrire(t, |c| {
            let (d, salaries) = trouver_mut(c, dossier)?;
            saisissable(d)?;
            affectation(d, saisie)?;
            matricule_libre(salaries, &saisie.matricule, Some(code))?;
            let entrees = saisie
                .entrees(d)
                .ok_or_else(|| refuse("entrées du salarié incomplètes"))?;
            let s = salaries
                .iter_mut()
                .find(|s| s.code == code)
                .ok_or_else(|| introuvable(format!("salarié {code}")))?;
            if s.saisie.is_none() {
                return Err(refuse(DEMONSTRATION));
            }
            s.saisie = Some(saisie.clone());
            s.entrees = entrees;
            s.classification = Some(saisie.classification());
            s.etablissement.clone_from(&saisie.etablissement);
            s.matricule.clone_from(&saisie.matricule);
            s.emploi.clone_from(&saisie.emploi);
            s.connu_a = saisie.connu_a;
            s.variables_confirmees = false;
            d.cycle = Cycle::Saisie;
            Ok(())
        })
    }
}
