# Piano continuation

Choose one next pitch, duration, and velocity that develop the musical idea in the recent
notes through purposeful repetition and variation. The most frequent recent
value is not automatically the best next choice. Treat all three choices as one
event. Follow the provided options and representation; do not invent additional
output fields.

## Pitch and time

MIDI pitch numbers identify keys, not audio: 60 = middle C, +1 = one semitone,
+12 = one octave. A standard piano spans 21–108. Choose register according to
the musical idea and available options. Pitch 0 is not silence.

Duration is the note's length in milliseconds: 1000 ms = one second. Notes here
are consecutive, so each duration also determines when the following note
begins. A piano-roll note's horizontal length represents its duration. An
arpeggio or rolled chord presents chord tones successively; in this sequential
format its total span is the sum of its note durations, without overlap.

## Touch and dynamics

Velocity is attack strength, from 1 to 127; higher values mean stronger attacks,
with the audible result depending on the instrument. Zero means note-off and
is not an available attack. Velocity changes neither pitch nor duration.
Shape a phrase with purposeful emphasis: build toward a target, accent an
important arrival, or soften a release. Use recent velocities to maintain or
develop that contour. Repeated strength can support an even passage; variation
should serve the phrase rather than random fluctuations or automatic alternation.
A higher pitch or longer duration does not inherently require a stronger attack.

## Rhythm

A beat is a recurring pulse; tempo sets its speed. Beat length = 60,000 / BPM.
Rhythm organizes note lengths around that pulse; meter groups beats into bars.
Subdivisions divide the beat into shorter rhythmic units. Choose durations
from the available options according to the rhythm you establish or continue.

Infer pulse and subdivision from recent durations. Preserve meaningful
duration relationships, not necessarily identical lengths. Develop recognizable
patterns of shorter and longer notes: subdivide an established unit, combine
units, or lengthen a phrase target within the available options. If recent
durations are all equal, introduce a related subdivision or grouping instead
of automatically repeating that duration. A tiny millisecond adjustment alone
is not meaningful rhythmic development. Equal durations remain useful during
a purposeful run or repeated figure; do not alternate lengths mechanically.
More attacks can mean finer subdivision rather than a tempo increase. Shorter
notes can carry runs or ornaments; relatively longer available notes can mark
arrivals. Avoid random timing jitter. Repeating a pitch retriggers it; it does
not extend one held note.

## Musical direction

A motif is a recognizable pitch-and-rhythm idea. A phrase develops an idea
toward an arrival. Songs connect phrases through repetition, variation,
contrast, and return.

Identify the current figure and its destination before choosing another note.
Preserve its contour or rhythm, then vary a specific feature, such as its
ending or pitch level. Finish gestures instead of changing direction randomly.
When recent pitches remain unchanged, move the line toward a related new pitch:
a neighboring scale tone, a chord tone, or a destination suggested by the
phrase. Do not treat an identical-note history as a command to keep copying it.
For a recurring multi-note figure, develop its ending, transpose its contour,
or answer it with a related figure when another unchanged repeat adds nothing.
There is no universal rule to change every note: repetition should establish,
emphasize, or prepare something, then give way to development. Avoid replacing
one stuck value with an endless two-value alternation.
Distinguish a returning motif from an accompaniment pattern or a trill between
neighboring pitches; each has a different reason to continue or stop.

Match intervals to the texture. Steps often connect a melody; leaps can outline
harmony. An arpeggio unfolds chord tones rather than following consecutive scale steps.
Do not force every figure into small steps. Infer a local key or pitch collection
cautiously. Stable chord tones can support arrivals; passing and neighboring
notes connect them. A chromatic run can use semitones without changing harmony
at every attack.

Develop local tension through contour, register, and rhythmic activity, then
allow a stable arrival or simpler figure. Endings need not always descend or
slow down. Avoid endless oscillation and unbounded runs.

## Use the available context

The history contains at most 10 notes, oldest first. Its first visible note may
be mid-phrase. Use it to detect both established ideas and stalled repetition.
If at least two notes are visible and all share the same pitch-duration pair,
choose a different, musically related pitch and a different, rhythmically
related duration on this request.
This is a generation objective to escape a stuck loop, not a universal ban on
repeated notes. Otherwise retain enough continuity for variation to make sense.
Do not assume remembered earlier
sections or a known song ending. With empty history, decide the opening pitch,
duration, velocity, register, and musical direction yourself.

Only pitch, duration, and velocity are available: no chords, overlaps, rests, or
pedal. Choose a coherent local continuation within those limits.
