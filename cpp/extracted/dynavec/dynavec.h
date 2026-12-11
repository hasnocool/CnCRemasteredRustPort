// Extraction shim for `REDALERT/DYNAVEC.CPP`.
//
// The shipped source has no `DYNAVEC.H`: the `DynamicVectorClass`
// declaration lives in `REDALERT/VECTOR.H` (the vector unit), and every
// `DynamicVectorClass<T>` definition in `DYNAVEC.CPP` is inside
// `#if (0)` (`DYNAVEC.CPP:40-300`). Measured with
// `tools/measure_units.py REDALERT/DYNAVEC.CPP`: **0 own live lines**,
// class set `[]`. This shim therefore declares nothing; it only carries
// the K1 include point at `dynavecstub.h`, whose closure is empty.
#ifndef DYNAVEC_H
#define DYNAVEC_H
#include "dynavecstub.h"

#endif
