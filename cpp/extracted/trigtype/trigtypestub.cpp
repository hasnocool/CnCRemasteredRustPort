// The state the `trigtype` closure keeps out of the translation.
//
// `TRIGTYPE.CPP` reaches the two INI-format/global counters and the two
// heaps through `function.h`/`EXTERNS.H`. They are defined here so the
// shipped `trigtype.cpp` translation unit and the differential harness
// share one instance in the C++ build; the Rust side carries the
// equivalent state in `rust/cnc_trigtype/src/lib.rs`.
#include "trigtype.h"

int NewINIFormat = 0;

TeamHeap TeamTypes;
TriggerHeap TriggerTypes;
