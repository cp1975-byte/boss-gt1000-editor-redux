// The ready-made blocks of the block library: starting points for the effects the GT-1000 has.
// Boss GT-1000 Editor Redux's own settings for the GT-1000. Where it has the same kind of effect, the times, speeds,
// ratios and filters were guided by the blocks Leon Todd shares for Fractal units (MECHANICS.md);
// none of those files is in here. Each entry says only what differs
// from the editor's own default for that block, by the editor's names for the settings; blocks.js
// looks up where each one goes and refuses anything outside its range.
//
// [name, what it's for, settings], and for an FX the sound first: [sound, name, what for, settings].
// Words stand for the choices in WORDS; plain numbers are what the editor shows, except a reverb's
// Time (tenths of a second), a chorus's PreDelay (half milliseconds), SEPARATION (steps of 15
// degrees), switches (1 is on), and BODY and LEVEL of the acoustic simulator (shown 50 higher).
window.$$readyBlocks = (function () {
    'use strict';
    var HZ = ['20', '25', '31.5', '40', '50', '63', '80', '100', '125', '160', '200', '250', '315', '400', '500',
        '630', '800', '1k', '1.25k', '1.6k', '2k', '2.5k', '3.15k', '4k', '5k', '6.3k', '8k', '10k', '12.5k', '16k', '20k'];
    var LOW = ['flat'].concat(HZ), HIGH = HZ.concat('flat');
    var RATIO = ['1', '1.2', '1.4', '1.6', '1.8', '2', '2.3', '2.6', '3', '3.5', '4', '5', '6', '8', '10', '12', '20', 'inf'];
    var COMP = ['BOSS COMP', 'X-COMP', 'D-COMP', 'ORANGE', 'STEREO COMP', 'X-BASS COMP'];
    var CHORUS = ['MONO', 'STEREO 1', 'STEREO 2', 'DUAL'];
    var OUT = ['MONO', 'STEREO'], WAVE = ['TRI', 'SINE'], FILTER = ['LPF', 'BPF', 'HPF'], SHIFT = ['FAST', 'MEDIUM', 'SLOW', 'MONO'];
    var ECHO = ['MONO', 'PAN', 'ANALOG', 'TAPE'];

    // The choices that have a name, in the unit's order. A setting named alike in every block
    // is under '*'.
    var WORDS = {
        '*': { LowCut: LOW, HighCut: HIGH, LowCut1: LOW, HighCut1: HIGH, LowCut2: LOW, HighCut2: HIGH, D1HighCut: HIGH, D2HighCut: HIGH, Ratio: RATIO },
        comp: { Type: COMP },
        chorus: { Type: CHORUS, OutputMode: OUT, WaveForm: WAVE, WaveForm1: WAVE, WaveForm2: WAVE },
        dist: {
            Type: ['MID BOOST', 'CLEAN BOOST', 'TREBLE BOOST', 'CRUNCH', 'NATURAL OD', 'WARM OD', 'FAT DS', 'LEAD DS',
                'METAL DS', 'OCT FUZZ', 'A-DIST', 'X-OD', 'X-DIST', 'BLUES OD', 'OD-1', 'T-SCREAM', 'TURBO OD', 'DIST',
                'RAT', 'GUV DS', 'DIST+', 'METAL ZONE', '\'60S FUZZ', 'MUFF FUZZ', 'CENTA OD', 'HM-2']
        },
        eq: { Type: ['PARAMETRIC', 'GRAPHIC'], LowMidFreq: HZ, HighMidFreq: HZ, LowMidQ: ['0.5', '1', '2', '4', '8', '16'], HighMidQ: ['0.5', '1', '2', '4', '8', '16'] },
        ns: { Detect: ['INPUT', 'NS INPUT', 'FV OUT'] },
        // Notes follow the patch's tempo.
        delay: { Time: { '8th': 2007, 'dotted 8th': 2009, 'quarter': 2010 } },
        mdly: {
            Type: ['MONO', 'PAN', 'STEREO1', 'STEREO2', 'ANALOG', 'ANALOG ST', 'TAPE', 'REVERSE', 'SHIMMER', 'DUAL', 'WARP', 'TWIST', 'SPACE ECHO', 'TAPE ECHO PX', 'BIN DRUM ECHO'],
            Head: ['1', '1+2', '1+3', '2+3', '1+2+3'],
            EchoRHead: ['1', '2', '3', '4', '1+2', '2+3', '3+4', '1+3', '2+4', '1+2+3', '2+3+4', '1+2+3+4'],
            EchoRSelector: ['ECHO', 'REPEAT', 'SWELL'],
            Mode: ['SERIES', 'PARALLEL', 'L/R'], D1Type: ECHO, D2Type: ECHO
        },
        reverb: { Type: ['HALL1', 'HALL2', 'PLATE', 'ROOM1', 'ROOM2', 'AMBIENCE', 'SPRING', 'SHIMMER', 'DUAL', 'TERA ECHO'] },
        // The sounds an FX block can have.
        AWah: { FilterMode: FILTER, Waveform: WAVE },
        Chorus: { Type: CHORUS.concat('PRIME', 'CE-1 CHORUS', 'CE-1 VIBRATO'), OutputMode: OUT, WaveForm: WAVE, WaveForm1: WAVE, WaveForm2: WAVE },
        CVibe: { Mode: ['CHORUS', 'VIBRATO'] },
        Comp: { Type: COMP },
        Flanger: { Waveform: WAVE },
        Octave: { Type: ['MONO', 'POLY'] },
        Overtone: { OutputMode: OUT },
        Phaser: { Type: ['PRIME', 'SCRIPT'], Stage: ['2', '4', '8', '16', '24'], Waveform: WAVE },
        PitchShift: { Voice: ['1VOICE', '2MONO', '2STEREO'], Ps1Mode: SHIFT, Ps2Mode: SHIFT },
        Rotary: { SpeedSelect: ['SLOW', 'FAST'] },
        TWah: { FilterMode: FILTER, Polarity: ['DOWN', 'UP'] }
    };

    // Each sound's number in FX TYPE, and what the unit calls it.
    var FX = {
        AGSim: [0, 'AC GUITAR SIM'], AWah: [2, 'AUTO WAH'], Chorus: [3, 'CHORUS'], CVibe: [4, 'CLASSIC-VIBE'],
        Comp: [5, 'COMPRESSOR'], Flanger: [8, 'FLANGER'], Octave: [11, 'OCTAVE'], Overtone: [12, 'OVERTONE'], Pan: [13, 'PAN'],
        Phaser: [14, 'PHASER'], PitchShift: [15, 'PITCH SHIFTER'], RingMod: [16, 'RING MOD'], Rotary: [17, 'ROTARY'],
        SlowGear: [20, 'SLOW GEAR'], TWah: [23, 'TOUCH WAH'], Tremolo: [24, 'TREMOLO'], Vibrato: [25, 'VIBRATO']
    };

    var BLOCKS = {
        comp: [
            ['Always on', 'Evens out your playing without being noticed.', { Type: 'X-COMP', Sustain: 42, Attack: 50, Level: 60, Ratio: '4' }],
            ['Clean funk', 'Tight, even strumming with the pick still clear.', { Type: 'BOSS COMP', Sustain: 60, Attack: 60, Level: 58, Tone: 8, Ratio: '6' }],
            ['Country snap', 'Strong squeeze for picking with pick and fingers.', { Type: 'D-COMP', Sustain: 80, Attack: 70, Level: 55, Tone: 5 }],
            ['Soft squeeze', 'Round and slow, for soft chords and single notes.', { Type: 'ORANGE', Sustain: 60, Attack: 55, Level: 58, Ratio: '2' }],
            ['Long notes', 'Holds lead notes for longer.', { Type: 'X-COMP', Sustain: 80, Attack: 45, Level: 58, Ratio: '6' }],
            ['Slide', 'Softens the pick and holds the note.', { Type: 'BOSS COMP', Sustain: 75, Attack: 20, Level: 58, Tone: -5 }],
            ['Squeezed and dry together', 'Heavy compression under your dry sound: fuller, and the pick stays.', { Type: 'X-COMP', Sustain: 75, Attack: 20, Level: 40, Ratio: '6', DirectMix: 60 }],
            ['Tapping and harmonics', 'Brings quiet notes up to the level of the others.', { Type: 'BOSS COMP', Sustain: 75, Attack: 70, Level: 52, Tone: 12 }],
            ['Stereo, after the effects', 'A light hold on the whole sound. Place it late in the chain.', { Type: 'STEREO COMP', Sustain: 30, Attack: 75, Level: 60, Ratio: '4' }]
        ],
        chorus: [
            ['Light thickening', 'Barely moves; makes a clean sound fuller.', { Type: 'STEREO 2', Rate: 29, Depth: 18, PreDelay: 8, EffectLevel: 55, WaveForm: 'SINE', HighCut: '8k' }],
            ['Clean and wide', 'For picked chords.', { Type: 'STEREO 2', Rate: 42, Depth: 45, PreDelay: 8, EffectLevel: 90, WaveForm: 'SINE', HighCut: '10k' }],
            ['Eighties clean', 'Bright, quick and obvious.', { Type: 'STEREO 1', Rate: 60, Depth: 52, PreDelay: 10, EffectLevel: 100, LowCut: '100', HighCut: '8k' }],
            ['Dark and watery', 'Deep with the top rolled off, for slow riffs.', { Type: 'MONO', Rate: 60, Depth: 65, PreDelay: 6, EffectLevel: 100, WaveForm: 'SINE', HighCut: '5k' }],
            ['Behind a lead', 'Adds body to a distorted solo without blurring it.', { Type: 'STEREO 2', Rate: 34, Depth: 32, PreDelay: 32, EffectLevel: 43, LowCut: '160', HighCut: '5k' }],
            ['Almost still', 'Very slow and shallow: width more than movement.', { Type: 'STEREO 2', Rate: 21, Depth: 14, PreDelay: 8, EffectLevel: 100, WaveForm: 'SINE', HighCut: '10k' }],
            ['Two speeds', 'A deep one and a slower light one together.', {
                Type: 'DUAL', Rate1: 50, Depth1: 45, PreDelay1: 15, EffectLevel1: 65, WaveForm1: 'SINE', HighCut1: '8k',
                Rate2: 24, Depth2: 28, PreDelay2: 10, EffectLevel2: 60, WaveForm2: 'SINE', LowCut2: '80', HighCut2: '8k'
            }],
            ['Fast and shallow', 'A quick shimmer, near a spinning speaker.', { Type: 'STEREO 2', Rate: 84, Depth: 8, PreDelay: 7, EffectLevel: 80, WaveForm: 'SINE', LowCut: '80', HighCut: '6.3k' }],
            ['Wobble', 'Only the moving sound, so the pitch itself bends.', { Type: 'MONO', Rate: 82, Depth: 42, PreDelay: 20, EffectLevel: 100, WaveForm: 'SINE', HighCut: '8k', DirectLevel: 0 }]
        ],
        dist: [
            ['Clean push', 'More level into the amp, hardly any distortion of its own.', { Type: 'CLEAN BOOST', Drive: 10, EffectLevel: 65 }],
            ['Solo lift', 'Pushes the middle so a solo stands out. Place it before the preamp.', { Type: 'MID BOOST', Drive: 35, EffectLevel: 60 }],
            ['Edge of breakup', 'Cleans up when you play softly.', { Type: 'BLUES OD', Drive: 30, Tone: 0, EffectLevel: 55 }],
            ['Warm rhythm', 'Soft overdrive for chords.', { Type: 'WARM OD', Drive: 45, Tone: -5, EffectLevel: 50 }],
            ['Tighten a heavy amp', 'Little drive, much level, less bass. Place it before a high-gain preamp.', { Type: 'T-SCREAM', Drive: 8, Tone: 8, EffectLevel: 75, Bottom: -15 }],
            ['Classic rock', 'A crunchy distortion for a clean amp.', { Type: 'GUV DS', Drive: 55, Tone: 0, EffectLevel: 50 }],
            ['Singing lead', 'Smooth and long.', { Type: 'LEAD DS', Drive: 70, Tone: -5, EffectLevel: 50 }],
            ['Old fuzz', 'Round and thick; turn the guitar down to clean it.', { Type: '\'60S FUZZ', Drive: 75, Tone: -5, EffectLevel: 50 }],
            ['Wall of fuzz', 'Big, held chords and slow leads.', { Type: 'MUFF FUZZ', Drive: 80, Tone: 5, EffectLevel: 45, Bottom: 8 }],
            ['Octave fuzz', 'An octave above on single notes, clearest high on the neck.', { Type: 'OCT FUZZ', Drive: 65, Tone: 5, EffectLevel: 48 }]
        ],
        ns: [
            ['Just the hiss', 'Quiet between phrases, notes die away naturally.', { Threshold: 25, Release: 40 }],
            ['Single coils', 'For pickups that hum.', { Threshold: 38, Release: 35 }],
            ['Tight riffs', 'Stops at once, for palm mutes with a lot of gain.', { Threshold: 55, Release: 8 }]
        ],
        eq: [
            ['Solo mid boost', 'Lifts the middle so a solo is heard over the band.', { Type: 'GRAPHIC', Geq125Hz: -3, Geq500Hz: 3, Geq1kHz: 5, Geq2kHz: 3, Geq8kHz: -2, GeqLevel: 2 }],
            ['Thicker lead', 'More low middle for a thin sound.', { Type: 'GRAPHIC', Geq31Hz: -6, Geq62Hz: -2, Geq125Hz: 1, Geq250Hz: 5, Geq500Hz: 3, Geq2kHz: -2 }],
            ['Single coil, fuller', 'Nearer to a humbucker: more middle, less sparkle.', { Type: 'PARAMETRIC', LowGain: 2, LowMidFreq: '1.6k', LowMidQ: '1', LowMidGain: 3, HighMidFreq: '5k', HighMidQ: '1', HighMidGain: -5, HighGain: -4 }],
            ['Humbucker, thinner', 'Nearer to a single coil: less body, more sparkle.', { Type: 'PARAMETRIC', LowGain: -4, LowMidFreq: '200', LowMidQ: '1', LowMidGain: -4, HighMidFreq: '5k', HighMidQ: '1', HighMidGain: 4, PeqLevel: 2 }],
            ['Less mud', 'Takes out boom and thickness in a band.', { Type: 'PARAMETRIC', LowCut: '80', LowMidFreq: '250', LowMidQ: '1', LowMidGain: -4 }],
            ['Less harsh', 'Softens a piercing distorted sound.', { Type: 'PARAMETRIC', HighMidFreq: '4k', HighMidQ: '4', HighMidGain: -4, HighCut: '8k' }],
            ['Tight low end', 'Less bass into a distorted preamp. Place it before.', { Type: 'PARAMETRIC', LowCut: '125', LowGain: -3, HighMidFreq: '1.6k', HighMidQ: '1', HighMidGain: 2 }],
            ['Old radio', 'Only the middle, for an intro or a break.', { Type: 'PARAMETRIC', LowCut: '500', HighCut: '2.5k', LowMidFreq: '1k', LowMidQ: '1', LowMidGain: 6 }]
        ],
        delay: [
            ['Slapback', 'A quick repeat or two, for rockabilly and country.', { Time: 120, Feedback: 20, HighCut: '3.15k', EffectLevel: 43 }],
            ['Doubling', 'So short that it sounds like a second guitar.', { Time: 24, Feedback: 0, HighCut: '8k', EffectLevel: 70 }],
            ['Blues lead', 'A few soft repeats.', { Time: 300, Feedback: 32, HighCut: '4k', EffectLevel: 33 }],
            ['Rock solo', 'Longer, sits under the lead.', { Time: 440, Feedback: 30, HighCut: '4k', EffectLevel: 33 }],
            ['Dotted eighth', 'Repeats between your notes, in time with the patch’s tempo.', { Time: 'dotted 8th', Feedback: 38, HighCut: '5k', EffectLevel: 75 }],
            ['Quarter notes', 'On the beat, in time with the patch’s tempo.', { Time: 'quarter', Feedback: 35, HighCut: '5k', EffectLevel: 43 }],
            ['Long and dark', 'Many soft repeats behind held chords.', { Time: 620, Feedback: 58, HighCut: '2.5k', EffectLevel: 42 }]
        ],
        mdly: [
            ['Tape slapback', 'A warm, quick repeat or two.', { Type: 'TAPE', Time: 135, Feedback: 28, HighCut: '6.3k', EffectLevel: 43, ModRate: 35, ModDepth: 12 }],
            ['Warm analog lead', 'Dark repeats that stay out of the way.', { Type: 'ANALOG', Time: 350, Feedback: 40, HighCut: '2.5k', EffectLevel: 50 }],
            ['Side to side', 'Repeats that jump between left and right.', { Type: 'PAN', Time: 500, Feedback: 40, HighCut: '8k', EffectLevel: 43 }],
            ['Steps back while you play', 'Quiet under your notes, rises when you stop.', { Type: 'STEREO2', Time: 400, Feedback: 35, HighCut: '5k', EffectLevel: 54, DuckSens: 55, DuckPreDepth: 0, DuckPostDepth: 60 }],
            ['Moving repeats', 'Repeats with a chorus of their own, for clean chords.', { Type: 'STEREO2', Time: 500, Feedback: 45, HighCut: '3.15k', EffectLevel: 65, ModRate: 45, ModDepth: 30 }],
            ['Two times, left and right', 'A different rhythm on each side.', {
                Type: 'DUAL', Mode: 'L/R', D1Type: 'TAPE', D1Time: 375, D1Feedback: 25, D1HighCut: '4k', D1EffectLevel: 40,
                D2Type: 'TAPE', D2Time: 500, D2Feedback: 20, D2HighCut: '4k', D2EffectLevel: 40
            }],
            ['Backwards', 'Plays each phrase in reverse.', { Type: 'REVERSE', Time: 700, Feedback: 15, HighCut: '6.3k', EffectLevel: 75 }],
            ['Rising octave', 'Repeats an octave up, for slow chords.', { Type: 'SHIMMER', Time: 550, Feedback: 40, HighCut: '4k', EffectLevel: 38, Pitch: 12, PitchBal: 55, PitchFeedback: 35 }],
            ['Dub', 'Many warm repeats with a slight waver.', { Type: 'TAPE', Time: 520, Feedback: 65, HighCut: '2.5k', EffectLevel: 50, ModRate: 30, ModDepth: 18 }],
            ['Wash', 'Long, loud and dark, for soundscapes.', { Type: 'ANALOG', Time: 650, Feedback: 72, HighCut: '4k', EffectLevel: 65, ModRate: 25, ModDepth: 35 }]
        ],
        reverb: [
            ['Small room', 'A little air around a dry sound.', { Type: 'ROOM1', Time: 8, PreDelay: 5, EffectLevel: 22, HighCut: '6.3k' }],
            ['Live room', 'Bigger, for rhythm.', { Type: 'ROOM2', Time: 13, PreDelay: 5, EffectLevel: 20, HighCut: '5k' }],
            ['Just space', 'Only the first reflections, no tail.', { Type: 'AMBIENCE', Time: 4, PreDelay: 4, EffectLevel: 28, HighCut: '4k' }],
            ['Big plate', 'Smooth and long, for clean sounds and leads.', { Type: 'PLATE', Time: 35, PreDelay: 5, EffectLevel: 33, Density: 8, LowCut: '160', HighCut: '6.3k' }],
            ['Amp spring', 'The splash of an old combo.', { Type: 'SPRING', Time: 22, PreDelay: 0, EffectLevel: 32 }],
            ['Surf', 'The same spring, much wetter.', { Type: 'SPRING', Time: 32, PreDelay: 0, EffectLevel: 58, Tone: 8 }],
            ['Solo hall', 'Long, with a slow movement, behind a lead.', { Type: 'HALL1', Time: 39, PreDelay: 30, EffectLevel: 35, ModRate: 35, ModDepth: 40, LowCut: '200', HighCut: '4k' }],
            ['Dark hall', 'Soft and far away.', { Type: 'HALL2', Time: 32, PreDelay: 30, EffectLevel: 30, HighDamp: -20, HighCut: '2.5k' }],
            ['Moving cloud', 'As long as the unit goes, with a slow movement, for swells.', { Type: 'HALL2', Time: 100, PreDelay: 20, EffectLevel: 55, ModRate: 40, ModDepth: 50, Density: 9, LowCut: '250', HighCut: '4k' }],
            ['Octave glow', 'A tail that rises an octave.', { Type: 'SHIMMER', Time: 60, PreDelay: 40, EffectLevel: 38, Pitch1: 12, Level1: 55, Pitch2: 24, Level2: 15, LowCut: '250', HighCut: '6.3k' }],
            ['Steps back while you play', 'A big hall that rises when you stop.', { Type: 'HALL1', Time: 45, PreDelay: 30, EffectLevel: 45, DuckSens: 55, DuckPreDepth: 0, DuckPostDepth: 55, LowCut: '250' }]
        ],
        fx: [
            ['Phaser', 'Slow phaser', 'A gentle sweep under chords.', { Type: 'PRIME', Stage: '4', Rate: 18, Depth: 45, Resonance: 40, Waveform: 'SINE' }],
            ['Phaser', 'Funk phaser', 'Quick and strong, for short chords.', { Type: 'PRIME', Stage: '8', Rate: 65, Depth: 70, Resonance: 60 }],
            ['Phaser', 'Wide and thick phaser', 'Two phasers in a row, spread left and right.', { Type: 'PRIME', Stage: '8', Rate: 22, Depth: 65, Resonance: 45, BiPhase: 1, Separation: 6 }],
            ['Flanger', 'Jet flanger', 'The slow aeroplane sweep, best on distortion.', { Rate: 22, Depth: 70, Resonance: 70, Manual: 60 }],
            ['Flanger', 'Light flanger', 'A little metal and movement on clean sounds.', { Rate: 44, Depth: 50, Resonance: 40, Manual: 60, EffectLevel: 80, Waveform: 'SINE', Separation: 6 }],
            ['Chorus', 'Extra chorus', 'For when the CHORUS block is already used.', { Type: 'STEREO 2', Rate: 42, Depth: 45, PreDelay: 8, EffectLevel: 90, WaveForm: 'SINE', HighCut: '10k' }],
            ['Chorus', 'Sweet and clear chorus', 'Modern and smooth, with little wobble.', { Type: 'PRIME', OutputMode: 'STEREO', Sweetness: 60, Bell: 55 }],
            ['CVibe', 'Slow vibe', 'A swirling throb for psychedelic rhythm.', { Mode: 'CHORUS', Rate: 45, Depth: 80 }],
            ['CVibe', 'Fast vibe', 'Quick and light, near a spinning speaker.', { Mode: 'CHORUS', Rate: 80, Depth: 35 }],
            ['Rotary', 'Slow spinning speaker', 'Like an organ speaker turning slowly. SPEED SELECT makes it fast.', { SpeedSelect: 'SLOW', SlowRate: 35, FastRate: 70, MicDistance: 60, Drive: 10 }],
            ['Rotary', 'Fast spinning speaker', 'The same speaker at full speed, a little dirty.', { SpeedSelect: 'FAST', SlowRate: 35, FastRate: 70, MicDistance: 45, Drive: 25 }],
            ['Tremolo', 'Amp tremolo', 'A soft pulse in the volume.', { Rate: 66, Depth: 55, Waveform: 25 }],
            ['Tremolo', 'Deep slow tremolo', 'Swells up and down, for held chords.', { Rate: 38, Depth: 85, Waveform: 20 }],
            ['Tremolo', 'Choppy tremolo', 'Cuts the sound on and off.', { Rate: 75, Depth: 100, Waveform: 95 }],
            ['Pan', 'Slow left and right', 'The sound walks between the speakers. Needs stereo.', { Rate: 30, Depth: 70, Waveform: 20 }],
            ['Vibrato', 'Gentle vibrato', 'A small waver in the pitch.', { Rate: 70, Depth: 18, RiseTime: 35 }],
            ['Vibrato', 'Worn tape', 'Slow and unsteady, like an old cassette.', { Rate: 35, Depth: 35, Color: 30, RiseTime: 0 }],
            ['PitchShift', 'Strong detune, wide', 'One side up, the other down: close to a chorus, with no wobble.', {
                Voice: '2STEREO', Ps1Pitch: 0, Ps1Fine: 14, Ps1PreDelay: 12, Ps1Level: 75, Ps1Mode: 'FAST',
                Ps2Pitch: 0, Ps2Fine: -18, Ps2PreDelay: 20, Ps2Level: 75, Ps2Mode: 'FAST'
            }],
            ['PitchShift', 'Octave up, underneath', 'Adds a twelve-string shine.', { Voice: '1VOICE', Ps1Pitch: 12, Ps1Fine: 0, Ps1Level: 35, Ps1Mode: 'MEDIUM' }],
            ['PitchShift', 'Fifth up', 'Turns single notes into power chords.', { Voice: '1VOICE', Ps1Pitch: 7, Ps1Fine: 0, Ps1Level: 65, Ps1Mode: 'MEDIUM' }],
            ['Octave', 'Octave down on chords', 'A bass under everything you play.', { Type: 'POLY', OctaveLevel: 50, Range: 60 }],
            ['Octave', 'Fat single notes', 'One and two octaves down, for riffs on one string.', { Type: 'MONO', Oct1: 65, Oct2: 25, DirectLevel: 90 }],
            ['Overtone', 'Organ-like layers', 'An octave above and below your notes.', { LowerLevel: 60, UpperLevel: 60, UnisonLevel: 30, DirectLevel: 60, Detune: 35, OutputMode: 'STEREO' }],
            ['TWah', 'Funk touch wah', 'Opens the harder you pick.', { FilterMode: 'BPF', Polarity: 'UP', Sens: 60, Frequency: 40, Resonance: 55, Decay: 40 }],
            ['TWah', 'Soft filter', 'Round and dark, opens a little with the pick.', { FilterMode: 'LPF', Polarity: 'UP', Sens: 45, Frequency: 30, Resonance: 35, Decay: 55 }],
            ['AWah', 'Slow sweeping wah', 'Opens and closes by itself.', { FilterMode: 'BPF', Rate: 30, Depth: 65, Frequency: 45, Resonance: 50 }],
            ['SlowGear', 'Violin swell', 'Takes away the pick, so each note fades in.', { Sens: 50, RiseTime: 55, Level: 55 }],
            ['RingMod', 'Bell notes', 'Follows your notes, for single-note lines.', { Intelligent: 1, Frequency: 60, EffectLevel: 55, DirectMix: 70 }],
            ['AGSim', 'Electric to acoustic', 'For a clean patch with no distortion.', { Body: 10, Low: -5, High: 8, Level: 0 }],
            ['Comp', 'Extra compressor', 'For when the COMPRESSOR block is already used.', { Type: 'X-COMP', Sustain: 40, Attack: 55, Level: 60, Ratio: '4' }]
        ]
    };

    // As near as this unit can get to well-known pedals and racks, from what was published about them and
    // from the blocks Leon Todd shares (MECHANICS.md, "Like real units"). For a chorus, RATE is
    // 50·log10(Hz / 0.1), DEPTH 20 for each ms the delay moves either way and PRE-DELAY the delay's
    // middle; the first two are estimates of the unit's scales.
    var UNITS = {
        comp: [
            ['Red compressor, 1972', 'Strong and simple, with a clear pop on each note.', { Type: 'D-COMP', Sustain: 65, Attack: 40, Level: 55 }],
            ['Little orange compressor', 'Plugged into the guitar in the seventies. Soft and thick.', { Type: 'ORANGE', Sustain: 80, Attack: 50, Level: 55, Ratio: '2' }],
            ['Blue compact compressor', 'Every knob in the middle.', { Type: 'BOSS COMP', Sustain: 50, Attack: 50, Level: 60, Tone: 0 }],
            ['Studio limiter, fast', 'Grabs the pick at once and brings up the rest.', { Type: 'X-COMP', Sustain: 60, Attack: 15, Level: 58, Ratio: '4' }],
            ['Studio leveller, slow', 'Gentle and round, as on a voice.', { Type: 'X-COMP', Sustain: 45, Attack: 60, Level: 60, Ratio: '3' }],
            ['Rockman squeeze', 'Long, even notes for eighties cleans.', { Type: 'X-COMP', Sustain: 75, Attack: 35, Level: 55, Ratio: '2' }]
        ],
        dist: [
            ['Green overdrive', 'Every knob in the middle: a warm push in the mids.', { Type: 'T-SCREAM', Drive: 50, Tone: 0, EffectLevel: 50 }],
            ['Green overdrive, as a boost', 'No drive, much level. Place it before a preamp that already distorts.', { Type: 'T-SCREAM', Drive: 0, Tone: 30, EffectLevel: 80 }],
            ['Golden overdrive, as a boost', 'The rare pedal of the nineties, set almost clean.', { Type: 'CENTA OD', Drive: 10, Tone: 20, EffectLevel: 75 }],
            ['Golden overdrive', 'The same pedal with more gain.', { Type: 'CENTA OD', Drive: 45, Tone: 5, EffectLevel: 55 }],
            ['Yellow compact overdrive, 1977', 'The first of its kind, pushed.', { Type: 'OD-1', Drive: 70, EffectLevel: 65 }],
            ['Blue blues overdrive', 'Open and dynamic.', { Type: 'BLUES OD', Drive: 50, Tone: 0, EffectLevel: 50 }],
            ['Black distortion, 1978', 'Thick and rough, between distortion and fuzz.', { Type: 'RAT', Drive: 55, Tone: 0, EffectLevel: 50 }],
            ['Black distortion, low gain', 'The same pedal as a rough boost.', { Type: 'RAT', Drive: 12, Tone: 0, EffectLevel: 70 }],
            ['Yellow distortion, hard rock', 'Into a preamp that already crunches.', { Type: 'DIST+', Drive: 50, EffectLevel: 70 }],
            ['Amp in a black box', 'A British stack’s crunch as a pedal.', { Type: 'GUV DS', Drive: 60, Tone: 5, EffectLevel: 50 }],
            ['Swedish chainsaw', 'Everything at maximum, the early nineties death metal sound. Loud: LEVEL is kept low.', { Type: 'HM-2', Drive: 120, Tone: 50, EffectLevel: 35, Bottom: 50 }],
            ['Metal pedal, 1991', 'Much gain, held together.', { Type: 'METAL ZONE', Drive: 60, Tone: 0, EffectLevel: 42 }],
            ['Round fuzz, sixties', 'Nearly full. Turn the guitar down to clean it.', { Type: '\'60S FUZZ', Drive: 83, Tone: 0, EffectLevel: 50 }],
            ['Big fuzz, seventies', 'Smooth and endless, with the tone rolled back.', { Type: 'MUFF FUZZ', Drive: 70, Tone: -20, EffectLevel: 50 }]
        ],
        chorus: [
            ['Dimension, button 1', 'The four-button studio chorus. Wide, with almost no movement.', { Type: 'STEREO 2', Rate: 25, Depth: 28, PreDelay: 9, EffectLevel: 100, WaveForm: 'TRI', LowCut: '125', HighCut: '10k' }],
            ['Dimension, button 2', 'As slow as button 1, but deeper: the widest.', { Type: 'STEREO 2', Rate: 25, Depth: 46, PreDelay: 9, EffectLevel: 100, WaveForm: 'TRI', LowCut: '125', HighCut: '10k' }],
            ['Dimension, button 3', 'A little more movement.', { Type: 'STEREO 2', Rate: 41, Depth: 28, PreDelay: 9, EffectLevel: 100, WaveForm: 'TRI', LowCut: '125', HighCut: '10k' }],
            ['Dimension, button 4', 'The quickest, nearest to a common chorus.', { Type: 'STEREO 2', Rate: 48, Depth: 28, PreDelay: 9, EffectLevel: 100, WaveForm: 'TRI', LowCut: '125', HighCut: '10k' }],
            ['First chorus pedal, 1976', 'Dry on the left, moving on the right. The FX block has the unit’s own model of it.', { Type: 'STEREO 1', Rate: 62, Depth: 30, PreDelay: 6, EffectLevel: 100, WaveForm: 'TRI', HighCut: '5k' }],
            ['Blue compact pedal, 1979', 'The eighties pedal chorus, in mono.', { Type: 'MONO', Rate: 50, Depth: 25, PreDelay: 9, EffectLevel: 100, WaveForm: 'TRI', LowCut: '50', HighCut: '6.3k' }],
            ['Eighties synth, chorus I', 'The soft chorus of a famous keyboard.', { Type: 'STEREO 2', Rate: 36, Depth: 37, PreDelay: 7, EffectLevel: 100, WaveForm: 'TRI', HighCut: '10k' }],
            ['Eighties synth, chorus II', 'The same keyboard, quicker and richer.', { Type: 'STEREO 2', Rate: 47, Depth: 37, PreDelay: 7, EffectLevel: 100, WaveForm: 'TRI', HighCut: '10k' }],
            ['Eighties synth, I and II', 'Both buttons: a fast shimmer, in mono.', { Type: 'MONO', Rate: 99, Depth: 4, PreDelay: 7, EffectLevel: 100, WaveForm: 'TRI', HighCut: '10k' }],
            ['Three-voice rack', 'The studio rack of the eighties. Here two moving voices and your own.', {
                Type: 'DUAL', Rate1: 50, Depth1: 45, PreDelay1: 21, EffectLevel1: 85, WaveForm1: 'SINE', LowCut1: '80', HighCut1: '6.3k',
                Rate2: 42, Depth2: 45, PreDelay2: 21, EffectLevel2: 85, WaveForm2: 'SINE', LowCut2: '80', HighCut2: '6.3k'
            }],
            ['Rockman chorus', 'The headphone amp’s: a long, deep and glossy stereo chorus.', { Type: 'STEREO 2', Rate: 40, Depth: 55, PreDelay: 33, EffectLevel: 100, WaveForm: 'SINE', HighCut: '6.3k' }],
            ['Rockman chorus, slow', 'The rack version: slower and shallower, very wide.', { Type: 'STEREO 2', Rate: 20, Depth: 35, PreDelay: 40, EffectLevel: 100, WaveForm: 'SINE', HighCut: '8k' }],
            ['Danish stereo chorus', 'Clear and discreet, for studio cleans.', { Type: 'STEREO 2', Rate: 29, Depth: 40, PreDelay: 7, EffectLevel: 52, WaveForm: 'SINE', HighCut: '8k' }],
            ['Nineties watery pedal', 'One knob and a depth switch, turned up: the grunge riff chorus.', { Type: 'MONO', Rate: 48, Depth: 55, PreDelay: 20, EffectLevel: 100, WaveForm: 'SINE', HighCut: '5k' }]
        ],
        delay: [
            ['Analog compact, 1981', 'At its longest, 300 ms. Each repeat is darker.', { Time: 300, Feedback: 38, HighCut: '3.15k', EffectLevel: 55 }],
            ['First digital compact, 1984', 'Clear repeats, nearly as loud as you.', { Time: 300, Feedback: 45, HighCut: '10k', EffectLevel: 75 }],
            ['Rockman echo', 'Short and quiet, always there behind the sound.', { Time: 200, Feedback: 30, HighCut: '4k', EffectLevel: 22 }]
        ],
        mdly: [
            ['Three-head tape echo, 1974', 'All three heads, so the repeats make a rhythm. TIME is the first head’s.', { Type: 'SPACE ECHO', Time: 150, Head: '1+2+3', Feedback: 35, EffectLevel: 48, WowFlutter: 40 }],
            ['Three-head tape echo, one head', 'The same machine as a warm slapback.', { Type: 'SPACE ECHO', Time: 130, Head: '1', Feedback: 22, EffectLevel: 50, WowFlutter: 35 }],
            ['Cartridge tape echo, 1970', 'Warm and a little unsteady, behind a lead.', { Type: 'TAPE ECHO PX', Time: 450, Feedback: 38, EffectLevel: 32, WowFlutter: 45 }],
            ['Drum echo, 1960s', 'A magnetic drum, heads 3 and 4, for spacious leads. TIME is taken as the first head’s.', { Type: 'BIN DRUM ECHO', Time: 75, EchoRHead: '3+4', EchoRSelector: 'REPEAT', Feedback: 40, EffectLevel: 48, WowFlutter: 35 }],
            ['Analog delay with chorus, 1978', 'Dark repeats that move.', { Type: 'ANALOG', Time: 400, Feedback: 45, HighCut: '3.15k', EffectLevel: 80, ModRate: 45, ModDepth: 30 }],
            ['Digital rack, 1983', 'Warm digital repeats with a slight movement.', { Type: 'STEREO2', Time: 300, Feedback: 35, HighCut: '8k', EffectLevel: 75, ModRate: 40, ModDepth: 25 }],
            ['Two digital racks', 'One per side, the second at twice the time: the big eighties lead.', {
                Type: 'DUAL', Mode: 'L/R', D1Type: 'MONO', D1Time: 400, D1Feedback: 20, D1HighCut: '8k', D1EffectLevel: 43,
                D2Type: 'MONO', D2Time: 800, D2Feedback: 20, D2HighCut: '8k', D2EffectLevel: 43
            }],
            ['Digital rack that ducks, 1985', 'Very clear, and steps back while you play.', { Type: 'STEREO2', Time: 440, Feedback: 48, HighCut: '16k', EffectLevel: 40, ModRate: 60, ModDepth: 8, DuckSens: 55, DuckPreDepth: 0, DuckPostDepth: 50 }]
        ],
        reverb: [
            ['Steel plate, 1957', 'The studio plate, short and light enough to leave on.', { Type: 'PLATE', Time: 15, PreDelay: 0, EffectLevel: 18, Density: 8, LowCut: '200', HighCut: '5k' }],
            ['First digital hall, 1978', 'Dark, deep and slightly moving.', { Type: 'HALL1', Time: 34, PreDelay: 20, EffectLevel: 25, ModRate: 50, ModDepth: 22, HighCut: '4k' }],
            ['Eighties rack plate', 'Bright and rich.', { Type: 'PLATE', Time: 25, PreDelay: 0, EffectLevel: 40, Density: 9, ModRate: 50, ModDepth: 20, LowCut: '40', HighCut: '10k' }],
            ['Compact reverb, modulated', 'A long hall with a chorus in its tail.', { Type: 'HALL2', Time: 54, PreDelay: 0, EffectLevel: 50, ModRate: 50, ModDepth: 50, LowCut: '160', HighCut: '4k' }]
        ],
        fx: [
            ['Chorus', 'CE-1 chorus', 'The unit’s own model of the 1976 pedal.', { Type: 'CE-1 CHORUS', Rate: 62, Depth: 50, EffectLevel: 100 }],
            ['Chorus', 'CE-1 chorus, warm', 'The same, with the pedal’s preamp a little pushed.', { Type: 'CE-1 CHORUS', Rate: 50, Depth: 50, EffectLevel: 100, PreampSw: 1, PreampGain: 55, PreampLevel: 50 }],
            ['Chorus', 'CE-1 vibrato', 'The vibrato side of the same pedal: the pitch itself bends.', { Type: 'CE-1 VIBRATO', Rate: 82, Depth: 45, EffectLevel: 100 }],
            ['Phaser', 'Orange phaser, 1974', 'One knob, four stages. A simple sweep for rhythm and leads.', { Type: 'SCRIPT', Rate: 31, Depth: 68 }],
            ['Phaser', 'Large orange phaser', 'More stages: a thicker, vocal sweep.', { Type: 'PRIME', Stage: '8', Rate: 38, Depth: 60, Resonance: 50, Waveform: 'SINE' }],
            ['Phaser', 'Silver phaser, colour on', 'A deep and resonant four-stage sweep.', { Type: 'PRIME', Stage: '4', Rate: 45, Depth: 85, Resonance: 65 }],
            ['Flanger', 'Purple compact flanger', 'Round and even, for chords.', { Rate: 35, Depth: 50, Resonance: 40, Manual: 60 }],
            ['Flanger', 'Electric flanger, 1976', 'Liquid, near a chorus, for clean arpeggios.', { Rate: 44, Depth: 37, Resonance: 51, Manual: 50, HighCut: '8k' }],
            ['Flanger', 'Electric flanger, slow', 'The same pedal, slow and far, for long leads.', { Rate: 25, Depth: 66, Resonance: 69, Manual: 50, HighCut: '8k' }],
            ['Flanger', 'Large grey flanger, riff', 'A short sweep with much resonance, for a distorted riff.', { Rate: 33, Depth: 33, Resonance: 90, Manual: 33 }],
            ['Flanger', 'Wide studio flanger', 'Sweeps very far and very slowly.', { Rate: 11, Depth: 72, Resonance: 45, Manual: 70, HighCut: '16k' }],
            ['CVibe', 'Sixties vibe', 'The throb of psychedelic rock.', { Mode: 'CHORUS', Rate: 55, Depth: 83 }],
            ['Vibrato', 'Compact vibrato, 1982', 'Only the moving sound, quick and clear.', { Rate: 82, Depth: 35, RiseTime: 0 }],
            ['PitchShift', 'Studio harmonizer, detuned', 'One side a hair up, the other a hair down: wide, with no wobble.', {
                Voice: '2STEREO', Ps1Pitch: 0, Ps1Fine: 9, Ps1PreDelay: 9, Ps1Level: 65, Ps1Mode: 'FAST',
                Ps2Pitch: 0, Ps2Fine: -9, Ps2PreDelay: 12, Ps2Level: 65, Ps2Mode: 'FAST'
            }],
            ['PitchShift', 'Eighties rack, detuned', 'Nearly the same, a little less even.', {
                Voice: '2STEREO', Ps1Pitch: 0, Ps1Fine: 10, Ps1PreDelay: 6, Ps1Level: 65, Ps1Mode: 'FAST',
                Ps2Pitch: 0, Ps2Fine: -8, Ps2PreDelay: 6, Ps2Level: 65, Ps2Mode: 'FAST'
            }],
            ['Octave', 'Brown compact octave, 1982', 'An octave down on single notes, with a little of the second.', { Type: 'MONO', Oct1: 80, Oct2: 20, DirectLevel: 100 }],
            ['TWah', 'Envelope filter, 1972', 'The funk filter that opens with the pick.', { FilterMode: 'LPF', Polarity: 'UP', Sens: 58, Frequency: 30, Resonance: 60, Decay: 48 }]
        ]
    };

    return { words: WORDS, fx: FX, blocks: BLOCKS, units: UNITS };
})();
