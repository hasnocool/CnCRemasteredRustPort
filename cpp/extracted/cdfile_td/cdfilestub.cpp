// The `function.h` closure `TIBERIANDAWN/CDFILE.CPP` reaches beyond the base.
//
// `Set_Search_Drives` probes a `?:` path with `Get_CD_Index`, the drive scan
// declared in `EXTERNS.H:389`. The scan is not in the unit's closure; the
// shipped harness has no CD, which is what `-1` means here. Both halves of the
// differential harness compile this file (C++) or the same answer (Rust).
#include "cdfilestub.h"

int Get_CD_Index(int, int)
{
	return(-1);
}
