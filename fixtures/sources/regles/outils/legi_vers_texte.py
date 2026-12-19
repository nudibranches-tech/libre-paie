"""Convertit des articles LEGI (XML DILA) en texte : une section par article.
Usage : python3 -I legi_vers_texte.py dossier_articles ordre_ids.txt > sortie.txt"""
import sys, os, re, html
import xml.etree.ElementTree as ET
d, ordre = sys.argv[1], [l.strip() for l in open(sys.argv[2]) if l.strip()]
def texte(el):
    if el is None: return ''
    h = ET.tostring(el, encoding='unicode')
    h = re.sub(r'<br\s*/?>|</p>|</tr>|</li>', '\n', h)
    h = re.sub(r'</t[dh]>', ' | ', h)
    h = re.sub(r'<[^>]+>', '', h)
    h = html.unescape(h)
    lignes = [re.sub(r'[ \t\u00a0]+', ' ', l).strip() for l in h.split('\n')]
    return '\n'.join(l for l in lignes if l)
code_courant = None
manquants = []
for i in ordre:
    f = os.path.join(d, i + '.xml')
    if not os.path.exists(f):
        manquants.append(i); continue
    r = ET.parse(f).getroot()
    num = r.findtext('.//META_ARTICLE/NUM')
    etat = r.findtext('.//META_ARTICLE/ETAT')
    deb = r.findtext('.//META_ARTICLE/DATE_DEBUT'); fin = r.findtext('.//META_ARTICLE/DATE_FIN')
    t = r.find('.//CONTEXTE/TEXTE')
    titre = (t.findtext('TITRE_TXT') if t is not None else '') or ''
    cid = t.get('cid') if t is not None else ''
    if cid != code_courant:
        print(f'# {titre.strip()} ({cid})'); code_courant = cid
    print(f'#### {num} | {i} [{etat} ; en vigueur du {deb} au {fin}]')
    print(texte(r.find('.//BLOC_TEXTUEL/CONTENU')))
    print()
if manquants: print('MANQUANTS: ' + ' '.join(manquants), file=sys.stderr)
