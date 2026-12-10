// The harness-driven surface for the monoc extraction: the
// `Text_String` table and the monochrome RAM backing store. The Rust
// side spells the same two tables in `rust/cnc_monoc/src/lib.rs`, so
// the differential harness drives one semantics on both sides.
#include "monocstub.h"

namespace {

unsigned char pages[16][4000];
char const *text_table[4096];

} // namespace

char const *Text_String(int string)
{
	if (string < 0 || string >= 4096 || !text_table[string]) {
		return "";
	}
	return text_table[string];
}

void MonoStub_Set_Text_String(int id, char const *text)
{
	if (id >= 0 && id < 4096) {
		text_table[id] = text;
	}
}

void MonoStub_Clear_Text_Strings(void)
{
	memset(text_table, 0, sizeof(text_table));
}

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
