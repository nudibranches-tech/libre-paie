"""Parcourt des archives DILA (tar.gz) et copie les fichiers XML dont le contenu satisfait un motif.
Usage : python3 -I parcourt_archives.py sortie_dir motifs.txt archive1.tar.gz [archive2 ...]
motifs.txt : une expression régulière par ligne (sur le texte UTF-8), « # » en commentaire."""
import sys, tarfile, os, re
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
motifs = [re.compile(l.strip(), re.S | re.I) for l in open(sys.argv[2], encoding='utf8')
          if l.strip() and not l.startswith('#')]
for arch in sys.argv[3:]:
    n = 0
    try:
        with tarfile.open(arch, 'r|gz') as t:
            for m in t:
                if not (m.isfile() and m.name.endswith('.xml')):
                    continue
                data = t.extractfile(m).read()
                texte = data.decode('utf8', 'replace')
                if any(r.search(texte) for r in motifs):
                    b = os.path.basename(m.name)
                    open(os.path.join(out, b), 'wb').write(data); n += 1
    except Exception as e:
        print(arch, 'ERREUR', e, flush=True)
    print(os.path.basename(arch), n, flush=True)
