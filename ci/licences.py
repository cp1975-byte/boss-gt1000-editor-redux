"""Writes the licences of the libraries inside the program to one file.

Usage: python licences.py <output.txt> [more options for cargo metadata]
"""
import json, pathlib, subprocess, sys

host = next(l[6:] for l in subprocess.check_output(["rustc", "-vV"], text=True).splitlines() if l.startswith("host: "))
found = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", host, *sys.argv[2:]]))
out = []
for p in sorted(found["packages"], key=lambda p: p["name"]):
    if p["source"] is None:
        continue
    out.append(f"{'=' * 70}\n{p['name']} {p['version']} · {p['license']}\n{p['repository'] or ''}\n")
    here = pathlib.Path(p["manifest_path"]).parent
    # The fonts of the comparison programs keep their licences beside them.
    for f in sorted(here.iterdir()) + sorted(here.glob("fonts/*.txt")):
        if f.is_file() and (f.parent.name == "fonts" or f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE"))):
            out.append(f.read_text("utf-8", "replace"))
pathlib.Path(sys.argv[1]).write_text("\n".join(out), "utf-8")
