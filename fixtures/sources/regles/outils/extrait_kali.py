"""Extrait du JSON KALI de @socialgouv/kali-data les articles dont l'identifiant est donné.
Usage : python3 -I extrait_kali.py KALICONT000005635173.json KALIARTI... > sortie.txt"""
import json,re,sys,html
d=json.load(open(sys.argv[1])); ids=set(sys.argv[2:])
def txt(h):
    h=re.sub(r'<br\s*/?>|</p>|</tr>|</li>','\n',h or ''); h=re.sub(r'</t[dh]>',' | ',h); h=re.sub(r'<[^>]+>','',h); h=html.unescape(re.sub(r'[ \t]+',' ',h)); return re.sub(r'\n\s*\n+','\n',h).strip()
def walk(n,path):
    dd=n.get('data',{})
    if n.get('type')=='article' and dd.get('id') in ids:
        print('#### art.',dd.get('num'),'|',dd.get('id'),'|',dd.get('etat'),'|',path[-1]); print(txt(dd.get('content'))); print()
    for c in n.get('children',[]) or []: walk(c,path+[(dd.get('title') or '')[:90]])
walk(d,[])
