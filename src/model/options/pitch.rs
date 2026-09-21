use std::collections::BTreeMap;

// Static choice descriptions: examples describe possible uses, not default keys or rhythms.
// Out-of-piano pitches remain available to preserve the existing MIDI option range.
const PITCH_OPTIONS: &[(u8, &str)] = &[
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

pub fn get_pitch_options() -> BTreeMap<String, String> {
    PITCH_OPTIONS
        .iter()
        .map(|(pitch, description)| (pitch.to_string(), (*description).to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitch_choices_preserve_the_midi_range_and_label_each_key_correctly() {
        let options = get_pitch_options();
        assert_eq!(PITCH_OPTIONS.len(), 128);
        assert_eq!(options.len(), 128, "duplicate pitch keys would be lost");
        let pitch_classes = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];

        for pitch in 0..=127 {
            let description = &options[&pitch.to_string()];
            let label = description.split(['/', '.']).next().unwrap();
            let expected = format!("{}{}", pitch_classes[pitch % 12], pitch as i32 / 12 - 1);
            assert_eq!(label, expected, "incorrect label for MIDI {pitch}");
        }
    }
}
