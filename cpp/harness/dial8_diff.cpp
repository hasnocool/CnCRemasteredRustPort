// Differential harness for the Red Alert `Dial8Class`.
//
// The C++ side is the shipped `Dial8Class` over the closure stub; the Rust
// side is `rust/cnc_dial8`. Both are driven with the same inputs, and both
// record what they asked the display, mouse and facing layers for. Every
// recorded value is checked against the shipped arithmetic and against the
// other side.
//
// The C++ recorder layout is repeated verbatim from
// `cpp/extracted/dial8/dial8stub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.

#define private public
#define protected public
#include "dial8.h"
#undef private
#undef protected

#include <cstdint>
#include <cstdio>
#include <cstring>

// --- the C++ recorder (defined in dial8stub.cpp) --------------------------

struct CNC_Dial8_Record {
	int HideMouse;
	int ShowMouse;

	int BoxCalls;
	int BoxX[10];
	int BoxY[10];
	int BoxW[10];
	int BoxH[10];
	int BoxStyle[10];
	int BoxFilled[10];

	int LineCalls;
	int LineX1[4];
	int LineY1[4];
	int LineX2[4];
	int LineY2[4];
	int LineColor[4];

	int DesiredCalls;
	int DesiredX1[4];
	int DesiredY1[4];
	int DesiredX2[4];
	int DesiredY2[4];

	int PeerCalls;
	int PeerFlags[4];
	int PeerKey[4];
	int PeerFromID[4];
};

extern "C" const CNC_Dial8_Record *CNC_Dial8_Record_Get(void);
extern "C" void CNC_Dial8_Record_Reset(void);
extern "C" void CNC_Dial8_Set_Desired(int dir);
extern "C" void CNC_Dial8_Set_Mouse(int x, int y);
extern "C" void CNC_Dial8_Set_Scheme(int shadow, int highlight);
extern "C" void CNC_Dial8_Set_LogicPage_Seen(int on);
extern "C" void CNC_Dial8_Stuck_Reset(void);
extern "C" void *CNC_Dial8_Stuck_Get(void);

// --- the Rust recorder (`DrawRecord`) -------------------------------------

struct RustDrawRecord {
	int32_t HideMouse;
	int32_t ShowMouse;

	int32_t BoxCalls;
	int32_t BoxX[10];
	int32_t BoxY[10];
	int32_t BoxW[10];
	int32_t BoxH[10];
	int32_t BoxStyle[10];
	int32_t BoxFilled[10];

	int32_t LineCalls;
	int32_t LineX1[4];
	int32_t LineY1[4];
	int32_t LineX2[4];
	int32_t LineY2[4];
	int32_t LineColor[4];

	int32_t DesiredCalls;
	int32_t DesiredX1[4];
	int32_t DesiredY1[4];
	int32_t DesiredX2[4];
	int32_t DesiredY2[4];

	int32_t PeerCalls;
	int32_t PeerFlags[4];
	int32_t PeerKey[4];
	int32_t PeerFromID[4];
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_dial8_create(int id, int x, int y, int w, int h, uint8_t dir);
void cnc_dial8_destroy(void *dial);
int cnc_dial8_draw_me(void *dial, int forced);
int cnc_dial8_action(void *dial, unsigned flags, int *key);
void cnc_dial8_set_direction(void *dial, uint8_t dir);
int cnc_dial8_get_direction(void *dial);
int cnc_dial8_get_facing(void *dial);
int cnc_dial8_get_old_facing(void *dial);
int cnc_dial8_get_face_x(void *dial);
int cnc_dial8_get_face_y(void *dial);
int cnc_dial8_get_face_point(void *dial, int i, int j);
int cnc_dial8_get_face_line(void *dial, int i, int j);
int cnc_dial8_get_x(void *dial);
int cnc_dial8_get_y(void *dial);
int cnc_dial8_get_width(void *dial);
int cnc_dial8_get_height(void *dial);
unsigned cnc_dial8_get_flags(void *dial);
unsigned cnc_dial8_get_id(void *dial);
int cnc_dial8_get_is_sticky(void *dial);
int cnc_dial8_get_to_repaint(void *dial);
void cnc_dial8_set_to_repaint(void *dial, int repaint);
void cnc_dial8_set_peer(void *dial, void *peer);
int cnc_dial8_is_stuck(void *dial);
void cnc_dial8_stuck_reset(void);
void cnc_dial8_is_sel_reset(void);
void cnc_dial8_set_desired_facing8(int dir);
void cnc_dial8_set_mouse(int x, int y);
void cnc_dial8_set_scheme(int shadow, int highlight);
void cnc_dial8_set_logic_page_seen(int on);
void cnc_dial8_draw_reset(void);
const RustDrawRecord *cnc_dial8_draw_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

struct DrawSnapshot {
	int hide, show;
	int box_calls;
	int box_x[10], box_y[10], box_w[10], box_h[10], box_style[10], box_filled[10];
	int line_calls;
	int line_x1[4], line_y1[4], line_x2[4], line_y2[4], line_color[4];
	int desired_calls;
	int desired_x1[4], desired_y1[4], desired_x2[4], desired_y2[4];
	int peer_calls;
	int peer_flags[4], peer_key[4], peer_from_id[4];
};

DrawSnapshot from_cpp(void)
{
	const CNC_Dial8_Record *r = CNC_Dial8_Record_Get();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideMouse;
	s.show = r->ShowMouse;
	s.box_calls = r->BoxCalls;
	for (int i = 0; i < 10; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
	}
	s.line_calls = r->LineCalls;
	for (int i = 0; i < 4; i++) {
		s.line_x1[i] = r->LineX1[i];
		s.line_y1[i] = r->LineY1[i];
		s.line_x2[i] = r->LineX2[i];
		s.line_y2[i] = r->LineY2[i];
		s.line_color[i] = r->LineColor[i];
	}
	s.desired_calls = r->DesiredCalls;
	for (int i = 0; i < 4; i++) {
		s.desired_x1[i] = r->DesiredX1[i];
		s.desired_y1[i] = r->DesiredY1[i];
		s.desired_x2[i] = r->DesiredX2[i];
		s.desired_y2[i] = r->DesiredY2[i];
	}
	s.peer_calls = r->PeerCalls;
	for (int i = 0; i < 4; i++) {
		s.peer_flags[i] = r->PeerFlags[i];
		s.peer_key[i] = r->PeerKey[i];
		s.peer_from_id[i] = r->PeerFromID[i];
	}
	return s;
}

DrawSnapshot from_rust(void)
{
	const RustDrawRecord *r = cnc_dial8_draw_record();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideMouse;
	s.show = r->ShowMouse;
	s.box_calls = r->BoxCalls;
	for (int i = 0; i < 10; i++) {
		s.box_x[i] = r->BoxX[i];
		s.box_y[i] = r->BoxY[i];
		s.box_w[i] = r->BoxW[i];
		s.box_h[i] = r->BoxH[i];
		s.box_style[i] = r->BoxStyle[i];
		s.box_filled[i] = r->BoxFilled[i];
	}
	s.line_calls = r->LineCalls;
	for (int i = 0; i < 4; i++) {
		s.line_x1[i] = r->LineX1[i];
		s.line_y1[i] = r->LineY1[i];
		s.line_x2[i] = r->LineX2[i];
		s.line_y2[i] = r->LineY2[i];
		s.line_color[i] = r->LineColor[i];
	}
	s.desired_calls = r->DesiredCalls;
	for (int i = 0; i < 4; i++) {
		s.desired_x1[i] = r->DesiredX1[i];
		s.desired_y1[i] = r->DesiredY1[i];
		s.desired_x2[i] = r->DesiredX2[i];
		s.desired_y2[i] = r->DesiredY2[i];
	}
	s.peer_calls = r->PeerCalls;
	for (int i = 0; i < 4; i++) {
		s.peer_flags[i] = r->PeerFlags[i];
		s.peer_key[i] = r->PeerKey[i];
		s.peer_from_id[i] = r->PeerFromID[i];
	}
	return s;
}

void check_eq(int expected, int actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %d, got %d)\n",
			case_index, what, expected, actual);
	}
}

void check_snapshot_same(const DrawSnapshot &cpp, const DrawSnapshot &rust)
{
	check_eq(cpp.hide, rust.hide, "Hide_Mouse calls agree");
	check_eq(cpp.show, rust.show, "Show_Mouse calls agree");
	check_eq(cpp.box_calls, rust.box_calls, "Draw_Box calls agree");
	for (int i = 0; i < 10; i++) {
		check_eq(cpp.box_x[i], rust.box_x[i], "Draw_Box x agrees");
		check_eq(cpp.box_y[i], rust.box_y[i], "Draw_Box y agrees");
		check_eq(cpp.box_w[i], rust.box_w[i], "Draw_Box width agrees");
		check_eq(cpp.box_h[i], rust.box_h[i], "Draw_Box height agrees");
		check_eq(cpp.box_style[i], rust.box_style[i], "Draw_Box style agrees");
		check_eq(cpp.box_filled[i], rust.box_filled[i], "Draw_Box filled agrees");
	}
	check_eq(cpp.line_calls, rust.line_calls, "Draw_Line calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.line_x1[i], rust.line_x1[i], "Draw_Line x1 agrees");
		check_eq(cpp.line_y1[i], rust.line_y1[i], "Draw_Line y1 agrees");
		check_eq(cpp.line_x2[i], rust.line_x2[i], "Draw_Line x2 agrees");
		check_eq(cpp.line_y2[i], rust.line_y2[i], "Draw_Line y2 agrees");
		check_eq(cpp.line_color[i], rust.line_color[i], "Draw_Line color agrees");
	}
	check_eq(cpp.desired_calls, rust.desired_calls, "Desired_Facing8 calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.desired_x1[i], rust.desired_x1[i], "FaceX argument agrees");
		check_eq(cpp.desired_y1[i], rust.desired_y1[i], "FaceY argument agrees");
		check_eq(cpp.desired_x2[i], rust.desired_x2[i], "mouse x argument agrees");
		check_eq(cpp.desired_y2[i], rust.desired_y2[i], "mouse y argument agrees");
	}
	check_eq(cpp.peer_calls, rust.peer_calls, "Peer_To_Peer calls agree");
	for (int i = 0; i < 4; i++) {
		check_eq(cpp.peer_flags[i], rust.peer_flags[i], "peer flags agree");
		check_eq(cpp.peer_key[i], rust.peer_key[i], "peer key agrees");
		check_eq(cpp.peer_from_id[i], rust.peer_from_id[i], "peer from-ID agrees");
	}
}

struct Pair {
	Dial8Class cpp;
	ControlClass peer_cpp;
	void *rust;
	void *rust_peer;

	Pair(int id, int x, int y, int w, int h, int dir)
		: cpp(id, x, y, w, h, (DirType)dir), peer_cpp(77, 300, 400, 10, 10),
		  rust(cnc_dial8_create(id, x, y, w, h, (uint8_t)dir)),
		  rust_peer(cnc_dial8_create(77, 300, 400, 10, 10, 0)) {}
	~Pair()
	{
		cnc_dial8_destroy(rust);
		cnc_dial8_destroy(rust_peer);
	}
};

void reset_all(void)
{
	CNC_Dial8_Record_Reset();
	cnc_dial8_draw_reset();
	CNC_Dial8_Stuck_Reset();
	cnc_dial8_stuck_reset();
}

// The shipped function-static `is_sel` persists; a release makes the starting
// state deterministic on both sides.
void prime(Pair &p)
{
	int cpp_key = -1, rust_key = -1;
	p.cpp.Action(LEFTRELEASE, cpp_key);
	cnc_dial8_action(p.rust, LEFTRELEASE, &rust_key);
	check_eq(cpp_key, rust_key, "prime release key agrees");
	reset_all();
}

void compare_state(Pair &p)
{
	check_eq(p.cpp.X, cnc_dial8_get_x(p.rust), "X agrees");
	check_eq(p.cpp.Y, cnc_dial8_get_y(p.rust), "Y agrees");
	check_eq(p.cpp.Width, cnc_dial8_get_width(p.rust), "Width agrees");
	check_eq(p.cpp.Height, cnc_dial8_get_height(p.rust), "Height agrees");
	check_eq((int)p.cpp.Flags, (int)cnc_dial8_get_flags(p.rust), "Flags agree");
	check_eq((int)p.cpp.ID, (int)cnc_dial8_get_id(p.rust), "ID agrees");
	check_eq((int)p.cpp.IsSticky, cnc_dial8_get_is_sticky(p.rust), "IsSticky agrees");
	check_eq((int)p.cpp.IsToRepaint, cnc_dial8_get_to_repaint(p.rust), "IsToRepaint agrees");
	check_eq((int)p.cpp.Direction, cnc_dial8_get_direction(p.rust), "Direction agrees");
	check_eq((int)p.cpp.Facing, cnc_dial8_get_facing(p.rust), "Facing agrees");
	check_eq((int)p.cpp.OldFacing, cnc_dial8_get_old_facing(p.rust), "OldFacing agrees");
	check_eq(p.cpp.FaceX, cnc_dial8_get_face_x(p.rust), "FaceX agrees");
	check_eq(p.cpp.FaceY, cnc_dial8_get_face_y(p.rust), "FaceY agrees");
	for (int i = 0; i < 8; i++) {
		check_eq(p.cpp.FacePoint[i][0], cnc_dial8_get_face_point(p.rust, i, 0), "FacePoint x agrees");
		check_eq(p.cpp.FacePoint[i][1], cnc_dial8_get_face_point(p.rust, i, 1), "FacePoint y agrees");
		check_eq(p.cpp.FaceLine[i][0], cnc_dial8_get_face_line(p.rust, i, 0), "FaceLine x agrees");
		check_eq(p.cpp.FaceLine[i][1], cnc_dial8_get_face_line(p.rust, i, 1), "FaceLine y agrees");
	}
}

void compare_draw(Pair &p, bool forced)
{
	reset_all();
	DrawSnapshot cpp_before, rust_before;
	cpp_before = from_cpp();
	rust_before = from_rust();
	check_snapshot_same(cpp_before, rust_before);

	int cpp_ret = p.cpp.Draw_Me(forced ? 1 : 0);
	int rust_ret = cnc_dial8_draw_me(p.rust, forced ? 1 : 0);
	check_eq(cpp_ret, rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(from_cpp(), from_rust());
	compare_state(p);
}

} // namespace

int main(void)
{
	CNC_Dial8_Set_Scheme(9, 15);
	cnc_dial8_set_scheme(9, 15);

	std::printf("==> the shipped constructor geometry\n");
	{
		const int cases[][6] = {
			{5, 100, 50, 40, 20, 0}, {1, 0, 0, 1, 1, 32},
			{2, -10, -20, 37, 91, 255}, {3, 640, 480, 64, 64, 128},
			{0, 17, 23, 33, 47, 224},
		};
		for (auto &c : cases) {
			case_index++;
			Pair p(c[0], c[1], c[2], c[3], c[4], (DirType)c[5]);
			compare_state(p);
			check_eq(7, (int)p.cpp.Flags, "the sticky constructor keeps the 1|2|4 mask");
			check_eq(1, (int)p.cpp.IsSticky, "sticky is true");
		}
	}

	std::printf("==> Set_Direction over the whole 0..255 range\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		for (int dir = 0; dir < 256; dir++) {
			p.cpp.Set_Direction((DirType)dir);
			cnc_dial8_set_direction(p.rust, (uint8_t)dir);
			compare_state(p);
		}
	}

	std::printf("==> forced draws, visible and off-page, every facing\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		for (int on = 0; on < 2; on++) {
			CNC_Dial8_Set_LogicPage_Seen(on);
			cnc_dial8_set_logic_page_seen(on);
			for (int dir = 0; dir < 256; dir++) {
				p.cpp.Set_Direction((DirType)dir);
				cnc_dial8_set_direction(p.rust, (uint8_t)dir);
				compare_state(p);
				compare_draw(p, true);
				DrawSnapshot r = from_cpp();
				check_eq(9, r.line_color[0], "the shadow line is the scheme's Shadow");
				check_eq(15, r.line_color[1], "the hand line is the scheme's Highlight");
			}
		}
	}

	std::printf("==> the line colours follow the scheme pointer\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		CNC_Dial8_Set_Scheme(3, 7);
		cnc_dial8_set_scheme(3, 7);
		compare_draw(p, true);
		DrawSnapshot cpp = from_cpp();
		DrawSnapshot rust = from_rust();
		check_eq(3, cpp.line_color[0], "shadow follows the supplied scheme");
		check_eq(7, cpp.line_color[1], "highlight follows the supplied scheme");
		check_eq(cpp.line_color[0], rust.line_color[0], "the shadow agrees");
		check_eq(cpp.line_color[1], rust.line_color[1], "the highlight agrees");

		CNC_Dial8_Set_Scheme(200, 1);
		cnc_dial8_set_scheme(200, 1);
		compare_draw(p, true);
		cpp = from_cpp();
		rust = from_rust();
		check_eq(200, cpp.line_color[0], "a new shadow is picked up");
		check_eq(1, cpp.line_color[1], "a new highlight is picked up");
		check_eq(cpp.line_color[0], rust.line_color[0], "the new shadow agrees");
		check_eq(cpp.line_color[1], rust.line_color[1], "the new highlight agrees");

		CNC_Dial8_Set_Scheme(9, 15);
		cnc_dial8_set_scheme(9, 15);
	}

	std::printf("==> unforced draw and the repaint flag\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		CNC_Dial8_Set_LogicPage_Seen(1);
		cnc_dial8_set_logic_page_seen(1);
		compare_draw(p, false);

		p.cpp.IsToRepaint = 1;
		cnc_dial8_set_to_repaint(p.rust, 1);
		compare_draw(p, false);
		compare_draw(p, false);
	}

	std::printf("==> press with every desired facing\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		prime(p);
		for (int dir = 0; dir < 256; dir++) {
			reset_all();
			CNC_Dial8_Set_Desired(dir);
			cnc_dial8_set_desired_facing8(dir);
			CNC_Dial8_Set_Mouse(dir + 3, 255 - dir);
			cnc_dial8_set_mouse(dir + 3, 255 - dir);
			int cpp_key = -7, rust_key = -7;
			int cpp_ret = p.cpp.Action(LEFTPRESS, cpp_key);
			int rust_ret = cnc_dial8_action(p.rust, LEFTPRESS, &rust_key);
			check_eq(cpp_ret, rust_ret, "press return agrees");
			check_eq(cpp_key, rust_key, "press key agrees");
			compare_state(p);
			check_snapshot_same(from_cpp(), from_rust());
		}
	}

	std::printf("==> held press after a selecting press\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		prime(p);
		CNC_Dial8_Set_Desired(32);
		cnc_dial8_set_desired_facing8(32);
		int cpp_key = -1, rust_key = -1;
		p.cpp.Action(LEFTPRESS, cpp_key);
		cnc_dial8_action(p.rust, LEFTPRESS, &rust_key);
		compare_state(p);
		for (int dir = 0; dir < 256; dir += 7) {
			reset_all();
			CNC_Dial8_Set_Desired(dir);
			cnc_dial8_set_desired_facing8(dir);
			CNC_Dial8_Set_Mouse(50 + dir, 60 - dir);
			cnc_dial8_set_mouse(50 + dir, 60 - dir);
			cpp_key = rust_key = -7;
			int cpp_ret = p.cpp.Action(LEFTHELD, cpp_key);
			int rust_ret = cnc_dial8_action(p.rust, LEFTHELD, &rust_key);
			check_eq(cpp_ret, rust_ret, "held return agrees");
			check_eq(cpp_key, rust_key, "held key agrees");
			compare_state(p);
			check_snapshot_same(from_cpp(), from_rust());
		}
	}

	std::printf("==> release and sticky processing\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		prime(p);
		CNC_Dial8_Set_Desired(96);
		cnc_dial8_set_desired_facing8(96);
		int cpp_key = -1, rust_key = -1;
		p.cpp.Action(LEFTPRESS, cpp_key);
		cnc_dial8_action(p.rust, LEFTPRESS, &rust_key);
		check_eq((CNC_Dial8_Stuck_Get() == &p.cpp) ? 1 : 0,
			cnc_dial8_is_stuck(p.rust), "both sides are stuck after the press");

		cpp_key = rust_key = -7;
		int cpp_ret = p.cpp.Action(LEFTRELEASE, cpp_key);
		int rust_ret = cnc_dial8_action(p.rust, LEFTRELEASE, &rust_key);
		check_eq(cpp_ret, rust_ret, "release return agrees");
		check_eq(cpp_key, rust_key, "release key agrees");
		check_eq((CNC_Dial8_Stuck_Get() == 0) ? 1 : 0,
			cnc_dial8_is_stuck(p.rust) ? 0 : 1, "both sides clear the stick");
		compare_state(p);
	}

	std::printf("==> peer notification and the peer redraw gate\n");
	{
		case_index++;
		Pair p(5, 100, 50, 40, 20, 0);
		prime(p);
		p.cpp.Peer = &p.peer_cpp;
		cnc_dial8_set_peer(p.rust, p.rust_peer);
		CNC_Dial8_Set_Desired(96);
		cnc_dial8_set_desired_facing8(96);
		reset_all();
		int cpp_key = -1, rust_key = -1;
		int cpp_ret = p.cpp.Action(LEFTPRESS, cpp_key);
		int rust_ret = cnc_dial8_action(p.rust, LEFTPRESS, &rust_key);
		check_eq(cpp_ret, rust_ret, "peer press return agrees");
		check_eq(cpp_key, rust_key, "peer press key agrees");
		check_snapshot_same(from_cpp(), from_rust());

		p.peer_cpp.IsToRepaint = 1;
		cnc_dial8_set_to_repaint(p.rust_peer, 1);
		reset_all();
		CNC_Dial8_Set_LogicPage_Seen(0);
		cnc_dial8_set_logic_page_seen(0);
		cpp_ret = p.cpp.Draw_Me(1);
		rust_ret = cnc_dial8_draw_me(p.rust, 1);
		check_eq(cpp_ret, rust_ret, "peer draw return agrees");
		check_eq((int)p.peer_cpp.IsToRepaint, cnc_dial8_get_to_repaint(p.rust_peer),
			"the peer redraw gate agrees");
		check_snapshot_same(from_cpp(), from_rust());
	}

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
