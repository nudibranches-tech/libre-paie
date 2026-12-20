"""Met en texte brut un texte du Bulletin officiel des conventions collectives (BOCC, DILA).
Usage : python3 -I extrait_bocc.py texte.pdf debut~fin [debut~fin ...] > sortie.txt
Le PDF vient d'une archive `CCOAAAANNNN.complet.taz` ; il est converti par `pdftotext -layout`
(poppler). Chaque plage `debut~fin` garde les lignes depuis la première qui commence par `debut`
jusqu'à celle qui commence par `fin` (exclue) ; `fin` vide garde jusqu'au bout.
Les lignes d'un alinéa sont réunies (une ligne par alinéa), les ligatures typographiques sont
décomposées, un mot coupé en fin de ligne garde son trait d'union, les pieds de page deviennent
une ligne `[page N]` et les cellules d'un tableau sont séparées par « | »."""
import collections, re, subprocess, sys, unicodedata

brut = subprocess.run(['pdftotext', '-layout', sys.argv[1], '-'], check=True, capture_output=True).stdout.decode('utf8')
lignes = unicodedata.normalize('NFKC', brut).replace('\f', '\n').split('\n')
pied = re.compile(r'^\s*BOCC \d{4}-\d+ \w+\s+(\d+)\s*$')
retrait = collections.Counter(len(l) - len(l.lstrip()) for l in lignes if l.strip() and not pied.match(l)).most_common(1)[0][0]
titre = re.compile(r'^(Article|Annexe|Préambule|Fait à |\(Suivent|–|\d+° |[a-z]\) |\[\d+\] )')
alineas, courant = [], ''
def ferme():
    global courant
    if courant:
        alineas.append(courant)
    courant = ''
for l in lignes:
    m = pied.match(l)
    nu = l.strip()
    if m or not nu:
        ferme()
        if m:
            alineas.append(f'[page {m.group(1)}]')
        continue
    tableau = len(re.findall(r'\S\s{3,}\S', nu)) >= 1 and re.search(r'€|%', nu)
    if tableau:
        ferme(); alineas.append(re.sub(r'\s{3,}', ' | ', nu)); continue
    decalage = len(l) - len(l.lstrip()) - retrait
    nouveau = 0 < decalage <= 3 or titre.match(nu)
    if nouveau:
        ferme()
    nu = re.sub(r'\s+', ' ', nu)
    courant = nu if not courant else (courant + nu if courant.endswith('-') else courant + ' ' + nu)
ferme()
for plage in sys.argv[2:]:
    debut, fin = plage.split('~')
    i = next(k for k, a in enumerate(alineas) if a.startswith(debut))
    j = next((k for k, a in enumerate(alineas) if k > i and fin and a.startswith(fin)), len(alineas))
    print('\n'.join(alineas[i:j]))
