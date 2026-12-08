// The recorder's storage: the two globals `bmp8stub.h` declares and the module
// fills. They are here rather than in the header so the header stays a pure
// spelling of the Windows surface, and so a second translation unit in the same
// program does not get a second copy.
#include "bmp8stub.h"

/// Every `ReadFile` the module made, the palette it built and the DIB header it
/// handed the GDI.
Bmp8Recorder bmp8_recorder = {};

/// Whether the recorder is armed. `bmp8_fopen` sets it on the first file call.
int bmp8_recorder_inited = 0;

/// Clear the recorder and re-arm it, so the next load's record is its own.
///
/// The recorder is a process-wide pair, exactly as the C++ global it stands for
/// is, and it accumulates across loads. The differential harness resets it
/// between its sections, the way its Rust counterpart does.
void bmp8_reset_recorder(void)
{
	memset(&bmp8_recorder, 0, sizeof(bmp8_recorder));
	bmp8_recorder_inited = 1;
}
