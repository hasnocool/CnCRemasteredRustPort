// Differential harness for the Red Alert `ControlClass`.
//
// The C++ side is the shipped `ControlClass` (constructors, `Action`,
// `Make_Peer`, `Get_ID`, `Draw_Me`) over the closure stub; the Rust side is
// `rust/cnc_control`. Both are driven with the same inputs, and both record
// what they asked the base `GadgetClass::Peer_To_Peer` to announce. Every
// recorded value is checked against the shipped behaviour and against the
// other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/control/controlstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] PeerRecord` in that crate.

#define private public
#define protected public
#include "control.h"
#undef protected
#undef private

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

// --- the Rust recorder (`PeerRecord`) -------------------------------------

struct RustPeerRecord {
	int32_t Calls;
	uint32_t Flags[4];
	int32_t Key[4];
	uint32_t FromID[4];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_control_create(uint32_t id, int x, int y, int w, int h,
                         uint32_t flags, int sticky);
void cnc_control_destroy(void *control);
void *cnc_control_copy(void *control);
void *cnc_control_peer_new(int x, int y, int w, int h, uint32_t flags, int sticky);
void cnc_control_peer_free(void *peer);
void cnc_control_make_peer(void *control, void *peer);
uint32_t cnc_control_get_id(void *control);
int cnc_control_get_x(void *control);
int cnc_control_get_y(void *control);
int cnc_control_get_width(void *control);
int cnc_control_get_height(void *control);
uint32_t cnc_control_get_flags(void *control);
int cnc_control_get_to_repaint(void *control);
void cnc_control_set_to_repaint(void *control, int flag);
int cnc_control_get_is_sticky(void *control);
int cnc_control_get_is_disabled(void *control);
int cnc_control_has_peer(void *control);
int cnc_control_is_stuck(void *control);
uint32_t cnc_control_get_id_by_virtual(void *control);
int cnc_control_action(void *control, uint32_t flags, int key_in, int *key_out);
int cnc_control_draw_me(void *control, int forced);
int cnc_control_peer_get_x(void *peer);
int cnc_control_peer_get_y(void *peer);
int cnc_control_peer_get_width(void *peer);
int cnc_control_peer_get_height(void *peer);
uint32_t cnc_control_peer_get_flags(void *peer);
uint32_t cnc_control_peer_get_to_repaint(void *peer);
uint32_t cnc_control_peer_get_is_sticky(void *peer);
uint32_t cnc_control_peer_get_is_disabled(void *peer);
void cnc_control_peer_set_to_repaint(void *peer, int flag);
const RustPeerRecord *cnc_control_peer_record(void);
void cnc_control_peer_record_reset(void);
void cnc_control_stuck_reset(void);
void *cnc_control_stuck_get(void);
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

void check_u(unsigned expected, unsigned actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %u, got %u)\n",
			case_index, what, expected, actual);
	}
}

struct Notify {
	int calls;
	unsigned flags[4];
	int key[4];
	unsigned from[4];
};

Notify cpp_notify(void)
{
	const CNC_Control_PeerRecord *r = CNC_Control_Peer_Record_Get();
	Notify n;
	std::memset(&n, 0, sizeof(n));
	n.calls = r->Calls;
	for (int i = 0; i < 4; i++) {
		n.flags[i] = r->Flags[i];
		n.key[i] = r->Key[i];
		n.from[i] = r->FromID[i];
	}
	return n;
}

Notify rust_notify(void)
{
	const RustPeerRecord *r = cnc_control_peer_record();
	Notify n;
	std::memset(&n, 0, sizeof(n));
	n.calls = r->Calls;
	for (int i = 0; i < 4; i++) {
		n.flags[i] = r->Flags[i];
		n.key[i] = r->Key[i];
		n.from[i] = r->FromID[i];
	}
	return n;
}

void check_notify_same(const Notify &cpp, const Notify &rust)
{
	check_eq(cpp.calls, rust.calls, "peer notifications agree");
	for (int i = 0; i < 4; i++) {
		check_u(cpp.flags[i], rust.flags[i], "peer notification flags agree");
		check_eq(cpp.key[i], rust.key[i], "peer notification key agrees");
		check_u(cpp.from[i], rust.from[i], "peer notification source ID agrees");
	}
}

struct ControlState {
	unsigned id;
	int x, y, w, h;
	unsigned flags;
	int repaint, sticky, disabled, has_peer;
};

ControlState cpp_state(ControlClass &c)
{
	ControlState s;
	std::memset(&s, 0, sizeof(s));
	s.id = c.ID;
	s.x = c.X;
	s.y = c.Y;
	s.w = c.Width;
	s.h = c.Height;
	s.flags = c.Flags;
	s.repaint = c.IsToRepaint ? 1 : 0;
	s.sticky = c.IsSticky ? 1 : 0;
	s.disabled = c.IsDisabled ? 1 : 0;
	s.has_peer = c.Peer ? 1 : 0;
	return s;
}

ControlState rust_state(void *c)
{
	ControlState s;
	std::memset(&s, 0, sizeof(s));
	s.id = cnc_control_get_id(c);
	s.x = cnc_control_get_x(c);
	s.y = cnc_control_get_y(c);
	s.w = cnc_control_get_width(c);
	s.h = cnc_control_get_height(c);
	s.flags = cnc_control_get_flags(c);
	s.repaint = cnc_control_get_to_repaint(c);
	s.sticky = cnc_control_get_is_sticky(c);
	s.disabled = cnc_control_get_is_disabled(c);
	s.has_peer = cnc_control_has_peer(c);
	return s;
}

void check_state_same(const ControlState &cpp, const ControlState &rust)
{
	check_u(cpp.id, rust.id, "the ID agrees");
	check_eq(cpp.x, rust.x, "x agrees");
	check_eq(cpp.y, rust.y, "y agrees");
	check_eq(cpp.w, rust.w, "width agrees");
	check_eq(cpp.h, rust.h, "height agrees");
	check_u(cpp.flags, rust.flags, "flags agree");
	check_eq(cpp.repaint, rust.repaint, "the repaint flag agrees");
	check_eq(cpp.sticky, rust.sticky, "the sticky flag agrees");
	check_eq(cpp.disabled, rust.disabled, "the disabled flag agrees");
	check_eq(cpp.has_peer, rust.has_peer, "the peer link agrees");
}

struct PeerState {
	int x, y, w, h;
	unsigned flags;
	int repaint, sticky, disabled;
};

PeerState cpp_peer_state(GadgetClass &g)
{
	PeerState s;
	std::memset(&s, 0, sizeof(s));
	s.x = g.X;
	s.y = g.Y;
	s.w = g.Width;
	s.h = g.Height;
	s.flags = g.Flags;
	s.repaint = g.IsToRepaint ? 1 : 0;
	s.sticky = g.IsSticky ? 1 : 0;
	s.disabled = g.IsDisabled ? 1 : 0;
	return s;
}

PeerState rust_peer_state(void *p)
{
	PeerState s;
	std::memset(&s, 0, sizeof(s));
	s.x = cnc_control_peer_get_x(p);
	s.y = cnc_control_peer_get_y(p);
	s.w = cnc_control_peer_get_width(p);
	s.h = cnc_control_peer_get_height(p);
	s.flags = cnc_control_peer_get_flags(p);
	s.repaint = (int)cnc_control_peer_get_to_repaint(p);
	s.sticky = (int)cnc_control_peer_get_is_sticky(p);
	s.disabled = (int)cnc_control_peer_get_is_disabled(p);
	return s;
}

void check_peer_same(const PeerState &cpp, const PeerState &rust)
{
	check_eq(cpp.x, rust.x, "peer x agrees");
	check_eq(cpp.y, rust.y, "peer y agrees");
	check_eq(cpp.w, rust.w, "peer width agrees");
	check_eq(cpp.h, rust.h, "peer height agrees");
	check_u(cpp.flags, rust.flags, "peer flags agree");
	check_eq(cpp.repaint, rust.repaint, "peer repaint flag agrees");
	check_eq(cpp.sticky, rust.sticky, "peer sticky flag agrees");
	check_eq(cpp.disabled, rust.disabled, "peer disabled flag agrees");
}

void reset_records(void)
{
	CNC_Control_Peer_Record_Reset();
	cnc_control_peer_record_reset();
	CNC_Control_Stuck_Reset();
	cnc_control_stuck_reset();
}

struct Pair {
	ControlClass cpp;
	void *rust;
	Pair(unsigned id, int x, int y, int w, int h, unsigned flags, int sticky)
		: cpp(id, x, y, w, h, flags, sticky),
		  rust(cnc_control_create(id, x, y, w, h, flags, sticky)) {}
	~Pair() { cnc_control_destroy(rust); }
};

struct PeerPair {
	GadgetClass cpp;
	void *rust;
	PeerPair(int x, int y, int w, int h, unsigned flags, int sticky)
		: cpp(x, y, w, h, flags, sticky),
		  rust(cnc_control_peer_new(x, y, w, h, flags, sticky)) {}
	~PeerPair() { cnc_control_peer_free(rust); }
};

void link(Pair &control, PeerPair &peer)
{
	control.cpp.Make_Peer(peer.cpp);
	cnc_control_make_peer(control.rust, peer.rust);
}

// Run one `Action` on both sides and compare answer and every recorded value.
void action(Pair &p, unsigned flags, int key_in, int *cpp_key, int *rust_key)
{
	KeyNumType key = (KeyNumType)key_in;
	int cpp_ret = p.cpp.Action(flags, key);
	int rust_out = key_in;
	int rust_ret = cnc_control_action(p.rust, flags, key_in, &rust_out);
	*cpp_key = (int)key;
	*rust_key = rust_out;
	check_eq(cpp_ret, rust_ret, "Action return value agrees");
	check_eq(*cpp_key, *rust_key, "Action key agrees");
}

int draw(Pair &p, int forced)
{
	int cpp_ret = p.cpp.Draw_Me(forced);
	int rust_ret = cnc_control_draw_me(p.rust, forced);
	check_eq(cpp_ret, rust_ret, "Draw_Me return value agrees");
	return cpp_ret;
}

} // namespace

int main(void)
{
	std::printf("==> the shipped constructor\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 30, 40, 50, 60, 0x0011u, 0);
		ControlState cpp = cpp_state(p.cpp);
		ControlState rust = rust_state(p.rust);
		check_eq(7, (int)cpp.id, "C++ records the ID");
		check_eq(30, cpp.x, "C++ records x");
		check_eq(40, cpp.y, "C++ records y");
		check_eq(50, cpp.w, "C++ records the width");
		check_eq(60, cpp.h, "C++ records the height");
		check_u(0x0011u, cpp.flags, "C++ records the flags");
		check_eq(0, cpp.repaint, "C++ starts unrepainted");
		check_eq(0, cpp.sticky, "C++ is not sticky");
		check_eq(0, cpp.disabled, "C++ is enabled");
		check_eq(0, cpp.has_peer, "C++ starts with a null peer");
		check_state_same(cpp, rust);
		check_u(7, cnc_control_get_id_by_virtual(p.rust), "Rust Get_ID answers the ID");
		check_eq(7, (int)p.cpp.Get_ID(), "C++ Get_ID answers the ID");
	}

	std::printf("==> the sticky constructor adds the left-button pair\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 10, 10, 0x0010u, 1);
		ControlState cpp = cpp_state(p.cpp);
		ControlState rust = rust_state(p.rust);
		check_u(0x0015u, cpp.flags, "LEFTPRESS|LEFTRELEASE are added");
		check_eq(1, cpp.sticky, "the sticky bit is set");
		check_state_same(cpp, rust);
	}

	std::printf("==> the copy constructor carries the base, the ID and the peer\n");
	{
		case_index++;
		reset_records();
		Pair p(9, 11, 12, 13, 14, 0x0011u, 1);
		PeerPair peer(1, 2, 3, 4, 0x0001u, 0);
		link(p, peer);
		p.cpp.IsToRepaint = true;
		cnc_control_set_to_repaint(p.rust, 1);

		ControlClass cpp_copy(p.cpp);
		void *rust_copy = cnc_control_copy(p.rust);
		ControlState cpp = cpp_state(cpp_copy);
		ControlState rust = rust_state(rust_copy);
		check_eq(9, (int)cpp.id, "the ID is copied");
		check_eq(11, cpp.x, "x is copied");
		check_eq(1, cpp.sticky, "the sticky bit is copied");
		check_eq(1, cpp.repaint, "the repaint flag is copied");
		check_eq(1, cpp.has_peer, "the peer link is copied, not reset");
		check_eq(1, cpp_copy.Peer == &peer.cpp, "the copy points at the same peer");
		check_state_same(cpp, rust);
		check_eq(1, cnc_control_has_peer(rust_copy), "Rust copies the peer link");
		cnc_control_destroy(rust_copy);
	}

	std::printf("==> action with no flags changes nothing\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 0, 0, 1, 1, 0x0011u, 0);
		int cpp_key = 0, rust_key = 0;
		action(p, 0, 1234, &cpp_key, &rust_key);
		check_eq(1234, cpp_key, "the key is untouched");
		check_eq(0, cpp_state(p.cpp).repaint, "no repaint is flagged");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
		Notify cpp = cpp_notify();
		Notify rust = rust_notify();
		check_eq(0, cpp.calls, "no peer to notify");
		check_notify_same(cpp, rust);
	}

	std::printf("==> action with flags assigns the pseudo-key\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 0, 0, 1, 1, 0x0011u, 0);
		int cpp_key = 0, rust_key = 0;
		action(p, 0x0001u, 0, &cpp_key, &rust_key);
		check_eq(0x8007, cpp_key, "the key is ID | KN_BUTTON");
		check_eq(1, cpp_state(p.cpp).repaint, "the action flags a repaint");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
	}

	std::printf("==> action with a zero ID reports KN_NONE\n");
	{
		case_index++;
		reset_records();
		Pair p(0, 0, 0, 1, 1, 0x0011u, 0);
		int cpp_key = 0, rust_key = 0;
		action(p, 0x0010u, 99, &cpp_key, &rust_key);
		check_eq(0, cpp_key, "the zero ID reports KN_NONE");
	}

	std::printf("==> action notifies the peer after the key assignment\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 0, 0, 1, 1, 0x0011u, 0);
		PeerPair peer(0, 0, 1, 1, 0x0001u, 0);
		link(p, peer);
		int cpp_key = 0, rust_key = 0;
		action(p, 0x0010u, 0, &cpp_key, &rust_key);
		check_eq(0x8007, cpp_key, "the pseudo-key is assigned");

		Notify cpp = cpp_notify();
		Notify rust = rust_notify();
		check_eq(1, cpp.calls, "one notification");
		check_u(0x0010u, cpp.flags[0], "the notification carries the flags");
		check_eq(0x8007, cpp.key[0],
			"Red Alert notifies the peer after the key is assigned");
		check_u(7, cpp.from[0], "the notification carries the source ID");
		check_notify_same(cpp, rust);
	}

	std::printf("==> action with no flags still notifies the peer\n");
	{
		case_index++;
		reset_records();
		Pair p(7, 0, 0, 1, 1, 0x0011u, 0);
		PeerPair peer(0, 0, 1, 1, 0x0001u, 0);
		link(p, peer);
		int cpp_key = 0, rust_key = 0;
		action(p, 0, 4321, &cpp_key, &rust_key);
		check_eq(4321, cpp_key, "the key is untouched");

		Notify cpp = cpp_notify();
		Notify rust = rust_notify();
		check_eq(1, cpp.calls, "the peer is notified regardless of flags");
		check_u(0, cpp.flags[0], "the notification carries no flags");
		check_eq(4321, cpp.key[0], "the notification carries the original key");
		check_u(7, cpp.from[0], "the source ID is carried");
		check_notify_same(cpp, rust);
	}

	std::printf("==> a sticky action takes and releases the StuckOn pointer\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 1, 1, 0x0011u, 1);
		int cpp_key = 0, rust_key = 0;
		action(p, 0x0001u, 0, &cpp_key, &rust_key);
		check_eq(1, CNC_Control_Stuck_Get() == &p.cpp, "LEFTPRESS sticks the gadget");
		check_eq(1, cnc_control_is_stuck(p.rust), "Rust sticks the same gadget");

		action(p, 0x0004u, 0, &cpp_key, &rust_key);
		check_eq(1, CNC_Control_Stuck_Get() == 0, "LEFTRELEASE clears it");
		check_eq(0, cnc_control_is_stuck(p.rust), "Rust clears it");

		Pair q(2, 0, 0, 1, 1, 0x0011u, 0);
		action(q, 0x0001u, 0, &cpp_key, &rust_key);
		check_eq(1, CNC_Control_Stuck_Get() == 0, "a non-sticky gadget never sticks");
		check_eq(0, cnc_control_is_stuck(q.rust), "Rust agrees");
	}

	std::printf("==> draw_me renders only when forced or flagged\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 1, 1, 0x0011u, 0);
		check_eq(0, draw(p, 0), "nothing to repaint");
		check_eq(1, draw(p, 1), "a forced draw renders");
		check_eq(0, cpp_state(p.cpp).repaint, "the forced draw clears the flag");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));

		p.cpp.IsToRepaint = true;
		cnc_control_set_to_repaint(p.rust, 1);
		check_eq(1, draw(p, 0), "the repaint flag renders once");
		check_eq(0, cpp_state(p.cpp).repaint, "the flag is consumed");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
		check_eq(0, draw(p, 0), "the next draw renders nothing");
	}

	std::printf("==> draw_me notifies the peer before its own gate\n");
	{
		case_index++;
		reset_records();
		Pair p(1, 0, 0, 1, 1, 0x0011u, 0);
		PeerPair peer(0, 0, 1, 1, 0x0001u, 0);
		link(p, peer);
		check_peer_same(cpp_peer_state(peer.cpp), rust_peer_state(peer.rust));

		peer.cpp.IsToRepaint = true;
		cnc_control_peer_set_to_repaint(peer.rust, 1);
		check_eq(0, draw(p, 0), "the control itself has nothing to render");
		check_eq(0, cpp_peer_state(peer.cpp).repaint,
			"the peer was drawn first and its flag cleared");
		check_peer_same(cpp_peer_state(peer.cpp), rust_peer_state(peer.rust));

		peer.cpp.IsToRepaint = false;
		cnc_control_peer_set_to_repaint(peer.rust, 0);
		check_eq(1, draw(p, 1), "a forced control renders");
		check_peer_same(cpp_peer_state(peer.cpp), rust_peer_state(peer.rust));

		p.cpp.IsToRepaint = true;
		cnc_control_set_to_repaint(p.rust, 1);
		peer.cpp.IsToRepaint = true;
		cnc_control_peer_set_to_repaint(peer.rust, 1);
		check_eq(1, draw(p, 0), "both flags render");
		check_eq(0, cpp_state(p.cpp).repaint, "the control flag is cleared");
		check_eq(0, cpp_peer_state(peer.cpp).repaint, "the peer flag is cleared");
		check_state_same(cpp_state(p.cpp), rust_state(p.rust));
		check_peer_same(cpp_peer_state(peer.cpp), rust_peer_state(peer.rust));
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
