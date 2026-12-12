// Differential harness for the Tiberian Dawn `ScrollClass`.
//
// The C++ side is the shipped `TIBERIANDAWN/SCROLL.CPP` over the closure stub;
// the Rust side is `rust/cnc_scroll_td`. Both are driven with the same inputs,
// and both record what the base help/sidebar hooks were asked to do. The
// constructor's autoscroll flag, the static `CountDownTimerClass` armed to the
// shipped `SCROLL_DELAY` (1) and started, `Set_Autoscroll`'s old-flag return
// and toggle, the live `AI` forward, the `Init_IO` counter-before-base
// ordering and the two pointer-code overrides are checked against the shipped
// values and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/scroll_td/scrollstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] CNC_Scroll_BaseRecord` in that crate.
//
// The own fields are implicitly private (`class` default), so the harness is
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
	int CodeCalls;
	int DecodeCalls;
};

extern "C" const CNC_Scroll_BaseRecord *CNC_Scroll_Base_Record_Get(void);
extern "C" void CNC_Scroll_Base_Record_Reset(void);
extern "C" void CNC_Scroll_Set_Ticks(int32_t ticks);
extern "C" int32_t CNC_Scroll_Get_Ticks(void);

// --- the Rust recorder (`CNC_Scroll_BaseRecord`) --------------------------

struct RustBaseRecord {
	int32_t AICalls;
	int32_t AIX[4];
	int32_t AIY[4];
	uint32_t AIInput[4];
	int32_t InitIOCalls;
	int32_t CodeCalls;
	int32_t DecodeCalls;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_scroll_td_create(void);
void cnc_scroll_td_destroy(void *scroll);
int cnc_scroll_td_set_autoscroll(void *scroll, int control);
uint32_t cnc_scroll_td_ai(void *scroll, uint32_t input, int x, int y);
void cnc_scroll_td_init_io(void *scroll);
void cnc_scroll_td_code_pointers(void *scroll);
void cnc_scroll_td_decode_pointers(void *scroll);
int cnc_scroll_td_get_auto_scroll(const void *scroll);
int cnc_scroll_td_get_inertia(const void *scroll);
int32_t cnc_scroll_td_counter(void);
const RustBaseRecord *cnc_scroll_td_base_record(void);
void cnc_scroll_td_base_reset(void);
void cnc_scroll_td_set_ticks(int32_t value);
int32_t cnc_scroll_td_get_ticks(void);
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

void check_i64(long long expected, long long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %lld, got %lld)\n",
			case_index, what, expected, actual);
	}
}

struct BaseSnapshot {
	int calls;
	int x[4];
	int y[4];
	unsigned input[4];
	int init_calls;
	int code_calls;
	int decode_calls;
};

BaseSnapshot from_cpp_base(void)
{
	const CNC_Scroll_BaseRecord *r = CNC_Scroll_Base_Record_Get();
	BaseSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->AICalls;
	s.init_calls = r->InitIOCalls;
	s.code_calls = r->CodeCalls;
	s.decode_calls = r->DecodeCalls;
	for (int i = 0; i < 4; i++) {
		s.x[i] = r->AIX[i];
		s.y[i] = r->AIY[i];
		s.input[i] = r->AIInput[i];
	}
	return s;
}

BaseSnapshot from_rust_base(void)
{
	const RustBaseRecord *r = cnc_scroll_td_base_record();
	BaseSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->AICalls;
	s.init_calls = r->InitIOCalls;
	s.code_calls = r->CodeCalls;
	s.decode_calls = r->DecodeCalls;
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
	if (cpp.calls != rust.calls || cpp.init_calls != rust.init_calls ||
		cpp.code_calls != rust.code_calls ||
		cpp.decode_calls != rust.decode_calls) {
		failures++;
		std::printf("FAIL case %d: %s base counts "
			"(cpp %d/%d/%d/%d, rust %d/%d/%d/%d)\n",
			case_index, where, cpp.calls, cpp.init_calls,
			cpp.code_calls, cpp.decode_calls,
			rust.calls, rust.init_calls, rust.code_calls,
			rust.decode_calls);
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
	cnc_scroll_td_base_reset();
}

int cpp_counter(void)
{
	return (int)ScrollClass::Counter.DelayTime;
}

long long rust_counter(void)
{
	return (long long)cnc_scroll_td_counter();
}

int cpp_auto(const ScrollClass &s)
{
	return s.IsAutoScroll != 0;
}

int rust_auto(const void *s)
{
	return cnc_scroll_td_get_auto_scroll(s) != 0;
}

struct Pair {
	ScrollClass cpp;
	void *rust;

	Pair() : cpp(), rust(cnc_scroll_td_create())
	{
	}

	~Pair()
	{
		cnc_scroll_td_destroy(rust);
	}

	int set(int control)
	{
		bool cpp_old = cpp.Set_Autoscroll(control);
		int rust_old = cnc_scroll_td_set_autoscroll(rust, control);
		check_eq((int)cpp_old, rust_old, "Set_Autoscroll returns the same old flag");
		check_eq(cpp_auto(cpp), rust_auto(rust),
			"Set_Autoscroll leaves the same flag");
		return rust_old;
	}

	unsigned ai(unsigned input, int x, int y)
	{
		KeyNumType key = (KeyNumType)input;
		cpp.AI(key, x, y);
		unsigned rust_key = cnc_scroll_td_ai(rust, input, x, y);
		check_u32((unsigned)key, rust_key, "AI passes the same key through");
		return rust_key;
	}

	void init_io()
	{
		cpp.Init_IO();
		cnc_scroll_td_init_io(rust);
	}

	void code_pointers()
	{
		cpp.Code_Pointers();
		cnc_scroll_td_code_pointers(rust);
	}

	void decode_pointers()
	{
		cpp.Decode_Pointers();
		cnc_scroll_td_decode_pointers(rust);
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
		check_eq(0, cnc_scroll_td_get_inertia(p.rust),
			"the Rust Inertia starts at zero");
		check_i64(1, cpp_counter(), "the C++ counter is SCROLL_DELAY (1)");
		check_i64(1, rust_counter(), "the Rust counter is SCROLL_DELAY (1)");
		check_i64(cpp_counter(), rust_counter(), "the counters agree");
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
		check_base_same("after six AI calls");
	}

	std::printf("==> Init_IO resets the counter before the base hook\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		check_i64(1, cpp_counter(), "the counter starts armed");
		check_i64(1, rust_counter(), "the Rust counter starts armed");

		p.init_io();
		check_i64(0, cpp_counter(), "the C++ counter resets to zero");
		check_i64(0, rust_counter(), "the Rust counter resets to zero");
		check_eq(1, from_cpp_base().init_calls, "the C++ base Init_IO ran once");
		check_eq(1, from_rust_base().init_calls, "the Rust base Init_IO ran once");
		check_base_same("after one Init_IO");

		p.init_io();
		check_eq(2, from_cpp_base().init_calls, "the second C++ call is counted");
		check_eq(2, from_rust_base().init_calls, "the second Rust call is counted");
		check_base_same("after two Init_IO calls");
	}

	std::printf("==> the pointer-coding overrides chain to the base\n");
	{
		case_index++;
		reset_recorders();
		Pair p;
		p.code_pointers();
		check_eq(1, from_cpp_base().code_calls, "the C++ Code_Pointers chain ran");
		check_eq(1, from_rust_base().code_calls, "the Rust Code_Pointers chain ran");
		p.decode_pointers();
		check_eq(1, from_cpp_base().decode_calls, "the C++ Decode_Pointers chain ran");
		check_eq(1, from_rust_base().decode_calls,
			"the Rust Decode_Pointers chain ran");
		check_base_same("after the pointer coding");
	}

	std::printf("==> a new object re-arms the shared static counter\n");
	{
		case_index++;
		reset_recorders();
		Pair first;
		first.init_io();
		check_i64(0, cpp_counter(), "the first C++ object reset the counter");
		check_i64(0, rust_counter(), "the first Rust object reset the counter");

		Pair second;
		check_i64(1, cpp_counter(), "the C++ static is process-wide and re-armed");
		check_i64(1, rust_counter(), "the Rust static is process-wide and re-armed");
		check_i64(cpp_counter(), rust_counter(), "the counters still agree");
	}

	std::printf("==> the clock knob is the stub's tick source\n");
	{
		case_index++;
		CNC_Scroll_Set_Ticks(7);
		cnc_scroll_td_set_ticks(7);
		check_i64(7, CNC_Scroll_Get_Ticks(), "the C++ knob reads back");
		check_i64(7, (long long)cnc_scroll_td_get_ticks(), "the Rust knob reads back");
		CNC_Scroll_Set_Ticks(0);
		cnc_scroll_td_set_ticks(0);
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
