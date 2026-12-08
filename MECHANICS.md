# Mechanics

Read from version 4.1.1 of the Windows program (32-bit). Addresses are functions in that program.
"Own choice" marks what this host decides for itself because Windows did it, or because the
original has no such thing. Values are repeated in `mechanics.json`.

## How the program is built

The Windows program is a shell. Its interface is a web page kept as a zip in the resource
`ZHTML`/`BUNDLE`, under `html/`. The page does all the editing work and calls the shell for the
window, MIDI, files, storage, the tone shop and IR conversion. This host reads that page from the
person's own copy at run time and answers the same calls; none of it is kept in this project.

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

### The closer conversion (own choice)

The original has nothing like this. After a .wav is chosen the person picks this or the original's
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
- Not read: the main program, which receives the IR from the computer. Its code is encrypted (no recognisable
  format, near-maximum randomness, and simple unscrambling reveals no code), so it was not opened: that needs
  the unit's key and would defeat the maker's protection. It could still check or change the numbers before
  they get here.

### RAW and MPT recordings

Step 3 makes every recording minimum phase (MPT), in all three ways. A RAW recording keeps its tone but not
its delay, so on the unit it won't line up with another microphone as the RAW files do.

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

### Differences

- A silent recording is refused (own choice; by the code, the original would divide by zero).
- Tempo and beat details of a .wav (0x43cf30, 0x43c410) aren't returned.
