//! Dépôt en mémoire : l'implémentation de démonstration du trait [`Depot`].
//!
//! Les données sont rangées **par cabinet** ; chaque méthode commence par sélectionner le cabinet
//! du tenant, et ne voit rien d'autre.

use std::collections::BTreeMap;
use std::future::{Future, ready};
use std::sync::RwLock;

use paie_types::CabinetId;

use super::depot::{Cabinet, Cycle, Depot, Dossier, ErreurDepot, ResultatDepot, Salarie, Tenant};

/// Données d'un cabinet.
#[derive(Debug, Clone)]
pub(crate) struct DonneesCabinet {
    /// Le cabinet.
    pub(crate) cabinet: Cabinet,
    /// Ses dossiers, chacun avec ses salariés.
    pub(crate) dossiers: Vec<(Dossier, Vec<Salarie>)>,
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
}
