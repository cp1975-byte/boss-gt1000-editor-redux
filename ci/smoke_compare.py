"""Opens ir-compare with a made-up IR and checks its numbers and its picture.

Usage: python smoke_compare.py <program>
"""
import math, pathlib, struct, subprocess, sys, tempfile, wave, zlib


def make_ir(path):
    """20 ms that ring and fade, as a cabinet's would."""
    n = [math.exp(-i / 90) * math.cos(i / 7) + 0.4 * math.exp(-i / 300) * math.cos(i / 60) for i in range(960)]
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1), w.setsampwidth(2), w.setframerate(48000)
        w.writeframes(b"".join(struct.pack("<h", int(20000 * v)) for v in n))


def colours(png):
    """The picture's size and how many pixels it has of each colour (as compare/main.rs writes it)."""
    data, at, body, size = png.read_bytes(), 8, b"", None
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at : at + 8])
        part = data[at + 8 : at + 8 + length]
        size = struct.unpack(">II", part[:8]) if kind == b"IHDR" else size
        body += part if kind == b"IDAT" else b""
        at += 12 + length
    raw, (w, h), count = zlib.decompress(body), size, {}
    for y in range(h):
        row = raw[y * (w * 4 + 1) + 1 : (y + 1) * (w * 4 + 1)]
        for x in range(0, len(row), 4):
            count[row[x : x + 3]] = count.get(row[x : x + 3], 0) + 1
    return size, count


def main():
    program = str(pathlib.Path(sys.argv[1]).resolve())
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as temp:
        ir, png = pathlib.Path(temp) / "made up.wav", pathlib.Path(temp) / "window.png"
        make_ir(ir)
        text = subprocess.run([program, "--report", str(ir)], stdout=subprocess.PIPE, timeout=600, check=True).stdout.decode("utf-8")
        print(text)
        rows = [line.split(" | ") for line in text.splitlines()[1:]]
        if [r[1] for r in rows] != ["Like the original", "Closer 0.4", "Closer", "Keep the silence"] or not all(len(r) == 5 and float(r[2]) < 20 for r in rows):
            sys.exit("The report isn't right.")
        # The conversions are remembered by now, so the window is quick.
        subprocess.run([program, str(ir), "--screenshot", str(png)], timeout=300, check=True)
        if not png.exists():
            sys.exit("The window didn't open.")
        size, count = colours(png)
        # The IR's own curve and the first three conversions', in the colours of compare/main.rs.
        curves = {name: count.get(bytes(c), 0) for name, c in {"IR": (70, 200, 230), "original": (120, 220, 110), "Closer": (240, 200, 80), "Closer 0.4": (220, 110, 240)}.items()}
        print("window:", size, "pixels of each curve:", curves)
        if min(curves.values()) < 50:
            sys.exit("A curve is missing in the window.")


main()
