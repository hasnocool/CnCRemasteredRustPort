// The declaration `TRACKER.CPP`'s one live function needs.
//
// `REDALERT/FUNCTION.H:982` declares it as
// `void Detach_This_From_All(TARGET target, bool all=true);`. The umbrella is
// routed at `trackerstub.h`, the way the other extracted units route it.
#ifndef TRACKER_H
#define TRACKER_H

#include "trackerstub.h"

void Detach_This_From_All(TARGET target, bool all = true);

#endif
