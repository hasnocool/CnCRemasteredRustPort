// Differential harness for the Tiberian Dawn `ControlClass`.
//
// The C++ side is the shipped `CONTROL.CPP` over the closure stub; the Rust
// side is `rust/cnc_control_td`. Both are driven with the same inputs, and
// both record what `Action` sent its peer. The event flags, the pseudo-key,
// the notification order (peer first, key second) and the base `Draw_Me` flag
// gate are checked against the shipped values and against the other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/control_td/controlstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] CNC_Control_PeerRecord` in that crate.

#define protected public
#define private public
#include "control.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in controlstub.cpp) ------------------------

struct CNC_Control_PeerRecord {
	int Calls;
	unsigned Flags[4];
	int Key[4];
	unsigned FromID[4];
};

extern "C" const CNC_Control_PeerRecord *CNC_Control_Peer_Record_Get(void);
extern "C" void CNC_Control_Peer_Record_Reset(void);
extern "C" void CNC_Control_Stuck_Reset(void);
extern "C" void *CNC_Control_Stuck_Get(void);

// --- the Rust recorder (`CNC_Control_PeerRecord`) -------------------------

struct RustPeerRecord {
	int32_t Calls;
	uint32_t Flags[4];
	int32_t Key[4];
	uint32_t FromID[4];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_control_td_create(
	unsigned id, int x, int y, int w, int h, unsigned flags, int sticky);
void cnc_control_td_destroy(void *control);
void *cnc_control_td_create_peer(
	int x, int y, int w, int h, unsigned flags, int sticky);
void cnc_control_td_destroy_peer(void *peer);
void cnc_control_td_make_peer(void *control, void *peer);
int cnc_control_td_draw_me(void *control, int forced);
int cnc_control_td_action(void *control, unsigned flags, int *key);
unsigned cnc_control_td_get_id(void *control);
int cnc_control_td_get_x(void *control);
int cnc_control_td_get_y(void *control);
int cnc_control_td_get_width(void *control);
int cnc_control_td_get_height(void *control);
unsigned cnc_control_td_get_flags(void *control);
int cnc_control_td_get_to_repaint(void *control);
void cnc_control_td_set_to_repaint(void *control, int flag);
int cnc_control_td_get_sticky(void *control);
int cnc_control_td_get_disabled(void *control);
size_t cnc_control_td_peer_address(void *control);
int cnc_control_td_peer_get_to_repaint(void *peer);
void cnc_control_td_peer_set_to_repaint(void *peer, int flag);
void cnc_control_td_peer_reset(void);
const RustPeerRecord *cnc_control_td_peer_record(void);
void cnc_control_td_stuck_reset(void);
void *cnc_control_td_stuck_get(void);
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

struct PeerSnapshot {
	int calls;
	unsigned flags[4];
	int key[4];
	unsigned from_id[4];
};

PeerSnapshot from_cpp_peer(void)
{
	const CNC_Control_PeerRecord *r = CNC_Control_Peer_Record_Get();
	PeerSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->Calls;
	for (int i = 0; i < 4; i++) {
		s.flags[i] = r->Flags[i];
		s.key[i] = r->Key[i];
		s.from_id[i] = r->FromID[i];
	}
	return s;
}

PeerSnapshot from_rust_peer(void)
{
	const RustPeerRecord *r = cnc_control_td_peer_record();
	PeerSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.calls = r->Calls;
	for (int i = 0; i < 4; i++) {
		s.flags[i] = r->Flags[i];
		s.key[i] = r->Key[i];
		s.from_id[i] = r->FromID[i];
	}
	return s;
}

void check_peer_same(const char *where)
{
	PeerSnapshot cpp = from_cpp_peer();
	PeerSnapshot rust = from_rust_peer();
	checks++;
	if (cpp.calls != rust.calls) {
		failures++;
		std::printf("FAIL case %d: %s peer calls (cpp %d, rust %d)\n",
			case_index, where, cpp.calls, rust.calls);
	}
	for (int i = 0; i < 4; i++) {
		check_u32(cpp.flags[i], rust.flags[i], "peer flags agree");
		check_eq(cpp.key[i], rust.key[i], "peer key agrees");
		check_u32(cpp.from_id[i], rust.from_id[i], "peer sender ID agrees");
	}
}

void reset_peer_recorders(void)
{
	CNC_Control_Peer_Record_Reset();
	cnc_control_td_peer_reset();
}

void reset_stuck(void)
{
	CNC_Control_Stuck_Reset();
	cnc_control_td_stuck_reset();
}

int cpp_stuck_set()
{
	checks++;
	return CNC_Control_Stuck_Get() != 0;
}

int rust_stuck_set()
{
	checks++;
	return cnc_control_td_stuck_get() != 0;
}

struct Pair {
	ControlClass cpp;
	GadgetClass cpp_peer;
	void *rust;
	void *rust_peer;

	Pair(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
		: cpp(id, x, y, w, h, flags, sticky),
		  cpp_peer(0, 0, 0, 0, 0, false),
		  rust(cnc_control_td_create(id, x, y, w, h, flags, sticky)),
		  rust_peer(cnc_control_td_create_peer(0, 0, 0, 0, 0, 0))
	{
	}

	~Pair()
	{
		cnc_control_td_destroy_peer(rust_peer);
		cnc_control_td_destroy(rust);
	}

	void link()
	{
		cpp.Make_Peer(cpp_peer);
		cnc_control_td_make_peer(rust, rust_peer);
	}
};

void compare_state(Pair &p)
{
	check_u32(p.cpp.ID, cnc_control_td_get_id(p.rust), "ID agrees");
	check_eq(p.cpp.X, cnc_control_td_get_x(p.rust), "X agrees");
	check_eq(p.cpp.Y, cnc_control_td_get_y(p.rust), "Y agrees");
	check_eq(p.cpp.Width, cnc_control_td_get_width(p.rust), "Width agrees");
	check_eq(p.cpp.Height, cnc_control_td_get_height(p.rust), "Height agrees");
	check_u32(p.cpp.Flags, cnc_control_td_get_flags(p.rust), "Flags agree");
	check_eq((int)p.cpp.IsToRepaint, cnc_control_td_get_to_repaint(p.rust),
		"IsToRepaint agrees");
	check_eq((int)p.cpp.IsSticky, cnc_control_td_get_sticky(p.rust),
		"IsSticky agrees");
	check_eq((int)p.cpp.IsDisabled, cnc_control_td_get_disabled(p.rust),
		"IsDisabled agrees");
}

struct ActionOutcome {
	int cpp_ret, rust_ret;
	int cpp_key, rust_key;
};

ActionOutcome action(Pair &p, unsigned flags, int key_in)
{
	int cpp_key = key_in;
	int rust_key = key_in;
	ActionOutcome o;
	o.cpp_ret = p.cpp.Action(flags, cpp_key);
	o.rust_ret = cnc_control_td_action(p.rust, flags, &rust_key);
	o.cpp_key = cpp_key;
	o.rust_key = rust_key;
	check_eq(o.cpp_ret, o.rust_ret, "Action return value agrees");
	check_eq(o.cpp_key, o.rust_key, "Action key agrees");
	compare_state(p);
	return o;
}

struct DrawOutcome {
	int cpp_ret, rust_ret;
};

DrawOutcome draw(Pair &p, int forced)
{
	DrawOutcome o;
	o.cpp_ret = p.cpp.Draw_Me(forced);
	o.rust_ret = cnc_control_td_draw_me(p.rust, forced);
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	compare_state(p);
	check_eq(cnc_control_td_peer_get_to_repaint(p.rust_peer),
		(int)p.cpp_peer.IsToRepaint, "peer repaint flag agrees");
	return o;
}

const int SENTINEL = 0x1234;

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor defaults (LEFTPRESS|RIGHTPRESS)\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(7u, 30, 40, 100, 20, 0x11u, 0);
		compare_state(p);
		check_u32(0x11u, (unsigned)p.cpp.Flags, "the C++ default flags are 0x11");
		check_u32(0x11u, cnc_control_td_get_flags(p.rust),
			"the Rust default flags are 0x11");
		check_eq(7, (int)cnc_control_td_get_id(p.rust), "Get_ID returns the ID");
		check_eq(1, p.cpp.Peer == 0, "the constructor nulls Peer");
		check_eq(1, cnc_control_td_peer_address(p.rust) == 0,
			"the Rust constructor nulls Peer");
	}

	std::printf("==> a sticky constructor ors the left-button pair\n");
	{
		case_index++;
		reset_stuck();
		Pair p(1u, 0, 0, 5, 5, 0u, 1);
		compare_state(p);
		check_u32(5u, (unsigned)p.cpp.Flags, "the shipped sticky mask is 1|4");
		check_eq(5, (int)cnc_control_td_get_flags(p.rust), "the Rust mask is 1|4");
	}

	std::printf("==> a reported event writes ID | KN_BUTTON\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(9u, 10, 20, 30, 40, 0x11u, 0);
		ActionOutcome o = action(p, 0x0001u, SENTINEL);
		check_eq(1, o.cpp_ret, "the C++ action reports handled");
		check_eq(9 | 0x8000, o.cpp_key, "the pseudo-key is ID | 0x8000");
		check_eq(1, (int)p.cpp.IsToRepaint, "the base action flags a repaint");
		check_eq(0, from_cpp_peer().calls, "no peer is linked");
		check_peer_same("no peer");
	}

	std::printf("==> a zero ID writes KN_NONE\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(0u, 0, 0, 1, 1, 0u, 0);
		ActionOutcome o = action(p, 0x0001u, SENTINEL);
		check_eq(0, o.cpp_key, "KN_NONE is the shipped 0");
	}

	std::printf("==> a zero-flag call writes no key and does not repaint\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(9u, 0, 0, 1, 1, 0u, 0);
		ActionOutcome o = action(p, 0u, SENTINEL);
		check_eq(0, o.cpp_ret, "the base action reports unhandled");
		check_eq(SENTINEL, o.cpp_key, "the key is untouched");
		check_eq(0, (int)p.cpp.IsToRepaint, "no repaint is flagged");
	}

	std::printf("==> Make_Peer links, and a zero-flag call still notifies\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(3u, 0, 0, 1, 1, 0u, 0);
		p.link();
		check_eq(1, p.cpp.Peer == &p.cpp_peer, "the C++ peer pointer is linked");
		check_eq(1, cnc_control_td_peer_address(p.rust) != 0,
			"the Rust peer pointer is linked");

		ActionOutcome o = action(p, 0u, SENTINEL);
		check_eq(0, o.cpp_ret, "the unhandled call still returns false");
		check_eq(SENTINEL, o.cpp_key, "the key is untouched");
		check_eq(1, from_cpp_peer().calls, "the notification is unconditional");
		check_u32(0u, from_cpp_peer().flags[0], "the peer sees the zero flags");
		check_eq(SENTINEL, from_cpp_peer().key[0], "the peer sees the sentinel key");
		check_u32(3u, from_cpp_peer().from_id[0], "the peer sees the sender ID");
		check_peer_same("zero-flag notification");
	}

	std::printf("==> the peer sees the key before ID | KN_BUTTON is written\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(5u, 0, 0, 1, 1, 0u, 0);
		p.link();
		ActionOutcome o = action(p, 0x0001u, SENTINEL);
		check_eq(1, o.cpp_ret, "the action reports handled");
		check_eq(SENTINEL, from_cpp_peer().key[0],
			"the shipped order notifies before the key write");
		check_u32(0x0001u, from_cpp_peer().flags[0], "the peer sees the flags");
		check_u32(5u, from_cpp_peer().from_id[0], "the peer sees the sender ID");
		check_eq(5 | 0x8000, o.cpp_key, "the key is written after the notification");
		check_peer_same("press notification");
	}

	std::printf("==> two actions accumulate two notifications\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(4u, 0, 0, 1, 1, 0u, 0);
		p.link();
		action(p, 0x0001u, SENTINEL);
		action(p, 0x0004u, SENTINEL);
		check_eq(2, from_cpp_peer().calls, "two calls are recorded");
		check_u32(0x0001u, from_cpp_peer().flags[0], "first press flags");
		check_u32(0x0004u, from_cpp_peer().flags[1], "second release flags");
		check_peer_same("accumulated notifications");
	}

	std::printf("==> the base Draw_Me flag gate\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(1u, 0, 0, 1, 1, 0u, 0);
		DrawOutcome fresh = draw(p, 0);
		check_eq(0, fresh.cpp_ret, "a fresh gadget is not due");

		cnc_control_td_set_to_repaint(p.rust, 1);
		p.cpp.IsToRepaint = 1;
		DrawOutcome flagged = draw(p, 0);
		check_eq(1, flagged.cpp_ret, "the repaint flag renders once");
		check_eq(0, (int)p.cpp.IsToRepaint, "the flag is cleared");
		check_eq(0, cnc_control_td_get_to_repaint(p.rust), "the Rust flag is cleared");

		DrawOutcome forced = draw(p, 1);
		check_eq(1, forced.cpp_ret, "a forced draw always renders");
		check_eq(0, (int)p.cpp.IsToRepaint, "the forced draw leaves the flag clear");
	}

	std::printf("==> Draw_Me redraws a linked peer first\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(1u, 0, 0, 1, 1, 0u, 0);
		p.link();

		p.cpp_peer.IsToRepaint = 1;
		cnc_control_td_peer_set_to_repaint(p.rust_peer, 1);
		DrawOutcome o = draw(p, 0);
		check_eq(0, o.cpp_ret, "the control itself is not due");
		check_eq(0, (int)p.cpp_peer.IsToRepaint,
			"the peer was drawn through the C++ link");
		check_eq(0, cnc_control_td_peer_get_to_repaint(p.rust_peer),
			"the peer was drawn through the Rust link");

		DrawOutcome forced = draw(p, 1);
		check_eq(1, forced.cpp_ret, "the forced control draw still renders");
		check_eq(0, (int)p.cpp_peer.IsToRepaint, "the peer has no flag left");
	}

	std::printf("==> the shipped sticky pointer tracks press and release\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(1u, 0, 0, 10, 10, 0u, 1);
		check_eq(cpp_stuck_set(), rust_stuck_set(), "both start unstuck");

		action(p, 0x0001u, SENTINEL);
		check_eq(1, cpp_stuck_set(), "the C++ press sticks");
		check_eq(1, rust_stuck_set(), "the Rust press sticks");
		check_eq(cpp_stuck_set(), rust_stuck_set(), "press state agrees");

		action(p, 0x0004u, SENTINEL);
		check_eq(0, cpp_stuck_set(), "the C++ release un-sticks");
		check_eq(0, rust_stuck_set(), "the Rust release un-sticks");
		check_eq(cpp_stuck_set(), rust_stuck_set(), "release state agrees");
	}

	std::printf("==> a non-sticky control never takes the pointer\n");
	{
		case_index++;
		reset_stuck();
		reset_peer_recorders();
		Pair p(1u, 0, 0, 10, 10, 0u, 0);
		action(p, 0x0001u, SENTINEL);
		check_eq(0, cpp_stuck_set(), "the C++ control is not sticky");
		check_eq(0, rust_stuck_set(), "the Rust control is not sticky");
		check_eq(cpp_stuck_set(), rust_stuck_set(), "non-sticky state agrees");
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
