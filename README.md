# Beatmaster

An experiment in generating music from natural-language prompts using TypeSafe AI's Jev. The goal is cheap music generation that keeps the music editable: users should be able to change notes, isolate or remove instruments, add new instruments, and extend a recording.

The output so far was very quiet and did not sound like convincing music. There was little meaningful variation: notes oscillated or gradually climbed, and velocity stayed unchanged. The main thing I haven't cracked is getting the engine to establish a rhythm and follow a motif while developing it into good music.

The current generator is also too expensive for the original goal. A major cost is repeatedly sending long lists of options describing what each note or value means and when to use it. Those descriptions have not produced the musical behavior I hoped for. That cost needs to come down.

One direction I may revisit is using another inexpensive LLM to create a compact plan or a pattern containing a motif and rhythm, then having Jev do the ongoing generation while following that plan. The plan would hold the music together and remain useful when a user wants to extend it. Both creating the plan cheaply and making the generator reliably follow it are still unsolved.

I still believe this is worth exploring, though it may need a different approach. This experiment hasn't made that work yet, but I want to pursue the question further.

Because what is music? Other then a decision on which note to play next
