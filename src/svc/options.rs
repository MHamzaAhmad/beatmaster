use std::collections::BTreeMap;

// Static choice descriptions: examples describe possible uses, not default keys or rhythms.
// Out-of-piano pitches remain available to preserve the existing MIDI option range.
const NOTE_OPTIONS: &[(u8, &str)] = &[
    (
        0,
        "C-1. Lowest MIDI pitch; outside standard piano range. Only select for an instrument explicitly supporting this extension; not silence.",
    ),
    (
        1,
        "C#-1/Db-1. Nonstandard sub-bass extension, a semitone above C-1; requires instrument support.",
    ),
    (
        2,
        "D-1. Nonstandard sub-bass D, one whole tone above C-1; requires an extended instrument.",
    ),
    (
        3,
        "D#-1/Eb-1. Sub-bass extension below the piano; usable only when the instrument supports this Eb register.",
    ),
    (
        4,
        "E-1. Outside piano range; an extreme low E extension, not a substitute for playable E bass.",
    ),
    (
        5,
        "F-1. Nonstandard low F; select only for an explicitly supported extended-register line.",
    ),
    (
        6,
        "F#-1/Gb-1. Below the piano; a tritone above C-1, usable only with extended instrument support.",
    ),
    (
        7,
        "G-1. Outside piano range; an extreme low G extension rather than a standard piano bass.",
    ),
    (
        8,
        "G#-1/Ab-1. Nonstandard sub-bass Ab; needs instrument support and a deliberate register choice.",
    ),
    (
        9,
        "A-1. One octave below the lowest standard piano A; choose only for supported extended bass.",
    ),
    (
        10,
        "A#-1/Bb-1. Below standard piano range; this Bb requires an extended instrument.",
    ),
    (
        11,
        "B-1. Nonstandard sub-bass B; a semitone below C0, not an ordinary piano key.",
    ),
    (
        12,
        "C0. Below the piano keyboard; use only when an extended C bass is supported.",
    ),
    (
        13,
        "C#0/Db0. Below standard piano range; requires support for this low chromatic extension.",
    ),
    (
        14,
        "D0. Nonstandard low D; do not confuse it with the playable D1 an octave higher.",
    ),
    (
        15,
        "D#0/Eb0. Outside standard piano range; an extended low Eb rather than a playable piano root.",
    ),
    (
        16,
        "E0. Nonstandard low E, a fourth below the lowest piano A0; requires extended support.",
    ),
    (
        17,
        "F0. Below the lowest piano key; use only for an instrument supporting this F extension.",
    ),
    (
        18,
        "F#0/Gb0. Three semitones below A0; an extended-register choice, not a standard piano key.",
    ),
    (
        19,
        "G0. Two semitones below the piano keyboard; requires an extended low G.",
    ),
    (
        20,
        "G#0/Ab0. One semitone below A0; select only when the instrument supports that extension.",
    ),
    (
        21,
        "A0. Lowest standard piano key; use for a deliberately extreme A bass anchor or the bottom of an A octave descent.",
    ),
    (
        22,
        "A#0/Bb0. Very low Bb bass; can approach A0 downward by semitone or support Bb-based harmony.",
    ),
    (
        23,
        "B0. Deep B anchor; can lead upward to C1 or underpin an E-based arpeggio when harmony calls for B.",
    ),
    (
        24,
        "C1. Deep C bass; use as a low C arrival or the lower endpoint of a C-octave figure.",
    ),
    (
        25,
        "C#1/Db1. Low Db/C# anchor; can connect C1 to D1 chromatically or ground harmony containing this pitch.",
    ),
    (
        26,
        "D1. Deep D foundation; can start a D arpeggio or answer a higher D in the bass register.",
    ),
    (
        27,
        "D#1/Eb1. Deep Eb bass; can descend to D1 chromatically or support an Eb-based harmonic destination.",
    ),
    (
        28,
        "E1. Deep E anchor; useful under an E-centered figure or as the low fifth of A harmony.",
    ),
    (
        29,
        "F1. Low F foundation; can follow E1 by semitone or launch an F-based broken chord.",
    ),
    (
        30,
        "F#1/Gb1. Deep F# bass; can support B harmony as its fifth or connect F1 to G1 chromatically.",
    ),
    (
        31,
        "G1. Low G anchor; can support C harmony as its fifth or lead into an upward G arpeggio.",
    ),
    (
        32,
        "G#1/Ab1. Deep Ab bass; can approach A1 by semitone or establish an Ab-related bass destination.",
    ),
    (
        33,
        "A1. Low A foundation; can ground an A phrase or answer A2 with an octave descent.",
    ),
    (
        34,
        "A#1/Bb1. Low Bb anchor; can support Eb harmony as its fifth or repeat as a Bb pedal-like bass figure.",
    ),
    (
        35,
        "B1. Low B bass; can support E harmony as its fifth or rise by semitone toward C2.",
    ),
    (
        36,
        "C2. Bass C; use for a C harmonic arrival, bass-line return, or the start of an ascending C arpeggio.",
    ),
    (
        37,
        "C#2/Db2. Bass C#/Db; can bridge C2 and D2 or anchor a new harmony containing this pitch.",
    ),
    (
        38,
        "D2. Bass D; can outline G harmony as its fifth or begin a D-rooted bass figure.",
    ),
    (
        39,
        "D#2/Eb2. Bass Eb; can color a C-minor arpeggio as its third or move chromatically toward E2.",
    ),
    (
        40,
        "E2. Bass E; can outline a C-major third or serve as the starting point of an E bass pattern.",
    ),
    (
        41,
        "F2. Bass F; can answer C2 by a fourth or provide a semitone arrival from E2.",
    ),
    (
        42,
        "F#2/Gb2. Bass F#; can form the third of D-major harmony or a leading approach to G2.",
    ),
    (
        43,
        "G2. Bass G; can act as C harmony's fifth or a G-based foundation before a register ascent.",
    ),
    (
        44,
        "G#2/Ab2. Bass Ab/G#; can outline E-major harmony as G# or serve as an Ab bass destination.",
    ),
    (
        45,
        "A2. Bass A; can support D harmony as its fifth or return an A arpeggio to its lower anchor.",
    ),
    (
        46,
        "A#2/Bb2. Bass Bb; can add the minor seventh above C2 when that harmony is intended.",
    ),
    (
        47,
        "B2. Bass B; can outline G-major harmony as its third or lead upward to C3.",
    ),
    (
        48,
        "C3. Lower-middle C; can link bass and melody in a broken chord or begin a mid-low C phrase.",
    ),
    (
        49,
        "C#3/Db3. Lower-middle C#/Db; can outline A-major harmony as its third or approach D3 from below.",
    ),
    (
        50,
        "D3. Lower-middle D; can join a G arpeggio or continue a C3-D3-E3 scalar ascent.",
    ),
    (
        51,
        "D#3/Eb3. Lower-middle Eb; can outline C-minor harmony or descend by semitone to D3.",
    ),
    (
        52,
        "E3. Lower-middle E; can connect C3 to G3 in a C-major arpeggio or approach F3 by semitone.",
    ),
    (
        53,
        "F3. Lower-middle F; can outline D-minor harmony as its third or turn a line back toward E3.",
    ),
    (
        54,
        "F#3/Gb3. Lower-middle F#; can complete a D-major arpeggio or lead toward G3.",
    ),
    (
        55,
        "G3. Lower-middle G; can answer C3 by a fifth or bridge a bass figure into the middle register.",
    ),
    (
        56,
        "G#3/Ab3. Lower-middle Ab/G#; can outline F-minor harmony as Ab or lead toward A3 as G#.",
    ),
    (
        57,
        "A3. A below middle C; can connect F3 to C4 in an F-major arpeggio or anchor a middle-register A line.",
    ),
    (
        58,
        "A#3/Bb3. Bb below middle C; can outline G-minor harmony as its third or descend toward A3.",
    ),
    (
        59,
        "B3. Semitone below middle C; can lead to C4 or provide the third of G-major harmony.",
    ),
    (
        60,
        "C4. Middle C; can be a C-related arrival, an inner chord tone, or the center of a C-based motif.",
    ),
    (
        61,
        "C#4/Db4. Semitone above middle C; can connect C4 and D4 chromatically or form A-major harmony's third.",
    ),
    (
        62,
        "D4. Middle-register D; can continue a scalar line from C4 or E4, or outline a D/G harmony.",
    ),
    (
        63,
        "D#4/Eb4. Middle-register Eb; can supply C-minor harmony's third or connect D4 and E4 chromatically.",
    ),
    (
        64,
        "E4. Middle-register E; can outline C-major harmony's third or act as a neighboring approach to F4.",
    ),
    (
        65,
        "F4. Middle-register F; can arrive from E4 by semitone or form the third of D-minor harmony.",
    ),
    (
        66,
        "F#4/Gb4. Middle-register F#; can outline D-major harmony or lead upward to G4 in the active line.",
    ),
    (
        67,
        "G4. Middle-register G; can be C harmony's fifth, a G-centered target, or an arpeggio turning point.",
    ),
    (
        68,
        "G#4/Ab4. Middle-register Ab/G#; can provide F-minor harmony's third or lead by semitone to A4.",
    ),
    (
        69,
        "A4. Middle-register A; can outline F-major harmony's third, an A-centered line, or a step between G4 and B4.",
    ),
    (
        70,
        "A#4/Bb4. Middle-register Bb; can outline G-minor harmony or serve as C harmony's minor seventh when intended.",
    ),
    (
        71,
        "B4. Middle-register B; can approach C5 by semitone or supply G-major harmony's third.",
    ),
    (
        72,
        "C5. C above middle C; can complete an ascending C arpeggio or restate a C4 motif one octave higher.",
    ),
    (
        73,
        "C#5/Db5. Upper C#/Db; can lead toward D5 or carry an A-major third in a higher melody register.",
    ),
    (
        74,
        "D5. Upper D; can cap a D arpeggio or answer a D4 idea an octave higher.",
    ),
    (
        75,
        "D#5/Eb5. Upper Eb; can be a C-minor melodic target or descend chromatically toward D5.",
    ),
    (
        76,
        "E5. Upper E; can project a C-major chord tone or connect to F5 by a melodic semitone.",
    ),
    (
        77,
        "F5. Upper F; can mark a local F-related peak or a D-minor third before the line turns.",
    ),
    (
        78,
        "F#5/Gb5. Upper F#; can outline D-major harmony at the top of a figure or approach G5.",
    ),
    (
        79,
        "G5. Upper G; can extend a G-centered melody or complete a C-based rise to its fifth.",
    ),
    (
        80,
        "G#5/Ab5. Upper Ab/G#; can serve an Ab-related target or approach A5 from below.",
    ),
    (
        81,
        "A5. Upper A; can extend an A arpeggio or carry the third of F-major harmony above the accompaniment.",
    ),
    (
        82,
        "A#5/Bb5. Upper Bb; can form an Eb-related fifth or continue a Bb5-A5 descending semitone gesture.",
    ),
    (
        83,
        "B5. Upper B; can lead toward C6 or extend a G-major arpeggio to its high third.",
    ),
    (
        84,
        "C6. High C; can cap a C-based ascent or transpose an established C5 figure upward by an octave.",
    ),
    (
        85,
        "C#6/Db6. High C#/Db; can continue a high chromatic line or be a target within A-related harmony.",
    ),
    (
        86,
        "D6. High D; can extend a D octave figure or form a high fifth over G-related material.",
    ),
    (
        87,
        "D#6/Eb6. High Eb; can crown a C-minor arpeggio or turn downward through D6.",
    ),
    (
        88,
        "E6. High E; can continue an E octave ascent or give a C-major arpeggio a high-register third.",
    ),
    (
        89,
        "F6. High F; can be a local upper turning point or an F-related octave echo.",
    ),
    (
        90,
        "F#6/Gb6. High F#; can complete a D-major ascent or lead into a high G6 destination.",
    ),
    (
        91,
        "G6. High G; can culminate a G-based run or answer G5 with an octave transfer.",
    ),
    (
        92,
        "G#6/Ab6. High Ab/G#; can continue a chromatic climb or mark an Ab-related upper destination.",
    ),
    (
        93,
        "A6. High A; can carry an A-related peak or finish an octave ascent from A5.",
    ),
    (
        94,
        "A#6/Bb6. High Bb; can extend an Eb arpeggio to its fifth or turn a Bb-related high phrase.",
    ),
    (
        95,
        "B6. High B; can prepare C7 by semitone or cap a G-major arpeggio at its third.",
    ),
    (
        96,
        "C7. Very high C; select for a deliberate upper-register extension or the endpoint of a C octave ascent.",
    ),
    (
        97,
        "C#7/Db7. Very high C#/Db; can connect C7 to D7 in an established high chromatic figure.",
    ),
    (
        98,
        "D7. Very high D; can extend a D octave pattern or a high G-related arpeggio.",
    ),
    (
        99,
        "D#7/Eb7. Very high Eb; can be a C-minor arpeggio peak or a semitone approach to E7.",
    ),
    (
        100,
        "E7. Very high E; can crown a C-major figure or extend an established E octave pattern.",
    ),
    (
        101,
        "F7. Very high F; use for an F-related endpoint or a semitone continuation from E7.",
    ),
    (
        102,
        "F#7/Gb7. Very high F#; can outline a D-major peak or approach G7 in a high-register run.",
    ),
    (
        103,
        "G7. Very high G; can serve a deliberate G/C-related peak before a register retreat.",
    ),
    (
        104,
        "G#7/Ab7. Near the keyboard top; can extend Ab/G# material or approach A7 by semitone.",
    ),
    (
        105,
        "A7. High A near the keyboard limit; can conclude an A octave ascent or turn an upper figure.",
    ),
    (
        106,
        "A#7/Bb7. Near-top Bb; can extend a Bb/Eb-related gesture while leaving only B7 and C8 above it.",
    ),
    (
        107,
        "B7. Semitone below the highest piano key; can approach C8 or turn a near-top chromatic figure.",
    ),
    (
        108,
        "C8. Highest standard piano key; use for a deliberate C culmination or upper boundary of a run.",
    ),
    (
        109,
        "C#8/Db8. One semitone above the piano keyboard; requires an instrument supporting a higher extension.",
    ),
    (
        110,
        "D8. Two semitones above C8; outside standard piano range, usable only with extended instrument support.",
    ),
    (
        111,
        "D#8/Eb8. Nonstandard high Eb; choose only for a supported extension beyond the piano keyboard.",
    ),
    (
        112,
        "E8. Nonstandard high E, a major third above C8; requires extended instrument support.",
    ),
    (
        113,
        "F8. Above the piano keyboard; an extended F destination rather than a playable standard piano key.",
    ),
    (
        114,
        "F#8/Gb8. Nonstandard high F#, a tritone above C8; requires an extended instrument.",
    ),
    (
        115,
        "G8. Outside piano range; a high G extension, not the playable G7 an octave below.",
    ),
    (
        116,
        "G#8/Ab8. Nonstandard high Ab; use only where the instrument supports that register.",
    ),
    (
        117,
        "A8. One octave above A7 and above the piano limit; requires extended instrument support.",
    ),
    (
        118,
        "A#8/Bb8. Nonstandard high Bb; choose only for a deliberate, supported high-register extension.",
    ),
    (
        119,
        "B8. Outside piano range; can approach C9 only on an instrument supporting these extended pitches.",
    ),
    (
        120,
        "C9. One octave above the highest piano C; requires an instrument explicitly supporting this extension.",
    ),
    (
        121,
        "C#9/Db9. Nonstandard extreme C#/Db; usable only in the supported range of an extended instrument.",
    ),
    (
        122,
        "D9. Extreme high D outside the piano keyboard; not a substitute for a playable D-register melody.",
    ),
    (
        123,
        "D#9/Eb9. Extreme high Eb; requires explicit instrument support beyond the piano range.",
    ),
    (
        124,
        "E9. Extreme high E extension; use only if the target instrument supports this pitch.",
    ),
    (
        125,
        "F9. Above standard piano range; an extreme F destination with no corresponding standard piano key.",
    ),
    (
        126,
        "F#9/Gb9. Second-highest MIDI pitch; outside piano range and requires extended instrument support.",
    ),
    (
        127,
        "G9. Highest MIDI pitch; outside standard piano range and leaves no higher MIDI continuation.",
    ),
];

// Adjacent millisecond values have no intrinsic emotional or harmonic meaning.
// Exact ratios and explicitly labelled rounding explain when each duration fits.
const DURATION_OPTIONS: &[(u32, &str)] = &[
    (
        1,
        "1 ms. Shortest available event: 1000 attacks/second if repeated. Only for an intentional ultra-short event, not a rest or a piano pulse.",
    ),
    (
        2,
        "2 ms. Half of 4 ms; 500 attacks/second if repeated. Only for deliberate ultra-short timing, not an ordinary piano line.",
    ),
    (
        3,
        "3 ms. About 333.3 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        4,
        "4 ms. Half of 8 ms; a tightly packed event with no following gap. Do not confuse it with short articulation over a longer beat.",
    ),
    (
        5,
        "5 ms. About 200.0 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        6,
        "6 ms. About 166.7 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        7,
        "7 ms. About 142.9 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        8,
        "8 ms. Half of 16 ms; 125 attacks/second if repeated. Requires an intentional very brief event, not a normal sustained figure.",
    ),
    (
        9,
        "9 ms. About 111.1 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        10,
        "10 ms. About 100.0 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        11,
        "11 ms. About 90.9 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        12,
        "12 ms. About 83.3 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        13,
        "13 ms. About 76.9 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        14,
        "14 ms. About 71.4 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        15,
        "15 ms. About 66.7 attacks/second if repeated. For a deliberate ultra-short event, not an ordinary piano pulse.",
    ),
    (
        16,
        "16 ms. Half of 32 ms or a quarter of 64 ms. Use for a brief ornamental subdivision only if the surrounding timing supports it.",
    ),
    (
        17,
        "17 ms. One eighth of a 136 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        18,
        "18 ms. One eighth of a 144 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        19,
        "19 ms. One eighth of a 152 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        20,
        "20 ms. One eighth of a 160 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        21,
        "21 ms. One eighth of a 168 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        22,
        "22 ms. One eighth of a 176 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        23,
        "23 ms. One eighth of a 184 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        24,
        "24 ms. One eighth of a 192 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        25,
        "25 ms. Half of 50 ms or one fifth of 125 ms. Use for a brief subdivision of an established figure, not a new default pulse.",
    ),
    (
        26,
        "26 ms. One eighth of a 208 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        27,
        "27 ms. One eighth of a 216 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        28,
        "28 ms. One eighth of a 224 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        29,
        "29 ms. One eighth of a 232 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        30,
        "30 ms. One eighth of a 240 ms span. For a very brief ornamental burst, not assumed sustainable passagework.",
    ),
    (
        31,
        "31 ms. Rounded-down quarter of 125 ms (31.25 ms). Use only when that subdivision and its rounding fit the local rhythm.",
    ),
    (
        32,
        "32 ms. Double 16 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        33,
        "33 ms. Dotted 22 ms, or three 11 ms units. For that relative rhythmic extension.",
    ),
    (
        34,
        "34 ms. Double 17 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        35,
        "35 ms. Five 7 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        36,
        "36 ms. Dotted 24 ms, or three 12 ms units. For that relative rhythmic extension.",
    ),
    (
        37,
        "37 ms. A thirty-second at 202.70 BPM (296 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        38,
        "38 ms. Double 19 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        39,
        "39 ms. Dotted 26 ms, or three 13 ms units. For that relative rhythmic extension.",
    ),
    (
        40,
        "40 ms. One third of 120 ms or half of 80 ms. Select for the corresponding established triplet or binary subdivision.",
    ),
    (
        41,
        "41 ms. A thirty-second at 182.93 BPM (328 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        42,
        "42 ms. Dotted 28 ms, or three 14 ms units. For that relative rhythmic extension.",
    ),
    (
        43,
        "43 ms. A thirty-second at 174.42 BPM (344 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        44,
        "44 ms. Double 22 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        45,
        "45 ms. Dotted 30 ms, or three 15 ms units. For that relative rhythmic extension.",
    ),
    (
        46,
        "46 ms. Double 23 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        47,
        "47 ms. A thirty-second at 159.57 BPM (376 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        48,
        "48 ms. Dotted 32 ms, or three 16 ms units. For that relative rhythmic extension.",
    ),
    (
        49,
        "49 ms. A thirty-second at 153.06 BPM (392 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        50,
        "50 ms. Half of 100 ms or one fifth of 250 ms. Select for binary or quintuplet subdivision when that grouping is intended.",
    ),
    (
        51,
        "51 ms. Dotted 34 ms, or three 17 ms units. For that relative rhythmic extension.",
    ),
    (
        52,
        "52 ms. Double 26 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        53,
        "53 ms. A thirty-second at 141.51 BPM (424 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        54,
        "54 ms. Dotted 36 ms, or three 18 ms units. For that relative rhythmic extension.",
    ),
    (
        55,
        "55 ms. Five 11 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        56,
        "56 ms. Double 28 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        57,
        "57 ms. Dotted 38 ms, or three 19 ms units. For that relative rhythmic extension.",
    ),
    (
        58,
        "58 ms. Double 29 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        59,
        "59 ms. A thirty-second at 127.12 BPM (472 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        60,
        "60 ms. Dotted 40 ms, or three 20 ms units. For that relative rhythmic extension.",
    ),
    (
        61,
        "61 ms. A thirty-second at 122.95 BPM (488 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        62,
        "62 ms. Rounded-down half of 125 ms. A 62+63 ms pair preserves the 125 ms span when integer rounding is needed.",
    ),
    (
        63,
        "63 ms. Rounded-up half of 125 ms. Pairing with 62 ms preserves 125 ms; use only for that intended subdivision.",
    ),
    (
        64,
        "64 ms. Half of 128 ms or a quarter of a 256 ms beat. Use for that exact grid rather than silently replacing a 62.5 ms subdivision.",
    ),
    (
        65,
        "65 ms. Five 13 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        66,
        "66 ms. Dotted 44 ms, or three 22 ms units. For that relative rhythmic extension.",
    ),
    (
        67,
        "67 ms. A sixteenth at 223.88 BPM (268 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        68,
        "68 ms. Double 34 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        69,
        "69 ms. Dotted 46 ms, or three 23 ms units. For that relative rhythmic extension.",
    ),
    (
        70,
        "70 ms. Double 35 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        71,
        "71 ms. A sixteenth at 211.27 BPM (284 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        72,
        "72 ms. Dotted 48 ms, or three 24 ms units. For that relative rhythmic extension.",
    ),
    (
        73,
        "73 ms. A sixteenth at 205.48 BPM (292 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        74,
        "74 ms. Double 37 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        75,
        "75 ms. Dotted counterpart of 50 ms, or one third of 225 ms. Use when the phrase calls for that longer-shorter relationship.",
    ),
    (
        76,
        "76 ms. Double 38 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        77,
        "77 ms. A sixteenth at 194.81 BPM (308 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        78,
        "78 ms. Dotted 52 ms, or three 26 ms units. For that relative rhythmic extension.",
    ),
    (
        79,
        "79 ms. A sixteenth at 189.87 BPM (316 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        80,
        "80 ms. One third of 240 ms or half of 160 ms. Choose to preserve the corresponding rhythmic grouping.",
    ),
    (
        81,
        "81 ms. Dotted 54 ms, or three 27 ms units. For that relative rhythmic extension.",
    ),
    (
        82,
        "82 ms. Double 41 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        83,
        "83 ms. Rounded-down third of 250 ms. The pattern 83+83+84 ms totals 250 ms when that triplet subdivision is intended.",
    ),
    (
        84,
        "84 ms. Completes 83+83+84 ms to 250 ms. Select for that rounded triplet position, not an unrelated timing fluctuation.",
    ),
    (
        85,
        "85 ms. Five 17 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        86,
        "86 ms. Double 43 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        87,
        "87 ms. Dotted 58 ms, or three 29 ms units. For that relative rhythmic extension.",
    ),
    (
        88,
        "88 ms. Double 44 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        89,
        "89 ms. A sixteenth at 168.54 BPM (356 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        90,
        "90 ms. Dotted 60 ms, or three 30 ms units. For that relative rhythmic extension.",
    ),
    (
        91,
        "91 ms. A sixteenth at 164.84 BPM (364 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        92,
        "92 ms. Double 46 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        93,
        "93 ms. Dotted 62 ms, or three 31 ms units. For that relative rhythmic extension.",
    ),
    (
        94,
        "94 ms. Double 47 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        95,
        "95 ms. Five 19 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        96,
        "96 ms. Three 32 ms units, or dotted 64 ms. Select when that grouping extends the established smaller unit.",
    ),
    (
        97,
        "97 ms. A sixteenth at 154.64 BPM (388 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        98,
        "98 ms. Double 49 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        99,
        "99 ms. Dotted 66 ms, or three 33 ms units. For that relative rhythmic extension.",
    ),
    (
        100,
        "100 ms. Two 50 ms units or one fifth of a 500 ms beat. Use when this binary grouping or quintuplet subdivision fits the context.",
    ),
    (
        101,
        "101 ms. A sixteenth at 148.51 BPM (404 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        102,
        "102 ms. Dotted 68 ms, or three 34 ms units. For that relative rhythmic extension.",
    ),
    (
        103,
        "103 ms. A sixteenth at 145.63 BPM (412 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        104,
        "104 ms. Double 52 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        105,
        "105 ms. Dotted 70 ms, or three 35 ms units. For that relative rhythmic extension.",
    ),
    (
        106,
        "106 ms. Double 53 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        107,
        "107 ms. A sixteenth at 140.19 BPM (428 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        108,
        "108 ms. Dotted 72 ms, or three 36 ms units. For that relative rhythmic extension.",
    ),
    (
        109,
        "109 ms. A sixteenth at 137.61 BPM (436 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        110,
        "110 ms. Double 55 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        111,
        "111 ms. Dotted 74 ms, or three 37 ms units. For that relative rhythmic extension.",
    ),
    (
        112,
        "112 ms. Double 56 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        113,
        "113 ms. A sixteenth at 132.74 BPM (452 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        114,
        "114 ms. Dotted 76 ms, or three 38 ms units. For that relative rhythmic extension.",
    ),
    (
        115,
        "115 ms. Five 23 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        116,
        "116 ms. Double 58 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        117,
        "117 ms. Dotted 78 ms, or three 39 ms units. For that relative rhythmic extension.",
    ),
    (
        118,
        "118 ms. Double 59 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        119,
        "119 ms. A sixteenth at 126.05 BPM (476 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        120,
        "120 ms. Dotted 80 ms, or three 40 ms units. For that relative rhythmic extension.",
    ),
    (
        121,
        "121 ms. A sixteenth at 123.97 BPM (484 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        122,
        "122 ms. Double 61 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        123,
        "123 ms. Dotted 82 ms, or three 41 ms units. For that relative rhythmic extension.",
    ),
    (
        124,
        "124 ms. Double 62 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        125,
        "125 ms. Half of 250 ms, or a sixteenth at 120 BPM. Choose only if that established or intended pulse supports this subdivision.",
    ),
    (
        126,
        "126 ms. Dotted 84 ms, or three 42 ms units. For that relative rhythmic extension.",
    ),
    (
        127,
        "127 ms. A sixteenth at 118.11 BPM (508 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        128,
        "128 ms. Two 64 ms units or four 32 ms units. Preserve this grid when it is intentional; it differs from a 125 ms subdivision.",
    ),
    (
        129,
        "129 ms. Dotted 86 ms, or three 43 ms units. For that relative rhythmic extension.",
    ),
    (
        130,
        "130 ms. Double 65 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        131,
        "131 ms. A sixteenth at 114.50 BPM (524 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        132,
        "132 ms. Dotted 88 ms, or three 44 ms units. For that relative rhythmic extension.",
    ),
    (
        133,
        "133 ms. A sixteenth at 112.78 BPM (532 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        134,
        "134 ms. Double 67 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        135,
        "135 ms. Dotted 90 ms, or three 45 ms units. For that relative rhythmic extension.",
    ),
    (
        136,
        "136 ms. Double 68 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        137,
        "137 ms. A sixteenth at 109.49 BPM (548 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        138,
        "138 ms. Dotted 92 ms, or three 46 ms units. For that relative rhythmic extension.",
    ),
    (
        139,
        "139 ms. A sixteenth at 107.91 BPM (556 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        140,
        "140 ms. Double 70 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        141,
        "141 ms. Dotted 94 ms, or three 47 ms units. For that relative rhythmic extension.",
    ),
    (
        142,
        "142 ms. Double 71 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        143,
        "143 ms. A sixteenth at 104.90 BPM (572 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        144,
        "144 ms. Dotted 96 ms, or three 48 ms units. For that relative rhythmic extension.",
    ),
    (
        145,
        "145 ms. Five 29 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        146,
        "146 ms. Double 73 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        147,
        "147 ms. Dotted 98 ms, or three 49 ms units. For that relative rhythmic extension.",
    ),
    (
        148,
        "148 ms. Double 74 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        149,
        "149 ms. A sixteenth at 100.67 BPM (596 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        150,
        "150 ms. Dotted 100 ms or three 50 ms units. Choose when prolonging that rhythmic unit or completing its three-part grouping.",
    ),
    (
        151,
        "151 ms. A sixteenth at 99.34 BPM (604 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        152,
        "152 ms. Double 76 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        153,
        "153 ms. Dotted 102 ms, or three 51 ms units. For that relative rhythmic extension.",
    ),
    (
        154,
        "154 ms. Double 77 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        155,
        "155 ms. Five 31 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        156,
        "156 ms. Dotted 104 ms, or three 52 ms units. For that relative rhythmic extension.",
    ),
    (
        157,
        "157 ms. A sixteenth at 95.54 BPM (628 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        158,
        "158 ms. Double 79 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        159,
        "159 ms. Dotted 106 ms, or three 53 ms units. For that relative rhythmic extension.",
    ),
    (
        160,
        "160 ms. Two 80 ms units or four 40 ms units. Select when combining those established subdivisions into one note.",
    ),
    (
        161,
        "161 ms. A sixteenth at 93.17 BPM (644 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        162,
        "162 ms. Dotted 108 ms, or three 54 ms units. For that relative rhythmic extension.",
    ),
    (
        163,
        "163 ms. A sixteenth at 92.02 BPM (652 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        164,
        "164 ms. Double 82 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        165,
        "165 ms. Dotted 110 ms, or three 55 ms units. For that relative rhythmic extension.",
    ),
    (
        166,
        "166 ms. Rounded-down third of a 500 ms beat. With 167+167 ms it completes 500 ms; only use for that intended triplet grid.",
    ),
    (
        167,
        "167 ms. Rounded-up third of a 500 ms beat. A 166+167+167 ms group preserves that beat without cumulative rounding drift.",
    ),
    (
        168,
        "168 ms. Dotted 112 ms, or three 56 ms units. For that relative rhythmic extension.",
    ),
    (
        169,
        "169 ms. A sixteenth at 88.76 BPM (676 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        170,
        "170 ms. Double 85 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        171,
        "171 ms. Dotted 114 ms, or three 57 ms units. For that relative rhythmic extension.",
    ),
    (
        172,
        "172 ms. Double 86 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        173,
        "173 ms. A sixteenth at 86.71 BPM (692 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        174,
        "174 ms. Dotted 116 ms, or three 58 ms units. For that relative rhythmic extension.",
    ),
    (
        175,
        "175 ms. Five 35 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        176,
        "176 ms. Double 88 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        177,
        "177 ms. Dotted 118 ms, or three 59 ms units. For that relative rhythmic extension.",
    ),
    (
        178,
        "178 ms. Double 89 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        179,
        "179 ms. A sixteenth at 83.80 BPM (716 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        180,
        "180 ms. Dotted 120 ms, or three 60 ms units. For that relative rhythmic extension.",
    ),
    (
        181,
        "181 ms. A sixteenth at 82.87 BPM (724 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        182,
        "182 ms. Double 91 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        183,
        "183 ms. Dotted 122 ms, or three 61 ms units. For that relative rhythmic extension.",
    ),
    (
        184,
        "184 ms. Double 92 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        185,
        "185 ms. Five 37 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        186,
        "186 ms. Dotted 124 ms, or three 62 ms units. For that relative rhythmic extension.",
    ),
    (
        187,
        "187 ms. Rounded-down 187.5 ms: dotted 125 ms. Paired with 188 ms it totals 375 ms when that dotted subdivision is intended.",
    ),
    (
        188,
        "188 ms. Rounded-up 187.5 ms: dotted 125 ms. Pairing with 187 ms preserves 375 ms; do not add it as arbitrary jitter.",
    ),
    (
        189,
        "189 ms. Dotted 126 ms, or three 63 ms units. For that relative rhythmic extension.",
    ),
    (
        190,
        "190 ms. Double 95 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        191,
        "191 ms. A sixteenth at 78.53 BPM (764 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        192,
        "192 ms. Three 64 ms units or dotted 128 ms. Use to extend the corresponding established rhythmic figure.",
    ),
    (
        193,
        "193 ms. A sixteenth at 77.72 BPM (772 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        194,
        "194 ms. Double 97 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        195,
        "195 ms. Dotted 130 ms, or three 65 ms units. For that relative rhythmic extension.",
    ),
    (
        196,
        "196 ms. Double 98 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        197,
        "197 ms. A sixteenth at 76.14 BPM (788 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        198,
        "198 ms. Dotted 132 ms, or three 66 ms units. For that relative rhythmic extension.",
    ),
    (
        199,
        "199 ms. A sixteenth at 75.38 BPM (796 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        200,
        "200 ms. Double 100 ms or four 50 ms units. Select for a longer attack interval on that grid, not necessarily a phrase ending.",
    ),
    (
        201,
        "201 ms. Dotted 134 ms, or three 67 ms units. For that relative rhythmic extension.",
    ),
    (
        202,
        "202 ms. Double 101 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        203,
        "203 ms. A sixteenth at 73.89 BPM (812 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        204,
        "204 ms. Dotted 136 ms, or three 68 ms units. For that relative rhythmic extension.",
    ),
    (
        205,
        "205 ms. Five 41 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        206,
        "206 ms. Double 103 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        207,
        "207 ms. Dotted 138 ms, or three 69 ms units. For that relative rhythmic extension.",
    ),
    (
        208,
        "208 ms. Double 104 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        209,
        "209 ms. A sixteenth at 71.77 BPM (836 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        210,
        "210 ms. Dotted 140 ms, or three 70 ms units. For that relative rhythmic extension.",
    ),
    (
        211,
        "211 ms. A sixteenth at 71.09 BPM (844 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        212,
        "212 ms. Double 106 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        213,
        "213 ms. Dotted 142 ms, or three 71 ms units. For that relative rhythmic extension.",
    ),
    (
        214,
        "214 ms. Double 107 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        215,
        "215 ms. Five 43 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        216,
        "216 ms. Dotted 144 ms, or three 72 ms units. For that relative rhythmic extension.",
    ),
    (
        217,
        "217 ms. A sixteenth at 69.12 BPM (868 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        218,
        "218 ms. Double 109 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        219,
        "219 ms. Dotted 146 ms, or three 73 ms units. For that relative rhythmic extension.",
    ),
    (
        220,
        "220 ms. Double 110 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        221,
        "221 ms. A sixteenth at 67.87 BPM (884 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        222,
        "222 ms. Dotted 148 ms, or three 74 ms units. For that relative rhythmic extension.",
    ),
    (
        223,
        "223 ms. A sixteenth at 67.26 BPM (892 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        224,
        "224 ms. Double 112 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        225,
        "225 ms. Dotted 150 ms or three 75 ms units. Use when that relative extension completes the rhythmic gesture.",
    ),
    (
        226,
        "226 ms. Double 113 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        227,
        "227 ms. A sixteenth at 66.08 BPM (908 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        228,
        "228 ms. Dotted 152 ms, or three 76 ms units. For that relative rhythmic extension.",
    ),
    (
        229,
        "229 ms. A sixteenth at 65.50 BPM (916 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        230,
        "230 ms. Double 115 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        231,
        "231 ms. Dotted 154 ms, or three 77 ms units. For that relative rhythmic extension.",
    ),
    (
        232,
        "232 ms. Double 116 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        233,
        "233 ms. A sixteenth at 64.38 BPM (932 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        234,
        "234 ms. Dotted 156 ms, or three 78 ms units. For that relative rhythmic extension.",
    ),
    (
        235,
        "235 ms. Five 47 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        236,
        "236 ms. Double 118 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        237,
        "237 ms. Dotted 158 ms, or three 79 ms units. For that relative rhythmic extension.",
    ),
    (
        238,
        "238 ms. Double 119 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        239,
        "239 ms. A sixteenth at 62.76 BPM (956 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        240,
        "240 ms. Three 80 ms units or double 120 ms. Fits those compound or binary groupings; it is not interchangeable with 250 ms.",
    ),
    (
        241,
        "241 ms. A sixteenth at 62.24 BPM (964 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        242,
        "242 ms. Double 121 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        243,
        "243 ms. Dotted 162 ms, or three 81 ms units. For that relative rhythmic extension.",
    ),
    (
        244,
        "244 ms. Double 122 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        245,
        "245 ms. Five 49 ms units. Select to complete that five-unit span on the established rhythmic grid.",
    ),
    (
        246,
        "246 ms. Dotted 164 ms, or three 82 ms units. For that relative rhythmic extension.",
    ),
    (
        247,
        "247 ms. A sixteenth at 60.73 BPM (988 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        248,
        "248 ms. Double 124 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        249,
        "249 ms. Dotted 166 ms, or three 83 ms units. For that relative rhythmic extension.",
    ),
    (
        250,
        "250 ms. Double 125 ms, or an eighth at 120 BPM. Select when this pulse relationship fits; it is not an opening or ending default.",
    ),
    (
        251,
        "251 ms. A sixteenth at 59.76 BPM (1004 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        252,
        "252 ms. Dotted 168 ms, or three 84 ms units. For that relative rhythmic extension.",
    ),
    (
        253,
        "253 ms. A sixteenth at 59.29 BPM (1012 ms quarter-note beat). For that specific subdivision and pulse.",
    ),
    (
        254,
        "254 ms. Double 127 ms. Combines two of those established subdivisions into one note without changing the pulse.",
    ),
    (
        255,
        "255 ms. Longest available event; three 85 ms units. Choose when that timing fits; longer holds cannot be represented by this choice.",
    ),
];

pub fn get_note_options() -> BTreeMap<String, String> {
    NOTE_OPTIONS
        .iter()
        .map(|(midi, description)| (midi.to_string(), (*description).to_string()))
        .collect()
}

pub fn get_duration_options() -> BTreeMap<String, String> {
    DURATION_OPTIONS
        .iter()
        .map(|(duration, description)| (duration.to_string(), (*description).to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitch_choices_preserve_the_midi_range_and_label_each_key_correctly() {
        let options = get_note_options();
        assert_eq!(NOTE_OPTIONS.len(), 128);
        assert_eq!(options.len(), 128, "duplicate pitch keys would be lost");
        let pitch_classes = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];

        for midi in 0..=127 {
            let description = &options[&midi.to_string()];
            let label = description.split(['/', '.']).next().unwrap();
            let expected = format!("{}{}", pitch_classes[midi % 12], midi as i32 / 12 - 1);
            assert_eq!(label, expected, "incorrect label for MIDI {midi}");
        }
    }

    #[test]
    fn duration_choices_preserve_every_allowed_millisecond_value() {
        let options = get_duration_options();
        assert_eq!(DURATION_OPTIONS.len(), 255);
        assert_eq!(options.len(), 255, "duplicate duration keys would be lost");
        assert!(!options.contains_key("0"));
        assert!(!options.contains_key("256"));

        for duration in 1..=255 {
            let description = &options[&duration.to_string()];
            assert!(description.starts_with(&format!("{duration} ms. ")));
        }
    }
}
