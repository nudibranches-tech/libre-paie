//! Rendu PDF déterministe en pur Rust (`pdf-writer`, polices standard Helvetica, sans compression,
//! sans date ni identifiant aléatoire) : mêmes entrées, mêmes octets.
//!
//! Les flottants ne servent qu'aux coordonnées d'affichage ; aucun montant n'en traverse : les
//! textes sont écrits par `document.rs` à partir d'entiers exacts.
#![allow(clippy::float_arithmetic, clippy::arithmetic_side_effects)]

mod geometrie;
mod metriques;

use geometrie::{
    BASE_NET, CORPS, CORPS_GRAND, COS_FILIGRANE, DEUX, EPAISSEUR_TRAIT, ESPACE_BLOC, ESPACE_LIGNE,
    ESPACE_TABLEAU, GRIS_CLAIR, HAUTEUR, HAUTEUR_NET, INTERLIGNE, LARGEUR, LARGEUR_PAR_DEFAUT,
    MARGE, MILLE, RELIEF, RESERVE_ENTETE, RESERVE_NET, RETRAIT_NET, SAUT_NET, SIN_FILIGRANE,
    TAILLE_FILIGRANE, TAILLE_TRACE, TEINTE_FILIGRANE, TITRE_DOCUMENT, TITRE_ENCART, TITRE_SECTION,
    UN, ZERO,
};

use pdf_writer::{Content, Name, Pdf, Rect, Ref, Str, TextStr};

use crate::FILIGRANE;
use crate::document::{Bloc, Colonne, Document, Genre, Rangee, Tableau};
use crate::erreur::{CaractereNonPrisEnChargeSnafu, ErreurBulletin, Resultat};

fn code(c: char) -> Resultat<u8> {
    let o = u32::from(c);
    let b = match c {
        '\u{20ac}' => 0x80,
        '\u{2018}' => 0x91,
        '\u{2019}' => 0x92,
        '\u{201c}' => 0x93,
        '\u{201d}' => 0x94,
        '\u{2022}' => 0x95,
        '\u{2013}' => 0x96,
        '\u{2014}' => 0x97,
        '\u{0153}' => 0x9c,
        '\u{0152}' => 0x8c,
        _ if (32..127).contains(&o) || (160..256).contains(&o) => {
            u8::try_from(o).map_err(|_| refus(c))?
        }
        _ => return Err(refus(c)),
    };
    Ok(b)
}

fn refus(c: char) -> ErreurBulletin {
    CaractereNonPrisEnChargeSnafu { caractere: c }.build()
}

fn largeur_code(b: u8, gras: bool) -> f32 {
    let table = if gras {
        &metriques::HELVETICA_BOLD
    } else {
        &metriques::HELVETICA
    };
    let i = usize::from(b);
    // Les métriques couvrent les codes 32 à 255 ; ceux de 0x80 à 0x9f suivent la page 1252.
    let w = table
        .get(i.saturating_sub(32))
        .copied()
        .unwrap_or(LARGEUR_PAR_DEFAUT);
    f32::from(w) / MILLE
}

fn octets(texte: &str) -> Resultat<Vec<u8>> {
    texte.chars().map(code).collect()
}

fn largeur(texte: &str, taille: f32, gras: bool) -> Resultat<f32> {
    let mut total = ZERO;
    for b in octets(texte)? {
        total += largeur_code(b, gras);
    }
    Ok(total * taille)
}

/// Coupe un texte en lignes qui tiennent dans `max` points (sur les espaces ordinaires ; un mot
/// plus long que la ligne est coupé au caractère).
fn couper(texte: &str, max: f32, taille: f32, gras: bool) -> Resultat<Vec<String>> {
    let mut lignes = Vec::new();
    for paragraphe in texte.split('\n') {
        let mut courante = String::new();
        for mot in paragraphe.split(' ') {
            let essai = if courante.is_empty() {
                mot.to_owned()
            } else {
                format!("{courante} {mot}")
            };
            if largeur(&essai, taille, gras)? <= max {
                courante = essai;
                continue;
            }
            if !courante.is_empty() {
                lignes.push(std::mem::take(&mut courante));
            }
            let mut reste = String::new();
            for c in mot.chars() {
                let mut essai = reste.clone();
                essai.push(c);
                if largeur(&essai, taille, gras)? > max && !reste.is_empty() {
                    lignes.push(std::mem::take(&mut reste));
                }
                reste.push(c);
            }
            courante = reste;
        }
        lignes.push(courante);
    }
    Ok(lignes)
}

struct Page {
    contenu: Content,
}

struct Mise {
    pages: Vec<Page>,
    courante: Content,
    y: f32,
    filigrane: bool,
}

impl Mise {
    fn nouvelle(filigrane: bool) -> Resultat<Self> {
        let mut m = Self {
            pages: Vec::new(),
            courante: Content::new(),
            y: HAUTEUR - MARGE,
            filigrane,
        };
        m.fond()?;
        Ok(m)
    }

    fn fond(&mut self) -> Resultat<()> {
        if self.filigrane {
            // Filigrane en diagonale, rouge clair, sous le contenu de la page.
            let cos = COS_FILIGRANE;
            let sin = SIN_FILIGRANE;
            let taille = TAILLE_FILIGRANE;
            let l = largeur(FILIGRANE, taille, true)?;
            let (x, y) = ((LARGEUR - l * cos) / DEUX, (HAUTEUR - l * sin) / DEUX);
            self.courante
                .set_fill_rgb(UN, TEINTE_FILIGRANE, TEINTE_FILIGRANE);
            self.courante.begin_text();
            self.courante.set_font(Name(b"F2"), taille);
            self.courante.set_text_matrix([cos, sin, -sin, cos, x, y]);
            self.courante.show(Str(&octets(FILIGRANE)?));
            self.courante.end_text();
            self.courante.set_fill_rgb(ZERO, ZERO, ZERO);
        }
        Ok(())
    }

    fn saut(&mut self) -> Resultat<()> {
        let fini = std::mem::replace(&mut self.courante, Content::new());
        self.pages.push(Page { contenu: fini });
        self.y = HAUTEUR - MARGE;
        self.fond()
    }

    fn reserve(&mut self, hauteur: f32) -> Resultat<()> {
        if self.y - hauteur < MARGE {
            self.saut()?;
        }
        Ok(())
    }

    fn texte(&mut self, x: f32, y: f32, t: &str, taille: f32, gras: bool) -> Resultat<()> {
        if t.is_empty() {
            return Ok(());
        }
        self.courante.begin_text();
        self.courante
            .set_font(Name(if gras { b"F2" } else { b"F1" }), taille);
        self.courante.set_text_matrix([UN, ZERO, ZERO, UN, x, y]);
        self.courante.show(Str(&octets(t)?));
        self.courante.end_text();
        Ok(())
    }

    fn paragraphe(&mut self, t: &str, taille: f32, gras: bool) -> Resultat<()> {
        for l in couper(t, LARGEUR - DEUX * MARGE, taille, gras)? {
            self.reserve(taille + DEUX)?;
            self.y -= taille + ESPACE_LIGNE;
            self.texte(MARGE, self.y, &l, taille, gras)?;
        }
        self.y -= DEUX;
        Ok(())
    }

    fn cadre(&mut self, x: f32, y: f32, l: f32, h: f32, gris: bool) {
        if gris {
            self.courante
                .set_fill_rgb(GRIS_CLAIR, GRIS_CLAIR, GRIS_CLAIR);
            self.courante.rect(x, y, l, h);
            self.courante.fill_nonzero();
            self.courante.set_fill_rgb(ZERO, ZERO, ZERO);
        }
        self.courante.set_line_width(EPAISSEUR_TRAIT);
        self.courante.rect(x, y, l, h);
        self.courante.stroke();
    }
}

fn positions(colonnes: &[Colonne]) -> Vec<f32> {
    let total: u32 = colonnes.iter().map(|c| c.poids).sum();
    let utile = LARGEUR - DEUX * MARGE;
    let mut xs = vec![MARGE];
    let mut x = MARGE;
    let mut cumul = 0_u32;
    for c in colonnes {
        cumul = cumul.saturating_add(c.poids);
        x = MARGE + utile * (cumul as f32 / total.max(1) as f32);
        xs.push(x);
    }
    let _ = x;
    xs
}

/// Emplacement d'une cellule : bords gauche et droit, haut et hauteur.
#[derive(Clone, Copy)]
struct Boite {
    x0: f32,
    x1: f32,
    haut: f32,
    h: f32,
}

/// Aspect d'une cellule.
#[derive(Clone, Copy)]
struct Style {
    a_droite: bool,
    gras: bool,
    gris: bool,
}

fn cellule(m: &mut Mise, b: Boite, texte: &str, st: Style) -> Resultat<()> {
    let Boite { x0, x1, haut, h } = b;
    let Style {
        a_droite,
        gras,
        gris,
    } = st;
    m.cadre(x0, haut - h, x1 - x0, h, gris);
    let max = x1 - x0 - DEUX * RELIEF;
    let mut y = haut - RELIEF - CORPS;
    for l in couper(texte, max, CORPS, gras)? {
        let x = if a_droite {
            x1 - RELIEF - largeur(&l, CORPS, gras)?
        } else {
            x0 + RELIEF
        };
        m.texte(x, y, &l, CORPS, gras)?;
        y -= INTERLIGNE;
    }
    Ok(())
}

fn hauteur_cellule(texte: &str, x0: f32, x1: f32, gras: bool) -> Resultat<f32> {
    let n = couper(texte, x1 - x0 - DEUX * RELIEF, CORPS, gras)?.len();
    Ok(DEUX * RELIEF + INTERLIGNE * n.max(1) as f32 - (INTERLIGNE - CORPS))
}

fn entete(m: &mut Mise, t: &Tableau, xs: &[f32]) -> Resultat<()> {
    let n = t.entete.len();
    let h_ligne = DEUX * RELIEF + CORPS + DEUX;
    m.reserve(h_ligne * n as f32 + RESERVE_ENTETE)?;
    let haut = m.y;
    let mut occupe = vec![0_usize; t.colonnes.len()];
    for (r, ligne) in t.entete.iter().enumerate() {
        let mut col = 0_usize;
        for c in ligne {
            while occupe.get(col).copied().unwrap_or(0) > r {
                col += 1;
            }
            let (x0, x1) = (
                xs.get(col).copied().unwrap_or(MARGE),
                xs.get(col + c.colonnes).copied().unwrap_or(LARGEUR - MARGE),
            );
            let y = haut - h_ligne * r as f32;
            cellule(
                m,
                Boite {
                    x0,
                    x1,
                    haut: y,
                    h: h_ligne * c.lignes as f32,
                },
                c.texte,
                Style {
                    a_droite: false,
                    gras: true,
                    gris: true,
                },
            )?;
            for k in col..col + c.colonnes {
                if let Some(o) = occupe.get_mut(k) {
                    *o = r + c.lignes;
                }
            }
            col += c.colonnes;
        }
    }
    m.y = haut - h_ligne * n as f32;
    Ok(())
}

fn rangee(m: &mut Mise, t: &Tableau, xs: &[f32], r: &Rangee) -> Resultat<()> {
    let gras = r.genre != Genre::Ligne;
    let bornes = |i: usize| {
        (
            xs.get(i).copied().unwrap_or(MARGE),
            xs.get(i + 1).copied().unwrap_or(LARGEUR - MARGE),
        )
    };
    let mut h = ZERO;
    if r.genre == Genre::Groupe {
        let texte = r.cellules.first().map_or("", String::as_str);
        h = hauteur_cellule(texte, MARGE, LARGEUR - MARGE, true)?;
    } else {
        for (i, c) in r.cellules.iter().enumerate() {
            let (x0, x1) = bornes(i);
            h = h.max(hauteur_cellule(c, x0, x1, gras)?);
        }
    }
    if m.y - h < MARGE {
        m.saut()?;
        entete(m, t, xs)?;
    }
    let haut = m.y;
    if r.genre == Genre::Groupe {
        let texte = r.cellules.first().map_or("", String::as_str);
        cellule(
            m,
            Boite {
                x0: MARGE,
                x1: LARGEUR - MARGE,
                haut,
                h,
            },
            texte,
            Style {
                a_droite: false,
                gras: true,
                gris: true,
            },
        )?;
    } else {
        for (i, c) in r.cellules.iter().enumerate() {
            let (x0, x1) = bornes(i);
            let droite = t.colonnes.get(i).is_some_and(|c| c.a_droite);
            cellule(
                m,
                Boite { x0, x1, haut, h },
                c,
                Style {
                    a_droite: droite,
                    gras: gras && i == 0 || r.genre == Genre::Total,
                    gris: r.genre == Genre::Total,
                },
            )?;
        }
    }
    m.y = haut - h;
    Ok(())
}

fn tableau(m: &mut Mise, t: &Tableau) -> Resultat<()> {
    let xs = positions(&t.colonnes);
    m.y -= ESPACE_TABLEAU;
    m.paragraphe(t.legende, CORPS, true)?;
    entete(m, t, &xs)?;
    for r in &t.rangees {
        rangee(m, t, &xs, r)?;
    }
    m.y -= ESPACE_BLOC;
    Ok(())
}

fn encarts(m: &mut Mise, e: &[crate::document::Encart]) -> Resultat<()> {
    for x in e {
        m.paragraphe(x.titre, TITRE_ENCART, true)?;
        for (i, l) in x.lignes.iter().enumerate() {
            m.paragraphe(l, CORPS_GRAND, i == 0)?;
        }
    }
    Ok(())
}

fn bloc(m: &mut Mise, b: &Bloc) -> Result<(), ErreurBulletin> {
    match b {
        Bloc::Encarts(e) => encarts(m, e),
        Bloc::Section(t) => {
            m.y -= ESPACE_TABLEAU;
            m.paragraphe(t, TITRE_SECTION, true)
        }
        Bloc::Lignes(l) => l
            .iter()
            .try_for_each(|x| m.paragraphe(x, CORPS_GRAND, false)),
        Bloc::Tableau(t) => tableau(m, t),
        Bloc::Net {
            libelle, valeur, ..
        } => {
            m.reserve(RESERVE_NET)?;
            let haut = m.y - ESPACE_TABLEAU;
            m.cadre(
                MARGE,
                haut - HAUTEUR_NET,
                LARGEUR - DEUX * MARGE,
                HAUTEUR_NET,
                false,
            );
            m.texte(
                MARGE + RETRAIT_NET,
                haut - BASE_NET,
                libelle,
                TITRE_SECTION,
                true,
            )?;
            let v = format!("{valeur}\u{a0}€");
            let l = largeur(&v, TITRE_SECTION, true)?;
            m.texte(
                LARGEUR - MARGE - RETRAIT_NET - l,
                haut - BASE_NET,
                &v,
                TITRE_SECTION,
                true,
            )?;
            m.y = haut - SAUT_NET;
            Ok(())
        }
        Bloc::Mentions(l) => l.iter().try_for_each(|x| {
            let t = match x.lien {
                Some(u) => format!("{} {u}", x.texte),
                None => x.texte.clone(),
            };
            m.paragraphe(&t, CORPS, false)
        }),
    }
}

pub(crate) fn rendre(d: &Document) -> Resultat<Vec<u8>> {
    let mut m = Mise::nouvelle(d.non_emissible.is_some())?;
    if let Some(motifs) = &d.non_emissible {
        m.paragraphe(FILIGRANE, TITRE_DOCUMENT, true)?;
        m.paragraphe(
            "Ce bulletin ne peut pas être remis au salarié. Motifs :",
            CORPS_GRAND,
            true,
        )?;
        for x in motifs {
            m.paragraphe(&format!("• {x}"), CORPS, false)?;
        }
        m.y -= ESPACE_BLOC;
    }
    m.paragraphe(&d.titre, TITRE_DOCUMENT, true)?;
    for b in &d.blocs {
        bloc(&mut m, b)?;
    }
    for t in &d.tracabilite {
        m.paragraphe(t, TAILLE_TRACE, false)?;
    }
    m.saut()?;

    let mut pdf = Pdf::new();
    let catalogue = Ref::new(1);
    let arbre = Ref::new(2);
    let police1 = Ref::new(3);
    let police2 = Ref::new(4);
    let info = Ref::new(5);
    pdf.catalog(catalogue).pages(arbre).lang(TextStr("fr-FR"));
    pdf.type1_font(police1)
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(police2)
        .base_font(Name(b"Helvetica-Bold"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.document_info(info).title(TextStr(&d.titre));
    let mut kids = Vec::new();
    let mut flux = Vec::new();
    let mut suivant = 6_i32;
    for p in m.pages {
        let page = Ref::new(suivant);
        let contenu = Ref::new(suivant.saturating_add(1));
        suivant = suivant.saturating_add(2);
        kids.push(page);
        flux.push((contenu, p.contenu.finish()));
        let mut pg = pdf.page(page);
        pg.media_box(Rect::new(ZERO, ZERO, LARGEUR, HAUTEUR));
        pg.parent(arbre);
        pg.contents(contenu);
        pg.resources()
            .fonts()
            .pair(Name(b"F1"), police1)
            .pair(Name(b"F2"), police2);
    }
    for (r, octets) in &flux {
        pdf.stream(*r, octets);
    }
    pdf.pages(arbre)
        .kids(kids.iter().copied())
        .count(i32::try_from(kids.len()).unwrap_or(i32::MAX));
    Ok(pdf.finish())
}
