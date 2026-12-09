// Differential harness for the Red Alert `ShapeButtonClass`.
//
// The C++ side is the shipped `SHAPEBTN.CPP` over the closure stub; the Rust
// side is `rust/cnc_shapebtn`. Both are driven with the same inputs, and both
// record what they asked the display and shape layers to paint. Every recorded
// value is checked against the shipped arithmetic and against the other side.
//
// What the module decides, and therefore what is pinned here:
//
//   * the constructor chain `ToggleClass(id, x, y, 0, 0)` --
//     `ControlClass`'s `LEFTPRESS|LEFTRELEASE`, sticky flags, then the toggle
//     fields off;
//   * `Set_Shape` taking `Width`/`Height` from the shipped
//     `KeyFrameHeaderType` (`2KEYFRAM.CPP:46-54`), width at byte 6 and height
//     at byte 8;
//   * `Draw_Me`'s redraw gate, its `ShapeData` non-null gate, the
//     `LogicPage == &SeenBuff` mouse bracketing, and the shape number:
//     `DISABLED_SHAPE` 2 when disabled, else `DOWN_SHAPE` 1 when pressed,
//     `UP_SHAPE` 0 when not, or `IsOn` itself when `ReflectButtonState` is
//     set.
//
// The recorder layout is repeated verbatim from
// `cpp/extracted/shapebtn/shapebtnstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] DrawRecord` in that crate.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cstdint>
#include <new>

#define private public
#include "shapebtn.h"
#undef private

// --- the C++ recorder (defined in shapebtnstub.cpp) -----------------------

struct CNC_ShapeButton_Record {
	int HideMouse;
	int HideX1;
	int HideY1;
	int HideX2;
	int HideY2;
	int ShowMouse;

	int ShapeCalls;
	const void *ShapeData;
	int ShapeNum;
	int ShapeX;
	int ShapeY;
	int ShapeWindow;
	int ShapeFlags;
};

extern "C" const CNC_ShapeButton_Record *CNC_ShapeButton_Record_Get(void);
extern "C" void CNC_ShapeButton_Record_Reset(void);
extern "C" void CNC_ShapeButton_Set_Logic_Page(int on_seen);

// --- the Rust recorder (`DrawRecord`) -------------------------------------

struct RustDrawRecord {
	int32_t HideMouse;
	int32_t HideX1;
	int32_t HideY1;
	int32_t HideX2;
	int32_t HideY2;
	int32_t ShowMouse;

	int32_t ShapeCalls;
	const void *ShapeData;
	int32_t ShapeNum;
	int32_t ShapeX;
	int32_t ShapeY;
	int32_t ShapeWindow;
	int32_t ShapeFlags;
};

// --- the Rust ABI ---------------------------------------------------------

extern "C" {
void *cnc_shapebtn_create(uint32_t id, const void *shape, int x, int y);
void *cnc_shapebtn_create_default(void);
void cnc_shapebtn_destroy(void *button);
int cnc_shapebtn_draw_me(void *button, int forced);
void cnc_shapebtn_set_shape(void *button, const void *shape);
const void *cnc_shapebtn_shape_data(const void *button);
uint32_t cnc_shapebtn_id(const void *button);
int cnc_shapebtn_x(const void *button);
int cnc_shapebtn_y(const void *button);
int cnc_shapebtn_width(const void *button);
int cnc_shapebtn_height(const void *button);
uint32_t cnc_shapebtn_flags(const void *button);
int cnc_shapebtn_is_pressed(const void *button);
int cnc_shapebtn_is_on(const void *button);
int cnc_shapebtn_is_sticky(const void *button);
int cnc_shapebtn_is_disabled(const void *button);
int cnc_shapebtn_reflect_button_state(const void *button);
int cnc_shapebtn_is_to_repaint(const void *button);
void cnc_shapebtn_set_pressed(void *button, int flag);
void cnc_shapebtn_set_on(void *button, int flag);
void cnc_shapebtn_set_disabled(void *button, int flag);
void cnc_shapebtn_set_reflect_button_state(void *button, int flag);
void cnc_shapebtn_set_to_repaint(void *button, int flag);
void cnc_shapebtn_set_logic_page(int on_seen);
void cnc_shapebtn_draw_reset(void);
const RustDrawRecord *cnc_shapebtn_draw_record(void);
}

// --- harness state --------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

// `2KEYFRAM.CPP:46-54`: the shipped keyframe header. `Set_Shape` reads width
// at byte 6 and height at byte 8, so these are the pinned dimensions.
struct KeyFrameHeader {
	unsigned short frames;
	unsigned short x;
	unsigned short y;
	unsigned short width;
	unsigned short height;
	unsigned short largest_frame_size;
	short flags;
};

static_assert(sizeof(KeyFrameHeader) == 14, "the shipped header is seven words");

struct DrawSnapshot {
	int hide, hide_x1, hide_y1, hide_x2, hide_y2, show;
	int shape_calls;
	const void *shape_data;
	int shape_num, shape_x, shape_y, shape_window, shape_flags;
};

DrawSnapshot from_cpp(void)
{
	const CNC_ShapeButton_Record *r = CNC_ShapeButton_Record_Get();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideMouse;
	s.hide_x1 = r->HideX1;
	s.hide_y1 = r->HideY1;
	s.hide_x2 = r->HideX2;
	s.hide_y2 = r->HideY2;
	s.show = r->ShowMouse;
	s.shape_calls = r->ShapeCalls;
	s.shape_data = r->ShapeData;
	s.shape_num = r->ShapeNum;
	s.shape_x = r->ShapeX;
	s.shape_y = r->ShapeY;
	s.shape_window = r->ShapeWindow;
	s.shape_flags = r->ShapeFlags;
	return s;
}

DrawSnapshot from_rust(void)
{
	const RustDrawRecord *r = cnc_shapebtn_draw_record();
	DrawSnapshot s;
	std::memset(&s, 0, sizeof(s));
	s.hide = r->HideMouse;
	s.hide_x1 = r->HideX1;
	s.hide_y1 = r->HideY1;
	s.hide_x2 = r->HideX2;
	s.hide_y2 = r->HideY2;
	s.show = r->ShowMouse;
	s.shape_calls = r->ShapeCalls;
	s.shape_data = r->ShapeData;
	s.shape_num = r->ShapeNum;
	s.shape_x = r->ShapeX;
	s.shape_y = r->ShapeY;
	s.shape_window = r->ShapeWindow;
	s.shape_flags = r->ShapeFlags;
	return s;
}

void check_eq(long expected, long actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (expected %ld, got %ld)\n",
			case_index, what, expected, actual);
	}
}

void check_ptr(const void *expected, const void *actual, const char *what)
{
	checks++;
	if (expected != actual) {
		failures++;
		std::printf("FAIL case %d: %s (%p vs %p)\n",
			case_index, what, expected, actual);
	}
}

void check_snapshot_same(const DrawSnapshot &cpp, const DrawSnapshot &rust)
{
	check_eq(cpp.hide, rust.hide, "Hide_Mouse calls agree");
	check_eq(cpp.hide_x1, rust.hide_x1, "Hide_Mouse x1 agrees");
	check_eq(cpp.hide_y1, rust.hide_y1, "Hide_Mouse y1 agrees");
	check_eq(cpp.hide_x2, rust.hide_x2, "Hide_Mouse x2 agrees");
	check_eq(cpp.hide_y2, rust.hide_y2, "Hide_Mouse y2 agrees");
	check_eq(cpp.show, rust.show, "Show_Mouse calls agree");
	check_eq(cpp.shape_calls, rust.shape_calls, "CC_Draw_Shape calls agree");
	check_ptr(cpp.shape_data, rust.shape_data, "CC_Draw_Shape data agrees");
	check_eq(cpp.shape_num, rust.shape_num, "CC_Draw_Shape number agrees");
	check_eq(cpp.shape_x, rust.shape_x, "CC_Draw_Shape x agrees");
	check_eq(cpp.shape_y, rust.shape_y, "CC_Draw_Shape y agrees");
	check_eq(cpp.shape_window, rust.shape_window, "CC_Draw_Shape window agrees");
	check_eq(cpp.shape_flags, rust.shape_flags, "CC_Draw_Shape flags agrees");
}

// The stored fields of one side, read through the native type.
struct Fields {
	int x, y, width, height;
	unsigned flags;
	unsigned id;
	int pressed, on, toggle, repaint, sticky, disabled, reflect;
	const void *shape;
};

Fields cpp_fields(ShapeButtonClass *b)
{
	Fields f;
	f.x = b->X;
	f.y = b->Y;
	f.width = b->Width;
	f.height = b->Height;
	f.flags = b->Flags;
	f.id = b->ID;
	f.pressed = b->IsPressed;
	f.on = b->IsOn;
	f.toggle = b->IsToggleType;
	f.repaint = b->IsToRepaint;
	f.sticky = b->IsSticky;
	f.disabled = b->IsDisabled;
	f.reflect = b->ReflectButtonState;
	f.shape = b->Get_Shape_Data();
	return f;
}

Fields rust_fields(const void *b)
{
	Fields f;
	f.x = cnc_shapebtn_x(b);
	f.y = cnc_shapebtn_y(b);
	f.width = cnc_shapebtn_width(b);
	f.height = cnc_shapebtn_height(b);
	f.flags = cnc_shapebtn_flags(b);
	f.id = cnc_shapebtn_id(b);
	f.pressed = cnc_shapebtn_is_pressed(b);
	f.on = cnc_shapebtn_is_on(b);
	f.toggle = 0;
	f.repaint = cnc_shapebtn_is_to_repaint(b);
	f.sticky = cnc_shapebtn_is_sticky(b);
	f.disabled = cnc_shapebtn_is_disabled(b);
	f.reflect = cnc_shapebtn_reflect_button_state(b);
	f.shape = cnc_shapebtn_shape_data(b);
	return f;
}

void check_fields(const Fields &cpp, const Fields &rust)
{
	check_eq(cpp.x, rust.x, "X agrees");
	check_eq(cpp.y, rust.y, "Y agrees");
	check_eq(cpp.width, rust.width, "Width agrees");
	check_eq(cpp.height, rust.height, "Height agrees");
	check_eq(cpp.flags, rust.flags, "Flags agrees");
	check_eq(cpp.id, rust.id, "ID agrees");
	check_eq(cpp.pressed, rust.pressed, "IsPressed agrees");
	check_eq(cpp.on, rust.on, "IsOn agrees");
	check_eq(cpp.repaint, rust.repaint, "IsToRepaint agrees");
	check_eq(cpp.sticky, rust.sticky, "IsSticky agrees");
	check_eq(cpp.disabled, rust.disabled, "IsDisabled agrees");
	check_eq(cpp.reflect, rust.reflect, "ReflectButtonState agrees");
	check_ptr(cpp.shape, rust.shape, "ShapeData agrees");
}

struct Pair {
	ShapeButtonClass cpp;
	void *rust;
	Pair(uint32_t id, const void *shape, int x, int y)
		: cpp(id, shape, x, y),
		  rust(cnc_shapebtn_create(id, shape, x, y)) {}
	~Pair() { cnc_shapebtn_destroy(rust); }
};

struct DefaultPair {
	alignas(ShapeButtonClass) unsigned char storage[sizeof(ShapeButtonClass)];
	ShapeButtonClass *cpp;
	void *rust;
	DefaultPair() : rust(cnc_shapebtn_create_default())
	{
		// The shipped default constructor leaves `ShapeData` uninitialised;
		// zeroed storage makes both sides observe the same null.
		std::memset(storage, 0, sizeof(storage));
		cpp = new (storage) ShapeButtonClass();
	}
	~DefaultPair() { cnc_shapebtn_destroy(rust); }
};

struct Outcome {
	int cpp_ret, rust_ret;
	DrawSnapshot cpp, rust;
};

Outcome draw(Pair &p, bool forced)
{
	CNC_ShapeButton_Record_Reset();
	cnc_shapebtn_draw_reset();
	Outcome o;
	o.cpp_ret = p.cpp.Draw_Me(forced ? 1 : 0);
	o.rust_ret = cnc_shapebtn_draw_me(p.rust, forced ? 1 : 0);
	o.cpp = from_cpp();
	o.rust = from_rust();
	check_eq(o.cpp_ret, o.rust_ret, "Draw_Me return value agrees");
	check_snapshot_same(o.cpp, o.rust);
	return o;
}

void set_pressed(Pair &p, bool flag)
{
	p.cpp.IsPressed = flag ? 1u : 0u;
	cnc_shapebtn_set_pressed(p.rust, flag ? 1 : 0);
}

void set_on(Pair &p, bool flag)
{
	p.cpp.IsOn = flag ? 1u : 0u;
	cnc_shapebtn_set_on(p.rust, flag ? 1 : 0);
}

void set_disabled(Pair &p, bool flag)
{
	p.cpp.IsDisabled = flag ? 1u : 0u;
	cnc_shapebtn_set_disabled(p.rust, flag ? 1 : 0);
}

void set_reflect(Pair &p, bool flag)
{
	p.cpp.ReflectButtonState = flag ? 1u : 0u;
	cnc_shapebtn_set_reflect_button_state(p.rust, flag ? 1 : 0);
}

void set_repaint(Pair &p, bool flag)
{
	p.cpp.IsToRepaint = flag ? 1u : 0u;
	cnc_shapebtn_set_to_repaint(p.rust, flag ? 1 : 0);
}

void set_page(bool on_seen)
{
	CNC_ShapeButton_Set_Logic_Page(on_seen ? 1 : 0);
	cnc_shapebtn_set_logic_page(on_seen ? 1 : 0);
}

} // namespace

int main(void)
{
	KeyFrameHeader small = {1, 0, 0, 24, 17, 408, 0};
	KeyFrameHeader large = {1, 0, 0, 640, 480, 0, 0};

	std::printf("==> the shipped constructors\n");
	{
		case_index++;
		Pair p(7u, &small, 30, 40);
		Fields c = cpp_fields(&p.cpp);
		Fields r = rust_fields(p.rust);
		check_fields(c, r);
		check_eq(30, c.x, "constructor X");
		check_eq(40, c.y, "constructor Y");
		check_eq(24, c.width, "constructor Width from the keyframe header");
		check_eq(17, c.height, "constructor Height from the keyframe header");
		check_eq(5, (int)c.flags, "Flags is LEFTPRESS|LEFTRELEASE");
		check_eq(7, (int)c.id, "constructor ID");
		check_eq(1, c.sticky, "the toggle constructor is sticky");
		check_eq(0, c.reflect, "ReflectButtonState starts false");
		check_ptr(&small, c.shape, "the constructor stores the shape");

		DefaultPair d;
		Fields dc = cpp_fields(d.cpp);
		Fields dr = rust_fields(d.rust);
		check_fields(dc, dr);
		check_eq(0, dc.x, "default X is zero");
		check_eq(0, dc.y, "default Y is zero");
		check_eq(0, dc.width, "default Width is zero");
		check_eq(0, dc.height, "default Height is zero");
		check_eq(5, (int)dc.flags, "default Flags is LEFTPRESS|LEFTRELEASE");
		check_eq(0, (int)dc.id, "default ID is zero");
		check_eq(1, dc.sticky, "default is sticky");
		check_eq(0, dc.reflect, "default ReflectButtonState is off");
		check_ptr(0, dc.shape, "the default ShapeData is null on a zeroed object");
	}

	std::printf("==> the shipped 24x17 keyframe header\n");
	{
		case_index++;
		Pair p(1u, &small, 10, 20);
		Fields c = cpp_fields(&p.cpp);
		Fields r = rust_fields(p.rust);
		check_fields(c, r);
		check_eq(24, c.width, "Width reads the header's byte 6");
		check_eq(17, c.height, "Height reads the header's byte 8");
		check_eq(0, c.pressed, "IsPressed starts false");
		check_eq(0, c.on, "IsOn starts off");
		check_eq(0, c.toggle, "IsToggleType starts off");
		check_eq(0, c.disabled, "IsDisabled starts off");
		check_eq(1, c.sticky, "the toggle constructor is sticky");
	}

	std::printf("==> Set_Shape null keeps the dimensions\n");
	{
		case_index++;
		Pair p(1u, &small, 10, 20);
		p.cpp.Set_Shape(0);
		cnc_shapebtn_set_shape(p.rust, 0);
		Fields c = cpp_fields(&p.cpp);
		Fields r = rust_fields(p.rust);
		check_fields(c, r);
		check_ptr(0, c.shape, "the shape is cleared");
		check_eq(24, c.width, "a null shape leaves Width alone");
		check_eq(17, c.height, "a null shape leaves Height alone");

		Outcome o = draw(p, true);
		check_eq(0, o.cpp_ret, "no shape means no draw");
		check_eq(0, o.cpp.hide, "and no mouse hide");
		check_eq(0, o.cpp.shape_calls, "and no shape call");

		p.cpp.Set_Shape(&large);
		cnc_shapebtn_set_shape(p.rust, &large);
		c = cpp_fields(&p.cpp);
		r = rust_fields(p.rust);
		check_fields(c, r);
		check_eq(640, c.width, "a replacement shape updates Width");
		check_eq(480, c.height, "a replacement shape updates Height");
	}

	std::printf("==> forced draw, up\n");
	{
		case_index++;
		Pair p(3u, &small, 30, 40);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "a forced draw renders");
		check_eq(1, o.cpp.hide, "one Conditional_Hide_Mouse");
		check_eq(30, o.cpp.hide_x1, "hide x1 is X");
		check_eq(40, o.cpp.hide_y1, "hide y1 is Y");
		check_eq(53, o.cpp.hide_x2, "hide x2 is X+Width-1");
		check_eq(56, o.cpp.hide_y2, "hide y2 is Y+Height-1");
		check_eq(1, o.cpp.show, "one Conditional_Show_Mouse");
		check_eq(1, o.cpp.shape_calls, "one CC_Draw_Shape");
		check_eq(0, o.cpp.shape_num, "UP_SHAPE is the shipped 0");
		check_eq(30, o.cpp.shape_x, "shape x is X");
		check_eq(40, o.cpp.shape_y, "shape y is Y");
		check_eq(0, o.cpp.shape_window, "WINDOW_MAIN is the shipped 0");
		check_eq(0, o.cpp.shape_flags, "SHAPE_NORMAL is the shipped 0");
		check_ptr(&small, o.cpp.shape_data, "the shape data is the constructor's");
		check_eq(0, (int)p.cpp.IsToRepaint, "a forced draw clears the flag");
	}

	std::printf("==> unforced draw with no repaint flag\n");
	{
		case_index++;
		Pair p(3u, &small, 30, 40);
		Outcome o = draw(p, false);
		check_eq(0, o.cpp_ret, "nothing is rendered");
		check_eq(0, o.cpp.hide, "no mouse hide");
		check_eq(0, o.cpp.show, "no mouse show");
		check_eq(0, o.cpp.shape_calls, "no shape call");
	}

	std::printf("==> the repaint flag forces one draw\n");
	{
		case_index++;
		Pair p(3u, &small, 0, 0);
		set_repaint(p, true);
		Outcome o = draw(p, false);
		check_eq(1, o.cpp_ret, "the flag renders once");
		check_eq(1, o.cpp.shape_calls, "one shape call");
		check_eq(0, (int)p.cpp.IsToRepaint, "C++ clears the flag");
		check_eq(0, cnc_shapebtn_is_to_repaint(p.rust), "Rust clears the flag");

		Outcome again = draw(p, false);
		check_eq(0, again.cpp_ret, "the consumed flag renders nothing");
		check_eq(0, again.cpp.shape_calls, "no second shape call");
	}

	std::printf("==> pressed and disabled shape numbers\n");
	{
		case_index++;
		Pair p(3u, &small, 1, 2);
		set_pressed(p, true);
		Outcome down = draw(p, true);
		check_eq(1, down.cpp.shape_num, "DOWN_SHAPE is the shipped 1");

		set_disabled(p, true);
		Outcome disabled = draw(p, true);
		check_eq(2, disabled.cpp.shape_num, "DISABLED_SHAPE is the shipped 2");
		check_eq(2, disabled.rust.shape_num, "the Rust side agrees on the disabled shape");
	}

	std::printf("==> ReflectButtonState uses IsOn as the shape number\n");
	{
		case_index++;
		Pair p(3u, &small, 1, 2);
		set_reflect(p, true);
		set_on(p, true);
		Outcome on = draw(p, true);
		check_eq(1, on.cpp.shape_num, "IsOn true selects 1");

		set_on(p, false);
		set_pressed(p, true);
		Outcome off = draw(p, true);
		check_eq(0, off.cpp.shape_num, "IsOn false selects 0, pressed ignored");
		check_eq(0, off.rust.shape_num, "the Rust side agrees on reflected 0");
	}

	std::printf("==> LogicPage off the seen buffer skips only the mouse\n");
	{
		case_index++;
		set_page(false);
		Pair p(3u, &small, 5, 6);
		Outcome o = draw(p, true);
		check_eq(1, o.cpp_ret, "the button still renders");
		check_eq(0, o.cpp.hide, "no hide off the seen buffer");
		check_eq(0, o.cpp.show, "no show off the seen buffer");
		check_eq(1, o.cpp.shape_calls, "the shape is still drawn");
		check_eq(0, o.cpp.shape_num, "and is still UP_SHAPE");
		set_page(true);
	}

	std::printf("==> the mouse rectangle follows the shape extent\n");
	{
		case_index++;
		Pair p(3u, &small, 100, 200);
		Outcome o = draw(p, true);
		check_eq(100, o.cpp.hide_x1, "hide x1 is X");
		check_eq(200, o.cpp.hide_y1, "hide y1 is Y");
		check_eq(123, o.cpp.hide_x2, "hide x2 is X+Width-1");
		check_eq(216, o.cpp.hide_y2, "hide y2 is Y+Height-1");
		check_eq(100, o.cpp.shape_x, "shape x follows X");
		check_eq(200, o.cpp.shape_y, "shape y follows Y");

		p.cpp.Set_Shape(&large);
		cnc_shapebtn_set_shape(p.rust, &large);
		Outcome l = draw(p, true);
		check_eq(739, l.cpp.hide_x2, "the replacement 640 width moves x2");
		check_eq(679, l.cpp.hide_y2, "the replacement 480 height moves y2");
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
