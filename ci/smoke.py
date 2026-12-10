"""Starts the program with a made-up editor and checks what its test page could do.

Usage: python smoke.py <program>
"""
import io, json, os, pathlib, struct, subprocess, sys, tempfile, zipfile

HERE = pathlib.Path(__file__).resolve().parent


def editor(files):
    """A Windows program with nothing in it but an interface, where the real one keeps its own."""
    packed = io.BytesIO()
    with zipfile.ZipFile(packed, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in files.items():
            z.writestr("html/" + name, data)
    body, base, names = packed.getvalue(), 0x1000, []
    entry = lambda name, to: struct.pack("<IIHHHHII", 0, 0, 0, 0, int(name is not None), int(name is None), name or 1033, to)
    text = lambda s: struct.pack("<H", len(s)) + s.encode("utf-16le")
    kind, label = text("ZHTML"), text("BUNDLE")
    leaf, at_kind = 72, 88
    at_label = at_kind + len(kind)
    start = (at_label + len(label) + 15) // 16 * 16
    top = 1 << 31
    tree = entry(top | at_kind, top | 24) + entry(top | at_label, top | 48) + entry(None, leaf)
    tree += struct.pack("<IIII", base + start, len(body), 0, 0) + kind + label
    section = tree.ljust(start, b"\0") + body
    optional = struct.pack("<H", 0x10B).ljust(96, b"\0") + struct.pack("<IIIIII", 0, 0, 0, 0, base, len(section))
    optional = optional.ljust(224, b"\0")
    head = b"MZ".ljust(0x3C, b"\0") + struct.pack("<I", 0x40) + b"PE\0\0"
    head += struct.pack("<HHIIIHH", 0x14C, 1, 0, 0, 0, len(optional), 0x102) + optional
    head += struct.pack("<8sIIIIIIHHI", b".rsrc", len(section), base, len(section), 0x400, 0, 0, 0, 0, 0x40000040)
    return head.ljust(0x400, b"\0") + section


def main():
    program = str(pathlib.Path(sys.argv[1]).resolve())
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as temp:
        temp = pathlib.Path(temp)
        exe = temp / "editor.exe"
        exe.write_bytes(editor({"index.html": (HERE / "page.html").read_bytes(), "js/part two.js": b"window.partTwo = 2;"}))
        env = dict(os.environ, GT1000_REDUX_HOME=str(temp), XDG_DATA_HOME=str(temp / "data"), XDG_CONFIG_HOME=str(temp / "config"), XDG_RUNTIME_DIR=str(temp))
        try:
            ended = subprocess.run([program, "--program", str(exe)], env=env, timeout=120).returncode
        except subprocess.TimeoutExpired:
            ended = "didn't finish"
        kept = {p.stem: p.read_text("utf-8") for p in temp.rglob("library/*.txt")}
        report = json.loads(kept.get("report") or "{}")
        print("events:", kept.get("heard", "").replace("\f", " | "))
        for name, good in report.items():
            print("ok  " if good else "BAD ", name)
        place = [p for p in temp.rglob("window.json")]
        print("exit:", ended, "· window place saved:", bool(place))
        if not (report and all(report.values()) and ended == 0 and place):
            sys.exit("The test failed.")


main()
