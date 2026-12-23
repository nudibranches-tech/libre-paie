//! Explication du bulletin (ADR-0024) : bordure entre `paie-bulletin` et `paie-ia`.
//!
//! - Les lignes **imprimées** du bulletin ([`paie_bulletin::LigneExplicable`]) deviennent
//!   l'entrée pseudonymisée de `paie-ia` ; les noms du salarié et de l'employeur sont passés à
//!   la construction, qui refuse tout texte qui les contient.
//! - L'IA n'est appelée que si la passerelle est configurée **et** que la session a le droit
//!   [`Action::ExpliquerBulletinIa`] (rôles du cabinet). Sinon : explication déterministe.
//! - L'appel est journalisé avant (action sensible) et après (issue, motif, modèle, durée), avec
//!   des codes seulement.

use std::time::Instant;

use paie_bulletin::BulletinClarifie;
use paie_ia::{BulletinPseudonymise, Explication, Issue, Ligne, Passerelle, Valeur};

use super::auth::RefusAcces;
use super::auth::Session;
use super::auth::audit::{ChampBorne, Evenement};
use super::auth::autorisation::Action;

/// Entrée pseudonymisée : les lignes imprimées, sans identité. `personnes` et `organisations` :
/// noms que l'entrée ne doit jamais transmettre (voir [`BulletinPseudonymise::nouveau`]).
pub(crate) fn entree(
    b: &BulletinClarifie,
    personnes: &[&str],
    organisations: &[&str],
) -> Result<BulletinPseudonymise, String> {
    let lignes = b
        .lignes_explicables()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| Ligne {
            cle: l.cle,
            section: l.section,
            libelle: l.libelle,
            valeurs: l
                .valeurs
                .into_iter()
                .map(|v| Valeur {
                    champ: v.champ,
                    intitule: v.intitule,
                    texte: v.texte,
                })
                .collect(),
            note: l.note,
            sources: l.sources,
            rubriques: l.rubriques,
        })
        .collect();
    Ok(BulletinPseudonymise::nouveau(
        lignes,
        personnes,
        organisations,
    ))
}

/// Où s'adresse la demande.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cible<'a> {
    /// Cabinet (identifiant), pour le sel de cache.
    pub(crate) cabinet: &'a str,
    /// Code du dossier.
    pub(crate) dossier: &'a str,
    /// Code du salarié.
    pub(crate) salarie: &'a str,
}

/// Explique : par l'IA si elle est configurée et permise à la session, sinon sans IA.
pub(crate) async fn expliquer(
    ia: Option<&Passerelle>,
    s: &Session,
    cible: Cible<'_>,
    entree: &BulletinPseudonymise,
) -> Result<Explication, RefusAcces> {
    let action = Action::ExpliquerBulletinIa {
        dossier: cible.dossier,
        salarie: cible.salarie,
    };
    let Some(p) = ia.filter(|_| s.peut(&action)) else {
        return Ok(paie_ia::sans_ia(entree, Issue::SansIa));
    };
    s.autoriser(action).await?;
    let debut = Instant::now();
    let x = paie_ia::expliquer(p, entree, &p.sel(cible.cabinet, cible.dossier)).await;
    let duree_ms = u64::try_from(debut.elapsed().as_millis()).unwrap_or(u64::MAX);
    let (motif, jetons) = match &x.issue {
        Issue::Repli(m) => (Some(m.code()), None),
        Issue::Ia { jetons, .. } => (None, *jetons),
        Issue::SansIa => (None, None),
    };
    s.consigner(Evenement::ExplicationBulletin {
        utilisateur: s.utilisateur.as_str().to_owned(),
        action: ChampBorne::nouveau(&action.decrire()),
        issue: x.issue.code(),
        motif,
        modele: ChampBorne::nouveau(paie_ia::LlmBackend::modele(p)),
        gabarit: paie_ia::VERSION_GABARIT,
        duree_ms,
        jetons,
    })
    .await?;
    Ok(x)
}
