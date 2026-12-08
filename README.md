**English** · [Português](README.pt.md) · [Español](README.es.md) · [Français](README.fr.md)

# Estúdio GT

Opens the GT-1000 editor you already have, on Linux, Windows and Mac.

The official Windows editor is a web page inside a program. Estúdio GT reads that page from **your own
copy** of the editor and does the rest: the window, the connection to the unit, files, the tone shop and
IR conversion. Nothing of the original editor is included in this project.

> Independent project, not affiliated with Roland or BOSS. Names belong to their owners. Read the official
> editor's terms of use before using or sharing this.

## What you need

- The `.exe` of the official GT-1000 editor **for Windows** (tested with version 4.1.1), on Linux and Mac
  too. It is the installed program, not the installer.
- The unit connected by USB. On Windows, with the BOSS driver.

## Install

Download the file for your system from [Releases](../../releases). What changed in each version is in [NEWS.md](NEWS.md).

| System | File | What to do |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 or newer | `.deb` | `sudo apt install ./estudio-gt_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./estudio-gt-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./estudio-gt-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U estudio-gt-*.pkg.tar.zst` |
| Other Linux | `linux.tar.gz` | Extract and open `estudio-gt`. Needs GTK 3, WebKitGTK 4.1, ALSA and glibc 2.35. |
| Windows 10 or 11 | `windows.zip` | Extract and open `Estudio GT.exe`. Needs WebView2, usually already in Windows. |
| macOS 11 or newer | `mac.zip` | Extract and open `Estudio GT.app`. |

The Linux files are for 64-bit Intel and AMD computers.

The program isn't signed, so Windows and Mac warn you the first time. On Windows: *More info → Run anyway*.
On Mac: *System Settings → Privacy & Security → Open Anyway*.

The first time, the program looks for the installed editor. If it doesn't find it, it asks for the `.exe`.

## What has been tested

| | Linux | Windows | Mac |
|---|---|---|---|
| Opening, files and IR conversion, with an automatic test page | yes | yes | yes |
| Opened by a person with the official editor | yes | yes | not yet |
| Reading the patches of a GT-1000 | yes | not yet | not yet |
| Loading an IR into the GT-1000 | yes | not yet | not yet |
| Opening the tone shop | yes | not yet | not yet |
| Signing in to the shop, downloading and uploading tones | not yet | not yet | not yet |
| Writing a patch to the GT-1000 | not yet | not yet | not yet |

Nobody has tried it on a Mac with the official editor yet. If you do, please say how it went in
[Issues](../../issues).

Back up your unit before writing to it.

## IR conversion

The GT-1000 doesn't keep the IR: it keeps an imitation made of filters, resonances and echoes. When you
choose a `.wav`, there are three ways to make it:

- **Like the original**: the same result as the Windows program.
- **Closer**: searches for longer for the imitation most like the IR.
- **Experimental**: a little closer still, and slower. Of the seven filters the GT-1000 plays, the
  original always leaves three empty for your IRs. Most of the unit's own cabinets use them (747 of 913 in
  its firmware 4.02), and this way uses them too. The firmware loads both the same way; it
  hasn't been measured on a unit, so turn the volume down first, and load it into a slot you don't need.

RAW and MPT (minimum phase) versions of an IR give the same sound: every way removes the delay before
converting, as the original does, and the last two reuse the result when they recognise the same IR.

Details are in [MECHANICS.md](MECHANICS.md).

## Build from source

With [Rust](https://rustup.rs) installed: `cargo build --release`. The program is in `target/release`.
`python3 ci/smoke.py target/release/estudio-gt` opens it with a test page and checks the answers.
