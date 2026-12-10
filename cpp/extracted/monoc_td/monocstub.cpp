// The harness-driven surface for the monoc_td extraction: the
// monochrome RAM backing store. The Rust side spells the same
// table in `rust/cnc_monoc_td/src/lib.rs`, so the differential
// harness drives one semantics on both sides.
#include "monocstub.h"

namespace {

unsigned char pages[16][4000];

} // namespace

void *MonoStub_Page(int page)
{
	return pages[page];
}

unsigned char *MonoStub_Page_Data(int page)
{
	return pages[page];
}

void MonoStub_Reset_Pages(void)
{
	memset(pages, 0, sizeof(pages));
}
