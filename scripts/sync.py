"""Sync Hugeicons and prepare the Rust catalog. Requires Python 3.11+."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
import tarfile
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
DEST = ASSETS / "hugeicons"
LOCK = ROOT / "upstream.json"
REPO = "https://github.com/hugeicons/hugeicons"
DIGITS = "Zero One Two Three Four Five Six Seven Eight Nine".split()
WORDS = {"1st": "First", "2nd": "Second", "3rd": "Third", "24": "TwentyFour"}


def download(rev):
    if not re.fullmatch("[0-9a-f]{40}", rev):
        raise ValueError("Expected a full commit SHA")
    url = f"https://codeload.github.com/hugeicons/hugeicons/tar.gz/{rev}"
    return subprocess.check_output(["curl", "-fsSL", "--retry", "3", url])


def read_archive(data, rev):
    files = {}
    license_data = None
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
        for item in tar:
            if not item.isfile():
                continue
            rel = item.name.removeprefix(f"hugeicons-{rev}/")
            if rel == "LICENSE.md":
                license_data = tar.extractfile(item).read()
            if not rel.startswith("icons/") or not rel.endswith(".svg"):
                continue
            name = rel[6:]
            if not re.fullmatch(r"[a-zA-Z0-9_+.' -]+\.svg", name) or name in files:
                raise ValueError(f"Unsupported or duplicate name {name}")
            raw = tar.extractfile(item).read()
            if ET.fromstring(raw).tag != "{http://www.w3.org/2000/svg}svg":
                raise ValueError(f"Invalid SVG {name}")
            files[name] = raw
    if not files or not license_data or not license_data.startswith(b"MIT License"):
        raise ValueError("Review the upstream directory layout and license")
    return files, license_data


def rust_name(filename):
    stem = filename.removesuffix(".svg")
    head, sep, tail = stem.partition("-")
    if sep and head in WORDS:
        prefix, stem = WORDS[head], tail
    else:
        digits = re.match(r"[0-9]*", stem)[0]
        prefix = "".join(DIGITS[int(c)] for c in digits)
        stem = stem[len(digits):]
    return prefix + "".join(p.capitalize() for p in re.findall(
        r"[A-Za-z0-9]+", stem.replace("+", "-plus-")))


def mappings(path):
    if not path.exists():
        return
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        key, value = map(str.strip, line.split("=", 1))
        yield key, value


def validate(name):
    if (not re.fullmatch("[A-Z][A-Za-z0-9]*", name)
            or name.endswith("Icon") or name in {"Self", "ALL"}):
        raise ValueError(f"Invalid Rust name {name}")


def catalog(files):
    overrides = {}
    for name, file in mappings(ASSETS / "names.txt"):
        if file in overrides or file not in files:
            raise ValueError(f"Duplicate or missing override target: {file}")
        overrides[file] = name

    # One entry per filename, even when two SVGs have identical bytes.
    bases = {file: rust_name(file) for file in files}

    # Only a terminal "-01" may take the unnumbered name. Look at the
    # entire archive first so tar entry order cannot change the result.
    natural = set(bases.values()) | set(overrides.values())
    for file in files:
        if not file.endswith("-01.svg") or file in overrides:
            continue
        plain = file.removesuffix("-01.svg") + ".svg"
        short = rust_name(plain)
        if (plain not in files and short not in natural and short
                and short not in {"Self", "ALL"} and not short.endswith("Icon")):
            bases[file] = short

    # Explicit names take priority. Reserve all natural names before adding
    # suffixes so a generated FooAlt2 cannot steal another icon's own name.
    assigned = {}
    names = set()
    for file, name in overrides.items():
        validate(name)
        if name in names:
            raise ValueError(f"Duplicate manual name {name} in assets/names.txt")
        assigned[file] = name
        names.add(name)

    reserved = names | set(bases.values())
    # Prefer 3d-rotate over 3-d-rotate for the plain ThreeDRotate variant.
    def priority(file):
        return (file[0].isdigit(), bool(re.match(r"^\d+-[a-z]-", file)), file)

    suffixed = 0
    for file in sorted(bases, key=priority):
        if file in assigned:
            continue
        base = bases[file]
        name = base
        if name in names:
            n = 2
            while f"{base}Alt{n}" in reserved:
                n += 1
            name = f"{base}Alt{n}"
            suffixed += 1
        validate(name)
        names.add(name)
        reserved.add(name)
        assigned[file] = name
    rows = [f"{assigned[file]}=hugeicons/{file}\n" for file in sorted(bases)]

    aliases = {}
    for alias, target in mappings(ASSETS / "aliases.txt"):
        validate(alias)
        if alias in names or alias in aliases or target not in names:
            raise ValueError(f"Invalid alias {alias}={target}")
        aliases[alias] = target
    print(f"{len(rows)} icons, {suffixed} suffixed names, {len(aliases)} aliases")
    return ("".join(rows).encode(),
            "".join(f"{a}={t}\n" for a, t in sorted(aliases.items())).encode())


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    cli = argparse.ArgumentParser()
    mode = cli.add_mutually_exclusive_group()
    mode.add_argument("--locked", action="store_true")
    mode.add_argument("--rev", help="Full Git SHA instead of main")
    cli.add_argument("--check", action="store_true", help="Compare without writing")
    args = cli.parse_args()
    if ASSETS.is_symlink() or DEST.is_symlink() or any(p.is_symlink() for p in DEST.glob("*.svg")):
        raise ValueError("Refusing to update a symlinked icon directory or SVG")
    old = json.loads(LOCK.read_text()) if LOCK.exists() else {}
    if args.locked:
        rev = old["rev"]
    elif args.rev:
        rev = args.rev
    else:
        rev = json.loads(subprocess.check_output([
            "curl", "-fsSL", "--retry", "3",
            "https://api.github.com/repos/hugeicons/hugeicons/commits/main",
        ]))["sha"]
    files, license_data = read_archive(download(rev), rev)
    hashes = {k: sha(v) for k, v in sorted(files.items())}
    record = dict(repository=REPO, directory="icons", rev=rev, icons=hashes)
    if args.locked and record != old:
        raise ValueError("Locked SVG hashes do not match the archive")
    index, aliases = catalog(files)
    existing = {p.name: p.read_bytes() for p in DEST.glob("*.svg")}
    new = files.keys() - existing.keys()
    removed = existing.keys() - files.keys()
    changed = {k for k in files.keys() & existing.keys() if files[k] != existing[k]}
    print(f"{rev}  {len(files)} SVGs")
    for label, keys in [("added", new), ("removed", removed), ("changed", changed)]:
        print(label, len(keys), " ".join(sorted(keys)) if existing else "")
    writes = {DEST / k: files[k] for k in new | changed}
    for path, data in [
        (LOCK, (json.dumps(record, indent=2) + "\n").encode()),
        (ROOT / "LICENSE-Hugeicons.md", license_data),
        (ASSETS / "index.txt", index),
        (ASSETS / "index-aliases.txt", aliases),
    ]:
        if path.is_symlink():
            raise ValueError(f"Refusing to overwrite symlink {path}")
        if not path.exists() or path.read_bytes() != data:
            print("update", path.relative_to(ROOT))
            writes[path] = data
    if args.check:
        raise SystemExit(int(bool(writes or removed)))
    for name in sorted(removed | changed):
        if sha(existing[name]) != old.get("icons", {}).get(name):
            raise ValueError(f"Review local SVG before syncing: {name}")
    DEST.mkdir(parents=True, exist_ok=True)
    for path, data in writes.items():
        path.write_bytes(data)
    for name in removed:
        (DEST / name).unlink()


if __name__ == "__main__":
    main()
