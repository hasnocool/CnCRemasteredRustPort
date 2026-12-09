// Differential test: `TextLabelClass` from REDALERT/TXTLABEL.CPP vs the cpp2rust translation.
//
// This is the Red Alert copy, and its shape is the point:
//
//   * RA's `TXTLABEL.CPP` is exactly two members -- the constructor and the
//     overridden `Draw_Me`. The constructor chains to `GadgetClass(x, y, 1, 1,
//     0, 0)` and records the text, the `RemapControlType *` colour, the style,
//     `UserData1 = 0`, `UserData2 = 0` and `PixWidth = -1`.
//   * `Draw_Me` asks the base's redraw gate first. The gate answers `forced ||
//     IsToRepaint`, clears `IsToRepaint`, and the label prints only when it
//     answers true. So a fresh label drawn unforced prints nothing.
//   * The branch is `PixWidth == -1`: the unclipped `Simple_Text_Print`; the
//     otherwise branch is `Conquer_Clip_Text_Print` with `PixWidth` as the
//     shipped `int` width. This is not the TD twin, which uses the variadic
//     `Fancy_Text_Print` and passes no width to the unclipped call.
//   * `UserData1`/`UserData2` are the shipped `unsigned long`, four bytes on
//     Win32. They are pinned to 32 bits on both sides; the host's 64-bit
//     `unsigned long` is the trap.
//
// The renderers are not this unit's arithmetic. Both are recorded: the choice,
// the position, the colour pointer, the flag, the clipping width and the text
// are compared on both sides. Drawing to a screen is out of scope, recording
// the call is not.
//
// Build/run by hand from the repository root:
//   clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/txtlabel cpp/harness/txtlabel_diff.cpp \
//     cpp/extracted/txtlabel/txtlabel.cpp \
//     rust/target/release/libcnc_txtlabel.a -lpthread -ldl -lm \
//     -o /tmp/cnc_txtlabel_diff
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cstdint>

#define private public
#include "txtlabel.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_txtlabel_make_label(char *, int, int, RemapControlType *, unsigned short);
void cnc_txtlabel_free_label(void *);
char *cnc_txtlabel_text(const void *);
void cnc_txtlabel_set_text(void *, char *);
int cnc_txtlabel_draw_me(void *, int);
int cnc_txtlabel_x(const void *);
int cnc_txtlabel_y(const void *);
int cnc_txtlabel_width(const void *);
int cnc_txtlabel_height(const void *);
unsigned cnc_txtlabel_user_data1(const void *);
unsigned cnc_txtlabel_user_data2(const void *);
unsigned short cnc_txtlabel_style(const void *);
RemapControlType *cnc_txtlabel_color(const void *);
int cnc_txtlabel_pix_width(const void *);
int cnc_txtlabel_is_to_repaint(const void *);
void cnc_txtlabel_set_pix_width(void *, int);
void cnc_txtlabel_set_to_repaint(void *, int);
void cnc_txtlabel_reset_call(void);
int cnc_txtlabel_call_kind(void);
unsigned cnc_txtlabel_call_x(void);
unsigned cnc_txtlabel_call_y(void);
RemapControlType *cnc_txtlabel_call_fore(void);
unsigned cnc_txtlabel_call_back(void);
unsigned short cnc_txtlabel_call_flag(void);
int cnc_txtlabel_call_width(void);
const char *cnc_txtlabel_call_text(void);
}

// The C++ side of the renderer closure: record instead of painting.
int rec_kind = 0;
unsigned rec_x = 0, rec_y = 0, rec_back = 0;
RemapControlType *rec_fore = 0;
TextPrintType rec_flag = 0;
int rec_width = 0;
const char *rec_text = 0;

void rec_reset()
{
	rec_kind = 0;
	rec_x = rec_y = rec_back = 0;
	rec_fore = 0;
	rec_flag = 0;
	rec_width = 0;
	rec_text = 0;
}

// `FUNCTION.H:603`: the shipped unclipped renderer. The text is a named
// parameter and the colour is a `RemapControlType *`.
void Simple_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag)
{
	rec_kind = 1;
	rec_text = text;
	rec_x = x;
	rec_y = y;
	rec_fore = fore;
	rec_back = back;
	rec_flag = flag;
}

// `FUNCTION.H:597`: the shipped clipping renderer, width included.
void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, int width)
{
	rec_kind = 2;
	rec_text = text;
	rec_x = x;
	rec_y = y;
	rec_fore = fore;
	rec_back = back;
	rec_flag = flag;
	rec_width = width;
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index)
{
	checks++;
	if (!ok) {
		std::printf("FAIL %s (case %d)\n", what, index);
		failures++;
	}
}

void check_eq(long c, long r, char const *what, int index)
{
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n",
			what, index, c, r);
		failures++;
	}
}

void check_text(const char *c, const char *r, char const *what, int index)
{
	checks++;
	if (c == 0 || r == 0 || std::strcmp(c, r) != 0) {
		std::printf("FAIL %s (case %d): C++ \"%s\" vs Rust \"%s\"\n",
			what, index, c ? c : "(null)", r ? r : "(null)");
		failures++;
	}
}

// One case: the same constructor arguments for both sides.
struct Case {
	char const *text;
	int x;
	int y;
	RemapControlType *color;
	unsigned short style;
};

// Everything the harness reads on one side, structurally identical.
struct Snapshot {
	int x, y, width, height, color_same, pix_width, to_repaint;
	unsigned user_data1, user_data2;
	unsigned short style;
	const char *text;
	RemapControlType *color;
	int draw_forced, draw_unforced;
	int kind_forced, kind_unforced, kind_width;
	unsigned call_x, call_y, call_back;
	RemapControlType *call_fore;
	unsigned short call_flag;
	int call_width;
	const char *call_text;
};

Snapshot c_side(Case const &c, int pix_width, RemapControlType *expected_color)
{
	TextLabelClass label((char *)c.text, c.x, c.y, c.color,
		(TextPrintType)c.style);
	Snapshot s;
	s.x = label.X;
	s.y = label.Y;
	s.width = label.Width;
	s.height = label.Height;
	s.user_data1 = label.UserData1;
	s.user_data2 = label.UserData2;
	s.style = label.Style;
	s.text = label.Text;
	s.color = label.Color;
	s.color_same = (label.Color == expected_color);
	s.pix_width = label.PixWidth;
	s.to_repaint = label.IsToRepaint;

	rec_reset();
	s.draw_unforced = label.Draw_Me(false);
	s.kind_unforced = rec_kind;

	rec_reset();
	s.draw_forced = label.Draw_Me(true);
	s.kind_forced = rec_kind;

	label.PixWidth = pix_width;
	rec_reset();
	label.Draw_Me(true);
	s.kind_width = rec_kind;
	s.call_x = rec_x;
	s.call_y = rec_y;
	s.call_fore = rec_fore;
	s.call_back = rec_back;
	s.call_flag = rec_flag;
	s.call_width = rec_width;
	s.call_text = rec_text;
	return s;
}

Snapshot rust_side(Case const &c, int pix_width, RemapControlType *expected_color)
{
	void *label = cnc_txtlabel_make_label(
		(char *)c.text, c.x, c.y, c.color, c.style);
	Snapshot s;
	s.x = cnc_txtlabel_x(label);
	s.y = cnc_txtlabel_y(label);
	s.width = cnc_txtlabel_width(label);
	s.height = cnc_txtlabel_height(label);
	s.user_data1 = cnc_txtlabel_user_data1(label);
	s.user_data2 = cnc_txtlabel_user_data2(label);
	s.style = cnc_txtlabel_style(label);
	s.text = cnc_txtlabel_text(label);
	s.color = cnc_txtlabel_color(label);
	s.color_same = (s.color == expected_color);
	s.pix_width = cnc_txtlabel_pix_width(label);
	s.to_repaint = cnc_txtlabel_is_to_repaint(label);

	cnc_txtlabel_reset_call();
	s.draw_unforced = cnc_txtlabel_draw_me(label, 0);
	s.kind_unforced = cnc_txtlabel_call_kind();

	cnc_txtlabel_reset_call();
	s.draw_forced = cnc_txtlabel_draw_me(label, 1);
	s.kind_forced = cnc_txtlabel_call_kind();

	cnc_txtlabel_set_pix_width(label, pix_width);
	cnc_txtlabel_reset_call();
	cnc_txtlabel_draw_me(label, 1);
	s.kind_width = cnc_txtlabel_call_kind();
	s.call_x = cnc_txtlabel_call_x();
	s.call_y = cnc_txtlabel_call_y();
	s.call_fore = cnc_txtlabel_call_fore();
	s.call_back = cnc_txtlabel_call_back();
	s.call_flag = cnc_txtlabel_call_flag();
	s.call_width = cnc_txtlabel_call_width();
	s.call_text = cnc_txtlabel_call_text();

	cnc_txtlabel_free_label(label);
	return s;
}

void compare(Snapshot const &c, Snapshot const &r, int index)
{
	check_eq(c.x, r.x, "X", index);
	check_eq(c.y, r.y, "Y", index);
	check_eq(c.width, r.width, "Width", index);
	check_eq(c.height, r.height, "Height", index);
	check_eq(c.user_data1, r.user_data1, "UserData1", index);
	check_eq(c.user_data2, r.user_data2, "UserData2", index);
	check_eq(c.style, r.style, "Style", index);
	check_eq(c.color_same, r.color_same, "the stored colour pointer", index);
	check_eq(c.pix_width, r.pix_width, "PixWidth", index);
	check_eq(c.to_repaint, r.to_repaint, "IsToRepaint", index);
	check(c.text == r.text, "the stored text pointer", index);

	check_eq(c.draw_unforced, r.draw_unforced, "Draw_Me(false) on a fresh label", index);
	check_eq(c.kind_unforced, r.kind_unforced, "no print on an unforced fresh draw", index);
	check_eq(c.draw_forced, r.draw_forced, "Draw_Me(true) on a fresh label", index);
	check_eq(c.kind_forced, r.kind_forced, "PixWidth -1 chooses Simple_Text_Print", index);

	check_eq(c.kind_width, r.kind_width, "a width chooses Conquer_Clip_Text_Print", index);
	check_eq(c.call_x, r.call_x, "the renderer's x", index);
	check_eq(c.call_y, r.call_y, "the renderer's y", index);
	check_eq(c.call_fore == c.color, r.call_fore == r.color,
		"the renderer receives the label's colour pointer", index);
	check_eq(c.call_back, r.call_back, "the renderer's background", index);
	check_eq(c.call_flag, r.call_flag, "the renderer's flag", index);
	check_eq(c.call_width, r.call_width, "the clipping width", index);
	check_text(c.call_text, r.call_text, "the renderer's text", index);
}

void sweep_construction()
{
	std::printf("==> the constructor, both sides\n");
	char const *texts[] = {"", "hello", "a longer label with spaces", "%s"};
	int xs[] = {0, 10, -5, 320, 65535};
	int ys[] = {0, 20, 300, -1};
	unsigned short styles[] = {0x0000, 0x0100, 0x0022, 0xFFFF};
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	RemapControlType *colors[] = {0, &remap};
	int index = 0;
	for (char const *text : texts) {
		for (int x : xs) {
			for (int y : ys) {
				for (RemapControlType *color : colors) {
					for (unsigned short style : styles) {
						Case c = {text, x, y, color, style};
						Snapshot cs = c_side(c, -1, color);
						Snapshot rs = rust_side(c, -1, color);
						compare(cs, rs, index++);
					}
				}
			}
		}
	}
}

void sweep_pix_width()
{
	std::printf("==> the PixWidth branch, both sides\n");
	int widths[] = {0, 1, 24, 120, 640, 0x7FFFFFFF, -2, -100};
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	int index = 0;
	for (int width : widths) {
		Case c = {"clipped", 7, 9, &remap, 0x0102};
		Snapshot cs = c_side(c, width, &remap);
		Snapshot rs = rust_side(c, width, &remap);
		compare(cs, rs, index++);
		check_eq(cs.kind_width, 2, "every non -1 width clips", index);
		check_eq(cs.call_width, width,
			"the width is the shipped signed int", index);
	}
}

void sweep_redraw_flag()
{
	std::printf("==> the base redraw gate, both sides\n");
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	Case c = {"redraw", 1, 2, &remap, 0x0020};
	TextLabelClass label((char *)c.text, c.x, c.y, c.color,
		(TextPrintType)c.style);
	void *rust = cnc_txtlabel_make_label(
		(char *)c.text, c.x, c.y, c.color, c.style);
	int index = 0;

	// A flag makes an unforced draw happen; the draw clears it.
	label.IsToRepaint = true;
	cnc_txtlabel_set_to_repaint(rust, 1);
	check_eq(label.IsToRepaint, cnc_txtlabel_is_to_repaint(rust),
		"the flag is set on both sides", index++);
	check_eq(label.Draw_Me(false), cnc_txtlabel_draw_me(rust, 0),
		"a set flag makes an unforced draw happen", index++);
	check_eq(label.IsToRepaint, cnc_txtlabel_is_to_repaint(rust),
		"and the base gate clears it", index++);
	check_eq(label.IsToRepaint, 0, "the cleared value is zero", index++);

	// `Set_Text` re-points the text, and the next draw uses the new pointer.
	char const *other = "replacement";
	label.Set_Text((char *)other);
	cnc_txtlabel_set_text(rust, (char *)other);
	check(label.Text == cnc_txtlabel_text(rust),
		"Set_Text re-points the text on both sides", index++);
	check_text(label.Text, cnc_txtlabel_text(rust),
		"and the new text reads the same", index++);

	rec_reset();
	label.Draw_Me(true);
	cnc_txtlabel_reset_call();
	cnc_txtlabel_draw_me(rust, 1);
	check_text(rec_text, cnc_txtlabel_call_text(),
		"the draw prints the replacement text", index++);
	check_eq(rec_x, cnc_txtlabel_call_x(), "and the same x", index++);
	check(rec_fore == cnc_txtlabel_call_fore(),
		"and the same colour pointer", index++);

	cnc_txtlabel_free_label(rust);
}

} // namespace

int main()
{
	std::printf("==> TextLabelClass (Red Alert) differential test\n");
	sweep_construction();
	sweep_pix_width();
	sweep_redraw_flag();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
