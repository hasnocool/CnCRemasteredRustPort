// Differential harness for the Red Alert `ScrollClass`.
//
// The C++ side is the shipped `SCROLL.CPP` over the closure stub; the Rust side
// is `rust/cnc_scroll`. Both are driven with the same inputs, and both record
// what the base help/sidebar hooks were asked to do. The constructor's
// autoscroll flag, the shipped Win32 `SCROLL_DELAY` (1), `Set_Autoscroll`'s
// old-flag return and toggle, the live `AI` forward, and the `Init_IO`
// counter-before-base ordering are checked against the shipped values and
// against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/scroll/scrollstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] CNC_Scroll_BaseRecord` in that crate.
//
// The shipped `IsAutoScroll` is a one-bit field. The translation carries a
// full `u32`; every observable use is boolean, so the harness only compares
// truthiness for values outside the documented 0/1/-1 controls.
//
// The own fields are *implicitly* private (`class` default), so the harness is
// compiled with `-fno-access-control` rather than the usual `#define private
// public`; the differential reads the shipped state directly.

#include "scroll.h"

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in scrollstub.cpp) -------------------------

struct CNC_Scroll_BaseRecord {
	int AICalls;
	int AIX[4];
	int AIY[4];
	unsigned AIInput[4];
	int InitIOCalls;
};

extern "C" const CNC_Scroll_BaseRecord *CNC_Scroll_Base_Record_Get(void);
extern "C" void CNC_Scroll_Base_Record_Reset(void);

// --- the Rust recorder (`CNC_Scroll_BaseRecord`) --------------------------

struct RustBaseRecord {
	int32_t AICalls;
	int32_t AIX[4];
	int32_t AIY[4];
	uint32_t AIInput[4];
	int32_t InitIOCalls;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_scroll_create(void);
void cnc_scroll_destroy(void *scroll);
int cnc_scroll_set_autoscroll(void *scroll, int control);
uint32_t cnc_scroll_ai(void *scroll, uint32_t input, int x, int y);
void cnc_scroll_init_io(void *scroll);
int cnc_scroll_get_auto_scroll(const void *scroll);
int cnc_scroll_get_inertia(const void *scroll);
uint32_t cnc_scroll_counter(void);
const RustBaseRecord *cnc_scroll_base_record(void);
void cnc_scroll_base_reset(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

void check_u32(unsigned expected, unsigned actual, const char *what)
{
	check_eq((int)expected, (int)actual, what);
}

struct BaseSnapshot {
	int calls;
	int x[4];
	int y[4];
	unsigned input[4];
	int init_calls;
};

BaseSnapshot from_cpp_base(void)
{
	const CNC_Scroll_BaseRecord *r = CNC_Scroll_Base_Record_Get();
	BaseSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->AICalls;
	s.init_calls = r->InitIOCalls;
	for (int i = 0; i < 4; i++) {
		s.x[i] = r->AIX[i];
		s.y[i] = r->AIY[i];
		s.input[i] = r->AIInput[i];
	}
	return s;
}

BaseSnapshot from_rust_base(void)
{
	const RustBaseRecord *r = cnc_scroll_base_record();
	BaseSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->AICalls;
	s.init_calls = r->InitIOCalls;
	for (int i = 0; i < 4; i++) {
		s.x[i] = r->AIX[i];
		s.y[i] = r->AIY[i];
		s.input[i] = r->AIInput[i];
	}
	return s;
}

void check_base_same(const char *where)
{
	BaseSnapshot cpp = from_cpp_base();
	BaseSnapshot rust = from_rust_base();
	checks++;
	if (cpp.calls != rust.calls || cpp.init_calls != rust.init_calls) {
		failures++;
		std::printf("FAIL case %d: %s base calls (cpp %d/%d, rust %d/%d)\n",
			case_index, where, cpp.calls, cpp.init_calls,
			rust.calls, rust.init_calls);
	}
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.x[i], rust.x[i], "base AI x agrees");
		check_eq(cpp.y[i], rust.y[i], "base AI y agrees");
		check_u32(cpp.input[i], rust.input[i], "base AI input agrees");
	}
}

void reset_recorders(void)
{
	CNC_Scroll_Base_Record_Reset();
	cnc_scroll_base_reset();
}

int cpp_counter(void)
{
	return (int)ScrollClass::Counter.DelayTime;
}

int cpp_auto(const ScrollClass &s)
{
	return s.IsAutoScroll != 0;
}

int rust_auto(const void *s)
{
	return cnc_scroll_get_auto_scroll(s) != 0;
}

struct Pair {
	ScrollClass cpp;
	void *rust;

	Pair() : cpp(), rust(cnc_scroll_create())
	{
	}

	~Pair()
	{
		cnc_scroll_destroy(rust);
	}

	int set(int control)
	{
		bool cpp_old = cpp.Set_Autoscroll(control);
		int rust_old = cnc_scroll_set_autoscroll(rust, control);
		check_eq((int)cpp_old, rust_old, "Set_Autoscroll returns the same old flag");
		check_eq(cpp_auto(cpp), rust_auto(rust),
			"Set_Autoscroll leaves the same flag");
		return rust_old;
	}

	unsigned ai(unsigned input, int x, int y)
	{
		KeyNumType key = (KeyNumType)input;
		cpp.AI(key, x, y);
		unsigned rust_key = cnc_scroll_ai(rust, input, x, y);
		check_u32((unsigned)key, rust_key, "AI passes the same key through");
		return rust_key;
	}

	void init_io()
	{
		cpp.Init_IO();
		cnc_scroll_init_io(rust);
	}
};

} // namespace

int main()
{
	std::printf("==> the shipped constructor state\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		check_eq(1, cpp_auto(p.cpp), "the C++ constructor starts autoscroll on");
		check_eq(1, rust_auto(p.rust), "the Rust constructor starts autoscroll on");
		check_eq(0, (int)p.cpp.Inertia, "the C++ Inertia starts at zero");
		check_eq(0, cnc_scroll_get_inertia(p.rust), "the Rust Inertia starts at zero");
		check_eq(1, cpp_counter(), "the C++ counter is SCROLL_DELAY (Win32 1)");
		check_u32(1, cnc_scroll_counter(), "the Rust counter is SCROLL_DELAY (Win32 1)");
		check_eq(cpp_counter(), (int)cnc_scroll_counter(), "the counters agree");
	}

	std::printf("==> Set_Autoscroll returns the old flag and assigns\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		check_eq(1, p.set(0), "turning off returns the old on state");
		check_eq(0, p.set(1), "turning on returns the old off state");
		check_eq(1, p.set(0), "turning off again returns the old on state");
		check_eq(0, p.set(0), "turning off an off flag returns off");
	}

	std::printf("==> Set_Autoscroll(-1) toggles\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		check_eq(1, p.set(-1), "the first toggle returns on");
		check_eq(0, p.set(-1), "the second toggle returns off");
		check_eq(1, p.set(-1), "the third toggle returns on");
	}

	std::printf("==> AI forwards the key and both coordinates\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		check_u32(0x8000u, p.ai(0x8000u, 11, 22), "KN_BUTTON is passed through");

		BaseSnapshot cpp = from_cpp_base();
		BaseSnapshot rust = from_rust_base();
		check_eq(1, cpp.calls, "the C++ base AI was called once");
		check_eq(1, rust.calls, "the Rust base AI was called once");
		check_eq(11, cpp.x[0], "the C++ base saw x");
		check_eq(22, cpp.y[0], "the C++ base saw y");
		check_u32(0x8000u, cpp.input[0], "the C++ base saw the key");
		check_base_same("after one AI");

		check_u32(0x1234u, p.ai(0x1234u, -5, 0), "an arbitrary key passes through");
		check_u32(0u, p.ai(0u, 320, 200), "KN_NONE passes through");
		check_base_same("after three AI calls");
		check_eq(3, from_cpp_base().calls, "every AI call is observed");
	}

	std::printf("==> the recorder counts past its four slots\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		for (int i = 0; i < 6; i++) {
			p.ai(0x77u, i, i * 2);
		}
		BaseSnapshot cpp = from_cpp_base();
		BaseSnapshot rust = from_rust_base();
		check_eq(6, cpp.calls, "the C++ recorder counts all six");
		check_eq(6, rust.calls, "the Rust recorder counts all six");
		check_eq(3, cpp.x[3], "the C++ fourth slot is the fourth call");
		check_eq(6, cpp.y[3], "the C++ fourth y is the fourth call");
		check_eq(3, rust.x[3], "the Rust fourth slot is the fourth call");
		check_eq(6, rust.y[3], "the Rust fourth y is the fourth call");
		check_base_same("after six AI calls");
	}

	std::printf("==> Init_IO resets the counter before the base hook\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		check_eq(1, cpp_counter(), "the counter starts armed");
		check_u32(1, cnc_scroll_counter(), "the Rust counter starts armed");

		p.init_io();
		check_eq(0, cpp_counter(), "the C++ counter resets to zero");
		check_u32(0, cnc_scroll_counter(), "the Rust counter resets to zero");
		check_eq(1, from_cpp_base().init_calls, "the C++ base Init_IO ran once");
		check_eq(1, from_rust_base().init_calls, "the Rust base Init_IO ran once");
		check_base_same("after one Init_IO");

		p.init_io();
		check_eq(2, from_cpp_base().init_calls, "the second C++ call is counted");
		check_eq(2, from_rust_base().init_calls, "the second Rust call is counted");
		check_base_same("after two Init_IO calls");
	}

	std::printf("==> a new object re-arms the shared static counter\n");
	{
		case_index++;
		reset_recorders();
		Pair first;
		first.init_io();
		check_eq(0, cpp_counter(), "the first C++ object reset the counter");
		check_u32(0, cnc_scroll_counter(), "the first Rust object reset the counter");

		Pair second;
		check_eq(1, cpp_counter(), "the C++ static is process-wide and re-armed");
		check_u32(1, cnc_scroll_counter(), "the Rust static is process-wide and re-armed");
		check_eq(cpp_counter(), (int)cnc_scroll_counter(), "the counters still agree");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
