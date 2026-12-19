"""Engendre src/pdf/metriques.rs : largeurs des glyphes de Helvetica et Helvetica-Bold pour
l'encodage WinAnsi (codes 32 à 255), lues dans les fichiers AFM d'Adobe (polices standard du PDF).
Usage : python3 -I genere_metriques.py phvr8a.afm phvb8a.afm > metriques.rs"""
import sys, unicodedata

def afm(chemin):
    noms = {}
    for l in open(chemin, encoding="latin-1"):
        if l.startswith("C "):
            p = [x.strip() for x in l.split(";")]
            noms[p[2].split()[1]] = int(p[1].split()[1])
    return noms

SPECIAL = {
    "\u00a0": "space", "\u2019": "quoteright", "\u2018": "quoteleft", "\u201c": "quotedblleft",
    "\u201d": "quotedblright", "\u2014": "emdash", "\u2013": "endash", "\u00ab": "guillemotleft",
    "\u00bb": "guillemotright", "\u00b7": "periodcentered", "\u00b0": "degree", "\u2026": "ellipsis",
    "\u0153": "oe", "\u0152": "OE", "\u2022": "bullet", "\u00a9": "copyright", "\u00a7": "section",
    "'": "quotesingle", "`": "grave",
}
EURO = 556

def largeurs(noms):
    # AFM « 8a » : les caractères ASCII sont repérés par leur nom via le code ; on reconstitue
    # la table nom -> largeur, puis le code ASCII -> nom.
    return noms

def table(chemin):
    lignes = [l for l in open(chemin, encoding="latin-1") if l.startswith("C ")]
    nom_par_code, larg_par_nom = {}, {}
    for l in lignes:
        p = [x.strip() for x in l.split(";")]
        code = int(p[0].split()[1]); nom = p[2].split()[1]; w = int(p[1].split()[1])
        larg_par_nom[nom] = w
        if code >= 0: nom_par_code[code] = nom
    sortie = []
    for code in range(32, 256):
        try:
            c = bytes([code]).decode("cp1252")
        except UnicodeDecodeError:
            sortie.append(larg_par_nom["space"]); continue
        if code == 127:
            sortie.append(larg_par_nom["space"]); continue
        if c == "\u20ac":
            sortie.append(EURO); continue
        if c in SPECIAL:
            sortie.append(larg_par_nom[SPECIAL[c]]); continue
        if ord(c) < 127:
            # ASCII hors quotesingle et grave : nom donné par le code dans l'AFM (codes identiques)
            sortie.append(larg_par_nom[nom_par_code[ord(c)]]); continue
        base = unicodedata.normalize("NFD", c)[0]
        if base != c and ord(base) < 127:
            sortie.append(larg_par_nom[nom_par_code[ord(base)]]); continue
        nom = {"\u00d7": "multiply", "\u00f7": "divide", "\u00a3": "sterling", "\u00a5": "yen",
               "\u00b1": "plusminus", "\u00b5": "mu", "\u00b6": "paragraph", "\u00bf": "questiondown",
               "\u00a1": "exclamdown", "\u00a2": "cent", "\u00a4": "currency", "\u00a6": "brokenbar",
               "\u00a8": "dieresis", "\u00aa": "ordfeminine", "\u00ac": "logicalnot", "\u00ad": "hyphen",
               "\u00ae": "registered", "\u00af": "macron", "\u00b2": "twosuperior", "\u00b3": "threesuperior",
               "\u00b4": "acute", "\u00b8": "cedilla", "\u00b9": "onesuperior", "\u00ba": "ordmasculine",
               "\u00bc": "onequarter", "\u00bd": "onehalf", "\u00be": "threequarters", "\u00df": "germandbls",
               "\u00c6": "AE", "\u00e6": "ae", "\u00d8": "Oslash", "\u00f8": "oslash", "\u00d0": "Eth",
               "\u00f0": "eth", "\u00de": "Thorn", "\u00fe": "thorn", "\u2020": "dagger", "\u2021": "daggerdbl",
               "\u2030": "perthousand", "\u2039": "guilsinglleft", "\u203a": "guilsinglright",
               "\u201a": "quotesinglbase", "\u201e": "quotedblbase", "\u0192": "florin", "\u02c6": "circumflex",
               "\u02dc": "tilde", "\u2122": "trademark", "\u0160": "Scaron", "\u0161": "scaron",
               "\u017d": "Zcaron", "\u017e": "zcaron", "\u0178": "Ydieresis"}.get(c)
        if nom is None or nom not in larg_par_nom:
            raise SystemExit(f"glyphe inconnu : {c!r} ({code})")
        sortie.append(larg_par_nom[nom])
    return sortie

def rust(nom, t):
    out = [f"pub(super) const {nom}: [u16; 224] = ["]
    for i in range(0, 224, 16):
        out.append("    " + ", ".join(str(x) for x in t[i:i+16]) + ",")
    out.append("];")
    return "\n".join(out)

print("//! Largeurs des glyphes (en millièmes d'em) des polices standard Helvetica et Helvetica-Bold,")
print("//! pour l'encodage WinAnsi, codes 32 à 255. Engendré par `outils/genere_metriques.py` à partir des")
print("//! métriques AFM d'Adobe ; ne pas modifier à la main.")
print()
print(rust("HELVETICA", table(sys.argv[1])))
print()
print(rust("HELVETICA_BOLD", table(sys.argv[2])))
