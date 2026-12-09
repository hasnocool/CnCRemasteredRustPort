// Differential test: `TextLabelClass` from TIBERIANDAWN/TXTLABEL.CPP vs the cpp2rust translation.
//
// This is the Tiberian Dawn twin, and its shape is the point:
//
//   * TD's `TXTLABEL.CPP` is exactly two members -- the constructor and the
//     overridden `Draw_Me`. The constructor chains to `GadgetClass(x, y, 1, 1,
//     0, 0)` and records the text, colour, style, `UserData = 0`, `PixWidth =
//     -1` and `Segments = 0`.
//   * `Draw_Me` asks the base's redraw gate first. The gate answers `forced ||
//     IsToRepaint`, clears `IsToRepaint`, and the label prints only when it
//     answers true. So a fresh label drawn unforced prints nothing.
//   * The branch is `PixWidth == -1`: the unclipped `Fancy_Text_Print`, whose
//     only vararg is the label's text; otherwise `Conquer_Clip_Text_Print`
//     with `PixWidth` as the clipping width.
//   * `UserData` is the shipped `unsigned long`, four bytes on Win32. It is
//     pinned to 32 bits on both sides; the host's 64-bit `unsigned long` is
//     the trap.
//
// The renderers are not this unit's arithmetic. Both are recorded: the choice,
// the position, the foreground, the flag, the clipping width and the text are
// compared on both sides. Drawing to a screen is out of scope, recording the
// call is not.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdarg>
#include <cstring>
#include <cstdlib>

#define private public
#include "txtlabel.h"
#undef private

// C ABI of the Rust translation.
extern "C" {
void *cnc_txtlabel_td_make_label(char *, int, int, int, unsigned short);
void cnc_txtlabel_td_free_label(void *);
char *cnc_txtlabel_td_text(const void *);
void cnc_txtlabel_td_set_text(void *, char *);
int cnc_txtlabel_td_draw_me(void *, int);
int cnc_txtlabel_td_x(const void *);
int cnc_txtlabel_td_y(const void *);
int cnc_txtlabel_td_width(const void *);
int cnc_txtlabel_td_height(const void *);
unsigned cnc_txtlabel_td_user_data(const void *);
unsigned short cnc_txtlabel_td_style(const void *);
int cnc_txtlabel_td_color(const void *);
int cnc_txtlabel_td_pix_width(const void *);
int cnc_txtlabel_td_segments(const void *);
int cnc_txtlabel_td_is_to_repaint(const void *);
void cnc_txtlabel_td_set_pix_width(void *, int);
void cnc_txtlabel_td_set_to_repaint(void *, int);
void cnc_txtlabel_td_reset_call(void);
int cnc_txtlabel_td_call_kind(void);
unsigned cnc_txtlabel_td_call_x(void);
unsigned cnc_txtlabel_td_call_y(void);
unsigned cnc_txtlabel_td_call_fore(void);
unsigned cnc_txtlabel_td_call_back(void);
unsigned short cnc_txtlabel_td_call_flag(void);
unsigned cnc_txtlabel_td_call_width(void);
const char *cnc_txtlabel_td_call_text(void);
}

// The C++ side of the renderer closure: record instead of painting.
int rec_kind = 0;
unsigned rec_x = 0, rec_y = 0, rec_fore = 0, rec_back = 0, rec_width = 0;
TextPrintType rec_flag = 0;
const char *rec_text = 0;

void rec_reset()
{
	rec_kind = 0;
	rec_x = rec_y = rec_fore = rec_back = rec_width = 0;
	rec_flag = 0;
	rec_text = 0;
}

// `FUNCTION.H:448`: the shipped unclipped renderer. The label passes `"%s"`
// and its text as the only vararg.
void Fancy_Text_Print(char const *fmt, unsigned x, unsigned y, unsigned fore,
	unsigned back, TextPrintType flag, ...)
{
	(void)fmt;
	va_list ap;
	va_start(ap, flag);
	rec_text = va_arg(ap, char const *);
	va_end(ap);
	rec_kind = 1;
	rec_x = x;
	rec_y = y;
	rec_fore = fore;
	rec_back = back;
	rec_flag = flag;
}

// `FUNCTION.H:444`: the shipped clipping renderer, width included.
void Conquer_Clip_Text_Print(char const *text, unsigned x, unsigned y,
	unsigned fore, unsigned back, TextPrintType flag, unsigned width)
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
	int color;
	unsigned short style;
};

// Everything the harness reads on one side, structurally identical.
struct Snapshot {
	int x, y, width, height, color, pix_width, segments, to_repaint;
	unsigned user_data;
	unsigned short style;
	const char *text;
	int draw_forced, draw_unforced;
	int kind_forced, kind_unforced, kind_width;
	unsigned call_x, call_y, call_fore, call_back, call_width;
	unsigned short call_flag;
	const char *call_text;
};

Snapshot c_side(Case const &c, int pix_width)
{
	TextLabelClass label((char *)c.text, c.x, c.y, c.color,
		(TextPrintType)c.style);
	Snapshot s;
	s.x = label.X;
	s.y = label.Y;
	s.width = label.Width;
	s.height = label.Height;
	s.user_data = label.UserData;
	s.style = label.Style;
	s.text = label.Text;
	s.color = label.Color;
	s.pix_width = label.PixWidth;
	s.segments = label.Segments;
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

Snapshot rust_side(Case const &c, int pix_width)
{
	void *label = cnc_txtlabel_td_make_label(
		(char *)c.text, c.x, c.y, c.color, c.style);
	Snapshot s;
	s.x = cnc_txtlabel_td_x(label);
	s.y = cnc_txtlabel_td_y(label);
	s.width = cnc_txtlabel_td_width(label);
	s.height = cnc_txtlabel_td_height(label);
	s.user_data = cnc_txtlabel_td_user_data(label);
	s.style = cnc_txtlabel_td_style(label);
	s.text = cnc_txtlabel_td_text(label);
	s.color = cnc_txtlabel_td_color(label);
	s.pix_width = cnc_txtlabel_td_pix_width(label);
	s.segments = cnc_txtlabel_td_segments(label);
	s.to_repaint = cnc_txtlabel_td_is_to_repaint(label);

	cnc_txtlabel_td_reset_call();
	s.draw_unforced = cnc_txtlabel_td_draw_me(label, 0);
	s.kind_unforced = cnc_txtlabel_td_call_kind();

	cnc_txtlabel_td_reset_call();
	s.draw_forced = cnc_txtlabel_td_draw_me(label, 1);
	s.kind_forced = cnc_txtlabel_td_call_kind();

	cnc_txtlabel_td_set_pix_width(label, pix_width);
	cnc_txtlabel_td_reset_call();
	cnc_txtlabel_td_draw_me(label, 1);
	s.kind_width = cnc_txtlabel_td_call_kind();
	s.call_x = cnc_txtlabel_td_call_x();
	s.call_y = cnc_txtlabel_td_call_y();
	s.call_fore = cnc_txtlabel_td_call_fore();
	s.call_back = cnc_txtlabel_td_call_back();
	s.call_flag = cnc_txtlabel_td_call_flag();
	s.call_width = cnc_txtlabel_td_call_width();
	s.call_text = cnc_txtlabel_td_call_text();

	cnc_txtlabel_td_free_label(label);
	return s;
}

void compare(Snapshot const &c, Snapshot const &r, int index)
{
	check_eq(c.x, r.x, "X", index);
	check_eq(c.y, r.y, "Y", index);
	check_eq(c.width, r.width, "Width", index);
	check_eq(c.height, r.height, "Height", index);
	check_eq(c.user_data, r.user_data, "UserData", index);
	check_eq(c.style, r.style, "Style", index);
	check_eq(c.color, r.color, "Color", index);
	check_eq(c.pix_width, r.pix_width, "PixWidth", index);
	check_eq(c.segments, r.segments, "Segments", index);
	check_eq(c.to_repaint, r.to_repaint, "IsToRepaint", index);
	check(c.text == r.text, "the stored text pointer", index);

	check_eq(c.draw_unforced, r.draw_unforced, "Draw_Me(false) on a fresh label", index);
	check_eq(c.kind_unforced, r.kind_unforced, "no print on an unforced fresh draw", index);
	check_eq(c.draw_forced, r.draw_forced, "Draw_Me(true) on a fresh label", index);
	check_eq(c.kind_forced, r.kind_forced, "PixWidth -1 chooses Fancy_Text_Print", index);

	check_eq(c.kind_width, r.kind_width, "a width chooses Conquer_Clip_Text_Print", index);
	check_eq(c.call_x, r.call_x, "the renderer's x", index);
	check_eq(c.call_y, r.call_y, "the renderer's y", index);
	check_eq(c.call_fore, r.call_fore, "the renderer's foreground", index);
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
	int colors[] = {0, 1, 200, 65535, -1};
	unsigned short styles[] = {0x0000, 0x0100, 0x0022, 0xFFFF};
	int index = 0;
	for (char const *text : texts) {
		for (int x : xs) {
			for (int y : ys) {
				for (int color : colors) {
					for (unsigned short style : styles) {
						Case c = {text, x, y, color, style};
						Snapshot cs = c_side(c, -1);
						Snapshot rs = rust_side(c, -1);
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
	int index = 0;
	for (int width : widths) {
		Case c = {"clipped", 7, 9, 12, 0x0102};
		Snapshot cs = c_side(c, width);
		Snapshot rs = rust_side(c, width);
		compare(cs, rs, index++);
		check_eq(cs.kind_width, 2, "every non -1 width clips", index);
		check_eq(cs.call_width, (unsigned)width,
			"the width is the shipped unsigned conversion", index);
	}
}

void sweep_redraw_flag()
{
	std::printf("==> the base redraw gate, both sides\n");
	Case c = {"redraw", 1, 2, 3, 0x0020};
	TextLabelClass label((char *)c.text, c.x, c.y, c.color,
		(TextPrintType)c.style);
	void *rust = cnc_txtlabel_td_make_label(
		(char *)c.text, c.x, c.y, c.color, c.style);
	int index = 0;

	// A flag makes an unforced draw happen; the draw clears it.
	label.IsToRepaint = true;
	cnc_txtlabel_td_set_to_repaint(rust, 1);
	check_eq(label.IsToRepaint, cnc_txtlabel_td_is_to_repaint(rust),
		"the flag is set on both sides", index++);
	check_eq(label.Draw_Me(false), cnc_txtlabel_td_draw_me(rust, 0),
		"a set flag makes an unforced draw happen", index++);
	check_eq(label.IsToRepaint, cnc_txtlabel_td_is_to_repaint(rust),
		"and the base gate clears it", index++);
	check_eq(label.IsToRepaint, 0, "the cleared value is zero", index++);

	// `Set_Text` re-points the text, and the next draw uses the new pointer.
	char const *other = "replacement";
	label.Set_Text((char *)other);
	cnc_txtlabel_td_set_text(rust, (char *)other);
	check(label.Text == cnc_txtlabel_td_text(rust),
		"Set_Text re-points the text on both sides", index++);
	check_text(label.Text, cnc_txtlabel_td_text(rust),
		"and the new text reads the same", index++);

	rec_reset();
	label.Draw_Me(true);
	cnc_txtlabel_td_reset_call();
	cnc_txtlabel_td_draw_me(rust, 1);
	check_text(rec_text, cnc_txtlabel_td_call_text(),
		"the draw prints the replacement text", index++);
	check_eq(rec_x, cnc_txtlabel_td_call_x(), "and the same x", index++);

	cnc_txtlabel_td_free_label(rust);
}

} // namespace

int main()
{
	std::printf("==> TextLabelClass (Tiberian Dawn) differential test\n");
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
