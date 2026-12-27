**English** · [Português](README.pt.md) · [Español](README.es.md) · [Français](README.fr.md)

# Boss GT-1000 Editor Redux

Opens the GT-1000 editor you already have, on Linux, Windows and Mac.

The official Windows editor is a web page inside a program. Boss GT-1000 Editor Redux reads that page from **your own
copy** of the editor and does the rest: the window, the connection to the unit, files, the tone shop and
IR conversion. Nothing of the original editor is included in this project.

> Independent project, not affiliated with Roland or BOSS. Names belong to their owners. Read the official
> editor's terms of use before using or sharing this.

![The GT-1000 editor open, with the patch's effect chain and the amp settings](docs/images/editor.png)

## Contents

- [New in 0.7.0](#new-in-070)
- [New in 0.6.0](#new-in-060)
- [What you need](#what-you-need)
- [Install](#install)
- [What has been tested](#what-has-been-tested)
- [Block library](#block-library)
- [IR conversion](#ir-conversion)
  - [IR compare (a separate program)](#ir-compare-a-separate-program)
  - [Output compare (a separate program)](#output-compare-a-separate-program)
- [Build from source](#build-from-source)

## New in 0.7.0

- **IR compare and output compare are downloads now**: two programs of their own, in one file for each system. They
  used to need building from source. Both open files with a button.
- **Output compare** is new: what each AIRD OUTPUT SELECT does to the sound, up to eight curves over one another, for
  any amp type. See [Output compare](#output-compare-a-separate-program).
- **Corrected**: the output mode charts were up to 3.4 dB off, mostly above 2 kHz.

## New in 0.6.0

- **Up to 20 ms**, a new IR conversion, closer to the real IR than *Closer* with three real cabinets: the mean
  difference went from 0.87 to 0.77 dB, 0.96 to 0.83 dB and 0.79 to 0.69 dB.
  - The echoes reach 20 ms instead of 10.4 ms, so more of the cabinet and the room is kept.
  - It goes by what is heard: each pitch counts for as much as it matters in the sound.
  - It takes IRs of any length and sample rate.
- **All five conversions in one window** on Windows and Mac, each with a line that explains it.
- **Output modes, drawn as curves**: what each AIRD OUTPUT SELECT does to the sound. See
  [docs/output-modes.md](docs/output-modes.md).

These differences are worked out, not measured on a unit. Start with the volume low. Earlier versions are in the
[news](NEWS.md).

## What you need

- The official GT-1000 editor **for Windows** (tested with version 4.1.1), on Linux and Mac too. Any of these
  works: the `.zip` as it comes from the BOSS site, the installer inside it, or the `.exe` of the editor
  already installed. Nothing has to be installed, and Windows and Wine aren't needed.
- The unit connected by USB. On Windows, with the BOSS driver.

## Install

Download the file for your system from [Releases](../../releases). What changed in each version is in [NEWS.md](NEWS.md).

| System | File | What to do |
|---|---|---|
| Debian 12, Ubuntu 22.04, Mint 21 or newer | `.deb` | `sudo apt install ./boss-gt1000-editor-redux_*.deb` |
| Fedora | `.rpm` | `sudo dnf install ./boss-gt1000-editor-redux-*.rpm` |
| openSUSE Tumbleweed | `.rpm` | `sudo zypper install --allow-unsigned-rpm ./boss-gt1000-editor-redux-*.rpm` |
| Arch, Manjaro | `.pkg.tar.zst` | `sudo pacman -U boss-gt1000-editor-redux-*.pkg.tar.zst` |
| Other Linux | `linux.tar.gz` | Extract and open `boss-gt1000-editor-redux`. Needs GTK 3, WebKitGTK 4.1, ALSA and glibc 2.35. |
| Windows 10 or 11 | `windows.zip` | Extract and open `Boss GT-1000 Editor Redux.exe`. Needs WebView2, usually already in Windows. |
| macOS 11 or newer | `mac.zip` | Extract and open `Boss GT-1000 Editor Redux.app`. |

The Linux files are for 64-bit Intel and AMD computers.

**IR compare** and **output compare** are in a file of their own: `tools-windows.zip`, `tools-mac.zip` or
`tools-linux.tar.gz`. Extract it and open the one you want; the editor isn't needed.

The program isn't signed, so Windows and Mac warn you the first time. On Windows: *More info → Run anyway*.
On Mac: *System Settings → Privacy & Security → Open Anyway*.

The first time, the program looks for the installed editor, and then for BOSS's download in your Downloads
folder (`gt1000_bts_w….zip`, unpacked or not). If it finds neither, it asks for the file. It only reads the
editor's interface from it and keeps that in its own folder, so the file can be deleted afterwards.

## What has been tested

| | Linux | Windows | Mac |
|---|---|---|---|
| Opening, files and IR conversion, with an automatic test page | yes | yes | yes |
| Opened by a person with the official editor | yes | yes | not yet |
| Reading the patches of a GT-1000 | yes | yes | not yet |
| Loading an IR into the GT-1000 | yes | yes | not yet |
| Opening the tone shop | yes | not yet | not yet |
| Signing in to the shop, downloading and uploading tones | not yet | not yet | not yet |
| Writing a patch to the GT-1000 | not yet | not yet | not yet |
| Saving and loading blocks, with an automatic test page | yes | not yet | not yet |
| Loading a block into a GT-1000 | not yet | not yet | not yet |

Nobody has tried it on a Mac with the official editor yet. If you do, please say how it went in
[Issues](../../issues).

Back up your unit before writing to it.

## Block library

Each block's page (amp, delay, FX, reverb...) has a **LIBRARY** button beside STOMPBOX. It keeps the
settings of that one block as a file of its own, like the block library of Fractal units, to load later
into the same kind of block of any patch: an amp saved from AMP 1 loads into AMP 2, an FX from FX 1 into
FX 4.

- **Save**: type a name and press Save. A name already used asks before it is replaced.
- **Load**: choose a block and press Load (or double-click it). The editor and the unit change at once,
  as when you turn a knob; write the patch to keep it. The block stays on or off as it was.
- **Open folder**: the files are in *Documents/Boss GT-1000 Editor Redux Blocks*, one folder per kind of block. Files
  copied there from someone else show up in the list.

The list also has 163 **ready-made** blocks, after your own: 15 compressors, 23 choruses, 24 distortions, 3
noise suppressors, 8 equalizers, 10 delays, 18 master delays, 15 reverbs and 47 FX (phaser, flanger,
tremolo, vibe, rotary, detune, octave...). They only use effects the GT-1000 has. Choosing one says what
it's for; two delays follow the patch's tempo. A ready-made FX changes only its own effect in the block.

![The library of a chorus block, with ready-made blocks like real units](docs/images/library-chorus.png)

66 of them, under **LIKE REAL UNITS**, aim at well-known pedals and racks: the four buttons of the Dimension
chorus, the Rockman's chorus and echo, tape and drum echoes, classic overdrives and fuzzes, phasers,
flangers, detuners... MECHANICS.md says which unit each one has in mind and where its numbers come from.
Where the GT-1000 has its own model of the unit, the block uses it; the others get near with the general
effects, and won't sound the same. The tape and drum echoes need version 2.00 of the GT-1000 or later.

<img src="docs/images/library-compressor.png" alt="The library of a compressor block" width="480">

All of them are this project's own starting points. Many were guided by the settings in the Fractal blocks
Leon Todd shares, converted by estimate to the GT-1000's controls. Neither Leon Todd nor the makers of those
units have any part in this project. Nobody has listened to the blocks on a GT-1000 yet: start with the
volume low and adjust.

The GT-1000 must be connected. A block that uses a STOMPBOX in the patch isn't saved or loaded until
STOMPBOX is set to OFF, so the stompbox's own settings are never changed by it. The GT-1000's
STOMPBOX keeps ten settings per kind of effect inside the unit; the library keeps as many as you like, on
the computer.

Loading into a connected GT-1000 hasn't been tried on a unit yet.

## IR conversion

The GT-1000 doesn't keep the IR: it keeps an imitation made of filters, resonances and echoes. When you
choose a `.wav`, there are five ways to make it:

<img src="docs/images/ir-conversion.png" alt="The window with the five conversions, each with a line that explains it" width="480">

- **Like the original**: the same result as the Windows program.
- **Closer**: much closer than the original. It first searches as *Experimental* did (until 0.5.0), using
  the three filters the original always leaves empty in your IRs: most of the unit's own cabinets use them
  (747 of 913 in its firmware 4.02). Then each echo moves to the sample that fits best (the unit's own
  cabinets also put echoes on any sample) and the levels are tuned again, without letting a few deep notches
  pull the rest away; when that isn't closer, it sends the search's result. The firmware loads both kinds the
  same way, but it hasn't been measured on a unit: turn the volume down first, and load it into a slot you
  don't need.
- **Closer 0.4**: the *Closer* of the first versions (up to 0.4.0). It searches on from the original's
  settings, inside the same filters (the three empty ones stay empty), so it is quicker but less close. With
  four real IRs, 1.01 to 1.12 dB from the IR against 0.69 to 0.96 dB for *Closer* (mean, 60 Hz-10 kHz).
- **Keep the silence**: like *Closer* before its tuning, but a RAW IR keeps the silence at its start (up to 5 ms).
  Use it to mix two IRs from the same session on the unit. An IR without that silence (MPT) is converted
  as by that search. The same precautions apply.
- **Up to 20 ms**: starts from the same search as *Closer*, then chooses every echo again, on any sample up to 20 ms
  instead of 10.4 ms, going by what is heard of each pitch. With three real IRs, 0.69 to 0.83 dB from the IR against
  0.79 to 0.96 dB for *Closer*; the gain is largest for IRs with room sound or far microphones. At least 4 of the 32
  echoes always come after 10.4 ms. It takes about a third longer, and about three times as long for an IR with a lot
  of late sound. The unit's own cabinets stop at 11.5 ms, and **whether the unit plays later echoes hasn't been
  measured**: turn the volume down first, and load it into a slot you don't need.

The silence at the start of a RAW IR is there on purpose: it is the time the sound took to reach the
microphone (about 1 ms for every 34 cm), so that IRs from the same session mix like the real microphones.
The GT-1000 itself removes nothing: the conversion does. The first three ways remove it, as the original
does, so RAW and MPT versions of an IR give the same sound, and the last two of those reuse the result when
they recognise the same IR. On its own, an IR with that silence only sounds later, not different.

To keep it, *Keep the silence* starts the echoes later and leaves out the four resonances, which always
start at the beginning. With three real IRs it came about as close to them as *Closer* did in 0.4.0.

### IR compare (a separate program)

![IR compare: one IR next to what the GT-1000 would play with each conversion](docs/images/ir-compare.png)

`ir-compare` shows, for one `.wav`, what the GT-1000 would play with each of the five conversions next to
the IR itself, how far apart they are, and, given the firmware `.zip` from the BOSS site, how loud the result
is next to the unit's own 740 cabinets. It uses this program's conversion and reads the cabinets from your
firmware file each time; none of them is in the code. It isn't part of the editor: it comes in the
`tools` file of the [Releases](../../releases). From source:

    cargo run --release --features compare --bin ir-compare -- <ir.wav>

`--report <ir.wav>...` prints the same comparison as text, without a window.

### Output compare (a separate program)

![Output compare: four output modes over one another](docs/images/output-compare.png)

Shows what each AIRD OUTPUT SELECT does to the sound, up to eight at a time: choose the outputs on the left, the amp
type of the patch, and what to compare them with (RECORDING with SP TYPE OFF, which is flat, or any other output). It
comes in the same `tools` file.

It needs the GT-1000 firmware 4.02, `gt1000_sys_v402.zip` from the BOSS site, and works the curves out from it each
time. USER 1, USER 2, LINE/PHONES and BASS AMP NO TWEETER have no curve; pointing at one says why. Not measured on a
unit. The same curves, all at once: [docs/output-modes.md](docs/output-modes.md).

Details are in [MECHANICS.md](MECHANICS.md).

What each output mode (AIRD OUTPUT SELECT) does to the sound, as curves: [docs/output-modes.md](docs/output-modes.md).

## Build from source

With [Rust](https://rustup.rs) installed: `cargo build --release`. The program is in `target/release`.
`python3 ci/smoke.py target/release/boss-gt1000-editor-redux` opens it with a test page and checks the answers.
