// The W95TRACE closure carries no behaviour beyond the stub header:
// the unit's only live function has an empty body (its implementation
// is `#if 0`). This TU exists so the extraction's translation-unit
// order (stub first, unit last) matches the other units' pipeline.
#include "w95tracestub.h"
