"""Sources Cargo d'une PR : contrôle et récupération de confiance (scripts/internal-ci.sh).

Lancé HORS du bac à sable par `python3 -I -B`, cwd `/`. Les fichiers de la PR sont lus comme données :
rien de la PR n'est importé ni exécuté, seul `tomllib` les analyse.

    cargo_sources.py check <arbre>
        Défense en profondeur (la garantie vient de `fetch`, qui n'interprète aucun manifeste) : refuse un
        Cargo.lock dont un paquet a une source autre que crates.io ou une clé inconnue, et, dans chaque
        Cargo.toml et .cargo/config(.toml), les clés git/registry/registry-index, les tables
        source/registries/registry/replace et tout patch hors crates-io. Un fichier illisible, un lien
        symbolique, de l'UTF-8 ou du TOML invalide, un répertoire illisible : refus (échec fermé).

    cargo_sources.py fetch <arbre> <cache> <vendor> <deny.toml de main>
        Lit le Cargo.lock de la PR comme une donnée, en extrait (nom, version, checksum) des seuls paquets
        crates.io et télécharge chacun depuis l'URL fixe
        https://static.crates.io/crates/{nom}/{nom}-{version}.crate. Le sha256 est vérifié contre le
        checksum du verrou, à chaque usage, y compris depuis le cache (adressé par contenu :
        <cache>/<sha256>.crate). Les crates sont extraites dans <vendor>/<nom>-<version>/ avec un
        .cargo-checksum.json, au format d'une source `directory` de cargo. Aucun manifeste n'est interprété :
        ni `path`, ni `workspace.members`, ni lien symbolique de la PR n'a d'effet sur le réseau.
        Les crates retirés (yanked) sont détectés ici, sur l'index fixe https://index.crates.io, selon
        `advisories.yanked` du deny.toml de main (deny : refus ; warn : avertissement ; allow : rien) :
        hors ligne, cargo-deny ne peut plus le faire.

Codes de sortie : 0 accepté, 1 refusé ou échec (motif sur la sortie d'erreur), 2 usage.
Un échec réseau est signalé par « failed to download » (réessayé par l'appelant) ; un crate absent de
crates.io ou une somme divergente ne l'est pas.
"""

import hashlib
import json
import os
import posixpath
import re
import stat
import shutil
import sys
import tarfile
import tempfile
import tomllib
import urllib.error
import urllib.request
import zlib

CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
DEFAULT_URL = "https://static.crates.io/crates"
DEFAULT_INDEX = "https://index.crates.io"
FORBIDDEN_KEYS = {"git", "registry", "registry-index"}
FORBIDDEN_TABLES = {"source", "registries", "registry", "replace"}
LOCK_TOP_KEYS = {"version", "package", "metadata", "patch"}
LOCK_PACKAGE_KEYS = {"name", "version", "source", "checksum", "dependencies"}
NAME_RE = re.compile(r"[A-Za-z0-9][A-Za-z0-9_-]{0,63}")
VERSION_RE = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?")
SHA_RE = re.compile(r"[0-9a-f]{64}")
MAX_CRATE = 64 * 1024 * 1024
MAX_UNPACKED = 512 * 1024 * 1024
MAX_MEMBERS = 50_000


class Refused(Exception):
    pass


class Network(Exception):
    pass


def load(path, rel):
    if os.path.islink(path) or not os.path.isfile(path):
        raise Refused(f"{rel} n'est pas un fichier ordinaire")
    try:
        with open(path, "rb") as f:
            return tomllib.loads(f.read().decode("utf-8"))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError, ValueError, RecursionError) as e:
        raise Refused(f"{rel} : TOML illisible ({type(e).__name__})") from None


def walk(node, rel, path=()):
    if isinstance(node, dict):
        for k, v in node.items():
            where = ".".join(path + (k,))
            if k in FORBIDDEN_KEYS:
                raise Refused(f"{rel} : clé « {where} » interdite (seul crates.io est admis)")
            walk(v, rel, path + (k,))
    elif isinstance(node, list):
        for i, v in enumerate(node):
            walk(v, rel, path + (f"[{i}]",))


def check_manifest(doc, rel):
    for t in FORBIDDEN_TABLES:
        if t in doc:
            raise Refused(f"{rel} : table « {t} » interdite")
    patch = doc.get("patch", {})
    if not isinstance(patch, dict):
        raise Refused(f"{rel} : « patch » doit être une table")
    for k in patch:
        if k != "crates-io":
            raise Refused(f"{rel} : « patch.{k} » interdit (seul patch.crates-io est admis)")
    walk(doc, rel)


def check_lock_package(pkg, rel):
    if not isinstance(pkg, dict):
        raise Refused(f"{rel} : paquet mal formé")
    unknown = set(pkg) - LOCK_PACKAGE_KEYS
    if unknown:
        raise Refused(f"{rel} : clé inconnue dans un paquet ({sorted(unknown)[0]!r})")
    if "source" in pkg and pkg["source"] != CRATES_IO:
        raise Refused(f"{rel} : paquet « {pkg.get('name', '?')} » d'une source autre que crates.io")
    deps = pkg.get("dependencies", [])
    if not isinstance(deps, list):
        raise Refused(f"{rel} : « dependencies » doit être un tableau")
    for d in deps:
        if not isinstance(d, str):
            raise Refused(f"{rel} : dépendance mal formée")
        if "(" in d and not d.endswith(f"({CRATES_IO})"):
            raise Refused(f"{rel} : dépendance « {d.split(' ')[0]} » d'une source autre que crates.io")


def check_lock(doc, rel):
    unknown = set(doc) - LOCK_TOP_KEYS
    if unknown:
        raise Refused(f"{rel} : clé inconnue ({sorted(unknown)[0]!r})")
    pkgs = doc.get("package", [])
    if not isinstance(pkgs, list):
        raise Refused(f"{rel} : « package » doit être un tableau de tables")
    for p in pkgs:
        check_lock_package(p, rel)
    patch = doc.get("patch", {})
    if not isinstance(patch, dict) or set(patch) - {"unused"} or not isinstance(patch.get("unused", []), list):
        raise Refused(f"{rel} : table « patch » mal formée")
    for p in patch.get("unused", []):
        check_lock_package(p, rel)
    meta = doc.get("metadata", {})
    if not isinstance(meta, dict) or not all(isinstance(v, str) for v in meta.values()):
        raise Refused(f"{rel} : table « metadata » mal formée")


def walk_error(err):
    raise Refused(f"répertoire illisible ({type(err).__name__})")


def cmd_check(root):
    root = os.path.abspath(root)
    for lock in lock_files(root):
        rel = os.path.relpath(lock, root)
        check_lock(load(lock, rel), rel)
    for name in ("config", "config.toml"):
        p = os.path.join(root, ".cargo", name)
        if os.path.lexists(p):
            check_manifest(load(p, f".cargo/{name}"), f".cargo/{name}")
    for d, dirs, files in os.walk(root, onerror=walk_error, followlinks=False):
        if d == root and ".git" in dirs:
            dirs.remove(".git")
        dirs.sort()
        for name in sorted(files + [x for x in dirs if x == "Cargo.toml"]):
            if name == "Cargo.toml":
                p = os.path.join(d, name)
                rel = os.path.relpath(p, root)
                check_manifest(load(p, rel), rel)


def lock_files(root):
    """Tous les Cargo.lock de l'arbre (hors .git), sans suivre de lien ; un répertoire illisible est refusé."""
    out = []
    for d, dirs, files in os.walk(root, onerror=walk_error, followlinks=False):
        if d == root and ".git" in dirs:
            dirs.remove(".git")
        dirs.sort()
        if "Cargo.lock" in files or "Cargo.lock" in dirs:
            out.append(os.path.join(d, "Cargo.lock"))
    return out


def crates_from_lock(root):
    """Union des (nom, version, checksum) crates.io de TOUS les Cargo.lock ; refuse toute autre source."""
    root = os.path.abspath(root)
    seen = {}
    for lock in lock_files(root):
        rel = os.path.relpath(lock, root)
        doc = load(lock, rel)
        check_lock(doc, rel)
        for p in doc.get("package", []):
            if "source" not in p:
                continue
            name, version, sha = p.get("name"), p.get("version"), p.get("checksum")
            if not (isinstance(name, str) and NAME_RE.fullmatch(name)):
                raise Refused(f"{rel} : nom de paquet invalide")
            if not (isinstance(version, str) and VERSION_RE.fullmatch(version)):
                raise Refused(f"{rel} : version invalide pour « {name} »")
            if not (isinstance(sha, str) and SHA_RE.fullmatch(sha)):
                raise Refused(f"{rel} : checksum absent ou invalide pour « {name} {version} »")
            if seen.setdefault((name, version), sha) != sha:
                raise Refused(f"« {name} {version} » a deux checksums différents selon les verrous")
    return sorted((n, v, sha) for (n, v), sha in seen.items())


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        raise urllib.error.HTTPError(req.full_url, code, "redirection refusée", headers, fp)


def download(base, name, version):
    return fetch_url(f"{base}/{name}/{name}-{version}.crate", f"crate « {name} {version} »")


def fetch_url(url, what):
    opener = urllib.request.build_opener(NoRedirect)
    req = urllib.request.Request(url, headers={"User-Agent": "libre-paie-ci"})
    try:
        with opener.open(req, timeout=60) as r:
            data = r.read(MAX_CRATE + 1)
    except urllib.error.HTTPError as e:
        if 400 <= e.code < 500:
            raise Refused(f"{what} introuvable sur crates.io (HTTP {e.code})") from None
        raise Network(f"failed to download {what} (HTTP {e.code})") from None
    except (urllib.error.URLError, OSError, TimeoutError) as e:
        raise Network(f"failed to download {what} ({type(e).__name__}: {e})") from None
    if len(data) > MAX_CRATE:
        raise Refused(f"{what} trop volumineux")
    return data


def index_path(name):
    n = name.lower()
    if len(n) <= 2:
        return f"{len(n)}/{n}"
    if len(n) == 3:
        return f"3/{n[0]}/{n}"
    return f"{n[0:2]}/{n[2:4]}/{n}"


def is_yanked(index, name, version):
    data = fetch_url(f"{index}/{index_path(name)}", f"entrée d'index de « {name} »")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        raise Refused(f"index de « {name} » illisible (UTF-8 invalide)") from None
    for line in text.splitlines():
        try:
            entry = json.loads(line)
        except ValueError:
            continue
        if isinstance(entry, dict) and entry.get("name", "").lower() == name.lower() and entry.get("vers") == version:
            return bool(entry.get("yanked", False))
    raise Refused(f"« {name} {version} » absent de l'index de crates.io")


def yanked_policy(deny_main):
    doc = load(deny_main, "deny.toml de main")
    pol = doc.get("advisories", {}).get("yanked", "warn")
    if pol not in ("deny", "warn", "allow"):
        raise Refused(f"deny.toml de main : advisories.yanked inconnu ({pol!r})")
    return pol


def cached_crate(cache, base, name, version, sha):
    path = os.path.join(cache, f"{sha}.crate")
    if os.path.isfile(path) and not os.path.islink(path):
        with open(path, "rb") as f:
            data = f.read(MAX_CRATE + 1)
        if hashlib.sha256(data).hexdigest() == sha:
            return data
        os.unlink(path)
    data = download(base, name, version)
    got = hashlib.sha256(data).hexdigest()
    if got != sha:
        raise Refused(f"checksum mismatch pour « {name} {version} » : le verrou ne correspond pas à crates.io")
    fd, tmp = tempfile.mkstemp(dir=cache, prefix=".tmp-")
    with os.fdopen(fd, "wb") as f:
        f.write(data)
    os.replace(tmp, path)
    return data


def member_path(m, prefix, what):
    """Chemin relatif sûr d'un membre, sous {prefix}/ exactement ; tout le reste est refusé."""
    n = m.name
    parts = n.split("/")
    if (n.startswith("/") or "\\" in n or "\0" in n or any(p in ("", ".", "..") for p in parts[:-1])
            or parts[-1] in (".", "..") or posixpath.normpath(n) != n.rstrip("/")):
        raise Refused(f"{what} : chemin d'archive refusé ({n[:80]!r})")
    if parts[0] != prefix:
        raise Refused(f"{what} : entrée hors de {prefix}/ ({n[:80]!r})")
    if m.type in (tarfile.REGTYPE, tarfile.AREGTYPE) and m.isreg() and not m.issparse():
        return "/".join(p for p in parts[1:] if p), "file"
    if m.type == tarfile.DIRTYPE:
        return "/".join(p for p in parts[1:] if p), "dir"
    raise Refused(f"{what} : entrée de type refusé (lien, périphérique, fichier creux…) ({n[:80]!r})")


def unpack(data, name, version, sha, vendor):
    """Extrait dans un répertoire temporaire privé, puis renomme atomiquement vers vendor/<sha256>/."""
    what = f"crate « {name} {version} »"
    prefix = f"{name}-{version}"
    final = os.path.join(vendor, sha)
    if os.path.lexists(final):
        raise Refused(f"{what} : déjà présent dans le vendor")
    tmp = tempfile.mkdtemp(dir=vendor, prefix=".extraction-")
    root = os.path.join(tmp, "crate")
    os.mkdir(root, 0o700)
    files = {}
    try:
        count = total = 0
        with tempfile.TemporaryFile() as f:
            f.write(data)
            f.seek(0)
            with tarfile.open(fileobj=f, mode="r|gz") as tar:
                for m in tar:
                    count += 1
                    if count > MAX_MEMBERS:
                        raise Refused(f"{what} : plus de {MAX_MEMBERS} entrées")
                    rel, kind = member_path(m, prefix, what)
                    if not rel:
                        continue
                    dest = os.path.join(root, rel)
                    if kind == "dir":
                        os.makedirs(dest, 0o755, exist_ok=True)
                        continue
                    total += m.size
                    if total > MAX_UNPACKED:
                        raise Refused(f"{what} : plus de {MAX_UNPACKED // (1024 * 1024)} Mio une fois extrait")
                    os.makedirs(os.path.dirname(dest), 0o755, exist_ok=True)
                    src = tar.extractfile(m)
                    h = hashlib.sha256()
                    fd = os.open(dest, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o644)
                    with os.fdopen(fd, "wb") as out:
                        while chunk := src.read(1 << 20):
                            h.update(chunk)
                            out.write(chunk)
                    files[rel] = h.hexdigest()
        if "Cargo.toml" not in files:
            raise Refused(f"{what} sans Cargo.toml")
        files.pop(".cargo-checksum.json", None)
        with open(os.path.join(root, ".cargo-checksum.json"), "w") as out:
            json.dump({"files": files, "package": sha}, out, sort_keys=True)
        os.rename(root, final)
    except (tarfile.TarError, EOFError, zlib.error) as e:
        raise Refused(f"{what} : archive invalide ({type(e).__name__})") from None
    except FileExistsError:
        raise Refused(f"{what} : entrée en double dans l'archive") from None
    finally:
        rmtree_ro(tmp)
    make_readonly(final)
    return len(files)


def make_readonly(path):
    for d, dirs, files in os.walk(path):
        for f in files:
            os.chmod(os.path.join(d, f), 0o444)
    for d, dirs, files in os.walk(path, topdown=False):
        os.chmod(d, 0o555)


def rmtree_ro(path):
    if not os.path.lexists(path):
        return
    for d, dirs, files in os.walk(path):
        if not os.path.islink(d):
            os.chmod(d, stat.S_IRWXU)
    shutil.rmtree(path)


def cmd_fetch(root, cache, vendor, deny_main):
    base = os.environ.get("CI_CRATES_URL", DEFAULT_URL).rstrip("/")
    index = os.environ.get("CI_INDEX_URL", DEFAULT_INDEX).rstrip("/")
    for var, val, default in (("CI_CRATES_URL", base, DEFAULT_URL), ("CI_INDEX_URL", index, DEFAULT_INDEX)):
        if not (val == default or val.startswith("file://")):
            raise Refused(f"{var} : seule l'URL de crates.io (ou file:// pour les tests) est admise")
    policy = yanked_policy(deny_main)
    crates = crates_from_lock(root)
    if policy != "allow":
        for name, version, _ in crates:
            if is_yanked(index, name, version):
                if policy == "deny":
                    raise Refused(f"crate retiré (yanked) : « {name} {version} » (advisories.yanked = deny sur main)")
                print(f"avertissement : crate retiré (yanked) : « {name} {version} »")
    os.makedirs(cache, exist_ok=True)
    rmtree_ro(vendor)
    os.makedirs(vendor)
    nfiles = 0
    for name, version, sha in crates:
        nfiles += unpack(cached_crate(cache, base, name, version, sha), name, version, sha, vendor)
    print(f"{len(crates)} crates crates.io : archives vérifiées (sha256 du verrou), {nfiles} fichiers extraits "
          "et sommés dans .cargo-checksum.json")


def main(argv):
    if len(argv) == 3 and argv[1] == "check":
        cmd_check(argv[2])
    elif len(argv) == 6 and argv[1] == "fetch":
        cmd_fetch(argv[2], argv[3], argv[4], argv[5])
    else:
        print("usage : cargo_sources.py check <arbre> | fetch <arbre> <cache> <vendor> <deny.toml>", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv))
    except Refused as e:
        print(f"refusé : {e}", file=sys.stderr)
        sys.exit(1)
    except Network as e:
        print(f"error: {e}", file=sys.stderr)
        sys.exit(1)
    except OSError as e:
        print(f"refusé : lecture ou écriture impossible ({type(e).__name__})", file=sys.stderr)
        sys.exit(1)
