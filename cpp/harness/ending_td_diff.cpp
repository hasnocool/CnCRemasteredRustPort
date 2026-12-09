// Differential harness for the Tiberian Dawn ending screens.
//
// The C++ side is the shipped `ENDING.CPP` over the closure stub; the Rust
// side is `rust/cnc_ending_td`. Both are driven with the same script -- the
// temple flag, the trailer probe, the countdown length, the keyboard queue and
// the queued mouse position -- and both record what they asked the movie,
// palette, buffer, sample, input and file layers to do. Every recorded event
// is checked against the other side, and the shipped selection arithmetic and
// movie names are pinned on the C++ side as well.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/ending_td/ending_tdstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] EventRecord` in that crate.

#include "ending.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in ending_tdstub.cpp) ----------------------

struct CNC_Ending_Record {
	int Calls;
	int Op[1200];
	long long A[1200][10];
	char Text[1200][40];
};

extern "C" const CNC_Ending_Record *CNC_Ending_Record_Get(void);
extern "C" void CNC_Ending_Record_Reset(void);
extern "C" void CNC_Ending_Script(int temple_ioned, int trailer_available,
	int clock_ticks, int keyboard_false_calls, int kanefinl_playing,
	int loopie6m_playing, int key, int mouse_x, int mouse_y);

// --- the Rust recorder (`EventRecord`) ------------------------------------

struct RustEndingRecord {
	int32_t Calls;
	int32_t Op[1200];
	int64_t A[1200][10];
	uint8_t Text[1200][40];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void cnc_ending_td_gdi_ending(void);
void cnc_ending_td_nod_ending(void);
const RustEndingRecord *cnc_ending_td_record(void);
void cnc_ending_td_record_reset(void);
void cnc_ending_td_script(int temple_ioned, int trailer_available,
	int clock_ticks, int keyboard_false_calls, int kanefinl_playing,
	int loopie6m_playing, int key, int mouse_x, int mouse_y);
int cnc_ending_td_get_font_x_spacing(void);
int cnc_ending_td_get_preserve_vqa(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct Snapshot {
	int calls;
	int op[1200];
	long long a[1200][10];
	char text[1200][40];
};

Snapshot from_cpp(void)
{
	const CNC_Ending_Record *r = CNC_Ending_Record_Get();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->Calls;
	for (int i = 0; i < 1200; i++) {
		s.op[i] = r->Op[i];
		for (int j = 0; j < 10; j++) {
			s.a[i][j] = r->A[i][j];
		}
		std::memcpy(s.text[i], r->Text[i], 40);
	}
	return s;
}

Snapshot from_rust(void)
{
	const RustEndingRecord *r = cnc_ending_td_record();
	Snapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->Calls;
	for (int i = 0; i < 1200; i++) {
		s.op[i] = r->Op[i];
		for (int j = 0; j < 10; j++) {
			s.a[i][j] = r->A[i][j];
		}
		std::memcpy(s.text[i], r->Text[i], 40);
	}
	return s;
}

void check_eq(long long expected, long long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %lld, got %lld)\n",
			case_index, what, expected, actual);
	}
}

void check_true(bool value, const char *what)
{
	checks++;
	if (!value) {
		failures++;
		std::printf("FAIL case %d: %s\n", case_index, what);
	}
}

void check_snapshot_same(const Snapshot &cpp, const Snapshot &rust)
{
	check_eq(cpp.calls, rust.calls, "event count agrees");
	int n = cpp.calls < rust.calls ? cpp.calls : rust.calls;
	for (int i = 0; i < n; i++) {
		check_eq(cpp.op[i], rust.op[i], "event op agrees");
		for (int j = 0; j < 10; j++) {
			check_eq(cpp.a[i][j], rust.a[i][j], "event argument agrees");
		}
		check_true(std::memcmp(cpp.text[i], rust.text[i], 40) == 0,
			"event text agrees");
	}
}

void apply_script(int temple, int trailer, int clock, int false_calls,
	int kanefinl, int loopie, int key, int mouse_x, int mouse_y)
{
	CNC_Ending_Script(temple, trailer, clock, false_calls, kanefinl,
		loopie, key, mouse_x, mouse_y);
	cnc_ending_td_script(temple, trailer, clock, false_calls, kanefinl,
		loopie, key, mouse_x, mouse_y);
	CNC_Ending_Record_Reset();
	cnc_ending_td_record_reset();
}

Snapshot run_gdi(int temple, int trailer, int clock)
{
	apply_script(temple, trailer, clock, 1, 0, 1, KN_LMOUSE, 400, 250);
	GDI_Ending();
	cnc_ending_td_gdi_ending();

	Snapshot cpp = from_cpp();
	Snapshot rust = from_rust();
	check_snapshot_same(cpp, rust);
	check_eq(FontXSpacing, cnc_ending_td_get_font_x_spacing(), "FontXSpacing agrees");
	check_eq(PreserveVQAScreen, cnc_ending_td_get_preserve_vqa(), "PreserveVQAScreen agrees");
	return cpp;
}

Snapshot run_nod(int trailer, int clock, int mouse_x, int mouse_y)
{
	apply_script(0, trailer, clock, 1, 0, 1, KN_LMOUSE, mouse_x, mouse_y);
	Nod_Ending();
	cnc_ending_td_nod_ending();

	Snapshot cpp = from_cpp();
	Snapshot rust = from_rust();
	check_snapshot_same(cpp, rust);
	check_eq(FontXSpacing, cnc_ending_td_get_font_x_spacing(), "FontXSpacing agrees");
	check_eq(PreserveVQAScreen, cnc_ending_td_get_preserve_vqa(), "PreserveVQAScreen agrees");
	return cpp;
}

int count_op(const Snapshot &s, int op)
{
	int n = 0;
	for (int i = 0; i < s.calls; i++) {
		if (s.op[i] == op) n++;
	}
	return n;
}

const char *text_of(const Snapshot &s, int index)
{
	return s.text[index];
}

int find_op(const Snapshot &s, int op, int nth = 0)
{
	for (int i = 0; i < s.calls; i++) {
		if (s.op[i] == op) {
			if (nth == 0) return i;
			nth--;
		}
	}
	return -1;
}

int movie_count(const Snapshot &s)
{
	return count_op(s, 0);
}

const char *movie_at(const Snapshot &s, int nth)
{
	int seen = 0;
	for (int i = 0; i < s.calls; i++) {
		if (s.op[i] == 0) {
			if (seen == nth) return text_of(s, i);
			seen++;
		}
	}
	return "";
}

} // namespace

int main(void)
{
	std::printf("==> the shipped closure constants\n");
	{
		case_index++;
		check_eq(0x1001, KN_LMOUSE, "KN_LMOUSE is VK_LBUTTON|WWKEY_VK_BIT");
		check_eq(0x800, KN_RLSE_BIT, "KN_RLSE_BIT is WWKEY_RLS_BIT");
		check_eq(60, TIMER_SECOND, "TIMER_SECOND is 60");
		check_eq(15, (int)FADE_PALETTE_MEDIUM, "FADE_PALETTE_MEDIUM is 60/4");
		check_eq(8, MAXSCOREOBJS, "MAXSCOREOBJS is 8");
		check_eq(675, TXT_SEL_TARGET, "TXT_SEL_TARGET is 675");
	}

	std::printf("==> GDI_Ending without the temple and without the trailer\n");
	{
		case_index++;
		Snapshot s = run_gdi(0, 0, 2);
		check_eq(3, movie_count(s), "three movies");
		check_true(std::strcmp(movie_at(s, 0), "GDIFINA") == 0, "GDIFINA");
		check_true(std::strcmp(movie_at(s, 1), "GDIEND1") == 0, "GDIEND1");
		check_true(std::strcmp(movie_at(s, 2), "CC2TEASE") == 0, "CC2TEASE");
		check_eq(1, count_op(s, 7), "one countdown");
		int set = find_op(s, 7);
		check_true(set >= 0, "the countdown is set");
		if (set >= 0) {
			check_eq(180, s.a[set][0], "count.Set(TIMER_SECOND*3)");
		}
		check_eq(1, count_op(s, 4), "one ATTRACT2 load");
		check_eq(3, count_op(s, 3), "three palette fades");
		check_eq(2, FontXSpacing, "FontXSpacing is untouched");
		check_eq(0, PreserveVQAScreen, "PreserveVQAScreen is untouched");
	}

	std::printf("==> GDI_Ending with the temple and the trailer\n");
	{
		case_index++;
		Snapshot s = run_gdi(1, 1, 2);
		check_eq(4, movie_count(s), "four movies");
		check_true(std::strcmp(movie_at(s, 0), "GDIFINB") == 0, "GDIFINB");
		check_true(std::strcmp(movie_at(s, 1), "GDIEND2") == 0, "GDIEND2");
		check_true(std::strcmp(movie_at(s, 2), "TRAILER") == 0, "TRAILER");
		check_true(std::strcmp(movie_at(s, 3), "CC2TEASE") == 0, "CC2TEASE");
		check_eq(2, count_op(s, 7), "both countdowns");
		check_eq(2, count_op(s, 4), "both ATTRACT2 loads");
		check_eq(6, count_op(s, 3), "six palette fades");
	}

	std::printf("==> Nod_Ending selects NODEND2..NODEND4\n");
	{
		static const struct { int x; int y; const char *name; } cases[] = {
			{100, 100, "NODEND2"},
			{100, 250, "NODEND3"},
			{400, 250, "NODEND4"},
			{400, 100, "NODEND1"},
		};
		for (int i = 0; i < 4; i++) {
			case_index++;
			Snapshot s = run_nod(0, 1, cases[i].x, cases[i].y);
			check_eq(3, movie_count(s), "three movies");
			check_true(std::strcmp(movie_at(s, 0), "NODFINAL") == 0, "NODFINAL");
			check_true(std::strcmp(movie_at(s, 1), cases[i].name) == 0,
				cases[i].name);
			check_true(std::strcmp(movie_at(s, 2), "CC2TEASE") == 0, "CC2TEASE");
			int set = find_op(s, 7);
			check_true(set >= 0, "the countdown is set");
			if (set >= 0) {
				check_eq(180, s.a[set][0], "count.Set(TIMER_SECOND*3)");
			}
			check_eq(1, PreserveVQAScreen, "PreserveVQAScreen = 1");
			check_eq(2, FontXSpacing, "the saved spacing is restored");
		}
	}

	std::printf("==> Nod_Ending draws the target text and clicks in the band\n");
	{
		case_index++;
		Snapshot s = run_nod(0, 1, 400, 250);
		check_eq(1, count_op(s, 30), "one ScorePrintClass text");
		int print = -1;
		for (int i = 0; i < s.calls; i++) {
			if (s.op[i] == 30) print = i;
		}
		check_true(print >= 0, "the text event exists");
		if (print >= 0) {
			check_true(std::strcmp(text_of(s, print), "Select a target") == 0,
				"TXT_SEL_TARGET resolves to Select a target");
			check_eq(0, s.a[print][0], "xpos 0");
			check_eq(180, s.a[print][1], "ypos 180");
			check_eq(0x2CEDED00LL, s.a[print][2], "the _tanpal bytes");
		}
		check_eq(1, count_op(s, 31), "the object is allocated");
		check_eq(2, count_op(s, 28), "two samples start");
		check_eq(2, count_op(s, 34), "two samples are freed");
		check_eq(2, count_op(s, 37), "two fill-rect calls");
	}

	std::printf("==> Nod_Ending takes the trailer path\n");
	{
		case_index++;
		Snapshot s = run_nod(1, 1, 400, 250);
		check_eq(4, movie_count(s), "four movies");
		check_true(std::strcmp(movie_at(s, 2), "TRAILER") == 0, "TRAILER");
		check_true(std::strcmp(movie_at(s, 3), "CC2TEASE") == 0, "CC2TEASE");
		check_eq(3, count_op(s, 4), "SATSEL plus ATTRACT2 twice");
		check_eq(2, count_op(s, 7), "both countdowns");
	}

	std::printf("==> the countdown calls back once per tick\n");
	{
		case_index++;
		Snapshot s = run_gdi(0, 0, 3);
		check_eq(4, count_op(s, 8), "three ticks plus the zero");
		check_eq(3, count_op(s, 9), "one Call_Back per nonzero tick");
	}

	std::printf("==> the GDI matrix agrees on both sides\n");
	{
		for (int temple = 0; temple <= 1; temple++) {
			for (int trailer = 0; trailer <= 1; trailer++) {
				for (int clock = 1; clock <= 3; clock++) {
					case_index++;
					run_gdi(temple, trailer, clock);
				}
			}
		}
	}

	std::printf("==> the Nod matrix agrees on both sides\n");
	{
		static const int xs[] = {100, 400};
		static const int ys[] = {100, 250};
		for (int trailer = 0; trailer <= 1; trailer++) {
			for (int clock = 1; clock <= 2; clock++) {
				for (int xi = 0; xi < 2; xi++) {
					for (int yi = 0; yi < 2; yi++) {
						case_index++;
						run_nod(trailer, clock, xs[xi], ys[yi]);
					}
				}
			}
		}
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
