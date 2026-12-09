// Differential test: `StaticButtonClass` from REDALERT/STATBTN.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped `STATBTN.CPP` over the closure stub; the Rust
// side is `rust/cnc_statbtn`. Both are driven with the same inputs, and both
// record what they asked the display and font layers to do. Every recorded
// value is checked against the other side.
//
// What the module decides, and therefore what is pinned here:
//
//   * the constructor chain `GadgetClass(x, y, w, h, FlagEnum(0))`, the
//     duplicated string, `PrintFlags = style`, and the `-1` fit:
//     `Width = String_Pixel_Width(String)` and `Height = FontHeight` -- only
//     `FontHeight` in the constructor; the resize path adds `FontYSpacing`;
//   * `Set_Text` calls `Flag_To_Redraw`, so even a fresh button has
//     `IsToRepaint` set and draws unforced. That is the constructor trap;
//   * `Draw_Me`'s redraw gate, the `LogicPage == &SeenBuff` mouse bracket,
//     the background capture/restore, and the print;
//   * `Set_Text(text, true)` captures the old background, refits the size with
//     `FontHeight + FontYSpacing`, and resets `Background = Buffer()`;
//   * `Draw_Background` allocates `Width*Height` once, captures once, and
//     restores on every call -- and only when both dimensions are positive;
//   * `Draw_Text` gates on the stored `String` (not on its argument), offsets
//     `x` by `Width/2` for `TPF_CENTER` and `Width-1` for `TPF_RIGHT`, and
//     prints with the gadget's colour scheme;
//   * the default constructor is the all-zero gadget with
//     `PrintFlags = TPF_8POINT` and no string.
//
// The recorder layout is repeated verbatim from
// `cpp/extracted/statbtn/statbtnstub.cpp`; the Rust recorder layout is the
// `#[repr(C)] StatbtnRecord` in that crate.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cstdint>
#include <new>

#define private public
#define protected public
#include "statbtn.h"
#undef protected
#undef private

// --- the recorder (defined in statbtnstub.cpp, mirrored by Rust) -----------

struct Rec {
	int32_t HideCalls;
	int32_t HideX1;
	int32_t HideY1;
	int32_t HideX2;
	int32_t HideY2;
	int32_t ShowCalls;

	int32_t ToBufferCalls;
	int32_t ToBufferX;
	int32_t ToBufferY;
	int32_t ToBufferW;
	int32_t ToBufferH;
	int64_t ToBufferSize;
	int32_t ToBufferNull;

	int32_t LockCalls;
	int32_t UnlockCalls;
	int32_t LockResult;

	int32_t BufferToPageCalls;
	int32_t BufferToPageX;
	int32_t BufferToPageY;
	int32_t BufferToPageW;
	int32_t BufferToPageH;
	int32_t BufferToPageNull;

	int32_t FancyCalls;
	uint32_t FancyX;
	uint32_t FancyY;
	int32_t FancyForeNull;
	int32_t FancyForeIsScheme;
	uint32_t FancyBack;
	uint16_t FancyFlag;
	const char *FancyText;

	int32_t PixelCalls;
	uint32_t PixelWidth;
	const char *PixelText;
};

extern "C" const Rec *CNC_StatButton_Record_Get(void);
extern "C" void CNC_StatButton_Record_Reset(void);
extern "C" void CNC_StatButton_Set_Logic_Page(int on_seen);
extern "C" void CNC_StatButton_Set_Lock_Result(int result);

// --- the Rust ABI ----------------------------------------------------------

extern "C" {
void *cnc_statbtn_make(unsigned id, const char *text, unsigned short style,
	int x, int y, int w, int h);
void *cnc_statbtn_make_default(void);
void cnc_statbtn_free(void *);
int cnc_statbtn_x(const void *);
int cnc_statbtn_y(const void *);
int cnc_statbtn_width(const void *);
int cnc_statbtn_height(const void *);
unsigned cnc_statbtn_flags(const void *);
int cnc_statbtn_is_to_repaint(const void *);
unsigned short cnc_statbtn_print_flags(const void *);
const char *cnc_statbtn_string(const void *);
void cnc_statbtn_set_to_repaint(void *, int);
void cnc_statbtn_set_size(void *, int, int);
void cnc_statbtn_set_text(void *, const char *, int);
int cnc_statbtn_draw_me(void *, int);
void cnc_statbtn_draw_background(void *);
void cnc_statbtn_draw_text(void *, const char *);
int cnc_statbtn_background_is_null(const void *);
int cnc_statbtn_background_size(const void *);
void cnc_statbtn_set_font(int, int);
void cnc_statbtn_set_color_scheme(RemapControlType *);
void cnc_statbtn_set_logic_page(int);
void cnc_statbtn_set_lock_result(int);
void cnc_statbtn_reset_record(void);
const Rec *cnc_statbtn_record(void);
}

namespace {

int failures = 0;
int checks = 0;

void check_eq(long long c, long long r, char const *what, int index)
{
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %lld vs Rust %lld\n",
			what, index, c, r);
		failures++;
	}
}

void check_text(const char *c, const char *r, char const *what, int index)
{
	checks++;
	if (c == 0 && r == 0) {
		return;
	}
	if (c == 0 || r == 0 || std::strcmp(c, r) != 0) {
		std::printf("FAIL %s (case %d): C++ \"%s\" vs Rust \"%s\"\n",
			what, index, c ? c : "(null)", r ? r : "(null)");
		failures++;
	}
}

struct Case {
	unsigned id;
	const char *text;
	const char *next;
	int x;
	int y;
	int w;
	int h;
	unsigned short style;
	int font_height;
	int font_spacing;
	RemapControlType *color;
	int on_seen;
	int lock_result;
};

// Everything a phase observes, filled identically from the C++ side and the
// Rust side.
struct Observed {
	int x, y, width, height;
	unsigned flags;
	unsigned short style;
	int repaint;
	int string_null;
	const char *string_text;
	int bg_null;
	int bg_size;

	int draw_ret;
	int second_tbc;
	int second_btpc;

	int hide, show;
	int hx1, hy1, hx2, hy2;
	int tbc, tbx, tby, tbw, tbh;
	long long tbsize;
	int tbnull;
	int lock, unlock;
	int btpc, btpx, btpy, btpw, btph;
	int btpnull;
	int fc;
	unsigned fx, fy;
	int fore_scheme;
	unsigned fback;
	unsigned short fflag;
	const char *ftext;

	int pixelc;
	unsigned pixelw;
	const char *pixeltext;

	int null_fancy;
};

void reset_observed(Observed &o)
{
	o = Observed();
	o.hx1 = o.hy1 = o.hx2 = o.hy2 = -1;
	o.tbx = o.tby = o.tbw = o.tbh = -1;
	o.tbsize = -1;
	o.btpx = o.btpy = o.btpw = o.btph = -1;
}

void fill_rec(Observed &o, const Rec *r)
{
	o.hide = r->HideCalls;
	o.hx1 = r->HideX1;
	o.hy1 = r->HideY1;
	o.hx2 = r->HideX2;
	o.hy2 = r->HideY2;
	o.show = r->ShowCalls;
	o.tbc = r->ToBufferCalls;
	o.tbx = r->ToBufferX;
	o.tby = r->ToBufferY;
	o.tbw = r->ToBufferW;
	o.tbh = r->ToBufferH;
	o.tbsize = r->ToBufferSize;
	o.tbnull = r->ToBufferNull;
	o.lock = r->LockCalls;
	o.unlock = r->UnlockCalls;
	o.btpc = r->BufferToPageCalls;
	o.btpx = r->BufferToPageX;
	o.btpy = r->BufferToPageY;
	o.btpw = r->BufferToPageW;
	o.btph = r->BufferToPageH;
	o.btpnull = r->BufferToPageNull;
	o.fc = r->FancyCalls;
	o.fx = r->FancyX;
	o.fy = r->FancyY;
	o.fore_scheme = r->FancyForeIsScheme;
	o.fback = r->FancyBack;
	o.fflag = r->FancyFlag;
	o.ftext = r->FancyText;
	o.pixelc = r->PixelCalls;
	o.pixelw = r->PixelWidth;
	o.pixeltext = r->PixelText;
}

void fill_label(Observed &o, const StaticButtonClass &label, int repaint)
{
	o.x = label.X;
	o.y = label.Y;
	o.width = label.Width;
	o.height = label.Height;
	o.flags = label.Flags;
	o.style = label.PrintFlags;
	o.repaint = repaint;
	o.string_null = (label.String == 0);
	o.string_text = label.String;
	o.bg_null = (label.Background.Get_Buffer() == 0);
	o.bg_size = label.Background.Get_Size();
}

void c_reset(const Case &c)
{
	CNC_StatButton_Record_Reset();
	CNC_StatButton_Set_Lock_Result(c.lock_result);
}

void r_reset(const Case &c)
{
	cnc_statbtn_reset_record();
	cnc_statbtn_set_lock_result(c.lock_result);
}

void configure_c(const Case &c)
{
	c_reset(c);
	FontHeight = (char)c.font_height;
	FontYSpacing = c.font_spacing;
	GadgetClass::Set_Color_Scheme(c.color);
	CNC_StatButton_Set_Logic_Page(c.on_seen);
	CNC_StatButton_Set_Lock_Result(c.lock_result);
}

void configure_r(const Case &c)
{
	r_reset(c);
	cnc_statbtn_set_font((char)c.font_height, c.font_spacing);
	cnc_statbtn_set_color_scheme(c.color);
	cnc_statbtn_set_logic_page(c.on_seen);
	cnc_statbtn_set_lock_result(c.lock_result);
}

StaticButtonClass c_make(const Case &c)
{
	return StaticButtonClass(c.id, c.text, (TextPrintType)c.style,
		c.x, c.y, c.w, c.h);
}

void *r_make(const Case &c)
{
	return cnc_statbtn_make(c.id, c.text, c.style, c.x, c.y, c.w, c.h);
}

// --- construction ----------------------------------------------------------

Observed c_construct(const Case &c)
{
	configure_c(c);
	Observed o;
	reset_observed(o);
	StaticButtonClass label = c_make(c);
	fill_label(o, label, label.IsToRepaint);
	fill_rec(o, CNC_StatButton_Record_Get());
	return o;
}

Observed r_construct(const Case &c)
{
	configure_r(c);
	Observed o;
	reset_observed(o);
	void *label = r_make(c);
	o.x = cnc_statbtn_x(label);
	o.y = cnc_statbtn_y(label);
	o.width = cnc_statbtn_width(label);
	o.height = cnc_statbtn_height(label);
	o.flags = cnc_statbtn_flags(label);
	o.style = cnc_statbtn_print_flags(label);
	o.repaint = cnc_statbtn_is_to_repaint(label);
	o.string_text = cnc_statbtn_string(label);
	o.string_null = (o.string_text == 0);
	o.bg_null = cnc_statbtn_background_is_null(label);
	o.bg_size = cnc_statbtn_background_size(label);
	fill_rec(o, cnc_statbtn_record());
	cnc_statbtn_free(label);
	return o;
}

// --- draw ----------------------------------------------------------------

Observed c_draw(const Case &c)
{
	configure_c(c);
	Observed o;
	reset_observed(o);
	StaticButtonClass label = c_make(c);
	c_reset(c);
	o.draw_ret = label.Draw_Me(false);
	fill_label(o, label, label.IsToRepaint);
	fill_rec(o, CNC_StatButton_Record_Get());

	c_reset(c);
	label.Draw_Me(true);
	o.second_tbc = CNC_StatButton_Record_Get()->ToBufferCalls;
	o.second_btpc = CNC_StatButton_Record_Get()->BufferToPageCalls;
	return o;
}

Observed r_draw(const Case &c)
{
	configure_r(c);
	Observed o;
	reset_observed(o);
	void *label = r_make(c);
	r_reset(c);
	o.draw_ret = cnc_statbtn_draw_me(label, 0);
	o.x = cnc_statbtn_x(label);
	o.y = cnc_statbtn_y(label);
	o.width = cnc_statbtn_width(label);
	o.height = cnc_statbtn_height(label);
	o.flags = cnc_statbtn_flags(label);
	o.style = cnc_statbtn_print_flags(label);
	o.repaint = cnc_statbtn_is_to_repaint(label);
	o.string_text = cnc_statbtn_string(label);
	o.string_null = (o.string_text == 0);
	o.bg_null = cnc_statbtn_background_is_null(label);
	o.bg_size = cnc_statbtn_background_size(label);
	fill_rec(o, cnc_statbtn_record());

	r_reset(c);
	cnc_statbtn_draw_me(label, 1);
	o.second_tbc = cnc_statbtn_record()->ToBufferCalls;
	o.second_btpc = cnc_statbtn_record()->BufferToPageCalls;
	cnc_statbtn_free(label);
	return o;
}

// --- resize --------------------------------------------------------------

Observed c_resize(const Case &c)
{
	configure_c(c);
	Observed o;
	reset_observed(o);
	StaticButtonClass label = c_make(c);
	c_reset(c);
	label.Set_Text(c.next, true);
	fill_label(o, label, label.IsToRepaint);
	fill_rec(o, CNC_StatButton_Record_Get());
	return o;
}

Observed r_resize(const Case &c)
{
	configure_r(c);
	Observed o;
	reset_observed(o);
	void *label = r_make(c);
	r_reset(c);
	cnc_statbtn_set_text(label, c.next, 1);
	o.x = cnc_statbtn_x(label);
	o.y = cnc_statbtn_y(label);
	o.width = cnc_statbtn_width(label);
	o.height = cnc_statbtn_height(label);
	o.flags = cnc_statbtn_flags(label);
	o.style = cnc_statbtn_print_flags(label);
	o.repaint = cnc_statbtn_is_to_repaint(label);
	o.string_text = cnc_statbtn_string(label);
	o.string_null = (o.string_text == 0);
	o.bg_null = cnc_statbtn_background_is_null(label);
	o.bg_size = cnc_statbtn_background_size(label);
	fill_rec(o, cnc_statbtn_record());
	cnc_statbtn_free(label);
	return o;
}

// --- background ----------------------------------------------------------

Observed c_background(const Case &c)
{
	configure_c(c);
	Observed o;
	reset_observed(o);
	StaticButtonClass label = c_make(c);
	c_reset(c);
	label.Draw_Background();
	fill_label(o, label, label.IsToRepaint);
	fill_rec(o, CNC_StatButton_Record_Get());
	return o;
}

Observed r_background(const Case &c)
{
	configure_r(c);
	Observed o;
	reset_observed(o);
	void *label = r_make(c);
	r_reset(c);
	cnc_statbtn_draw_background(label);
	o.x = cnc_statbtn_x(label);
	o.y = cnc_statbtn_y(label);
	o.style = cnc_statbtn_print_flags(label);
	o.repaint = cnc_statbtn_is_to_repaint(label);
	o.width = cnc_statbtn_width(label);
	o.height = cnc_statbtn_height(label);
	o.string_text = cnc_statbtn_string(label);
	o.string_null = (o.string_text == 0);
	o.bg_null = cnc_statbtn_background_is_null(label);
	o.bg_size = cnc_statbtn_background_size(label);
	fill_rec(o, cnc_statbtn_record());
	cnc_statbtn_free(label);
	return o;
}

// --- text drawing --------------------------------------------------------

Observed c_text(const Case &c, const char *arg)
{
	configure_c(c);
	Observed o;
	reset_observed(o);
	StaticButtonClass label = c_make(c);
	c_reset(c);
	label.Draw_Text(arg);
	fill_rec(o, CNC_StatButton_Record_Get());

	label.Set_Text(0, false);
	c_reset(c);
	label.Draw_Me(true);
	o.null_fancy = CNC_StatButton_Record_Get()->FancyCalls;
	o.second_btpc = CNC_StatButton_Record_Get()->BufferToPageCalls;
	return o;
}

Observed r_text(const Case &c, const char *arg)
{
	configure_r(c);
	Observed o;
	reset_observed(o);
	void *label = r_make(c);
	r_reset(c);
	cnc_statbtn_draw_text(label, arg);
	fill_rec(o, cnc_statbtn_record());

	cnc_statbtn_set_text(label, 0, 0);
	r_reset(c);
	cnc_statbtn_draw_me(label, 1);
	o.null_fancy = cnc_statbtn_record()->FancyCalls;
	o.second_btpc = cnc_statbtn_record()->BufferToPageCalls;
	cnc_statbtn_free(label);
	return o;
}

// --- default constructor -------------------------------------------------

Observed c_default(const Case &c)
{
	configure_c(c);
	Observed o;
	reset_observed(o);
	StaticButtonClass label;
	fill_label(o, label, label.IsToRepaint);
	fill_rec(o, CNC_StatButton_Record_Get());
	return o;
}

Observed r_default(const Case &c)
{
	configure_r(c);
	Observed o;
	reset_observed(o);
	void *label = cnc_statbtn_make_default();
	o.x = cnc_statbtn_x(label);
	o.y = cnc_statbtn_y(label);
	o.width = cnc_statbtn_width(label);
	o.height = cnc_statbtn_height(label);
	o.flags = cnc_statbtn_flags(label);
	o.style = cnc_statbtn_print_flags(label);
	o.repaint = cnc_statbtn_is_to_repaint(label);
	o.string_text = cnc_statbtn_string(label);
	o.string_null = (o.string_text == 0);
	o.bg_null = cnc_statbtn_background_is_null(label);
	o.bg_size = cnc_statbtn_background_size(label);
	fill_rec(o, cnc_statbtn_record());
	cnc_statbtn_free(label);
	return o;
}

void compare(Observed const &c, Observed const &r, int index)
{
	check_eq(c.x, r.x, "X", index);
	check_eq(c.y, r.y, "Y", index);
	check_eq(c.width, r.width, "Width", index);
	check_eq(c.height, r.height, "Height", index);
	check_eq(c.flags, r.flags, "Flags", index);
	check_eq(c.style, r.style, "PrintFlags", index);
	check_eq(c.repaint, r.repaint, "IsToRepaint", index);
	check_eq(c.string_null, r.string_null, "the stored string's presence", index);
	check_text(c.string_text, r.string_text, "the stored string", index);
	check_eq(c.bg_null, r.bg_null, "Background presence", index);
	check_eq(c.bg_size, r.bg_size, "Background size", index);

	check_eq(c.draw_ret, r.draw_ret, "Draw_Me's answer", index);
	check_eq(c.second_tbc, r.second_tbc, "the second draw's To_Buffer calls", index);
	check_eq(c.second_btpc, r.second_btpc,
		"the second draw's Buffer_To_Page calls", index);

	check_eq(c.hide, r.hide, "Conditional_Hide_Mouse calls", index);
	check_eq(c.hx1, r.hx1, "the hide rectangle x1", index);
	check_eq(c.hy1, r.hy1, "the hide rectangle y1", index);
	check_eq(c.hx2, r.hx2, "the hide rectangle x2", index);
	check_eq(c.hy2, r.hy2, "the hide rectangle y2", index);
	check_eq(c.show, r.show, "Conditional_Show_Mouse calls", index);

	check_eq(c.tbc, r.tbc, "To_Buffer calls", index);
	check_eq(c.tbx, r.tbx, "To_Buffer x", index);
	check_eq(c.tby, r.tby, "To_Buffer y", index);
	check_eq(c.tbw, r.tbw, "To_Buffer w", index);
	check_eq(c.tbh, r.tbh, "To_Buffer h", index);
	check_eq(c.tbsize, r.tbsize, "To_Buffer size", index);
	check_eq(c.tbnull, r.tbnull, "To_Buffer receives non-null memory", index);
	check_eq(c.lock, r.lock, "LogicPage->Lock calls", index);
	check_eq(c.unlock, r.unlock, "LogicPage->Unlock calls", index);

	check_eq(c.btpc, r.btpc, "Buffer_To_Page calls", index);
	check_eq(c.btpx, r.btpx, "Buffer_To_Page x", index);
	check_eq(c.btpy, r.btpy, "Buffer_To_Page y", index);
	check_eq(c.btpw, r.btpw, "Buffer_To_Page w", index);
	check_eq(c.btph, r.btph, "Buffer_To_Page h", index);
	check_eq(c.btpnull, r.btpnull, "Buffer_To_Page receives non-null memory", index);

	check_eq(c.fc, r.fc, "Fancy_Text_Print calls", index);
	check_eq(c.fx, r.fx, "the print x", index);
	check_eq(c.fy, r.fy, "the print y", index);
	check_eq(c.fore_scheme, r.fore_scheme,
		"the print receives the gadget colour scheme", index);
	check_eq(c.fback, r.fback, "the print background", index);
	check_eq(c.fflag, r.fflag, "the print flag", index);
	check_text(c.ftext, r.ftext, "the print text", index);

	check_eq(c.pixelc, r.pixelc, "String_Pixel_Width calls", index);
	check_eq(c.pixelw, r.pixelw, "String_Pixel_Width's width", index);
	check_text(c.pixeltext, r.pixeltext, "String_Pixel_Width's text", index);

	check_eq(c.null_fancy, r.null_fancy,
		"a null String suppresses the print", index);
}

void sweep_construction()
{
	std::printf("==> the constructor, both sides\n");
	const char *texts[] = {"", "label", "a longer static button", 0};
	int widths[] = {-1, 0, 1, 40, 320};
	int heights[] = {-1, 0, 12, 60};
	unsigned short styles[] = {0x0000, 0x0002, 0x0100, 0x0200, 0x0300, 0xFFFF};
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	RemapControlType *colors[] = {0, &remap};
	int index = 0;
	for (const char *text : texts) {
		for (int w : widths) {
			for (int h : heights) {
				for (unsigned short style : styles) {
					for (RemapControlType *color : colors) {
						Case c = {3, text, "next", 7, 9, w, h, style,
							14, 5, color, 1, 1};
						Observed cs = c_construct(c);
						Observed rs = r_construct(c);
						compare(cs, rs, index++);
						// The `-1` fit: only `FontHeight` in the constructor.
						if (w == -1) {
							check_eq(cs.width,
								(int)(text ? std::strlen(text) * 6 : 0),
								"-1 width fits the text", index);
						}
						if (h == -1) {
							check_eq(cs.height, 14, "-1 height uses FontHeight alone",
								index);
						}
						check_eq(cs.repaint, 1,
							"Set_Text flags a fresh button for redraw", index);
					}
				}
			}
		}
	}
}

void sweep_draw()
{
	std::printf("==> Draw_Me and the capture/restore, both sides\n");
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	struct DrawCase {
		const char *text;
		int x, y, w, h;
		unsigned short style;
		int on_seen;
		int lock;
	} cases[] = {
		{"label", 10, 20, 40, 15, 0x0000, 1, 1},
		{"centered", 10, 20, 40, 15, 0x0100, 1, 1},
		{"right", 10, 20, 40, 15, 0x0200, 1, 1},
		{"both", 10, 20, 40, 15, 0x0300, 1, 1},
		{"offscreen", -5, -7, 12, 9, 0x0100, 0, 1},
		{"empty text", 1, 2, 30, 8, 0x0100, 1, 1},
		{0, 1, 2, 30, 8, 0x0100, 1, 1},
		{"zero size", 1, 2, 0, 0, 0x0100, 1, 1},
		{"lock fails", 4, 5, 10, 6, 0x0200, 1, 0},
	};
	int index = 0;
	for (const DrawCase &d : cases) {
		Case c = {2, d.text, "next", d.x, d.y, d.w, d.h, d.style,
			11, 4, &remap, d.on_seen, d.lock};
		Observed cs = c_draw(c);
		Observed rs = r_draw(c);
		compare(cs, rs, index++);
		// The unforced draw is due because `Set_Text` flagged it.
		check_eq(cs.draw_ret, 1, "an unforced fresh draw happens", index);
		// Only the first draw captured; the second restored from the buffer.
		if (d.w > 0 && d.h > 0) {
			check_eq(cs.tbc, 1, "the background is captured once", index);
			check_eq(cs.second_tbc, 0, "the second draw does not recapture", index);
			check_eq(cs.bg_size, d.w * d.h, "the capture is Width*Height bytes",
				index);
		} else {
			check_eq(cs.tbc, 0, "a non-positive size captures nothing", index);
			check_eq(cs.bg_null, 1, "and leaves no background", index);
		}
		if (d.on_seen) {
			check_eq(cs.hide, 1, "the seen page hides the mouse", index);
			check_eq(cs.show, 1, "and shows it again", index);
		} else {
			check_eq(cs.hide, 0, "another page does not hide the mouse", index);
			check_eq(cs.show, 0, "and does not show it", index);
		}
	}
}

void sweep_resize()
{
	std::printf("==> Set_Text(resize), both sides\n");
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	struct ResizeCase {
		const char *text;
		const char *next;
		int w, h;
		int font_height, font_spacing;
	} cases[] = {
		{"label", "replacement", 40, 15, 14, 5},
		{"x", "", 40, 15, 14, 5},
		{0, "from null", 30, 9, 8, 2},
		{"label", 0, 40, 15, 14, 5},
	};
	int index = 0;
	for (const ResizeCase &r : cases) {
		Case c = {1, r.text, r.next, 3, 4, r.w, r.h, 0x0100,
			r.font_height, r.font_spacing, &remap, 1, 1};
		Observed cs = c_resize(c);
		Observed rs = r_resize(c);
		compare(cs, rs, index++);
		check_eq(cs.bg_null, 1, "resize resets Background = Buffer()", index);
		check_eq(cs.bg_size, 0, "the reset background has size zero", index);
		check_eq(cs.repaint, 1, "resize flags the gadget", index);
		if (r.next) {
			check_eq(cs.width, (int)std::strlen(r.next) * 6,
				"resize refits the width", index);
			check_eq(cs.height, r.font_height + r.font_spacing,
				"resize uses FontHeight + FontYSpacing", index);
			check_eq(cs.string_null, 0, "the new text is stored", index);
		} else {
			check_eq(cs.string_null, 1, "a null text clears the string", index);
		}
	}
}

void sweep_background()
{
	std::printf("==> Draw_Background's allocation gate, both sides\n");
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	struct BgCase {
		int w, h;
		int lock;
		int on_seen;
	} cases[] = {
		{10, 8, 1, 1},
		{10, 0, 1, 1},
		{0, 8, 1, 1},
		{-3, 8, 1, 1},
		{10, -3, 1, 1},
		{0, 0, 1, 1},
		{25, 17, 0, 0},
	};
	int index = 0;
	for (const BgCase &b : cases) {
		Case c = {0, "bg", "next", 6, 7, b.w, b.h, 0x0100, 12, 3,
			&remap, b.on_seen, b.lock};
		Observed cs = c_background(c);
		Observed rs = r_background(c);
		compare(cs, rs, index++);
		if (b.w > 0 && b.h > 0) {
			check_eq(cs.bg_null, 0, "a positive size allocates", index);
			check_eq(cs.bg_size, b.w * b.h, "the size is Width*Height", index);
			check_eq(cs.tbc, 1, "and captures once", index);
			check_eq(cs.tbsize, b.w * b.h, "with the same size", index);
			if (b.lock) {
				check_eq(cs.btpc, 1, "a lock restores once", index);
				check_eq(cs.unlock, 1, "and unlocks", index);
			} else {
				check_eq(cs.btpc, 0, "a failed lock does not restore", index);
				check_eq(cs.unlock, 0, "and does not unlock", index);
			}
		} else {
			check_eq(cs.bg_null, 1, "a non-positive size allocates nothing", index);
			check_eq(cs.tbc, 0, "and captures nothing", index);
			check_eq(cs.btpc, 0, "and restores nothing", index);
		}
	}
}

void sweep_text()
{
	std::printf("==> Draw_Text's offset and gates, both sides\n");
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	unsigned short styles[] = {0x0000, 0x0100, 0x0200, 0x0300, 0xFFFF};
	int widths[] = {1, 40, 41, 0};
	int index = 0;
	for (unsigned short style : styles) {
		for (int w : widths) {
			Case c = {0, "stored", "next", 10, 20, w, 12, style,
				12, 3, &remap, 1, 1};
			Observed cs = c_text(c, "argument");
			Observed rs = r_text(c, "argument");
			compare(cs, rs, index++);
			check_text(cs.ftext, "argument",
				"Draw_Text prints its argument", index);
			int expected = 10;
			if (style & 0x0100) expected += w / 2;
			if (style & 0x0200) expected += w - 1;
			check_eq(cs.fx, expected, "the shipped x offsets", index);
			check_eq(cs.fy, 20, "the print y is the button's", index);
			check_eq(cs.fore_scheme, 1,
				"the gadget colour scheme is forwarded", index);
			check_eq(cs.fback, 0, "the background is TBLACK", index);
			check_eq(cs.fflag, style, "the print flags are the stored ones",
				index);
			check_eq(cs.null_fancy, 0,
				"a null String suppresses the print", index);
		}
	}
}

void sweep_default()
{
	std::printf("==> the default constructor, both sides\n");
	RemapControlType remap;
	std::memset(&remap, 0, sizeof(remap));
	Case c = {0, 0, 0, 0, 0, 0, 0, 0, 14, 5, &remap, 1, 1};
	Observed cs = c_default(c);
	Observed rs = r_default(c);
	compare(cs, rs, 0);
	check_eq(cs.x, 0, "default X", 1);
	check_eq(cs.y, 0, "default Y", 1);
	check_eq(cs.width, 0, "default Width", 1);
	check_eq(cs.height, 0, "default Height", 1);
	check_eq(cs.flags, 0, "default Flags", 1);
	check_eq(cs.repaint, 0, "default IsToRepaint", 1);
	check_eq(cs.style, 0x0002, "default PrintFlags is TPF_8POINT", 1);
	check_eq(cs.string_null, 1, "default String is null", 1);
	check_eq(cs.bg_null, 1, "default Background is empty", 1);
	check_eq(cs.pixelc, 0, "the default constructor measures nothing", 1);
}

} // namespace

int main()
{
	std::printf("==> StaticButtonClass (Red Alert) differential test\n");
	sweep_construction();
	sweep_draw();
	sweep_resize();
	sweep_background();
	sweep_text();
	sweep_default();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}
