"""Extrait d'une archive KALI (DILA) les articles dont l'identifiant est donné, en texte.
Usage : python3 -I extrait_kali_xml.py archive.tar.gz KALIARTI... > sortie.txt"""
import sys, tarfile, re, html, os
ids = set(sys.argv[2:]); trouves = {}
with tarfile.open(sys.argv[1], 'r|gz') as t:
    for m in t:
        b = os.path.basename(m.name)
        if m.isfile() and b.endswith('.xml') and b[:-4] in ids:
            trouves[b[:-4]] = t.extractfile(m).read().decode('utf8')
def champ(d, nom):
    x = re.search(rf'<{nom}>(.*?)</{nom}>', d, re.S)
    return x.group(1).strip() if x else ''
for i in sys.argv[2:]:
    d = trouves[i]
    titre = re.search(r'<TITRE_TXT[^>]*>(.*?)</TITRE_TXT>', d, re.S)
    c = re.sub(r'<br\s*/?>|</p>', '\n', champ(d, 'CONTENU'))
    c = html.unescape(re.sub(r'<[^>]+>', '', c)); c = re.sub(r'[ \t]+', ' ', c)
    c = re.sub(r'\n\s*\n+', '\n', c).strip()
    print('#### art.', champ(d, 'NUM') or 'None', '|', i, '|', champ(d, 'ETAT'), '|',
          (titre.group(1).strip() if titre else '')[:90], '|', champ(d, 'DATE_DEBUT'), 'au', champ(d, 'DATE_FIN'))
    print(c); print()
