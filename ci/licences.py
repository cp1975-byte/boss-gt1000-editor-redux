"""Writes the licences of the libraries inside the program to one file.

Usage: python licences.py <output.txt> [cargo options, such as --features compare]
"""
import json, pathlib, subprocess, sys

host = next(l[6:] for l in subprocess.check_output(["rustc", "-vV"], text=True).splitlines() if l.startswith("host: "))
found = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", host, *sys.argv[2:]]))
out = []
for p in sorted(found["packages"], key=lambda p: p["name"]):
    if p["source"] is None:
        continue
    out.append(f"{'=' * 70}\n{p['name']} {p['version']} · {p['license']}\n{p['repository'] or ''}\n")
    for f in sorted(pathlib.Path(p["manifest_path"]).parent.iterdir()):
        if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE")):
            out.append(f.read_text("utf-8", "replace"))
    # The fonts ir-compare draws with keep theirs next to the fonts.
    for f in sorted((pathlib.Path(p["manifest_path"]).parent / "fonts").glob("*.txt")):
        out.append(f"{f.name}\n{f.read_text('utf-8', 'replace')}")
pathlib.Path(sys.argv[1]).write_text("\n".join(out), "utf-8")
