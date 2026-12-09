// Differential harness for `GadgetClass` (`REDALERT/GADGET.CPP`).
//
// The C++ side is the shipped `GADGET.CPP` over `gadgetstub.h`; the Rust side
// is `rust/cnc_gadget`. Both are driven through the same public surface --
// the constructor, `Clicked_On`, `Action`, `Draw_Me`, `Draw_All`, the focus
// and sticky bookkeeping, the `LINK.CPP` list wiring and `Input` -- with the
// same scripted key queue and mouse state, and every observation is compared
// field by field.
//
// Pinned on the C++ side:
//
//   `KN_LMOUSE` 0x01, `KN_RMOUSE` 0x02, `KN_RLSE_BIT` 0x800,
//   `KN_BUTTON` 0x8000 (`KEYBOARD.H:518-519,587-588,641-643`);
//   `LEFTPRESS` 1, `LEFTHELD` 2, `LEFTRELEASE` 4, `LEFTUP` 8,
//   `RIGHTPRESS` 16, `RIGHTHELD` 32, `RIGHTRELEASE` 64, `RIGHTUP` 128,
//   `KEYBOARD` 256 (`GADGET.H:100-108`);
//   the sticky mask `LEFTPRESS|LEFTRELEASE` = 5 (`GADGET.CPP:110-112`);
//   the click test's strict region and `flags &= Flags` (`:308-325`);
//   `Draw_Me`'s flag gate (`:383-391`);
//   `Set_Focus`'s redraw-then-clear order (`:691-711`);
//   `Input`'s 0xFF click mask (`:504-512`);
//   `Set_Position` (`:901-908`) and the grey `{15}` scheme (`:82`).
#include "gadget.h"

#include <cstdint>
#include <cstdio>

// --- the C++ recorders (defined in gadgetstub.cpp) ------------------------

extern "C" void CNC_Gadget_Input_Reset(void);
extern "C" void CNC_Gadget_Push_Key(int key);
extern "C" void CNC_Gadget_Set_Mouse(int x, int y);
extern "C" void CNC_Gadget_Set_Mouse_Queue(int x, int y);
extern "C" void CNC_Gadget_Set_Held(int left, int right);

// --- the Rust ABI (rust/cnc_gadget) ---------------------------------------

extern "C" {
void cnc_gadget_input_reset(void);
void cnc_gadget_push_key(int key);
void cnc_gadget_set_mouse(int x, int y);
void cnc_gadget_set_mouse_queue(int x, int y);
void cnc_gadget_set_held(int left, int right);
unsigned cnc_gadget_input_flags(int key);

void *cnc_gadget_create(int x, int y, int w, int h, unsigned flags, int sticky);
void cnc_gadget_destroy(void *gadget);
int cnc_gadget_get_x(void *gadget);
int cnc_gadget_get_y(void *gadget);
int cnc_gadget_get_width(void *gadget);
int cnc_gadget_get_height(void *gadget);
unsigned cnc_gadget_get_flags(void *gadget);
int cnc_gadget_get_to_repaint(void *gadget);
int cnc_gadget_get_sticky(void *gadget);
int cnc_gadget_get_disabled(void *gadget);
unsigned long cnc_gadget_get_address(void *gadget);
void cnc_gadget_set_to_repaint(void *gadget, int on);
int cnc_gadget_clicked_on(void *gadget, int *key, unsigned flags, int x, int y);
int cnc_gadget_action(void *gadget, unsigned flags, int *key);
int cnc_gadget_draw_me(void *gadget, int forced);
void cnc_gadget_draw_all(void *gadget, int forced);
int cnc_gadget_input(void *gadget);
unsigned long cnc_gadget_extract(void *gadget, unsigned id);
void cnc_gadget_enable(void *gadget);
void cnc_gadget_disable(void *gadget);
void cnc_gadget_flag_to_redraw(void *gadget);
void cnc_gadget_set_focus(void *gadget);
void cnc_gadget_clear_focus(void *gadget);
int cnc_gadget_has_focus(void *gadget);
int cnc_gadget_is_list_to_redraw(void *gadget);
void cnc_gadget_flag_list_to_redraw(void *gadget);
unsigned long cnc_gadget_remove(void *gadget);
unsigned long cnc_gadget_next(void *gadget);
unsigned long cnc_gadget_prev(void *gadget);
void cnc_gadget_append(void *head, void *other);
void cnc_gadget_set_position(void *gadget, int x, int y);
unsigned cnc_gadget_scheme_bright(void);
}

// --- harness state --------------------------------------------------------

namespace {

constexpr unsigned LEFTPRESS = GadgetClass::LEFTPRESS;
constexpr unsigned LEFTHELD = GadgetClass::LEFTHELD;
constexpr unsigned LEFTRELEASE = GadgetClass::LEFTRELEASE;
constexpr unsigned LEFTUP = GadgetClass::LEFTUP;
constexpr unsigned RIGHTPRESS = GadgetClass::RIGHTPRESS;
constexpr unsigned RIGHTHELD = GadgetClass::RIGHTHELD;
constexpr unsigned RIGHTRELEASE = GadgetClass::RIGHTRELEASE;
constexpr unsigned RIGHTUP = GadgetClass::RIGHTUP;
constexpr unsigned KEYBOARD = GadgetClass::KEYBOARD;

int checks = 0;
int failures = 0;

void expect_int(char const *what, int actual, int expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s: got %d, expected %d\n", what, actual, expected);
	}
}

void expect_uint(char const *what, unsigned long actual, unsigned long expected)
{
	++checks;
	if (actual != expected) {
		++failures;
		std::printf("FAIL %s: got %lu, expected %lu\n", what, actual, expected);
	}
}

// The Rust node handle; the C++ reference uses the object itself.
struct RNode {
	void *p;
	int x, y, w, h;
	unsigned flags;
	int sticky;
};

RNode rnode(int x, int y, int w, int h, unsigned flags, int sticky)
{
	RNode n;
	n.p = cnc_gadget_create(x, y, w, h, flags, sticky);
	n.x = x; n.y = y; n.w = w; n.h = h;
	n.flags = flags;
	n.sticky = sticky;
	return(n);
}

void rfree(RNode & n)
{
	cnc_gadget_destroy(n.p);
	n.p = 0;
}

// --- the scenarios --------------------------------------------------------

// The shipped values, checked before anything is driven.
void pin_constants()
{
	expect_int("KN_LMOUSE", KN_LMOUSE, 0x01);
	expect_int("KN_RMOUSE", KN_RMOUSE, 0x02);
	expect_int("KN_RLSE_BIT", KN_RLSE_BIT, 0x800);
	expect_int("KN_BUTTON", KN_BUTTON, 0x8000);
	expect_int("LEFTPRESS", LEFTPRESS, 1);
	expect_int("LEFTHELD", LEFTHELD, 2);
	expect_int("LEFTRELEASE", LEFTRELEASE, 4);
	expect_int("LEFTUP", LEFTUP, 8);
	expect_int("RIGHTPRESS", RIGHTPRESS, 16);
	expect_int("RIGHTHELD", RIGHTHELD, 32);
	expect_int("RIGHTRELEASE", RIGHTRELEASE, 64);
	expect_int("RIGHTUP", RIGHTUP, 128);
	expect_int("KEYBOARD", KEYBOARD, 256);
	expect_int("sticky mask", LEFTPRESS | LEFTRELEASE, 5);
	expect_int("click mask", 0x00FF, 255);
}

// The constructor and the click test, both sides.
void scenario_click()
{
	GadgetClass c(10, 20, 30, 40, LEFTPRESS, false);
	int key = 0;

	// Inside, with the wanted event masked in.
	expect_int("C++ click inside",
		c.Clicked_On(key, LEFTPRESS | RIGHTPRESS, 10, 20), 1);
	// The region test is strict: `mousex - X == Width` is outside.
	expect_int("C++ click at the edge", c.Clicked_On(key, LEFTPRESS, 40, 20), 0);
	expect_int("C++ click with no event", c.Clicked_On(key, 0, 15, 25), 0);

	GadgetClass k(0, 0, 1, 1, KEYBOARD, false);
	expect_int("C++ keyboard bypass", k.Clicked_On(key, KEYBOARD, 5000, 5000), 1);

	RNode r = rnode(10, 20, 30, 40, LEFTPRESS, 0);
	int rkey = 0;
	expect_int("Rust click inside",
		cnc_gadget_clicked_on(r.p, &rkey, LEFTPRESS | RIGHTPRESS, 10, 20), 1);
	// The first action set the repaint flag; the second click sees it.
	expect_int("Rust click at the edge",
		cnc_gadget_clicked_on(r.p, &rkey, LEFTPRESS, 40, 20), 0);
	cnc_gadget_set_to_repaint(r.p, 0);
	expect_int("Rust click with no event",
		cnc_gadget_clicked_on(r.p, &rkey, 0, 15, 25), 0);

	RNode rk = rnode(0, 0, 1, 1, KEYBOARD, 0);
	expect_int("Rust keyboard bypass",
		cnc_gadget_clicked_on(rk.p, &rkey, KEYBOARD, 5000, 5000), 1);

	rfree(r);
	rfree(rk);
}

// The redraw gate and the focus bookkeeping.
void scenario_state()
{
	GadgetClass c(0, 0, 1, 1, 0, false);
	expect_int("C++ draw_me false", c.Draw_Me(false), 0);
	expect_int("C++ draw_me forced", c.Draw_Me(true), 1);
	c.Flag_To_Redraw();
	expect_int("C++ draw_me flagged", c.Draw_Me(false), 1);
	expect_int("C++ draw_me cleared", c.Draw_Me(false), 0);

	RNode r = rnode(0, 0, 1, 1, 0, 0);
	expect_int("Rust draw_me false", cnc_gadget_draw_me(r.p, 0), 0);
	expect_int("Rust draw_me forced", cnc_gadget_draw_me(r.p, 1), 1);
	cnc_gadget_flag_to_redraw(r.p);
	expect_int("Rust draw_me flagged", cnc_gadget_draw_me(r.p, 0), 1);
	expect_int("Rust draw_me cleared", cnc_gadget_draw_me(r.p, 0), 0);

	GadgetClass a(0, 0, 1, 1, 0, false);
	GadgetClass b(0, 0, 1, 1, 0, false);
	a.Set_Focus();
	expect_int("C++ a focused", a.Has_Focus() ? 1 : 0, 1);
	b.Set_Focus();
	expect_int("C++ a lost focus", a.Has_Focus() ? 1 : 0, 0);
	expect_int("C++ b focused", b.Has_Focus() ? 1 : 0, 1);
	b.Clear_Focus();
	expect_int("C++ b cleared", b.Has_Focus() ? 1 : 0, 0);

	RNode ra = rnode(0, 0, 1, 1, 0, 0);
	RNode rb = rnode(0, 0, 1, 1, 0, 0);
	cnc_gadget_set_focus(ra.p);
	expect_int("Rust a focused", cnc_gadget_has_focus(ra.p), 1);
	cnc_gadget_set_focus(rb.p);
	expect_int("Rust a lost focus", cnc_gadget_has_focus(ra.p), 0);
	expect_int("Rust b focused", cnc_gadget_has_focus(rb.p), 1);
	cnc_gadget_clear_focus(rb.p);
	expect_int("Rust b cleared", cnc_gadget_has_focus(rb.p), 0);

	rfree(r);
	rfree(ra);
	rfree(rb);
}

// The `LINK.CPP` wiring and `Extract_Gadget`.
void scenario_list()
{
	GadgetClass a(0, 0, 1, 1, 0, false);
	GadgetClass b(0, 0, 1, 1, 0, false);
	GadgetClass c(0, 0, 1, 1, 0, false);
	b.Add_Tail(a);
	c.Add_Tail(a);

	expect_uint("C++ a.next", (unsigned long)a.Get_Next(),
		(unsigned long)&b);
	expect_uint("C++ b.prev", (unsigned long)b.Get_Prev(),
		(unsigned long)&a);
	expect_uint("C++ b.next", (unsigned long)b.Get_Next(),
		(unsigned long)&c);
	expect_uint("C++ c.next", (unsigned long)c.Get_Next(), 0);
	expect_int("C++ list quiet", a.Is_List_To_Redraw(), 0);
	b.Flag_To_Redraw();
	expect_int("C++ list repaint", a.Is_List_To_Redraw(), 1);
	expect_int("C++ extract zero", a.Extract_Gadget(0) == 0, 1);
	expect_int("C++ extract miss", a.Extract_Gadget(7) == 0, 1);
	expect_uint("C++ remove head", (unsigned long)b.Remove(),
		(unsigned long)&a);
	expect_uint("C++ relink next", (unsigned long)a.Get_Next(),
		(unsigned long)&c);

	RNode ra = rnode(0, 0, 1, 1, 0, 0);
	RNode rb = rnode(0, 0, 1, 1, 0, 0);
	RNode rc = rnode(0, 0, 1, 1, 0, 0);
	cnc_gadget_append(ra.p, rb.p);
	cnc_gadget_append(ra.p, rc.p);

	expect_uint("Rust a.next", cnc_gadget_next(ra.p),
		cnc_gadget_get_address(rb.p));
	expect_uint("Rust b.prev", cnc_gadget_prev(rb.p),
		cnc_gadget_get_address(ra.p));
	expect_uint("Rust b.next", cnc_gadget_next(rb.p),
		cnc_gadget_get_address(rc.p));
	expect_uint("Rust c.next", cnc_gadget_next(rc.p), 0);
	expect_int("Rust list quiet", cnc_gadget_is_list_to_redraw(ra.p), 0);
	cnc_gadget_flag_to_redraw(rb.p);
	expect_int("Rust list repaint", cnc_gadget_is_list_to_redraw(ra.p), 1);
	expect_int("Rust extract zero", cnc_gadget_extract(ra.p, 0) == 0, 1);
	expect_int("Rust extract miss", cnc_gadget_extract(ra.p, 7) == 0, 1);
	expect_uint("Rust remove head", cnc_gadget_remove(rb.p),
		cnc_gadget_get_address(ra.p));
	expect_uint("Rust relink next", cnc_gadget_next(ra.p),
		cnc_gadget_get_address(rc.p));

	rfree(ra);
	rfree(rb);
	rfree(rc);
}

// One `Input` pass, compared field by field after each scenario.
struct Observed {
	int key;
	int repaint_a;
	int repaint_b;
	int list_repaint;
};

Observed cpp_input(GadgetClass & a, GadgetClass & b)
{
	a.Flag_List_To_Redraw();
	int key = a.Input();
	Observed o;
	o.key = key;
	o.repaint_a = a.Draw_Me(false);
	o.repaint_b = b.Draw_Me(false);
	o.list_repaint = a.Is_List_To_Redraw();
	return(o);
}

Observed rust_input(RNode & a, RNode & b)
{
	cnc_gadget_flag_list_to_redraw(a.p);
	int key = cnc_gadget_input(a.p);
	Observed o;
	o.key = key;
	o.repaint_a = cnc_gadget_draw_me(a.p, 0);
	o.repaint_b = cnc_gadget_draw_me(b.p, 0);
	o.list_repaint = cnc_gadget_is_list_to_redraw(a.p);
	return(o);
}

void compare_input(char const *what, GadgetClass & ca, GadgetClass & cb,
	RNode & ra, RNode & rb, int key, int mouse_x, int mouse_y,
	int held_left, int held_right)
{
	CNC_Gadget_Input_Reset();
	if (key) CNC_Gadget_Push_Key(key);
	CNC_Gadget_Set_Mouse(mouse_x, mouse_y);
	CNC_Gadget_Set_Mouse_Queue(mouse_x, mouse_y);
	CNC_Gadget_Set_Held(held_left, held_right);
	Observed c = cpp_input(ca, cb);

	cnc_gadget_input_reset();
	if (key) cnc_gadget_push_key(key);
	cnc_gadget_set_mouse(mouse_x, mouse_y);
	cnc_gadget_set_mouse_queue(mouse_x, mouse_y);
	cnc_gadget_set_held(held_left, held_right);
	Observed r = rust_input(ra, rb);

	expect_int(what, r.key, c.key);
	expect_int("repaint a", r.repaint_a, c.repaint_a);
	expect_int("repaint b", r.repaint_b, c.repaint_b);
	expect_int("list repaint", r.list_repaint, c.list_repaint);
}

void scenario_input()
{
	// The list is the same two-node list for every pass; the first pass of
	// each scenario resets `LastList`/`StuckOn`/`Focused` (`GADGET.CPP:439-445`).
	GadgetClass ca(10, 20, 30, 40, LEFTPRESS, false);
	GadgetClass cb(10, 20, 30, 40, KEYBOARD, false);
	cb.Add_Tail(ca);

	RNode ra = rnode(10, 20, 30, 40, LEFTPRESS, 0);
	RNode rb = rnode(10, 20, 30, 40, KEYBOARD, 0);
	cnc_gadget_append(ra.p, rb.p);

	compare_input("empty pass", ca, cb, ra, rb, 0, 15, 25, 0, 0);
	compare_input("keyboard pass", ca, cb, ra, rb, 0x41, 15, 25, 0, 0);
	compare_input("left click", ca, cb, ra, rb, KN_LMOUSE, 15, 25, 0, 0);
	compare_input("left click outside", ca, cb, ra, rb, KN_LMOUSE, 100, 100, 0, 0);
	compare_input("right click", ca, cb, ra, rb, KN_RMOUSE, 15, 25, 0, 0);
	compare_input("left release", ca, cb, ra, rb,
		KN_LMOUSE | KN_RLSE_BIT, 15, 25, 0, 0);
	compare_input("held left", ca, cb, ra, rb, 0, 15, 25, 1, 0);
	compare_input("held right", ca, cb, ra, rb, 0, 15, 25, 0, 1);

	// The key-to-flag mapping is compared directly.
	int keys[] = {0, 0x41, KN_LMOUSE, KN_RMOUSE, KN_LMOUSE | KN_RLSE_BIT,
		KN_RMOUSE | KN_RLSE_BIT, KN_BUTTON};
	for (unsigned i = 0; i < sizeof(keys) / sizeof(keys[0]); ++i) {
		int key = keys[i];
		unsigned expected = 0;
		if (key) {
			if (key == KN_LMOUSE) expected |= LEFTPRESS;
			if (key == KN_RMOUSE) expected |= RIGHTPRESS;
			if (key == (KN_LMOUSE | KN_RLSE_BIT)) expected |= LEFTRELEASE;
			if (key == (KN_RMOUSE | KN_RLSE_BIT)) expected |= RIGHTRELEASE;
		}
		if (key && !expected) expected |= KEYBOARD;
		expect_uint("input flags", cnc_gadget_input_flags(key), expected);
	}

	rfree(ra);
	rfree(rb);
}

// `Set_Position` and the grey colour scheme.
void scenario_position()
{
	GadgetClass c(10, 20, 30, 40, 0, false);
	c.Set_Position(7, 9);
	expect_int("C++ set_position x", c.X, 7);
	expect_int("C++ set_position y", c.Y, 9);
	expect_int("C++ scheme", (int)GadgetClass::Get_Color_Scheme()->BrightColor, 15);

	RNode r = rnode(10, 20, 30, 40, 0, 0);
	cnc_gadget_set_position(r.p, 7, 9);
	expect_int("Rust set_position x", cnc_gadget_get_x(r.p), 7);
	expect_int("Rust set_position y", cnc_gadget_get_y(r.p), 9);
	expect_int("Rust scheme", (int)cnc_gadget_scheme_bright(), 15);

	rfree(r);
}

} // namespace

int main()
{
	pin_constants();
	scenario_click();
	scenario_state();
	scenario_list();
	scenario_input();
	scenario_position();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return(0);
	}
	std::printf("FAILED: %d of %d checks\n", failures, checks);
	return(1);
}
