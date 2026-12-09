// Differential test: `ProgressBarClass` from REDALERT/BAR.CPP vs the cpp2rust
// translation.
//
// The C++ side is the shipped `ProgressBarClass` over the closure stub
// (`cpp/extracted/bar/barstub.h`); the Rust side is `rust/cnc_bar`. Both are
// driven with the same constructor arguments and the same `fixed` values, and
// both record every display call.
//
// Pinned from the shipped source:
//
//   * the constructor stores the ten members, with both `fixed` values zero and
//     `IsDrawn` false;
//   * `Is_Horizontal()` is `Width > Height`, `Is_Outlined()` is
//     `BorderColor != 0`;
//   * `Update` assigns first, then redraws when `!IsDrawn` or
//     `value - LastDisplayCurrent >= fixed(1, 10)` (raw 6553);
//   * `Redraw` hides the mouse, draws the four outline lines when outlined,
//     insets the working rectangle by one pixel, fills according to the
//     orientation, paints the remainder, and records `LastDisplayCurrent` and
//     `IsDrawn`.
//
// The display layer is not this unit's arithmetic: `Hide_Mouse`/`Show_Mouse`
// and `LogicPage->Fill_Rect`/`Draw_Line` are recorders here, so the painted
// arguments are compared without a screen.
//
// Build/run via `cpp/harness/run.sh` from the repository root.

#include <cstdint>
#include <cstdio>
#include <cstring>

#define private public
#include "bar.h"
#undef private

// --- the C++ recorder -----------------------------------------------------

struct CNC_Bar_Record {
	int HideMouse;
	int ShowMouse;

	int LineCalls;
	int LineX1[4];
	int LineY1[4];
	int LineX2[4];
	int LineY2[4];
	int LineColor[4];

	int FillCalls;
	int FillX1[4];
	int FillY1[4];
	int FillX2[4];
	int FillY2[4];
	int FillColor[4];
};

static CNC_Bar_Record Record;
static GraphicViewPortClass ThePage;

GraphicViewPortClass *LogicPage = &ThePage;

static void record_reset()
{
	std::memset(&Record, 0, sizeof(Record));
	for (int i = 0; i < 4; i++) {
		Record.LineX1[i] = Record.LineY1[i] = Record.LineX2[i] = -1;
		Record.LineY2[i] = Record.LineColor[i] = -1;
		Record.FillX1[i] = Record.FillY1[i] = Record.FillX2[i] = -1;
		Record.FillY2[i] = Record.FillColor[i] = -1;
	}
}

void Hide_Mouse(void)
{
	Record.HideMouse++;
}

void Show_Mouse(void)
{
	Record.ShowMouse++;
}

void GraphicViewPortClass::Draw_Line(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	int i = Record.LineCalls;
	if (i < 4) {
		Record.LineX1[i] = sx;
		Record.LineY1[i] = sy;
		Record.LineX2[i] = dx;
		Record.LineY2[i] = dy;
		Record.LineColor[i] = (int)color;
	}
	Record.LineCalls++;
}

void GraphicViewPortClass::Fill_Rect(int sx, int sy, int dx, int dy,
	unsigned char color)
{
	int i = Record.FillCalls;
	if (i < 4) {
		Record.FillX1[i] = sx;
		Record.FillY1[i] = sy;
		Record.FillX2[i] = dx;
		Record.FillY2[i] = dy;
		Record.FillColor[i] = (int)color;
	}
	Record.FillCalls++;
}

extern "C" const CNC_Bar_Record *CNC_Bar_Record_Get(void)
{
	return &Record;
}

extern "C" void CNC_Bar_Record_Reset(void)
{
	record_reset();
}

// --- the Rust ABI ---------------------------------------------------------

struct RustDrawRecord {
	int32_t HideMouse;
	int32_t ShowMouse;

	int32_t LineCalls;
	int32_t LineX1[4];
	int32_t LineY1[4];
	int32_t LineX2[4];
	int32_t LineY2[4];
	int32_t LineColor[4];

	int32_t FillCalls;
	int32_t FillX1[4];
	int32_t FillY1[4];
	int32_t FillX2[4];
	int32_t FillY2[4];
	int32_t FillColor[4];
};

extern "C" {
void *cnc_bar_create(int x, int y, int width, int height, int forecolor,
	int backcolor, int bordercolor);
void cnc_bar_destroy(void *bar);
int cnc_bar_update_raw(void *bar, uint32_t bits);
void cnc_bar_redraw(void *bar);
int cnc_bar_get_x(const void *bar);
int cnc_bar_get_y(const void *bar);
int cnc_bar_get_width(const void *bar);
int cnc_bar_get_height(const void *bar);
int cnc_bar_get_bar_color(const void *bar);
int cnc_bar_get_back_color(const void *bar);
int cnc_bar_get_border_color(const void *bar);
uint32_t cnc_bar_get_current_bits(const void *bar);
uint32_t cnc_bar_get_last_bits(const void *bar);
int cnc_bar_get_drawn(const void *bar);
int cnc_bar_get_horizontal(const void *bar);
int cnc_bar_get_outlined(const void *bar);
void cnc_bar_reset_record(void);
const RustDrawRecord *cnc_bar_record(void);
}

// --- harness helpers ------------------------------------------------------

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long c, long r, char const *what, int index)
{
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n",
			what, index, c, r);
		failures++;
	}
}

// The same `fixed` the C++ compiler builds from an exact 32-bit word: the
// `(numerator, denominator)` constructor with denominator 65536 copies the
// numerator, which is how the harness drives both sides with identical bits.
fixed value_of(unsigned bits)
{
	return fixed((int)bits, 65536);
}

struct Snapshot {
	int x, y, width, height;
	int bar_color, back_color, border_color;
	unsigned current, last;
	int drawn, horizontal, outlined;
	CNC_Bar_Record record;
};

Snapshot c_snapshot(ProgressBarClass const &bar)
{
	Snapshot s;
	s.x = bar.X;
	s.y = bar.Y;
	s.width = bar.Width;
	s.height = bar.Height;
	s.bar_color = bar.BarColor;
	s.back_color = bar.BackColor;
	s.border_color = bar.BorderColor;
	s.current = bar.CurrentValue.Data.Raw;
	s.last = bar.LastDisplayCurrent.Data.Raw;
	s.drawn = bar.IsDrawn;
	s.horizontal = bar.Is_Horizontal();
	s.outlined = bar.Is_Outlined();
	std::memcpy(&s.record, &Record, sizeof(Record));
	return s;
}

Snapshot rust_snapshot(void *bar)
{
	Snapshot s;
	s.x = cnc_bar_get_x(bar);
	s.y = cnc_bar_get_y(bar);
	s.width = cnc_bar_get_width(bar);
	s.height = cnc_bar_get_height(bar);
	s.bar_color = cnc_bar_get_bar_color(bar);
	s.back_color = cnc_bar_get_back_color(bar);
	s.border_color = cnc_bar_get_border_color(bar);
	s.current = cnc_bar_get_current_bits(bar);
	s.last = cnc_bar_get_last_bits(bar);
	s.drawn = cnc_bar_get_drawn(bar);
	s.horizontal = cnc_bar_get_horizontal(bar);
	s.outlined = cnc_bar_get_outlined(bar);
	std::memcpy(&s.record, cnc_bar_record(), sizeof(Record));
	return s;
}

void compare(Snapshot const &c, Snapshot const &r, int index)
{
	check_eq(c.x, r.x, "X", index);
	check_eq(c.y, r.y, "Y", index);
	check_eq(c.width, r.width, "Width", index);
	check_eq(c.height, r.height, "Height", index);
	check_eq(c.bar_color, r.bar_color, "BarColor", index);
	check_eq(c.back_color, r.back_color, "BackColor", index);
	check_eq(c.border_color, r.border_color, "BorderColor", index);
	check_eq(c.current, r.current, "CurrentValue", index);
	check_eq(c.last, r.last, "LastDisplayCurrent", index);
	check_eq(c.drawn, r.drawn, "IsDrawn", index);
	check_eq(c.horizontal, r.horizontal, "Is_Horizontal", index);
	check_eq(c.outlined, r.outlined, "Is_Outlined", index);

	check_eq(c.record.HideMouse, r.record.HideMouse, "Hide_Mouse", index);
	check_eq(c.record.ShowMouse, r.record.ShowMouse, "Show_Mouse", index);
	check_eq(c.record.LineCalls, r.record.LineCalls, "outline call count", index);
	check_eq(c.record.FillCalls, r.record.FillCalls, "fill call count", index);
	for (int i = 0; i < c.record.LineCalls && i < 4; i++) {
		check_eq(c.record.LineX1[i], r.record.LineX1[i], "line x1", index);
		check_eq(c.record.LineY1[i], r.record.LineY1[i], "line y1", index);
		check_eq(c.record.LineX2[i], r.record.LineX2[i], "line x2", index);
		check_eq(c.record.LineY2[i], r.record.LineY2[i], "line y2", index);
		check_eq(c.record.LineColor[i], r.record.LineColor[i], "line color", index);
	}
	for (int i = 0; i < c.record.FillCalls && i < 4; i++) {
		check_eq(c.record.FillX1[i], r.record.FillX1[i], "fill x1", index);
		check_eq(c.record.FillY1[i], r.record.FillY1[i], "fill y1", index);
		check_eq(c.record.FillX2[i], r.record.FillX2[i], "fill x2", index);
		check_eq(c.record.FillY2[i], r.record.FillY2[i], "fill y2", index);
		check_eq(c.record.FillColor[i], r.record.FillColor[i], "fill color", index);
	}
}

// One construction and one update. The Rust side is driven through its C ABI,
// the C++ side through the shipped methods.
void one_case(int x, int y, int width, int height, int fore, int back,
	int border, unsigned bits)
{
	ProgressBarClass cbar(x, y, width, height, fore, back, border);
	void *rbar = cnc_bar_create(x, y, width, height, fore, back, border);
	int index = case_index++;

	record_reset();
	cnc_bar_reset_record();
	Snapshot before_c = c_snapshot(cbar);
	Snapshot before_r = rust_snapshot(rbar);
	compare(before_c, before_r, index);

	record_reset();
	cnc_bar_reset_record();
	bool c_updated = cbar.Update(value_of(bits));
	int r_updated = cnc_bar_update_raw(rbar, bits);
	check_eq(c_updated, r_updated, "Update return", index);
	Snapshot after_c = c_snapshot(cbar);
	Snapshot after_r = rust_snapshot(rbar);
	compare(after_c, after_r, index);

	cnc_bar_destroy(rbar);
}

void sweep_construction()
{
	std::printf("==> the constructor and the first update, both sides\n");
	int xs[] = {0, 10, -5, 320};
	int ys[] = {0, 20, -1};
	int sizes[][2] = {{100, 10}, {10, 100}, {20, 20}, {1, 1}, {0, 0}};
	int colors[] = {0, 1, 255, -1};
	int borders[] = {0, 9, 255};
	unsigned values[] = {0, 1, 100, 6552, 6553, 32768, 65535, 100000};

	for (int x : xs) {
		for (int y : ys) {
			for (auto &size : sizes) {
				for (int fore : colors) {
					for (int back : colors) {
						for (int border : borders) {
							for (unsigned bits : values) {
								one_case(x, y, size[0], size[1], fore,
									back, border, bits);
							}
						}
					}
				}
			}
		}
	}
}

void sweep_threshold()
{
	std::printf("==> the one-tenth redraw step, both sides\n");
	ProgressBarClass cbar(10, 20, 100, 10, 1, 2, 0);
	void *rbar = cnc_bar_create(10, 20, 100, 10, 1, 2, 0);
	int index = case_index++;

	// The first update always draws and sets LastDisplayCurrent.
	record_reset();
	cnc_bar_reset_record();
	check_eq(cbar.Update(value_of(0)),
		cnc_bar_update_raw(rbar, 0), "first Update return", index);
	Snapshot c = c_snapshot(cbar);
	Snapshot r = rust_snapshot(rbar);
	compare(c, r, index);

	unsigned probes[] = {6552, 6553, 6552, 1, 6553, 13106, 13105};
	for (unsigned bits : probes) {
		int i = case_index++;
		record_reset();
		cnc_bar_reset_record();
		check_eq(cbar.Update(value_of(bits)),
			cnc_bar_update_raw(rbar, bits), "Update return", i);
		Snapshot cs = c_snapshot(cbar);
		Snapshot rs = rust_snapshot(rbar);
		compare(cs, rs, i);
	}

	cnc_bar_destroy(rbar);
}

void sweep_redraw()
{
	std::printf("==> explicit redraws, both sides\n");
	int cases[][9] = {
		// x, y, width, height, fore, back, border, current raw, redraws
		{10, 20, 100, 20, 5, 6, 9, 32768, 2},
		{10, 20, 100, 20, 5, 6, 0, 65535, 1},
		{10, 20, 10, 100, 5, 6, 9, 32768, 2},
		{0, 0, 1, 1, 255, 255, 255, 65535, 3},
		{-5, -7, 20, 20, -1, 7, 9, 40000, 2},
		{320, 200, 0, 40, 1, 2, 0, 1000, 1},
	};
	for (auto &c : cases) {
		int index = case_index++;
		ProgressBarClass cbar(c[0], c[1], c[2], c[3], c[4], c[5], c[6]);
		void *rbar = cnc_bar_create(c[0], c[1], c[2], c[3], c[4], c[5], c[6]);
		record_reset();
		cnc_bar_reset_record();
		cbar.Update(value_of(c[7]));
		cnc_bar_update_raw(rbar, c[7]);
		compare(c_snapshot(cbar), rust_snapshot(rbar), index);

		for (int n = 1; n < c[8]; n++) {
			int i = case_index++;
			record_reset();
			cnc_bar_reset_record();
			cbar.Redraw();
			cnc_bar_redraw(rbar);
			compare(c_snapshot(cbar), rust_snapshot(rbar), i);
		}
		cnc_bar_destroy(rbar);
	}
}

} // namespace

int main()
{
	std::printf("==> ProgressBarClass (Red Alert) differential test\n");
	sweep_construction();
	sweep_threshold();
	sweep_redraw();
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
