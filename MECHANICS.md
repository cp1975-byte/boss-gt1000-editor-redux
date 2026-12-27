# Mechanics

Read from version 4.1.1 of the Windows program (32-bit). Addresses are functions in that program.
"Own choice" marks what this host decides for itself because Windows did it, or because the
original has no such thing. Values are repeated in `mechanics.json`.

## How the program is built

The Windows program is a shell. Its interface is a web page kept as a zip in the resource
`ZHTML`/`BUNDLE`, under `html/`. The page does all the editing work and calls the shell for the
window, MIDI, files, storage, the tone shop and IR conversion. This host reads that page from the
person's own copy at run time and answers the same calls; none of it is kept in this project.

The copy can be the installed program, BOSS's installer (Inno Setup; the program is the `.exe` at the top of
the install folder, read with the `inno` library) or the `.zip` BOSS's site gives, with the installer in it
(own choice). Looked for in that order: the installed program, then the newest download in the Downloads
folder.

On Linux the page runs in WebKitGTK with ALSA for MIDI. On Windows and macOS it runs in the system's web
view with WinMM or Core MIDI (own choice). There the page is served from a private address, and a call is
a request to that address that carries a key made at each start.

## Window

| Rule | Value | Source |
|---|---|---|
| Smallest size | 1350 x 680, less on a smaller screen | 0x448ba0 |
| Remembered | x, y, width, height, maximized | 0x448f00, 0x448ba0 |
| Closing | the page gets `exit` and decides when to leave | 0x448f00 |
| Computer wakes up | the page gets `wakeup` | 0x448f00 |
| Page doesn't answer `exit` | leave after 3 s | own choice |
| Waking up, on Windows and macOS | a 2 s wait that took over 12 s | own choice |

## MIDI

- Each connection is described with four text fields (0x432f80).
- Devices are looked for every 700 ms, and used 500 ms after they appear (own choice; Windows
  announces devices itself).

## Tone shop

| Rule | Value | Source |
|---|---|---|
| Added to the browser's name | ` roland.quattro(Win)` | 0x408480 |
| Shop page to editor | the text goes to `onSendMsgToBTS` | 0x409280 |
| Editor to shop page | `window.onSendMsgToBTX(text)` | 0x416950 |
| Page loaded | 0 | 0x4094d0 |
| Timed out | 0x101 | 0x4094d0 |
| No connection | 0x102 | 0x4094d0 |
| Any other failure | 0x100 | 0x4094d0 |

On Windows and macOS a failure to load is found by connecting to the shop's site separately, for at most
10 s per address (own choice). Only a timeout or no connection is told apart there.

The original also adds an `Origin` header to the shop's requests (0x409420). This host doesn't.

## Block library (own choice)

The original has no block library; this host adds one to the page (`src/blocks.js`). It is like the
block library of Fractal units: the settings of one block, kept as a file of its own and loaded into the
same kind of block of any patch. The unit itself has STOMPBOX, ten settings per kind of effect kept
inside it (BOSS TONE STUDIO for GT-1000 owner's manual, eng05, "STOMPBOX DATA BACKUP"); the library
doesn't use or change it.

Where each block's settings are, in the patch being edited (the temporary patch at 10 00 00 00, 10 01 00
00 and 10 02 00 00; GT-1000 MIDI Implementation eng12, and the editor's own address map, read from the
page at run time):

| Block | Kind (folder) | Parts |
|---|---|---|
| CMP | Compressor | 10 00 12 00 |
| DS 1, DS 2 | Distortion | 10 00 13 00, 10 00 14 00 |
| AMP 1, AMP 2 | Preamp | 10 00 15 00, 10 00 16 00 |
| NS 1, NS 2 | Noise suppressor | 10 00 17 00, 10 00 18 00 |
| EQ 1 to 4 | Equalizer | 10 00 19 00 to 10 00 1C 00 |
| DLY 1 to 4 | Delay | 10 00 1D 00 to 10 00 20 00 |
| M DLY | Master delay | 10 00 21 00 and 10 01 0B 00 |
| CHO | Chorus | 10 00 22 00 |
| FX 1 to 3 | FX | its common part and 26 sounds (10 00 23 00, 10 00 3E 00, 10 00 59 00 onwards), chorus bass and flanger bass in patch2, distortion and mastering FX in patch3: 31 parts |
| FX 4 | FX | the same 31 parts, all in patch3 (10 02 01 00 onwards) |
| REV | Reverb | 10 00 74 00 |
| PDL | Pedal FX | 10 00 75 00 |

An FX block keeps all its sounds, not only the one chosen, so a block loads with the sound it was saved
with and the others as they were then.

- **Saving** reads the block from the editor's own copy of the patch, which is what the unit sent when the
  patch was read, with the person's changes since.
- **Loading** puts each part into the editor's copy (which redraws the page the same way as when the unit
  sends it) and sends it to the unit as one DT1 message per part, split where the editor splits it. The
  first value of each block is its ON/OFF switch, and it is kept as it was.
- A part is only loaded when this editor has it at the same size; others are left and counted.
- Every value is checked to be below 80 (hex), as every value sent to the unit must be, when saving, when
  listing and when loading.
- Nothing is saved or loaded while the unit isn't connected, or while the block uses a STOMPBOX in this
  patch, so a stompbox's own settings never change by it.

Files are JSON with the extension `.gtblock`, in *Documents/Boss GT-1000 Editor Redux Blocks/<kind>/<name>.gtblock*
(*Documents/Estudio GT Blocks* up to 0.3.0, moved on the first start after the rename; the `format` mark keeps the old name):
`format` ("estudio-gt block"), `version` (1), `kind`, `name`, `saved`, `from` (the block it was saved
from) and `parts` (each part's values as hexadecimal text). The list shows the files of that kind; a
name of at most 60 characters, without the characters no system allows in a file name. Files bigger than
256 KiB, of another kind or damaged are left out of the list.

When an FX is loaded, the STOMPBOX that counts is the one of the type being loaded; its other sounds that
use a STOMPBOX in this patch are left as they are.

### Ready-made blocks (own choice)

163 blocks come with the program (`src/ready_blocks.js`) and are listed after the person's own. No file is
written for them and they can't be deleted; saving one makes it the person's own. Every setting is an
estimate of this project: not measured and not yet heard on a unit. Each one gives only what differs from the editor's default for that block; names, places, sizes and ranges come
from the editor's address map at run time, and a value outside its range is refused. An FX sends two parts,
its sound and the block's type; the block's other sounds stay.

- Kinds: compressor 15, chorus 23, distortion 24, noise suppressor 3, equalizer 8, delay 10, master delay 18,
  reverb 15, FX 47 (17 of the FX types). None for the preamp and the pedal. 66 of them are like real units (below).
- Only effects the GT-1000 has (GT-1000 Parameter Guide, eng13). Order of the types: GT-1000 MIDI
  Implementation eng12. It's not the order of the editor's menus, and every type was checked on its page.
- Master delay: types 0 to 9, and 12 to 14 (SPACE ECHO, TAPE ECHO PX, BIN DRUM ECHO, ver. 2.00 and later) for
  the units they model; times in milliseconds, because the numbers of the notes changed between versions.
  DELAY 1 to 4 can follow the tempo. STEREO1 and ANALOG ST aren't used: they put the direct sound only on the
  left and the effect only on the right.
- Guide for compressors, choruses, delays, reverbs, phasers, flangers, vibes, tremolo, detune and three of the
  equalizers: the settings inside the blocks Leon Todd shares for Fractal units, read from the person's copy
  with the parameter names of the public project axefx-sysex-maps. None of those files is in the program.
  Seen there: slapback 120 to 150 ms, lead delays 300 to 440 ms with 30 to 40 % feedback and the top cut at
  3 to 4 kHz, the other side of a dual delay at 75 % of the time, detune 9 cents each way, everyday
  compressors at 4:1, plate 1.5 and 3.5 s, room 1.25 s, solo hall 3.9 s with slow movement.
- Conversion (own estimate): times, feedback and filters start from the same numbers, at the nearest step the
  GT-1000 has; a mix of m % starts from EFFECT LEVEL 100·m/(100 - m) with the direct sound at 100. Several
  were then moved by judgement, so no block is an exact conversion. Rates, depths, SUSTAIN and
  ATTACK have no known conversion and were set by judgement. Reverb stops at 10 s, where one there lasts 20 s.
- Distortion, noise suppressor and the remaining blocks: own choice, not from those files.
- Other ranges used as a guide: slapback 60 to 250 ms with little feedback, doubling under 50 ms (Wikipedia,
  "Delay (audio effect)"); blues 250 to 350 ms, rock solo 300 to 500 ms with two or three repeats, long
  ambient 500 to 700 ms with many (BOSS, "Using delay for specific genres"); chorus for clean sounds with
  rate and depth up to the middle, phaser with 4 stages slow or more stages fast, tremolo deep and square
  or light and round (BOSS, "Five creative ways to use a chorus / phaser / tremolo pedal").

### Like real units (own choice)

What each block has in mind. "Own model" means the Parameter Guide says the GT-1000 type models that unit, and
only the knobs are this project's. The rest are general effects set as near as they go. The names are
trademarks of their owners, used only to say what is meant.

| Block | Unit in mind | Basis |
|---|---|---|
| Dimension, button 1 to 4 | Roland SDD-320, BOSS DC-2 | 0.316, 0.316, 0.656 and 0.895 Hz; ±1.4, 2.3, 1.4, 1.4 ms around 4.7 ms; triangle, opposite on each side (circuit study in danielhuebert/dimensions, its delays ±25 %). Leon Todd's blocks: 0.27, 0.27, 0.62, 0.75 Hz |
| First chorus pedal, 1976; CE-1 chorus, vibrato | BOSS CE-1 | 0.417 to 3.08 Hz, 1.28 to 4.27 ms (service notes, quoted by dataforte-audio/coral-ensemble); the FX ones use the own model |
| Blue compact pedal, 1979 | BOSS CE-2 | 0.3 to 3.5 Hz, 3.7 to 6.2 ms around 4.65 ms, wet cut near 6.6 kHz (same source) |
| Eighties synth, chorus I, II, I and II | Roland Juno-60 | 0.513, 0.863, 9.75 Hz; 1.66 to 5.35 ms, and 3.3 to 3.7 ms (measured, pendragon-andyh/Juno60) |
| Three-voice rack | Dytronics Tri-Stereo Chorus | Leon Todd; two voices plus the direct sound here |
| Rockman chorus; slow | Rockman X100; Rockman stereo chorus | Leon Todd: 0.62 Hz, 16 ms, cut near 6.8 kHz; 0.25 Hz, 20 ms, cut near 8 kHz. Depths by judgement |
| Danish stereo chorus | TC Electronic SCF | Leon Todd: 0.39 Hz, 3.7 ms |
| Nineties watery pedal | Electro-Harmonix Small Clone | about 10 ms (nickdc8/small-clone-circuit-chorus, an approximation); the rest by judgement |
| Red compressor; Little orange; Blue compact | MXR Dyna Comp; Dan Armstrong Orange Squeezer; BOSS CS-3 | own models; Leon Todd for the first two |
| Studio limiter; Studio leveller; Rockman squeeze | 1176; LA-2A; Rockman | Leon Todd: 4:1 and 0.2 ms; slower; 2:1 and 1 s |
| Green overdrive; Golden overdrive | Ibanez TS-808; Klon Centaur | own models; as a boost, Leon Todd: drive 0 to 10 %, much level |
| Yellow compact; Blue blues | BOSS OD-1; BOSS BD-2 | own models |
| Black distortion; Yellow distortion; Amp in a black box | ProCo RAT; MXR Distortion +; Marshall Guv'nor | own models; Leon Todd for the low-gain one and the yellow one |
| Swedish chainsaw; Metal pedal | BOSS HM-2; BOSS MT-2 | own models; all at maximum (Wikipedia, "Boss HM-2") |
| Round fuzz; Big fuzz | Fuzz Face; Electro-Harmonix Big Muff | own models; Leon Todd: 83 %; 70 % with the tone at 30 % |
| Analog compact, 1981; First digital compact, 1984 | BOSS DM-2; BOSS DD-2 | 20 to 300 ms (BOSS, DM-2W page); Leon Todd |
| Rockman echo | Rockman | Leon Todd: 200 ms, 30 %, cut near 4.3 kHz |
| Three-head tape echo | Roland RE-201 | own model; heads at one, two and three times the first (Parameter Guide) |
| Cartridge tape echo, 1970 | Maestro Echoplex EP-3 | own model; Leon Todd: 450 ms, 38 %, mix 20 % |
| Drum echo, 1960s | Binson Echorec 2 | own model; the guide doesn't say which head TIME belongs to, the first is assumed |
| Analog delay with chorus, 1978 | Electro-Harmonix Deluxe Memory Man | Leon Todd |
| Digital rack, 1983; Two digital racks | Roland SDE-3000 | Leon Todd: 300 ms, 35 %; 400 and 800 ms, 20 %. The SDE-3000 type isn't used: it's outside the range this editor gives |
| Digital rack that ducks, 1985 | TC Electronic 2290 | Leon Todd: 440 ms, 50 %; the ducking by judgement |
| Steel plate; First digital hall; Eighties rack plate | EMT 140; Lexicon 224; Lexicon PCM | Leon Todd: 1.5, 3.4 and 2.5 s |
| Compact reverb, modulated | BOSS RV-5 | Leon Todd: 5.4 s, mix 35 % |
| Orange phaser; Large orange; Silver phaser | MXR Phase 90; MXR Phase 100; Electro-Harmonix Small Stone | Leon Todd. Stages as near as the unit has |
| Purple compact flanger; Electric flanger; Large grey flanger; Wide studio flanger | BOSS BF-2; Electro-Harmonix Electric Mistress; MXR 117; A/DA | Leon Todd: 0.5, 0.77 and 0.32, 0.45, 0.16 Hz |
| Sixties vibe; Compact vibrato | Uni-Vibe; BOSS VB-2 | Leon Todd: depth 83 %; 4.3 Hz |
| Studio harmonizer; Eighties rack, detuned | Eventide H3000; Yamaha SPX90 | Leon Todd: +9 and -9 cents; +10 and -8 cents |
| Brown compact octave; Envelope filter, 1972 | BOSS OC-2; Mu-Tron III | Leon Todd |

Scales (own estimates): RATE = 50·log10(Hz / 0.1), as if 0 to 100 were 0.1 to 10 Hz; chorus DEPTH = 20 for each
ms either way; chorus PRE-DELAY = the middle of the delay. Nothing was measured on a unit.

## IR conversion

The result is settings for a fixed set of parts: a high-pass, two equal shelves, a peak, four
resonances and 32 echoes. The recording itself isn't sent.

Gains are 2^(dB/6). Frequencies are warped with tan(pi f / 96000). Q is in hundredths.

1. **Reading** (0x43b160, 0x43bc60, 0x44b110). PCM of 8, 16, 24 or 32 bits or 32-bit float, one or
   two channels. A file shorter than it says is refused. Only the left channel is used, at most
   rate x 16384 / 96000 + 0.5 samples.
2. **Removing delay and changing rate** (0x450c50, 0x44b310). When the rate isn't 96000 Hz the sound
   is made minimum phase, then resampled with a plain sinc. The gain rate/96000 applies only when the
   result isn't shorter than the source.
3. **Target** (0x44fe40). Transform size is the power of two at or above 35 x length. DC is zero;
   below 30 Hz the level falls as (f/30)^2. Made minimum phase, with -110 for the logarithm of
   silence. Level is set so the mean of 200-300 Hz is 1. The sound is *bright* when anything from
   1000 Hz up exceeds 2^(4/6) = 1.587.
4. **Search** (0x449af0, 0x44b300). Error is the sum of squared differences (0x44bad0), starting from
   1000. A later equal result replaces an earlier one. In order:

   | Part | Frequency (Hz) | Q | Gain (dB) |
   |---|---|---|---|
   | High-pass, first pass | 20-300 step 10 | 50-500 step 15 | |
   | Bright: shelf | 1000-10000 step 100 | 50-400 step 10 | -90 to 0 step 3 |
   | Bright: peak | 200-2000 step 50 | 20-400 step 10 | -18 to 0 step 1 |
   | Not bright, together: shelf | 2000-10000 step 500 | 50-400 step 150 | -90 |
   | Not bright, together: peak | 200-2000 step 200 | 50-400 step 150 | -18 to -3 step 3 |
   | Not bright: shelf | 1000-10000 step 100 | 50-400 step 10 | -90 to -3 step 3 |
   | Not bright: peak | 200-2000 step 50 | 20-400 step 10 | -24 to 0 step 1 |
   | High-pass, second pass | 20-300 step 1 | 50-500 step 10 | |

   Filter forms: high-pass 0x44e7d0 and 0x44e5b0; shelf 0x44ea10 and 0x44f490, as two equal
   sections that each take the square root of the gain; peak 0x44f200.
5. **Resonances** (0x44bfd0, 0x44c410). Four, one after another, each normal or inverted: 50-400 Hz
   step 1, decay 5-230 ms step 15, level -42 to 3 dB step 5, then 4 dB either side step 1.
   Decay per sample is ln(1024^(-2 / (ms/1000 x 96000))).
6. **Echoes** (0x44c6a0). The filters are undone on the target and the resonances subtracted. What is
   left in the first 999 samples is smoothed with sinc(pi (j-i) / 7) at every 7th sample, and the 32
   strongest are kept.
7. **Result** (0x43b410). 119 little-endian 32-bit floats: 15 neutral, 20 filter, 20 resonance, 32 echo
   levels, 32 echo positions (sample / 16384).
8. **Progress** (0x44b270) follows a table of stages at 0x49c28c.

### Checked against the original

The original's own conversion routine was run on 15 made-up sounds. 14 gave the same numbers, at most
about 1e-7 apart. A 10-sample sound gave 8 different values, up to about 9 % apart; the cause isn't
known.

One real cabinet recording (96 kHz, 24-bit, mono, 500 ms) was compared too: 118 of the 119 numbers are
the same and the other is about 7e-8 apart.

### The closer search (own choice)

This is the search both closer ways start with (up to 0.4.0 it was the whole *Closer* way; from 0.5.0
*Closer* goes on from *Experimental*, see "The closer conversion, tuned" below; from 0.5.1 the button
*Closer 0.4* takes *Experimental*'s place and does what *Closer* did up to 0.4.0: this search alone, once,
inside the original's filters). The original has nothing like this. After a .wav is chosen the person picks this or the original's
way. It starts from the original's result and looks for better settings of the same parts, so what
is sent keeps the original's form: settings inside the ranges above, resonance levels up to 7 dB,
32 echoes at multiples of 7 below 999. The unit's response to these numbers hasn't been measured.

- What comes before the sound (under a thousandth of its peak, -60 dB) is skipped first. The original keeps
  it, so a recording that starts late loses as much at the end of the 16384 samples used.
- 500 pitches from 40 Hz to 20 kHz, evenly spread by ear, are compared. Errors count in proportion to
  the recording's level at each pitch; pitches more than 15 dB under the loudest count less.
- For each choice of filter and resonance settings, the echoes are added one at a time, each time the
  one that helps most, and all levels are worked out together. No echo is above 1.3, about the most
  the original gave cabinet-like sounds.
- Settings are moved one at a time in shrinking steps, then at random (300 rounds of 256, always the
  same for the same sound), then one at a time again.
- If nothing is better by this measure, the original's result is kept.

Computed for the real recording, 80 Hz to 5 kHz in twelfths of an octave: 0.87 dB from the recording
the original's way, 0.41 dB this way. It takes a few seconds more.

By thirds of an octave, the original's way is 0.5 to 1.0 dB too loud from 450 to 890 Hz and 8 dB too loud
from 7.1 to 9 kHz; this way is within 0.4 dB and 2.3 dB too loud there. This way is worse from 4.5 to
5.7 kHz (1.4 dB too quiet, against 0.2) and above 9 kHz (6 to 15 dB too quiet), where the recording is faint.

### The experimental conversion (own choice)

The original always sends its first three filters empty. This way puts a peak in each: 80 Hz to 12 kHz,
width 30 to 1200, gain -6 to 6 dB. Everything else keeps the closer way's limits. The unit's own cabinets use
those three filters, and its firmware loads a person's IR the same way (see below). **It hasn't been measured
on a unit.**

- Together the three peaks change none of the compared pitches by more than 6 dB, so a unit that skips them
  plays nothing much louder than meant.
- It runs the closer search, then four more with the peaks: one going on from the closer result, three from
  the original's. The best is kept, so by this measure it is never further off than the closer way.

Computed for the same recording: 0.40 dB from it, against 0.41 dB the closer way. It took about 19 seconds
on the computer it was written on.

Letting the three peaks go from -18 to 8 dB, which the unit's own cabinets do, was tried with 12 searches each
on three recordings (two cabinets): no clear gain (0.34 to 0.58 dB, against 0.39 to 0.63), so the limit stayed.

### The closer conversion, tuned (own choice, from 0.5.0)

*Closer* takes the 119 numbers *Experimental* sends (found again, or remembered) and changes two things in
`src/ir/tune.rs`; the filters and the resonances' pitches stay as they are:

- Echo places: every echo may move up to 6 samples either way, to any sample below 999 (not only multiples of
  7), in up to 3 passes, keeping a move when the fit gets better. The unit's own cabinets do this too: of the
  31042 echoes in the 972 factory records of firmware 4.02 (below), 13437 aren't on a multiple of 7, and they
  go up to sample 1107.
- Levels: the 32 echo levels and the 4 resonance levels are worked out again (Levenberg-Marquardt) against the
  recording's level in dB at 400 pitches from 40 Hz to 20 kHz, evenly spread by ear, each the power averaged
  over a 24th of an octave around it, both pitch by pitch and smoothed by thirds of an octave. Pitches from
  60 Hz to 10 kHz count fully, the rest 0.3. Differences up to 1 dB count as their square, bigger ones only in
  proportion (Huber), so that a few deep notches, or the steep fall above the cabinet's top, don't pull the rest
  away. The overall level is set once at the start and not searched (otherwise every level can shrink or grow
  together and the limits then cut them).
- Limits as the closer search: echoes up to 1.3, resonance levels up to 7 dB. The factory records go up to 2.03
  and 1.78.
- The result is then scaled to *Experimental*'s level at 200-300 Hz, and sent only if it is closer to the
  recording by a second measure: the mean difference in dB at 1500 pitches from 60 Hz to 10 kHz (overall level
  matched). Otherwise *Experimental*'s numbers are sent.
- Remembered results carry a version; it went from 1 to 2, so results from 0.4.0 are searched again once.

Computed with `ir-compare --report` (mean / largest difference in dB from the recording, 60 Hz-10 kHz, 256
pitches; four real cabinets, 48 kHz, 24-bit):

| Recording | Samples | Like the original | Experimental | Closer |
|---|---|---|---|---|
| Mesa Oversized V30 1 SM58 2 | 732 | 1.37 / 19.3 | 0.95 / 10.7 | 0.69 / 7.3 |
| OH 412 FMAN 57 | 9984 | 1.44 / 15.7 | 0.88 / 9.4 | 0.79 / 6.9 |
| ML-RX-DJENT-30-57-B | 24000 | 1.70 / 26.2 | 0.96 / 21.5 | as Experimental |
| YA BGNR 412 V30 57-1 | 24000 | 1.64 / 17.7 | 0.88 / 9.1 | as Experimental |

It took 6 to 8 seconds more than *Experimental*. Tried and not kept: fading a long recording out after 12, 20 or
40 ms before comparing (what the unit can play: echoes up to 10.4 ms) made no recording closer; comparing at
1040 pitches (every 25 Hz above 1 kHz) or smoothing by an 8th or a 3rd of an octave was further off; weighting
quiet pitches less, as the closer search does, was further off for the first recording. Every way first resamples
to 96 kHz, so any rate is taken. One cabinet as its maker sells it at 44.1, 48 and 96 kHz (YA BGNR 412 V30
57-1): like the original 1.68 / 1.64 / 1.61 dB, *Experimental* 1.02 / 0.88 / 0.87 dB, *Closer* the same as
*Experimental* at each. The Mesa recording resampled here from 48 to 44.1 and 96 kHz: *Experimental* 0.96 /
0.95 / 0.96 dB, *Closer* 0.72 / 0.69 / 0.83 dB. So 48 kHz or more is a little safer than 44.1 kHz.

Speed (0.5.1): the search adds up, pitch by pitch, what every echo place has in common with the first one, the
four resonances and the recording, all places together, keeps the growing factor in one block, and does not
work out again settings it already tried (about a fifth of the tries in a search). Every sum still adds the
same numbers in the same order, so the result is the same to the last bit: same 119 numbers for all four ways
with five recordings (Mesa, ML-RX-DJENT, OH 412, YA BGNR, YA 41). *Closer* went from 22-24 to 11-13 seconds on
a 20-thread computer that was busy with other programs; *Closer 0.4* takes 2-4 seconds.

**Not heard on a unit.**

### What the unit does with an IR (read from its firmware)

Source: the GT-1000 firmware 4.02, read without running it. No code or cabinet data from it is in this program.

| Read in the firmware | Value |
|---|---|
| Places for a person's IRs | 16 |
| Size of each | 492 bytes: 16, then the 119 numbers |
| Factory cabinets | the same 119 numbers each |

- For a person's IR and for a factory cabinet, the same routine copies all 119 numbers, one by one and
  unchanged, to the same places in the sound processor.
- Of 913 factory records measured (many are repeats), 747 use at least one of the three filters the original
  leaves empty for IRs, and 579 use all three.
- With a person's IR, the filters that imitate the microphone for factory cabinets are set to do nothing.
- Where the factory records are (found for `ir-compare`, which reads them from the person's firmware file each
  time): in `BG709_C1A_up.bin` (inside `GT-1000_UPA_up.bin`, inside the zip), one after another, 476 bytes each,
  at byte 0x167DBC (address 0x0C267DBC): 972 records, 740 different. Found by their 32 echo times: whole
  samples below 1300, the first at 0, every 119 numbers. For which is
  which, see "Which factory record is which", below.
- Their loudness (average power from 80 Hz to 8 kHz, every octave counting the same, worked out from the
  numbers at 96 kHz): lowest -7.9 dB, middle +0.1 dB, highest +11.8 dB. Their level at 200-300 Hz: middle
  0.0 dB, the same level this program and the original give an IR there. Two of the recordings above
  (Mesa, ML-RX-DJENT) came out 2.8 to 3.8 dB under the middle cabinet, every way: as loud at 200-300 Hz,
  less bright above.
- Not read: the main program, which receives the IR from the computer. Its code is encrypted (no recognisable
  format, near-maximum randomness, and simple unscrambling reveals no code), so it was not opened: that needs
  the unit's key and would defeat the maker's protection. It could still check or change the numbers before
  they get here.

### Which factory record is which

Read from the code of firmware 4.02 that picks them, without running it: `BG709_C1B_up.bin` from byte 0xE1EC, and
`BG709_C1A_up.bin` at 0x3A5A0 (cabinet of each amp type), 0x3A7DC (SP TYPE) and 0x3ABB2 (output). **Not checked on
a unit.** Records count from 0, at byte 0x167DBC.

| AIRD OUTPUT SELECT | Record |
|---|---|
| LINE/PHONES, RECORDING | 858 + 3 x cabinet + MIC DISTANCE (SHORT 0, MEDIUM 1, LONG 2) |
| Any other except USER 1 and 2 | 26 x group + cabinet |
| USER 1, USER 2 | not in this table: read from 0x60AD0000, 40 records each |

- 33 groups x 26 cabinets are the first 858 records; 38 cabinets x 3 distances are the other 114.
- So only the last 114 are cabinets as heard when recording. The first 858 are made to be played through the
  speaker of a real amp. The counts and loudness of all 972 above mix both kinds.
- MIC TYPE isn't in the records: it has filters of its own. How MIC POSITION is applied wasn't followed.
- LINE/PHONES always uses the ORIGINAL cabinet of the amp type; the modes for real amps do too.
- Cabinets 10 and 15 have the same records, and so do 16 and 31.
- SP TYPE USER 1 to 16 are cabinets 38 to 53, a person's own IRs.

| Cabinet | SP TYPE | ORIGINAL of |
|---|---|---|
| 0 | 2x12" 4 | DIAMOND AMP |
| 1 | 4x10" 2 | TWEED COMBO |
| 2 | 2x12" 5 | BOUTIQUE, X-CRUNCH, MATCH COMBO |
| 3 | 1x12" 2 | DELUXE COMBO |
| 4 | | TRANSPARENT |
| 5 | 2x12" 2 | JC-120 |
| 6 | | NATURAL |
| 7 | 4x12" 2 | BRIT STACK |
| 8 | 4x12" 3 | RECTI STACK |
| 9 | 2x12" 3 | TWIN COMBO |
| 10 | | SUPREME, MAXIMUM, JUGGERNAUT, X-HI GAIN, X-MODDED |
| 11 | | BG COMBO |
| 12 | 4x12" 4 | ORNG STACK |
| 13 | 4x12" 5 | BGNR UB METAL |
| 14 | | X-ULTRA |
| 15 | | X-OPTIMA |
| 16 | | X-TITAN |
| 17 | | NATURAL BASS |
| 18 | | X-DRIVE BASS |
| 19 | | CONCERT |
| 20 | | STUDIO BASS |
| 21 | | SILVER TUBE |
| 22 | | CLASSIC BLUE |
| 23 | | SOLID STACK |
| 24 | | FAT TUBE |
| 25 | | DARK DRV |
| 26 | 1x8" | |
| 27 | 1x10" | |
| 28 | 1x12" | |
| 29 | 2x12" | |
| 30 | 4x10" | |
| 31 | 4x12" | |
| 32 | 8x12" | |
| 33 | B1x15" | |
| 34 | B1x18" | |
| 35 | B2x15" | |
| 36 | B4x10" | |
| 37 | B8x10" | |

Groups 4 and 5 (WAZA Amp 412) use cabinet 2 for the amp types whose ORIGINAL is 0, 1, 7 or 10.

| Output | Group |
|---|---|
| LINE/PHONES | 33 |
| RECORDING | 34 |
| JC-120 RETURN | 1 |
| JC-120 INPUT | 0 |
| Blues Cube Tour410 RETURN | 7 |
| Blues Cube Tour410 INPUT | 6 |
| Blues Cube Artist212 RETURN | 9 |
| Blues Cube Artist212 INPUT | 8 |
| WAZA Amp 412 RETURN | 5 |
| WAZA Amp 412 INPUT | 4 |
| WAZA Amp 212 RETURN | 3 |
| WAZA Amp 212 INPUT | 2 |
| KATANA-100/212 RETURN | 15 |
| KATANA-100/212 INPUT | 14 |
| KATANA-100 RETURN | 13 |
| KATANA-100 INPUT | 12 |
| TUBE COMBO 212 RETURN | 19 |
| TUBE COMBO 212 INPUT | 18 |
| TUBE COMBO 112 RETURN | 17 |
| TUBE COMBO 112 INPUT | 16 |
| TUBE STACK 412 RETURN | 11 |
| TUBE STACK 412 INPUT | 10 |
| USER 1 | 35 |
| USER 2 | 36 |
| KATANA-50 INPUT | 20 |
| NEXTONE-Artist RETURN | 21 |
| NEXTONE-Stage RETURN | 22 |
| MUSTANG 212 RETURN | 23 |
| Hot Rod Deluxe RETURN | 17 |
| Twin Reverb INPUT | 18 |
| AC30 INPUT | 24 |
| JCM2000 412 RETURN | 11 |
| JVM410H 412 RETURN | 25 |
| Rectifier 412 RETURN | 26 |
| TriAmp 412 RETURN | 27 |
| BASS AMP WITH TWEETER | 28 |
| BASS AMP NO TWEETER | 29 |
| KATANA-100/212 MkII POWER AMP IN | 32 |
| KATANA-100 MkII POWER AMP IN | 31 |
| KATANA-50 MkII POWER AMP IN | 30 |
| KATANA-100/212 GEN 3 POWER AMP IN | 32 |
| KATANA-100 GEN 3 POWER AMP IN | 31 |
| KATANA-50 GEN 3 POWER AMP IN | 30 |

### RAW and MPT recordings

Step 3 makes every recording minimum phase (MPT), in every way. In the first three, a RAW recording keeps its
tone but not its delay, so on the unit it won't line up with another microphone as the RAW files do. The
fourth way puts the delay back (below).

The leading silence of a RAW IR is meant to be there: it is the sound's time of flight from the speaker to the
microphone, kept so that IRs of one session mix like the real microphones. MPT removes it and makes IRs line up
with each other instead. Source: the Fractal Audio wiki, "Impulse responses (IR)", section Minimum Phase
Transformation (https://wiki.fractalaudio.com/wiki/index.php?title=Impulse_responses_(IR), read through the
Internet Archive copy of 2026-01-16). It quotes Fractal Audio: for a cabinet IR "the difference is basically nil
because a speaker is a minimum-phase device", and raw is "technically better but the difference between raw and
MPT is minimal"; some hear a subtle difference in attack and feel.

The unit plays the 119 numbers it is sent and removes nothing; the delay is removed by the conversion, here
as in the original. It can't be kept cleanly in those numbers:

- In firmware 4.02, all 913 factory cabinet records measured have their first echo at sample 0, and 882 their
  strongest echo there. The unit's own cabinets have no leading silence.
- The four resonances in the 119 numbers always start at sample 0; only echoes have a position. Echoes can
  be placed later (factory cabinets put them as far as sample 1107), but then the resonances would sound
  before the cabinet itself, or would have to be left out, which makes the imitation less close.

### Echoes up to 20 ms (own choice)

*Up to 20 ms* starts, like *Closer*, from the 119 numbers *Experimental* sends, and keeps their filters and the
resonances' pitches. The echoes are chosen again (`src/ir/tune.rs`), on any sample below 1920 (20 ms at 96 kHz)
instead of 999. The 119 numbers have room for it: an echo's place is sent as sample / 16384.

- Choosing: one echo at a time, each time the one that helps most, all levels worked out together, against the
  recording made minimum phase, at the tuning's 400 pitches. Pitches count in proportion to how loud they are,
  less and less below a limit. It is done five times, with that limit 15, 20, 25, 30 and 35 dB under the loudest
  pitch, each result is tuned, and the closest is sent.
- Tuning: as *Closer*, with two differences. Each pitch counts for as much as is heard of it: loudness grows with
  the 0.3 power of the intensity (Stevens), with half the A-weighting, on the recording's level smoothed by a third
  of an octave; the last measure counts the same way. And in each pass every echo, the weakest first, is also tried
  at the 6 places anywhere below 1920 where it promises to help most.
- At least 4 of the 32 echoes come after sample 998 (10.4 ms), and the tuning doesn't bring them back.
- When the result is still further than 1.2 dB from the recording, the filters are searched again for echoes up to
  1920, and the closer of the two is sent. That is for recordings with a lot of late sound.
- It can come out further off than *Closer*, because of the late echoes: it is meant for those who want them.
- **Whether the unit plays an echo that late hasn't been measured.** The factory records stop at sample 1107
  (11.5 ms), so the delay line is at least that long; its real length wasn't found. A unit with a shorter one
  could leave the late echoes out or play them at another time. One person loaded an IR made this way on a unit
  and reports that it works, by ear.

Computed for three real cabinets. *Mean*: difference in dB, 60 Hz to 10 kHz, 256 pitches, as `ir-compare` shows it.
*Bands*: root mean square difference in dB between the levels in bands as wide as the ear's (ERB), 60 Hz to 5 kHz, a
measure the conversion doesn't use:

| Recording | Closer: mean, bands | Up to 20 ms: mean, bands | Last echo |
|---|---|---|---|
| YA BGNR 412 V30 57-1 (96 kHz, 500 ms) | 0.87, 0.31 | 0.77, 0.22 | 13.4 ms |
| ML-RX-DJENT-30-57-B (48 kHz, 500 ms) | 0.96, 0.44 | 0.83, 0.15 | 19.0 ms |
| OH 412 FMAN 57 (48 kHz, 208 ms) | 0.79, 0.21 | 0.69, 0.17 | 20.0 ms |

From 1 to 4 kHz, pitch by pitch, *Closer* is about as close (0.79, 0.81 and 0.76 dB against 0.87, 0.82 and 0.76).

### Keeping the silence (own choice)

The fourth way, *Keep the silence*, leaves the resonances out so that the silence can be kept:

- The silence is what step 1 skips: the samples before the first one louder than 0.1% of the peak, counted
  at 96 kHz.
- Under 10 samples (about 0.1 ms) the recording is taken as MPT and converted exactly as the experimental
  way converts it, sharing its remembered results.
- Otherwise the experimental search runs with the four resonance levels at 0 and echoes only up to sample
  999 minus the silence; then every echo moves later by the silence. The silence kept is at most 480 samples
  (5 ms, about 1.7 m), so that at least 519 samples are left for echoes.
- Its results aren't remembered: one recording always searches to the same numbers.

Computed for three real recordings (80 Hz to 5 kHz, twelfths of an octave, before the silence is put back):

| Recording | Silence | Like the original | Closer | Experimental | Keep the silence |
|---|---|---|---|---|---|
| YA BGNR 412 V30 57-1, RAW | 0.66 ms | 0.93 dB | 0.72 dB | 0.56 dB | 0.72 dB |
| YA BGNR 412 V30 57-1, MPT | 0 ms | 0.93 dB | 0.71 dB | 0.66 dB | as Experimental |
| YA MTCH 212 H30 57-1 | 0.98 ms | 0.87 dB | 0.41 dB | 0.40 dB | 0.42 dB |

**Whether the unit plays echoes that start this late with nothing at sample 0 hasn't been checked on a unit.**

Computed for one real cabinet (96 kHz, 24-bit) in both versions. The RAW one peaks 1.1 ms later.

| | RAW, from its recording | MPT, from its recording | RAW and MPT results apart |
|---|---|---|---|
| What the filters have to imitate | | | 0.01 dB |
| Like the original | 0.93 dB | 0.93 dB | 0.05 dB |
| Closer, searched for each | 0.72 dB | 0.71 dB | 0.19 dB |
| Experimental, searched for each | 0.56 dB | 0.66 dB | 0.39 dB |

These numbers are for 80 Hz to 5 kHz. Searched for each, the results were further apart where the recording is
faint: by thirds of an octave up to 1.4 dB (closer) and 2.7 dB (experimental) above 7 kHz. The long searches
have many about equally close ends, and the smallest difference leads to another one.

So the closer ways remember the last 500 results (own choice, in the file `known-irs` in the program's data
folder). A recording whose levels at the compared pitches match an earlier one's gets the same 119 numbers,
without a search. They match when the mean squared difference, as a proportion, is under 0.0001; pitches down
to 40 dB under the loudest count fully. RAW and MPT of that cabinet are 0.00002 apart; a 0.25 dB change around
one pitch is 0.00007 to 0.0001. Whichever version is converted first decides the numbers.

### IR compare (a separate program, own choice)

`compare/main.rs`, built only with `--features compare`. It converts one `.wav` the four ways with
`src/ir.rs` itself (results remembered in the system's temp folder, as the editor does), and draws what the
unit plays with each result: out = the seven filters x (the echoes + each resonance x its level), at 96 kHz.
The recording is drawn from its first 8192 samples. Curves are moved to the same mean over 200 Hz-5 kHz before
they are compared, so only the shape counts; differences are the mean and largest from 60 Hz to 10 kHz. The
loudness view reads the factory records as above and compares levels without moving anything. Nothing it
shows has been measured on a unit.

### Differences

- A silent recording is refused (own choice; by the code, the original would divide by zero).
- Tempo and beat details of a .wav (0x43cf30, 0x43c410) aren't returned.
