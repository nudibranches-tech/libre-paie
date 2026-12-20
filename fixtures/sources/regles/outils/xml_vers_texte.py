"""Écrit en texte brut une sélection de fichiers XML DILA (textes et articles), dans l'ordre donné.
Usage : python3 -I xml_vers_texte.py sortie.txt en_tete.txt dossier1,dossier2 ID1 ID2 ...
Un identifiant suivi de « :début~fin » ne garde que les lignes entre ces deux marqueurs (inclus/exclu)."""
import sys, re, html, os
sortie, en_tete, dossiers = sys.argv[1], sys.argv[2], sys.argv[3].split(',')
def texte(p, extrait):
    d = open(p, encoding='utf8').read()
    def champ(nom):
        x = re.search(rf'<{nom}[^>]*>(.*?)</{nom}>', d, re.S); return html.unescape(x.group(1).strip()) if x else ''
    zone = d
    if '<TEXTE_VERSION' in d:  # texte : seule la notice (objet, entrée en vigueur), sans visas ni signataires
        x = re.search(r'<NOTICE>(.*?)</NOTICE>', d, re.S); zone = x.group(1) if x else ''
    else:
        x = re.search(r'<BLOC_TEXTUEL>(.*?)</BLOC_TEXTUEL>', d, re.S); n = re.search(r'<NOTA>(.*?)</NOTA>', d, re.S)
        zone = (x.group(1) if x else '') + (n.group(1) if n else '')
    corps = '\n'.join(re.findall(r'<CONTENU>(.*?)</CONTENU>', zone, re.S))
    corps = re.sub(r'<br\s*/?>|</p>|</tr>|</div>', '\n', corps); corps = re.sub(r'</t[dh]>', ' | ', corps)
    corps = html.unescape(re.sub(r'<[^>]+>', '', corps)); corps = re.sub(r'[ \t\u00a0]+', ' ', corps)
    lignes = [l.strip() for l in corps.split('\n') if l.strip()]
    if extrait:
        deb, fin = extrait.split('~'); i = next(k for k, l in enumerate(lignes) if l.startswith(deb))
        j = next(k for k, l in enumerate(lignes) if k > i and l.startswith(fin)); lignes = ['[extrait]'] + lignes[i:j]
    titre = re.sub(r'\s+', ' ', champ('TITREFULL') or champ('TITRE_TXT'))
    ident = champ('ID')
    if 'TEXT' in ident:
        tete = f"#### {titre} | {ident} | {champ('ORIGINE_PUBLI')} | NOR {champ('NOR')}"
    else:
        etat = champ('ETAT'); dates = f"{champ('DATE_DEBUT')} au {champ('DATE_FIN')}"
        tete = f"#### art. {champ('NUM') or '—'} | {ident} | {titre}" + (f" [{etat} ; en vigueur du {dates}]" if etat else '')
    return tete + '\n' + '\n'.join(lignes) + '\n'
blocs = [open(en_tete, encoding='utf8').read().rstrip('\n') + '\n']
for arg in sys.argv[4:]:
    ident, _, extrait = arg.partition(':')
    p = next((os.path.join(dd, ident + '.xml') for dd in dossiers if os.path.exists(os.path.join(dd, ident + '.xml'))), None)
    if not p: sys.exit('introuvable : ' + ident)
    blocs.append(texte(p, extrait))
open(sortie, 'w', encoding='utf8').write('\n'.join(blocs))
