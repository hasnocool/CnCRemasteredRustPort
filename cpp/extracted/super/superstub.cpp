// The two definitions the `super` closure needs, and only those.
//
// `superstub.h` declares them; the module's own source and the differential
// harness both link against this file, so the shipped class's reads of `Frame`
// and its calls to `Speak` have one definition.
#include "superstub.h"

/* `JSHELL.H`'s process-wide frame counter. `CONQUER.CPP` increments it once per
** frame; here the harness does, so the countdown can be walked tick by tick. */
int Frame = 0;

/* The EVA voice the module last spoke. The shipped `Speak` hands the voice to
** the audio system; what this unit is responsible for is *which* voice, so the
** recorder keeps exactly that. The initial value is outside every `VoxType`
** so "nothing spoken yet" is distinguishable from `VOX_NONE`. */
int Super_Last_Speak = -128;

void Speak(VoxType voice)
{
	Super_Last_Speak = (int)voice;
}
