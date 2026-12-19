"""Extrait d'archives LEGI (DILA) les articles dont l'identifiant est listé.
Usage : python3 -I extrait_legi.py ids.txt sortie_dir archive1.tar.gz [archive2 ...]
Les archives sont lues dans l'ordre ; une version plus récente écrase la précédente."""
import sys, tarfile, os
ids = {l.strip() for l in open(sys.argv[1]) if l.strip()}
out = sys.argv[2]; os.makedirs(out, exist_ok=True)
for arch in sys.argv[3:]:
    n = 0
    with tarfile.open(arch, 'r|gz') as t:
        for m in t:
            b = os.path.basename(m.name)
            if b.endswith('.xml') and b[:-4] in ids and m.isfile():
                data = t.extractfile(m).read()
                open(os.path.join(out, b), 'wb').write(data); n += 1
    print(arch, n, flush=True)
