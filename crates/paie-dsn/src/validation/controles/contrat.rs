//! Contrôles des blocs contrat (S21.G00.40) et de ses enfants (60, 65, 70, 71), et lieu de
//! travail (S21.G00.85).
//!
//! Les blocs « Fin du contrat » (S21.G00.62) et « Temps partiel thérapeutique » (S21.G00.66)
//! ne sont pas dans le catalogue du périmètre : les contrôles qui en dépendent ne sont pas
//! implémentés.

use std::collections::BTreeMap;

use paie_referentiel::time::{Date, Month};

use super::{Contexte, ControleNatif, date_de, ligne_de};
use crate::message::Noeud;
use crate::validation::outils::{centimes, luhn};

const BLOC_CONTRAT: &str = "S21.G00.40";
const BLOC_ARRET: &str = "S21.G00.60";
const BLOC_SUSPENSION: &str = "S21.G00.65";
const BLOC_AFFILIATION: &str = "S21.G00.70";
const BLOC_RETRAITE: &str = "S21.G00.71";
const BLOC_LIEU: &str = "S21.G00.85";

/// Régime spécial de la branche ferroviaire (code régime de base).
const REGIME_FERROVIAIRE: &str = "134";
/// Codes PCS-ESE dont l'affiliation prévoyance peut être partagée entre contrats.
const PCS_AFFILIATION_PARTAGEE: &[&str] = &[
    "352a", "353b", "353c", "354b", "354c", "354e", "354f", "465b", "637c",
];
/// Conventions collectives associées à l'affiliation prévoyance partagée.
const CCN_AFFILIATION_PARTAGEE: &[&str] = &["0892", "1480", "1922", "2412", "2642", "2770", "3241"];

/// Contrôles implémentés.
pub(super) const CONTROLES: &[ControleNatif] = &[
    ControleNatif {
        id: "S21.G00.40.001/CCH-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, ind, c| {
                let (d, n) = (date_de(c, "001")?, date_de(ind, "006")?);
                (d <= n).then(|| ligne_de(c, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.003/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("003") == Some("01") && hors(c.valeur("002"), &["03", "04", "08"]))
                    .then(|| ligne_de(c, "003"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.003/CCH-16",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (dans(c.valeur("003"), &["01", "02"])
                    && c.valeur("020") != Some(REGIME_FERROVIAIRE)
                    && !a_retraite(c, &["RETC", "RUAA", "CNBF", "CAVEC"]))
                .then(|| ligne_de(c, "003"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.003/CCH-17",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("003") == Some("04")
                    && hors(c.valeur("002"), &["04"])
                    && c.valeur("020") != Some(REGIME_FERROVIAIRE)
                    && !a_retraite(c, &["RETA", "RUAA", "CAVEC"]))
                .then(|| ligne_de(c, "003"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.003/SIG-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (a_retraite(c, &["IRCANTEC", "CRPNPAC"])
                    && hors(c.valeur("003"), &["04", "98", "99"]))
                .then(|| ligne_de(c, "003"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.003/SIG-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("003") == Some("02") && hors(c.valeur("002"), &["05"]))
                    .then(|| ligne_de(c, "003"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.004/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                complement_pcs(c, &["389b"], &["T389N", "T389M", "C389N", "C389M"])
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.004/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                complement_pcs(c, &["352a"], &["NP352", "P352"])
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.004/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                complement_pcs(
                    c,
                    &["463a", "463b", "463c", "463d", "463e"],
                    &["06", "07", "08", "09"],
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.004/CCH-14",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                complement_pcs(c, &["643a"], &["C643", "L643"])
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.004/SIG-16",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                complement_pcs(c, &["546d"], &["546dN", "546dM"])
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.005/CCH-19",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("005") == Some("S001") && c.valeur("004") != Some("424a"))
                    .then(|| ligne_de(c, "005"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.006/CSL-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                c.valeur("006")
                    .is_some_and(|v| !libelle_valide(v))
                    .then(|| ligne_de(c, "006"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.007/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                (ctx.nature_declaration() == Some("10")
                    && hors(c.valeur("007"), &["01", "02", "09", "10"]))
                .then(|| ligne_de(c, "007"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| dispositif_nature(c, &["81"], &["02", "92"])),
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| dispositif_nature(c, &["70"], &["02", "92"])),
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                dispositif_nature(c, &["80"], &["01", "82", "91"])
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-14",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                dispositif_nature(c, &["64", "65"], &["01", "02", "03", "08", "91", "92"])
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                dispositif_nature(
                    c,
                    &["21", "41", "42", "61"],
                    &["01", "02", "03", "08", "82", "91", "92"],
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-16",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                dispositif_nature(c, &["71"], &["02", "03", "92"])
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-17",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                (ctx.nature_declaration() == Some("10")
                    && dans(c.valeur("008"), &["66", "92", "93", "99"]))
                .then(|| ligne_de(c, "008"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.008/CCH-18",
        verifier: |ctx| par_contrat(ctx, |_, _, c| dispositif_nature(c, &["83"], &["01"])),
    },
    ControleNatif {
        id: "S21.G00.40.009/CCH-12",
        verifier: numero_contrat_unique,
    },
    ControleNatif {
        id: "S21.G00.40.009/CCH-13",
        verifier: contrat_a_une_remuneration,
    },
    ControleNatif {
        id: "S21.G00.40.009/CCH-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("007") == Some("03")
                    && c.valeur("009")
                        .is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b == b'0')))
                .then(|| ligne_de(c, "009"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.010/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                let (debut, fin) = (date_de(c, "001")?, date_de(c, "010")?);
                (fin < debut).then(|| ligne_de(c, "010"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.010/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                exige(
                    c,
                    "010",
                    dans(c.valeur("007"), &["02", "03", "10", "29", "70", "92"]),
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.011/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("011") == Some("31") && c.valeur("004") != Some("352a"))
                    .then(|| ligne_de(c, "011"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.011/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                quotite_au_plus(c, &["12", "20"], ctx.norme.constantes().quotite_max_jours)
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.011/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                quotite_au_plus(c, &["10", "21"], ctx.norme.constantes().quotite_max_heures)
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.011/CCH-15",
        verifier: activite_obligatoire,
    },
    ControleNatif {
        id: "S21.G00.40.011/CCH-16",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(c, "085", hors(c.valeur("011"), &["20"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.011/SIG-14",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("011") == Some("32") && c.valeur("005") != Some("49"))
                    .then(|| ligne_de(c, "011"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.012/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                let unite: u32 = c.valeur("011")?.parse().ok()?;
                let nulle = centimes(c.valeur("012")?)? == 0;
                (unite <= 21 && nulle).then(|| ligne_de(c, "012"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.014/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (dans(c.valeur("014"), &["40", "41", "42"])
                    && c.valeur("026") == Some("99")
                    && hors(c.valeur("020"), &[REGIME_FERROVIAIRE]))
                .then(|| ligne_de(c, "014"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.014/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(
                    c,
                    "044",
                    c.valeur("014").is_some() && hors(c.valeur("014"), &["20", "41", "42"]),
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.018/CCH-14",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                let depot = ctx
                    .occurrences("S10.G00.00")
                    .first()
                    .and_then(|n| n.valeur("007"));
                (c.valeur("018") == Some("300") && depot != Some("02")).then(|| ligne_de(c, "018"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.019/CCH-11",
        verifier: lieu_de_travail_declare,
    },
    ControleNatif {
        id: "S21.G00.40.019/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                let siret = siret_etablissement(ctx)?;
                (c.valeur("007") == Some("03") && c.valeur("019").is_none_or(|v| v == siret))
                    .then(|| ligne_de(c, "019"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.020/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                regime_nature(
                    c,
                    "120",
                    &[
                        "01", "02", "03", "07", "08", "09", "10", "29", "32", "53", "54", "60",
                        "70", "80", "81", "82", "89", "90", "91", "92", "93",
                    ],
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.020/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                regime_nature(
                    c,
                    "995",
                    &[
                        "01", "02", "03", "07", "08", "09", "10", "20", "21", "29", "32", "50",
                        "51", "53", "54", "60", "70", "80", "81", "82", "89", "90", "91", "92",
                        "93",
                    ],
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.020/CCH-14",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("020") == Some("996") && dans(c.valeur("024"), &["01", "03", "99"]))
                    .then(|| ligne_de(c, "024"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.020/CCH-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                regime_nature(
                    c,
                    "997",
                    &[
                        "01", "02", "03", "07", "08", "09", "10", "20", "21", "32", "50", "51",
                        "52", "53", "54", "60", "70", "80", "81", "82", "89", "90", "91", "92",
                        "93",
                    ],
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.020/CCH-16",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                regime_nature(
                    c,
                    "998",
                    &[
                        "01", "02", "03", "07", "08", "09", "10", "20", "21", "29", "32", "50",
                        "51", "52", "53", "54", "60", "70", "80", "82", "89", "90", "91", "92",
                        "93",
                    ],
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.020/CCH-17",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                regime_nature(
                    c,
                    "994",
                    &[
                        "01", "02", "03", "07", "08", "09", "10", "20", "21", "29", "32", "50",
                        "51", "52", "53", "54", "60", "70", "80", "81", "82", "89", "91", "92",
                        "93",
                    ],
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.021/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("021") == Some("11")
                    && c.valeur("007") != Some("03")
                    && !dans(c.valeur("008"), &["64", "65", "81"]))
                .then(|| ligne_de(c, "021"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.021/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("021") == Some("14") && c.valeur("007") != Some("92"))
                    .then(|| ligne_de(c, "021"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.021/SIG-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                exige(
                    c,
                    "021",
                    dans(c.valeur("007"), &["02", "03", "92"]) && c.valeur("008") == Some("99"),
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.022/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("022") == Some("99")).then(|| ligne_de(c, "022"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.027/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(c, "027", c.valeur("029") != Some("02"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.027/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                exige(
                    c,
                    "027",
                    c.valeur("033").is_some_and(|v| !v.starts_with('C')),
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.029/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("029") == Some("05") && c.valeur("008") != Some("81"))
                    .then(|| ligne_de(c, "029"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.029/SIG-12",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                let nature = ctx
                    .occurrences("S21.G00.11")
                    .first()
                    .and_then(|e| e.valeur("017"));
                exige(c, "029", dans(nature, &["02", "03"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.030/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                correspond(c, "030", dans(c.valeur("029"), &["03", "04"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.031/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(c, "031", dans(c.valeur("029"), &["01", "02", "04", "05"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.032/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(c, "032", c.valeur("029") != Some("02"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.033/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                correspond(c, "033", c.valeur("029") == Some("02"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.033/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                let effet = date_de(c, "032")?;
                let seuil = ctx.norme.constantes().date_forme_convention_gestion;
                let num = c.valeur("033")?;
                let forme = num.len() == 4 && num.starts_with('C');
                (effet < seuil && !forme).then(|| ligne_de(c, "033"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.039/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                let risque = c.valeur("040")?;
                (c.valeur("039") == Some("300") && !risque.starts_with("RA") && risque != "999ZZ")
                    .then(|| ligne_de(c, "040"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.040/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("039") == Some("147")
                    && c.valeur("046").is_none()
                    && c.valeur("040") != Some("401ZE"))
                .then(|| ligne_de(c, "040"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.040/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (dans(c.valeur("039"), &["200", "402"])
                    && c.valeur("046").is_some()
                    && hors(c.valeur("040"), &["745BD", "745BE", "752EE"]))
                .then(|| ligne_de(c, "040"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.040/CCH-15",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                (c.valeur("040").is_some_and(|v| v.starts_with("RA"))
                    && c.valeur("039") != Some("300"))
                .then(|| ligne_de(c, "040"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.041/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "041", "ZZZ")),
    },
    ControleNatif {
        id: "S21.G00.40.042/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                correspond(c, "042", c.valeur("018") == Some("300"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.043/SIG-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                c.valeur("040")?;
                correspond(c, "043", c.valeur("040") != Some("999ZZ"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.046/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                exige(c, "046", dans(c.valeur("007"), &["03", "53", "54"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.046/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                exige(c, "046", c.valeur("007") == Some("08"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.046/CCH-13",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                let id = c.valeur("046")?;
                (!ids_lieux(ctx).contains(&id)).then(|| ligne_de(c, "046"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.050/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(
                    c,
                    "050",
                    c.valeur("007").is_some() && hors(c.valeur("007"), &["02", "10"]),
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.052/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "052")),
    },
    ControleNatif {
        id: "S21.G00.40.053/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(
                    c,
                    "053",
                    c.valeur("026") == Some("99") && hors(c.valeur("020"), &[REGIME_FERROVIAIRE]),
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.054/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                correspond(c, "054", c.valeur("053") == Some("02"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.057/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "057")),
    },
    ControleNatif {
        id: "S21.G00.40.057/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "057", "ZZ9")),
    },
    ControleNatif {
        id: "S21.G00.40.058/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "058")),
    },
    ControleNatif {
        id: "S21.G00.40.059/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "059")),
    },
    ControleNatif {
        id: "S21.G00.40.060/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "060")),
    },
    ControleNatif {
        id: "S21.G00.40.060/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "060", "ZZ9")),
    },
    ControleNatif {
        id: "S21.G00.40.061/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "061")),
    },
    ControleNatif {
        id: "S21.G00.40.061/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "061", "ZZ9")),
    },
    ControleNatif {
        id: "S21.G00.40.062/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "062")),
    },
    ControleNatif {
        id: "S21.G00.40.063/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                correspond(c, "063", c.valeur("062").is_some())
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.063/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "063", "ZZ9")),
    },
    ControleNatif {
        id: "S21.G00.40.064/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "064")),
    },
    ControleNatif {
        id: "S21.G00.40.064/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "064", "ZZ9")),
    },
    ControleNatif {
        id: "S21.G00.40.065/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "065")),
    },
    ControleNatif {
        id: "S21.G00.40.065/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "065", "ZZ9")),
    },
    ControleNatif {
        id: "S21.G00.40.066/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                correspond(c, "066", dans(c.valeur("007"), &["20", "21"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.069/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "069", "ZZZ")),
    },
    ControleNatif {
        id: "S21.G00.40.071/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "071", "000")),
    },
    ControleNatif {
        id: "S21.G00.40.074/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                let siret = siret_etablissement(ctx)?;
                (c.valeur("074") == Some("03") && c.valeur("019") == Some(siret.as_str()))
                    .then(|| ligne_de(c, "019"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.075/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                interdit_si(c, "075", hors(c.valeur("020"), &["136"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.076/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                correspond(c, "076", c.valeur("007") == Some("93"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.078/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |_, ind, c| {
                c.valeur("078")?;
                let heures = remunerations(ind).any(|r| {
                    r.valeur("011") == Some("019")
                        && r.valeur("012")
                            .is_some_and(|h| centimes(h).is_none_or(|v| v > 0))
                });
                (!heures).then(|| ligne_de(c, "078"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.078/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, ind, c| {
                c.valeur("078")?;
                let chomage = ind.enfants_de(BLOC_CONTRAT).any(|k| {
                    k.enfants_de(BLOC_SUSPENSION)
                        .any(|s| s.valeur("001") == Some("602") && s.valeur("002").is_some())
                });
                (!chomage).then(|| ligne_de(c, "078"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.079/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "079", "99999")),
    },
    ControleNatif {
        id: "S21.G00.40.080/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| interdit_hors_fp(c, "080")),
    },
    ControleNatif {
        id: "S21.G00.40.080/CCH-12",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "080", "999")),
    },
    ControleNatif {
        id: "S21.G00.40.081/CCH-11",
        verifier: |ctx| par_contrat(ctx, |_, _, c| valeur_reservee(c, "081", "999999999")),
    },
    ControleNatif {
        id: "S21.G00.40.082/CCH-11",
        verifier: |ctx| {
            par_contrat(ctx, |ctx, _, c| {
                exige(
                    c,
                    "082",
                    ctx.nature_declaration() == Some("10") && dans(c.valeur("007"), &["01", "09"]),
                )
            })
        },
    },
    ControleNatif {
        id: "S21.G00.40.082/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                let (debut, fin) = (date_de(c, "001")?, date_de(c, "010")?);
                let limite = plus_six_mois(debut)?;
                exige(
                    c,
                    "082",
                    dans(c.valeur("007"), &["02", "10"]) && fin > limite,
                )
            })
        },
    },
    // Arrêt de travail (S21.G00.60).
    ControleNatif {
        id: "S21.G00.60.001/CCH-12",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |ctx, _, _, e| {
                (e.valeur("001") == Some("99") && !nature_mensuelle_ou_fin(ctx))
                    .then(|| ligne_de(e, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.001/CCH-14",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |ctx, _, _, e| {
                (dans(e.valeur("001"), &["15", "16", "17", "18"]) && !nature_mensuelle_ou_fin(ctx))
                    .then(|| ligne_de(e, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.002/CCH-12",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, _, e| {
                let (dernier, fin) = (date_de(e, "002")?, date_de(e, "003")?);
                (dernier > fin).then(|| ligne_de(e, "002"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.002/CCH-13",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |ctx, _, c, e| {
                let (dernier, debut) = (date_de(e, "002")?, date_de(c, "001")?);
                let motif_applicable = hors(e.valeur("001"), &["99", "15", "16", "17", "18"]);
                let reprise_applicable = e.valeur("011").is_none_or(|v| v != "02");
                (nature_mensuelle_ou_fin(ctx)
                    && motif_applicable
                    && reprise_applicable
                    && c.valeur("007") != Some("50")
                    && dernier < debut)
                    .then(|| ligne_de(e, "002"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.002/CCH-18",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |ctx, _, c, e| {
                let (dernier, debut) = (date_de(e, "002")?, date_de(c, "001")?);
                (ctx.nature_declaration().is_some()
                    && !nature_mensuelle_ou_fin(ctx)
                    && dernier < debut)
                    .then(|| ligne_de(e, "002"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.005/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, _, e| {
                correspond(e, "005", e.valeur("004") == Some("01"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.006/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, _, e| {
                correspond(e, "006", e.valeur("004") == Some("01"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.006/CCH-12",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, _, e| {
                let (debut, fin) = (date_de(e, "005")?, date_de(e, "006")?);
                (fin < debut).then(|| ligne_de(e, "006"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.007/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, _, e| {
                exige(e, "007", e.valeur("004") == Some("01"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.008/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, _, e| {
                exige(e, "008", e.valeur("004") == Some("01"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.010/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, c, e| {
                let reprise = date_de(e, "010")?;
                let avant_debut = date_de(c, "001").is_some_and(|d| reprise < d);
                let avant_dernier = date_de(e, "002").is_some_and(|d| reprise < d);
                (avant_debut || avant_dernier).then(|| ligne_de(e, "010"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.011/CCH-12",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |ctx, _, _, e| {
                (e.valeur("011") == Some("02") && !nature_mensuelle_ou_fin(ctx))
                    .then(|| ligne_de(e, "011"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.012/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, _, e| {
                correspond(e, "012", dans(e.valeur("001"), &["04", "05", "06"]))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.60.012/SIG-14",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_ARRET, |_, _, c, e| {
                let (accident, debut) = (date_de(e, "012")?, date_de(c, "001")?);
                (accident < debut).then(|| ligne_de(e, "012"))
            })
        },
    },
    // Autre suspension (S21.G00.65).
    ControleNatif {
        id: "S21.G00.65.001/CCH-12",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_SUSPENSION, |_, _, _, e| {
                let debut = date_de(e, "002")?;
                let seuil = ctx.norme.constantes().date_motifs_suspension;
                (dans(
                    e.valeur("001"),
                    &[
                        "605", "612", "628", "630", "631", "633", "642", "645", "647",
                    ],
                ) && debut >= seuil)
                    .then(|| ligne_de(e, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.65.001/SIG-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_SUSPENSION, |ctx, _, _, e| {
                let chomage = dans(e.valeur("001"), &["507", "602"]);
                let heures = ctx
                    .individus()
                    .into_iter()
                    .any(|i| remunerations(i).any(|r| dans(r.valeur("011"), &["019", "025"])));
                (ctx.nature_declaration() == Some("01") && chomage && !heures)
                    .then(|| ligne_de(e, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.65.002/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_SUSPENSION, |_, _, c, e| {
                let (debut, contrat) = (date_de(e, "002")?, date_de(c, "001")?);
                (debut < contrat).then(|| ligne_de(e, "002"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.65.003/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_SUSPENSION, |_, _, _, e| {
                let (debut, fin) = (date_de(e, "002")?, date_de(e, "003")?);
                (fin < debut).then(|| ligne_de(e, "003"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.65.004/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_SUSPENSION, |_, _, _, e| {
                correspond(e, "004", dans(e.valeur("001"), &["655", "674"]))
            })
        },
    },
    // Affiliation prévoyance (S21.G00.70).
    ControleNatif {
        id: "S21.G00.70.012/CCH-11",
        verifier: affiliation_identifiant_unique,
    },
    ControleNatif {
        id: "S21.G00.70.013/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_AFFILIATION, |ctx, _, _, e| {
                let id = e.valeur("013")?;
                let connu = ctx
                    .occurrences("S21.G00.15")
                    .iter()
                    .any(|a| a.valeur("005") == Some(id));
                (!connu).then(|| ligne_de(e, "013"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.70.013/CCH-12",
        verifier: |ctx| {
            par_contrat(ctx, |_, _, c| {
                let mut vus: Vec<(Option<&str>, Option<&str>, &str)> = Vec::new();
                for a in c.enfants_de(BLOC_AFFILIATION) {
                    let Some(adhesion) = a.valeur("013") else {
                        continue;
                    };
                    let triplet = (a.valeur("004"), a.valeur("005"), adhesion);
                    if vus.contains(&triplet) {
                        return Some(ligne_de(a, "013"));
                    }
                    vus.push(triplet);
                }
                None
            })
        },
    },
    ControleNatif {
        id: "S21.G00.70.015/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_AFFILIATION, |_, _, _, e| {
                let (debut, fin) = (date_de(e, "014")?, date_de(e, "015")?);
                (fin < debut).then(|| ligne_de(e, "015"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.70.016/CCH-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_AFFILIATION, |_, ind, _, e| {
                e.valeur("016")?;
                let contrats: Vec<&Noeud> = ind.enfants_de(BLOC_CONTRAT).collect();
                let missions = contrats
                    .iter()
                    .filter(|k| k.valeur("007") == Some("03"))
                    .count();
                let conventionnels = contrats
                    .iter()
                    .filter(|k| {
                        dans(k.valeur("004"), PCS_AFFILIATION_PARTAGEE)
                            && dans(k.valeur("017"), CCN_AFFILIATION_PARTAGEE)
                    })
                    .count();
                (missions < 2 && conventionnels < 2).then(|| ligne_de(e, "016"))
            })
        },
    },
    // Retraite complémentaire (S21.G00.71).
    ControleNatif {
        id: "S21.G00.71.002/CCH-12",
        verifier: |ctx| {
            par_contrat_liste(ctx, |c| {
                let blocs: Vec<&Noeud> = c.enfants_de(BLOC_RETRAITE).collect();
                if blocs.iter().any(|r| r.valeur("002") == Some("90000")) {
                    blocs.iter().skip(1).map(|r| ligne_de(r, "002")).collect()
                } else {
                    Vec::new()
                }
            })
        },
    },
    ControleNatif {
        id: "S21.G00.71.002/CCH-13",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_RETRAITE, |_, _, c, e| {
                let statut = c.valeur("003");
                let admis = dans(statut, &["01", "02"])
                    || (statut == Some("04") && c.valeur("002") == Some("04"));
                (e.valeur("002") == Some("RETC") && !admis).then(|| ligne_de(e, "002"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.71.002/SIG-11",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_RETRAITE, |_, _, c, e| {
                (e.valeur("002") == Some("CRPCEN") && c.valeur("016") != Some("01"))
                    .then(|| ligne_de(e, "002"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.71.002/SIG-14",
        verifier: |ctx| {
            par_enfant(ctx, BLOC_RETRAITE, |_, _, c, e| {
                (c.valeur("020") == Some("140") && hors(e.valeur("002"), &["90000"]))
                    .then(|| ligne_de(e, "002"))
            })
        },
    },
    // Lieu de travail (S21.G00.85).
    ControleNatif {
        id: "S21.G00.85.001/CCH-11",
        verifier: |ctx| {
            par_lieu(ctx, |l| {
                let id = l.valeur("001")?;
                (l.valeur("010") == Some("01") && !id.get(0..9).is_some_and(luhn))
                    .then(|| ligne_de(l, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.85.001/CCH-12",
        verifier: |ctx| {
            par_lieu(ctx, |l| {
                let id = l.valeur("001")?;
                (l.valeur("010") == Some("01") && !siret_valide(id)).then(|| ligne_de(l, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.85.001/CCH-13",
        verifier: |ctx| {
            par_lieu(ctx, |l| {
                let id = l.valeur("001")?;
                (siret_valide(id) && l.valeur("010") == Some("03")).then(|| ligne_de(l, "001"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.85.004/CCH-12",
        verifier: |ctx| {
            par_lieu(ctx, |l| {
                (l.valeur("004").is_some()
                    && (l.valeur("006").is_some() || l.valeur("007").is_some()))
                .then(|| ligne_de(l, "004"))
            })
        },
    },
    ControleNatif {
        id: "S21.G00.85.005/CCH-11",
        verifier: |ctx| par_lieu(ctx, |l| exige(l, "005", l.valeur("004").is_some())),
    },
    ControleNatif {
        id: "S21.G00.85.011/CCH-11",
        verifier: |ctx| par_lieu(ctx, |l| exige(l, "011", l.valeur("006").is_none())),
    },
];

/// Parcourt les contrats de chaque individu : `f(contexte, individu, contrat)` renvoie la ligne
/// en anomalie.
fn par_contrat<F>(ctx: &Contexte<'_>, f: F) -> Vec<usize>
where
    F: Fn(&Contexte<'_>, &Noeud, &Noeud) -> Option<usize>,
{
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for c in ind.enfants_de(BLOC_CONTRAT) {
            out.extend(f(ctx, ind, c));
        }
    }
    out
}

/// Comme [`par_contrat`], avec une liste de lignes par contrat.
fn par_contrat_liste<F>(ctx: &Contexte<'_>, f: F) -> Vec<usize>
where
    F: Fn(&Noeud) -> Vec<usize>,
{
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for c in ind.enfants_de(BLOC_CONTRAT) {
            out.extend(f(c));
        }
    }
    out
}

/// Parcourt les blocs enfants `bloc` de chaque contrat : `f(contexte, individu, contrat, enfant)`.
fn par_enfant<F>(ctx: &Contexte<'_>, bloc: &str, f: F) -> Vec<usize>
where
    F: Fn(&Contexte<'_>, &Noeud, &Noeud, &Noeud) -> Option<usize>,
{
    let mut out = Vec::new();
    for ind in ctx.individus() {
        for c in ind.enfants_de(BLOC_CONTRAT) {
            for e in c.enfants_de(bloc) {
                out.extend(f(ctx, ind, c, e));
            }
        }
    }
    out
}

/// Parcourt les lieux de travail (S21.G00.85) du message.
fn par_lieu<F>(ctx: &Contexte<'_>, f: F) -> Vec<usize>
where
    F: Fn(&Noeud) -> Option<usize>,
{
    ctx.occurrences(BLOC_LIEU)
        .into_iter()
        .filter_map(f)
        .collect()
}

fn dans(v: Option<&str>, ensemble: &[&str]) -> bool {
    v.is_some_and(|x| ensemble.contains(&x))
}

/// Rubrique renseignée avec une valeur hors de l'ensemble.
fn hors(v: Option<&str>, ensemble: &[&str]) -> bool {
    v.is_some_and(|x| !ensemble.contains(&x))
}

/// Rubrique `rub` requise quand `condition` est vraie.
fn exige(n: &Noeud, rub: &str, condition: bool) -> Option<usize> {
    (condition && n.valeur(rub).is_none()).then(|| ligne_de(n, rub))
}

/// Rubrique `rub` interdite quand `condition` est vraie.
fn interdit_si(n: &Noeud, rub: &str, condition: bool) -> Option<usize> {
    (condition && n.valeur(rub).is_some()).then(|| ligne_de(n, rub))
}

/// Rubrique `rub` présente si et seulement si `condition`.
fn correspond(n: &Noeud, rub: &str, condition: bool) -> Option<usize> {
    (n.valeur(rub).is_some() != condition).then(|| ligne_de(n, rub))
}

/// Rubrique interdite pour un salarié sans statut d'emploi de la fonction publique.
fn interdit_hors_fp(c: &Noeud, rub: &str) -> Option<usize> {
    interdit_si(c, rub, c.valeur("026") == Some("99"))
}

/// Valeur réservée aux blocs de changement : interdite dans le bloc contrat.
fn valeur_reservee(c: &Noeud, rub: &str, valeur: &str) -> Option<usize> {
    (c.valeur(rub) == Some(valeur)).then(|| ligne_de(c, rub))
}

/// Le contrat a une retraite complémentaire dont le code figure dans `codes`.
fn a_retraite(c: &Noeud, codes: &[&str]) -> bool {
    c.enfants_de(BLOC_RETRAITE)
        .any(|r| dans(r.valeur("002"), codes))
}

/// Compatibilité code PCS-ESE / complément : le complément est exigé (et ses valeurs réservées)
/// si et seulement si le code PCS-ESE est dans `codes`.
fn complement_pcs(c: &Noeud, codes: &[&str], complements: &[&str]) -> Option<usize> {
    let complement = c.valeur("005");
    let concerne = dans(c.valeur("004"), codes);
    let conforme = if concerne {
        dans(complement, complements)
    } else {
        !dans(complement, complements)
    };
    (!conforme).then(|| ligne_de(c, "005"))
}

/// Dispositif de politique publique réservé à certaines natures de contrat.
fn dispositif_nature(c: &Noeud, dispositifs: &[&str], natures: &[&str]) -> Option<usize> {
    (dans(c.valeur("008"), dispositifs) && hors(c.valeur("007"), natures))
        .then(|| ligne_de(c, "008"))
}

/// Régime de base vieillesse sans affiliation, interdit pour ces natures de contrat.
fn regime_nature(c: &Noeud, regime: &str, natures_interdites: &[&str]) -> Option<usize> {
    (c.valeur("020") == Some(regime) && dans(c.valeur("007"), natures_interdites))
        .then(|| ligne_de(c, "007"))
}

/// Quotités de référence et du contrat plafonnées (en centièmes) pour certaines unités.
fn quotite_au_plus(c: &Noeud, unites: &[&str], plafond: i128) -> Option<usize> {
    if !dans(c.valeur("011"), unites) {
        return None;
    }
    ["012", "013"].into_iter().find_map(|r| {
        let v = centimes(c.valeur(r)?)?;
        (v > plafond).then(|| ligne_de(c, r))
    })
}

/// Libellé d'emploi : pas plus de deux caractères identiques consécutifs (trois pour le « i »,
/// sans limite pour les chiffres), et début alphanumérique.
fn libelle_valide(s: &str) -> bool {
    let mut precedent: Option<char> = None;
    let mut serie: u32 = 0;
    for (i, ch) in s.chars().enumerate() {
        if i == 0 && !ch.is_alphanumeric() {
            return false;
        }
        let cle = if ch == 'I' { 'i' } else { ch };
        if precedent == Some(cle) {
            serie = serie.saturating_add(1);
        } else {
            precedent = Some(cle);
            serie = 1;
        }
        let max = if ch.is_ascii_digit() {
            u32::MAX
        } else if cle == 'i' {
            3
        } else {
            2
        };
        if serie > max {
            return false;
        }
    }
    true
}

/// Nature de déclaration « mensuelle » ou « signalement fin de contrat unique ».
fn nature_mensuelle_ou_fin(ctx: &Contexte<'_>) -> bool {
    matches!(ctx.nature_declaration(), Some("01" | "07"))
}

/// SIRET de l'établissement déclarant : SIREN (S21.G00.06.001) puis NIC (S21.G00.11.001).
fn siret_etablissement(ctx: &Contexte<'_>) -> Option<String> {
    let siren = ctx.occurrences("S21.G00.06").first()?.valeur("001")?;
    let nic = ctx.occurrences("S21.G00.11").first()?.valeur("001")?;
    Some(format!("{siren}{nic}"))
}

/// Identifiants des lieux de travail déclarés (S21.G00.85.001).
fn ids_lieux<'a>(ctx: &Contexte<'a>) -> Vec<&'a str> {
    ctx.occurrences(BLOC_LIEU)
        .into_iter()
        .filter_map(|n| n.valeur("001"))
        .collect()
}

fn siret_valide(v: &str) -> bool {
    v.len() == 14 && luhn(v)
}

/// Rémunérations (S21.G00.51) d'un individu.
fn remunerations(ind: &Noeud) -> impl Iterator<Item = &Noeud> {
    ind.enfants_de("S21.G00.50")
        .flat_map(|v| v.enfants_de("S21.G00.51"))
}

/// Six mois après `d` (jour ramené à la fin du mois d'arrivée si nécessaire).
fn plus_six_mois(d: Date) -> Option<Date> {
    let mois = u8::from(d.month());
    let (annee, mois) = if mois > 6 {
        (d.year().checked_add(1)?, mois.checked_sub(6)?)
    } else {
        (d.year(), mois.checked_add(6)?)
    };
    let mois = Month::try_from(mois).ok()?;
    (1..=d.day())
        .rev()
        .find_map(|j| Date::from_calendar_date(annee, mois, j).ok())
}

fn numero_contrat_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let mut vus: Vec<&str> = Vec::new();
        for c in ind.enfants_de(BLOC_CONTRAT) {
            if let Some(num) = c.valeur("009") {
                if vus.contains(&num) {
                    out.push(ligne_de(c, "009"));
                }
                vus.push(num);
            }
        }
    }
    out
}

/// Chaque contrat a au moins une rémunération (S21.G00.51.010) de même numéro chez l'individu.
fn contrat_a_une_remuneration(ctx: &Contexte<'_>) -> Vec<usize> {
    par_contrat(ctx, |_, ind, c| {
        // Numéro absent : aucune rémunération ne peut lui correspondre (DSN-Val lève aussi ce
        // contrôle quand S21.G00.40.009 manque).
        let num = c.valeur("009");
        let trouve = num.is_some() && remunerations(ind).any(|r| r.valeur("010") == num);
        (!trouve).then(|| ligne_de(c, "009"))
    })
}

/// Un contrat en heures ou en jours exige un bloc activité (S21.G00.53), quelle que soit la nature.
/// Les blocs de fin de contrat n'étant pas modélisés, l'exception du cahier n'est pas évaluée.
fn activite_obligatoire(ctx: &Contexte<'_>) -> Vec<usize> {
    // Toutes natures de déclaration (la norme ne restreint pas ce contrôle à la DSN mensuelle).
    par_contrat(ctx, |_, ind, c| {
        let a_activite = remunerations(ind).any(|r| r.enfants_de("S21.G00.53").next().is_some());
        (dans(c.valeur("011"), &["10", "12"]) && !a_activite).then(|| ligne_de(c, "011"))
    })
}

/// Chaque lieu de travail référencé, autre que l'établissement, a son bloc S21.G00.85.
fn lieu_de_travail_declare(ctx: &Contexte<'_>) -> Vec<usize> {
    let Some(siret) = siret_etablissement(ctx) else {
        return Vec::new();
    };
    let lieux = ids_lieux(ctx);
    par_contrat(ctx, |_, _, c| {
        let id = c.valeur("019")?;
        (id != siret && !lieux.contains(&id)).then(|| ligne_de(c, "019"))
    })
}

/// Identifiant d'affiliation prévoyance unique par individu, sauf cas d'affiliation partagée
/// (contrats de mission ou métiers listés, même adhésion, option, population et statuts).
fn affiliation_identifiant_unique(ctx: &Contexte<'_>) -> Vec<usize> {
    let mut out = Vec::new();
    for ind in ctx.individus() {
        let mut groupes: BTreeMap<&str, Vec<(&Noeud, &Noeud)>> = BTreeMap::new();
        for c in ind.enfants_de(BLOC_CONTRAT) {
            for a in c.enfants_de(BLOC_AFFILIATION) {
                if let Some(id) = a.valeur("012") {
                    groupes.entry(id).or_default().push((a, c));
                }
            }
        }
        for groupe in groupes.values() {
            if groupe.len() > 1 && !affiliation_partagee_admise(groupe) {
                out.extend(groupe.iter().skip(1).map(|(a, _)| ligne_de(a, "012")));
            }
        }
    }
    out
}

fn affiliation_partagee_admise(groupe: &[(&Noeud, &Noeud)]) -> bool {
    let missions = groupe.iter().all(|(_, c)| c.valeur("007") == Some("03"));
    let metiers = groupe
        .iter()
        .all(|(_, c)| dans(c.valeur("004"), PCS_AFFILIATION_PARTAGEE));
    let affiliations = groupe.iter().map(|(a, _)| *a);
    let contrats = groupe.iter().map(|(_, c)| *c);
    (missions || metiers)
        && identiques(affiliations, &["013", "004", "005"])
        && identiques(contrats, &["002", "003", "008", "017"])
}

/// Les nœuds portent les mêmes valeurs (ou absences) pour chacune des rubriques.
fn identiques<'a>(noeuds: impl Iterator<Item = &'a Noeud>, rubriques: &[&str]) -> bool {
    let valeurs: Vec<Vec<Option<&str>>> = noeuds
        .map(|n| rubriques.iter().map(|r| n.valeur(r)).collect())
        .collect();
    valeurs.windows(2).all(|p| p.first() == p.get(1))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{libelle_valide, plus_six_mois};
    use paie_referentiel::time::{Date, Month};

    #[test]
    fn dsn_contrat_libelle_repetitions() {
        assert!(libelle_valide("INGENIEUR ETUDE"));
        assert!(libelle_valide("AIII 2000"));
        assert!(!libelle_valide("AAA"));
        assert!(!libelle_valide("IIII"));
        assert!(!libelle_valide("-ABC"));
    }

    #[test]
    fn dsn_contrat_plus_six_mois_fin_de_mois() {
        let d = Date::from_calendar_date(2026, Month::August, 31).unwrap();
        let attendu = Date::from_calendar_date(2027, Month::February, 28).unwrap();
        assert_eq!(plus_six_mois(d), Some(attendu));
    }
}
