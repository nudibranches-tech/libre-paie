//! Contenu du bulletin sous forme de blocs (textes déjà écrits à la française), commun au rendu
//! HTML et au rendu PDF : les deux montrent exactement les mêmes libellés et les mêmes valeurs.

use paie_moteur::Nombre;
use paie_types::Montant;

use crate::erreur::Resultat;
use crate::format::{self, NBSP};
use crate::modele::{
    BulletinClarifie, Composant, Convention, Emissibilite, LigneCotisation, LigneHeures,
};

/// Lien affiché dans les mentions finales.
pub(crate) const URL_SERVICE_PUBLIC: &str = "https://www.service-public.fr";

/// Explication d'une ligne : lignes du moteur (règle, paramètres, arrondi) et note libre.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Detail {
    pub(crate) note: Option<String>,
    pub(crate) composants: Vec<Composant>,
}

/// Rôle d'une rangée de tableau.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Genre {
    Ligne,
    Groupe,
    Total,
}

/// Rangée de tableau.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rangee {
    pub(crate) genre: Genre,
    pub(crate) cellules: Vec<String>,
    pub(crate) detail: Option<Detail>,
}

/// Cellule d'en-tête.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entete {
    pub(crate) texte: &'static str,
    pub(crate) colonnes: usize,
    pub(crate) lignes: usize,
}

/// Colonne : poids relatif de largeur et alignement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Colonne {
    pub(crate) poids: u32,
    pub(crate) a_droite: bool,
}

/// Tableau.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tableau {
    pub(crate) legende: &'static str,
    pub(crate) colonnes: Vec<Colonne>,
    pub(crate) entete: Vec<Vec<Entete>>,
    pub(crate) rangees: Vec<Rangee>,
    /// Une dernière colonne « justification » existe en HTML seulement.
    pub(crate) justifiable: bool,
}

/// Un encart de texte (employeur, salarié).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Encart {
    pub(crate) titre: &'static str,
    pub(crate) lignes: Vec<String>,
}

/// Mentions de fin de bulletin (R. 3243-5, R. 3243-1 15°), avec leur lien éventuel.
/// Publiques : une autre présentation du bulletin (l'interface) doit les reprendre à l'identique.
pub const MENTIONS_FINALES: [(&str, Option<&str>); 2] = [
    (
        "Dans votre intérêt, et pour vous aider à faire valoir vos droits, conservez ce bulletin de paie sans limitation de durée.",
        None,
    ),
    (
        "Pour vous informer sur le bulletin de paie : rubrique dédiée du portail www.service-public.fr.",
        Some(URL_SERVICE_PUBLIC),
    ),
];

/// Mention de fin de bulletin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MentionFinale {
    pub(crate) texte: String,
    pub(crate) lien: Option<&'static str>,
}

/// Bloc du document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Bloc {
    Encarts(Vec<Encart>),
    Section(&'static str),
    Lignes(Vec<String>),
    Tableau(Tableau),
    /// Valeur mise en évidence (arrêté, art. 1er VI : brut et net à payer lisibles).
    Net {
        libelle: &'static str,
        valeur: String,
        detail: Detail,
    },
    Mentions(Vec<MentionFinale>),
}

/// Le document complet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Document {
    pub(crate) titre: String,
    pub(crate) periode: String,
    /// Motifs de non-émissibilité : leur présence impose le filigrane.
    pub(crate) non_emissible: Option<Vec<String>>,
    pub(crate) blocs: Vec<Bloc>,
    pub(crate) tracabilite: Vec<String>,
}

fn taux_opt(t: &Option<Nombre>) -> Resultat<String> {
    t.as_ref()
        .map_or_else(|| Ok(String::new()), format::pourcentage)
}

fn montant_opt(m: Option<Montant>) -> String {
    m.map(format::montant).unwrap_or_default()
}

fn rangee(genre: Genre, cellules: Vec<String>, detail: Option<Detail>) -> Rangee {
    Rangee {
        genre,
        cellules,
        detail,
    }
}

fn detail_composants(composants: &[Composant]) -> Detail {
    Detail {
        note: None,
        composants: composants.to_vec(),
    }
}

fn detail_note(note: &str) -> Detail {
    Detail {
        note: Some(note.to_owned()),
        composants: Vec::new(),
    }
}

fn ligne_cotisation(l: &LigneCotisation) -> Resultat<Rangee> {
    let base = match (l.base, l.base_employeur) {
        (Some(b), Some(p)) => format!(
            "{} (employeur : {})",
            format::montant(b),
            format::montant(p)
        ),
        (Some(b), None) => format::montant(b),
        (None, _) => String::new(),
    };
    Ok(rangee(
        Genre::Ligne,
        vec![
            l.libelle.to_owned(),
            base,
            taux_opt(&l.taux_salarie)?,
            montant_opt(l.montant_salarie),
            taux_opt(&l.taux_employeur)?,
            montant_opt(l.montant_employeur),
        ],
        Some(detail_composants(&l.composants)),
    ))
}

fn ligne_heures(l: &LigneHeures) -> Resultat<String> {
    let heures = format::decimal(&l.heures, 2, 0)?;
    Ok(match (&l.majoration, l.taux_horaire) {
        (Some(maj), Some(taux)) => format!(
            "{} : {heures}{NBSP}h, majoration de {}, taux horaire de base {}{NBSP}€",
            l.libelle,
            format::pourcentage(maj)?,
            format::montant(taux)
        ),
        _ => format!("{} : {heures}{NBSP}h", l.libelle),
    })
}

#[allow(clippy::too_many_lines)]
pub(crate) fn construire(b: &BulletinClarifie) -> Resultat<Document> {
    let e = &b.entete;
    let periode = format::periode_en_lettres(e.periode);
    let mut blocs = Vec::new();

    let mut employeur = vec![e.employeur_nom.clone()];
    employeur.extend(e.employeur_adresse.iter().cloned());
    if let Some(d) = &e.etablissement_designation {
        employeur.push(format!("Établissement : {d}"));
    }
    employeur.push(format!("SIRET : {}", e.siret));
    employeur.push(format!("Code d'activité (NAF) : {}", e.code_activite));
    employeur.push(match &e.convention {
        Convention::Branche { intitule, idcc } => {
            format!("Convention collective : {intitule} (IDCC {idcc})")
        }
        Convention::CodeDuTravail => "Aucune convention collective : dispositions du code du travail applicables (durée des congés payés, délais de préavis)".to_owned(),
    });
    let mut salarie = vec![e.salarie_nom.clone()];
    if let Some(m) = &e.matricule {
        salarie.push(format!("Matricule : {m}"));
    }
    salarie.push(format!("Emploi : {}", e.emploi));
    if let Some(c) = &e.classification {
        salarie.push(format!("Classification : {c}"));
    }
    blocs.push(Bloc::Encarts(vec![
        Encart {
            titre: "Employeur",
            lignes: employeur,
        },
        Encart {
            titre: "Salarié",
            lignes: salarie,
        },
    ]));

    let mut periode_lignes = vec![
        format!(
            "Période : du {} au {}",
            format::date(e.debut),
            format::date(e.fin)
        ),
        format!("Date de paiement : {}", format::date(e.date_paiement)),
    ];
    for h in &b.heures {
        periode_lignes.push(ligne_heures(h)?);
    }
    if let Some(f) = &b.forfait {
        periode_lignes.push(format!(
            "{} : {}{NBSP}{}",
            f.nature,
            format::decimal(&f.volume, 2, 0)?,
            f.unite
        ));
    }
    blocs.push(Bloc::Section("Période et durée du travail"));
    blocs.push(Bloc::Lignes(periode_lignes));

    // Rémunération.
    let mut rangees = Vec::new();
    for l in &b.remuneration {
        let nombre = match &l.quantite {
            Some(q) => format!("{}{NBSP}h", format::decimal(q, 2, 0)?),
            None => String::new(),
        };
        rangees.push(rangee(
            Genre::Ligne,
            vec![
                l.libelle.clone(),
                nombre,
                montant_opt(l.taux_horaire),
                format::montant(l.montant),
            ],
            Some(detail_composants(std::slice::from_ref(&l.composant))),
        ));
    }
    rangees.push(rangee(
        Genre::Total,
        vec![
            crate::libelles::MONTANT_BRUT.to_owned(),
            String::new(),
            String::new(),
            format::montant(b.brut),
        ],
        Some(detail_note("Somme des lignes de rémunération ci-dessus.")),
    ));
    blocs.push(Bloc::Section("Rémunération"));
    blocs.push(Bloc::Tableau(Tableau {
        legende: "Rémunération du mois, en euros",
        colonnes: vec![
            Colonne {
                poids: 6,
                a_droite: false,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
        ],
        entete: vec![vec![
            Entete {
                texte: "Libellé",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Nombre",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Taux horaire",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Montant",
                colonnes: 1,
                lignes: 1,
            },
        ]],
        rangees,
        justifiable: true,
    }));

    // Cotisations.
    let mut rangees = Vec::new();
    for g in &b.cotisations {
        if let Some(titre) = g.titre {
            rangees.push(rangee(Genre::Groupe, vec![titre.to_owned()], None));
        }
        for l in &g.lignes {
            rangees.push(ligne_cotisation(l)?);
        }
    }
    rangees.push(rangee(
        Genre::Total,
        vec![
            crate::libelles::TOTAL_COTISATIONS.to_owned(),
            String::new(),
            String::new(),
            format::montant(b.total_cotisations.salarie),
            String::new(),
            format::montant(b.total_cotisations.employeur),
        ],
        Some(Detail {
            note: Some("Somme des cotisations et contributions de chaque ligne du moteur, avant exonérations (R. 3243-1 8° a).".to_owned()),
            composants: b.total_cotisations.composants.clone(),
        }),
    ));
    rangees.push(rangee(
        Genre::Total,
        vec![
            crate::libelles::EXONERATIONS.to_owned(),
            String::new(),
            String::new(),
            format::montant(b.exonerations.salarie),
            String::new(),
            format::montant(b.exonerations.employeur),
        ],
        Some(Detail {
            note: Some("Somme des réductions et exonérations non déduites des lignes de cotisations (arrêté du 25/02/2016, art. 4 ; R. 3243-1 13°).".to_owned()),
            composants: b.exonerations.composants.clone(),
        }),
    ));
    blocs.push(Bloc::Section(crate::libelles::COTISATIONS_OBLIGATOIRES));
    blocs.push(Bloc::Tableau(Tableau {
        legende: "Cotisations et contributions sociales obligatoires, en euros",
        colonnes: vec![
            Colonne {
                poids: 6,
                a_droite: false,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
        ],
        entete: vec![
            vec![
                Entete {
                    texte: "Libellé",
                    colonnes: 1,
                    lignes: 2,
                },
                Entete {
                    texte: "Base",
                    colonnes: 1,
                    lignes: 2,
                },
                Entete {
                    texte: "Part salariale",
                    colonnes: 2,
                    lignes: 1,
                },
                Entete {
                    texte: "Part employeur",
                    colonnes: 2,
                    lignes: 1,
                },
            ],
            vec![
                Entete {
                    texte: "Taux",
                    colonnes: 1,
                    lignes: 1,
                },
                Entete {
                    texte: "Montant",
                    colonnes: 1,
                    lignes: 1,
                },
                Entete {
                    texte: "Taux",
                    colonnes: 1,
                    lignes: 1,
                },
                Entete {
                    texte: "Montant",
                    colonnes: 1,
                    lignes: 1,
                },
            ],
        ],
        rangees,
        justifiable: true,
    }));

    // Nets.
    let mut rangees = vec![rangee(
        Genre::Ligne,
        vec![
            crate::libelles::NET_SOCIAL.to_owned(),
            format::montant(b.net_social),
        ],
        Some(Detail {
            note: Some("Arrêté du 25/02/2016, art. 1er II ; R. 3243-1 9° bis.".to_owned()),
            composants: Vec::new(),
        }),
    )];
    if !b.divers.is_empty() {
        rangees.push(rangee(
            Genre::Groupe,
            vec![crate::libelles::REMBOURSEMENTS.to_owned()],
            None,
        ));
        for d in &b.divers {
            rangees.push(rangee(
                Genre::Ligne,
                vec![d.libelle.to_owned(), format::montant(d.montant)],
                Some(detail_note("Remboursement ou déduction diverse fournie en entrée du moteur (R. 3243-1 8° b).")),
            ));
        }
    }
    rangees.push(rangee(
        Genre::Total,
        vec![
            crate::libelles::NET_AVANT_IMPOT.to_owned(),
            format::montant(b.net_avant_impot),
        ],
        Some(Detail {
            note: Some("Brut - cotisations et contributions salariales + exonérations salariales + remboursements - déductions diverses.".to_owned()),
            composants: Vec::new(),
        }),
    ));
    blocs.push(Bloc::Tableau(Tableau {
        legende: "Montant net social et montant net à payer avant impôt, en euros",
        colonnes: vec![
            Colonne {
                poids: 9,
                a_droite: false,
            },
            Colonne {
                poids: 3,
                a_droite: true,
            },
        ],
        entete: vec![vec![
            Entete {
                texte: "Libellé",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Montant",
                colonnes: 1,
                lignes: 1,
            },
        ]],
        rangees,
        justifiable: true,
    }));

    // Impôt sur le revenu.
    let rangees = vec![
        rangee(
            Genre::Ligne,
            vec![
                crate::libelles::NET_IMPOSABLE.to_owned(),
                String::new(),
                String::new(),
                format::montant(b.net_imposable.mois),
                format::montant(b.net_imposable.cumul),
            ],
            Some(Detail {
                note: Some("Arrêté du 25/02/2016, art. 1er III ; le cumul est la somme des mois de l'année, ce mois compris (art. 1er V).".to_owned()),
                composants: Vec::new(),
            }),
        ),
        rangee(
            Genre::Ligne,
            vec![
                crate::libelles::HEURES_EXONEREES.to_owned(),
                String::new(),
                String::new(),
                format::montant(b.heures_exonerees.mois),
                format::montant(b.heures_exonerees.cumul),
            ],
            Some(Detail {
                note: Some("Arrêté du 25/02/2016, art. 1er IV : valeur brute des éléments de L. 241-17 CSS réduite de la seule CSG déductible ; le mois est la différence des cumuls du moteur.".to_owned()),
                composants: Vec::new(),
            }),
        ),
        rangee(
            Genre::Ligne,
            vec![
                crate::libelles::PAS.to_owned(),
                format::montant(b.pas.base),
                format::pourcentage(&b.pas.taux)?,
                format::montant(b.pas.montant),
                format::montant(b.pas.cumul),
            ],
            Some(detail_composants(&[Composant {
                rubrique: "pas".to_owned(),
                libelle: "Prélèvement à la source".to_owned(),
                justification: b.pas.justification.clone(),
            }])),
        ),
    ];
    blocs.push(Bloc::Section(crate::libelles::IMPOT));
    blocs.push(Bloc::Tableau(Tableau {
        legende: "Impôt sur le revenu, en euros",
        colonnes: vec![
            Colonne {
                poids: 6,
                a_droite: false,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
            Colonne {
                poids: 2,
                a_droite: true,
            },
        ],
        entete: vec![vec![
            Entete {
                texte: "Libellé",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Base",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Taux",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Montant",
                colonnes: 1,
                lignes: 1,
            },
            Entete {
                texte: "Cumul annuel",
                colonnes: 1,
                lignes: 1,
            },
        ]],
        rangees,
        justifiable: true,
    }));

    blocs.push(Bloc::Lignes(vec![format!(
        "Prélèvement à la source : taux {}.",
        b.pas.type_taux
    )]));
    blocs.push(Bloc::Net {
        libelle: crate::libelles::NET_A_PAYER,
        valeur: format::montant(b.net_a_payer),
        detail: Detail {
            note: Some("Net avant impôt - impôt prélevé à la source (R. 3243-1 10°).".to_owned()),
            composants: Vec::new(),
        },
    });
    blocs.push(Bloc::Lignes(vec![
        format!(
            "Somme qui aurait été versée en l'absence de retenue à la source : {}{NBSP}€",
            format::montant(b.somme_sans_retenue)
        ),
        format!(
            "{} : {}{NBSP}€ (rémunération brute + cotisations employeur - exonérations)",
            crate::libelles::TOTAL_VERSE,
            format::montant(b.total_verse_employeur)
        ),
    ]));

    if let Some(c) = &b.conge {
        blocs.push(Bloc::Section("Congé annuel"));
        blocs.push(Bloc::Lignes(vec![format!(
            "Congé du {} au {} : indemnité de congés payés de {}{NBSP}€",
            format::date(c.du),
            format::date(c.au),
            format::montant(c.indemnite)
        )]));
    }

    blocs.push(Bloc::Section("Informations"));
    blocs.push(Bloc::Mentions(
        MENTIONS_FINALES
            .iter()
            .map(|(texte, lien)| MentionFinale {
                texte: (*texte).to_owned(),
                lien: *lien,
            })
            .collect(),
    ));

    let t = &b.tracabilite;
    let tracabilite = vec![format!(
        "Traçabilité : moteur {} · entrées {} · référentiel {} (effet {}, connu le {})",
        t.version_moteur, t.empreinte_entrees, t.empreinte_instantane, t.date_effet, t.connu_a
    )];

    Ok(Document {
        titre: format!("Bulletin de paie — {periode}"),
        periode,
        non_emissible: match &b.emissibilite {
            Emissibilite::Emissible => None,
            Emissibilite::NonEmissible(motifs) => Some(motifs.clone()),
        },
        blocs,
        tracabilite,
    })
}
