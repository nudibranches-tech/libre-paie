//! Dépôt en mémoire : l'implémentation de démonstration du trait [`Depot`].
//!
//! Les données sont rangées **par cabinet** ; chaque méthode commence par sélectionner le cabinet
//! du tenant, et ne voit rien d'autre.

use std::collections::BTreeMap;
use std::future::{Future, ready};
use std::sync::RwLock;

use paie_types::CabinetId;

use super::depot::{
    Cabinet, Cloture, CompteConges, Cycle, Depot, Dossier, ErreurDepot, ParametrageConges,
    ParametresDsn, ResultatDepot, Salarie, Tenant,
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
}

/// Dépôt en mémoire, cloisonné par cabinet.
#[derive(Debug, Default)]
pub(crate) struct DepotMemoire {
    cabinets: RwLock<BTreeMap<CabinetId, DonneesCabinet>>,
}

fn introuvable(quoi: impl Into<String>) -> ErreurDepot {
    ErreurDepot::Introuvable { quoi: quoi.into() }
}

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

    fn parametres_dsn(
        &self,
        t: &Tenant,
        dossier: &str,
    ) -> impl Future<Output = ResultatDepot<Option<ParametresDsn>>> + Send {
        ready(self.lire(t, |d| {
            trouver(d, dossier)?;
            Ok(d.dsn.get(dossier).cloned())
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
