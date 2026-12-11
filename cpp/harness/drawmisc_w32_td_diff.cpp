// Differential test: TIBERIANDAWN/WIN32LIB/DrawMisc.cpp (extracted, the 21
// MSVC __asm blocks re-spelled as C by tools/prepare_drawmisc_w32_td.py)
// vs the cnc_drawmisc_w32_td Rust translation.
//
// Both sides compile the same C spellings of the shipped assembly (the
// shipped MSVC inline assembly is not compilable on this target). What
// this harness proves is that the Rust translation reproduces the C
// semantics value for value over grids of inputs: viewport writes,
// clipped lines, blits (forward/backward/transparent), scales (all four
// modes), stamps (remap/transparent/fast/clipped), delta streams, LCW
// streams, fading tables, palette seams and rectangle clipping.
//
// Viewport buffers use MAP_32BIT because the shipped Offset field is a
// 32-bit address. Standalone build:
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/drawmisc_w32_td -isystem cpp/win32shim cpp/harness/drawmisc_w32_td_diff.cpp \
//     cpp/extracted/drawmisc_w32_td/drawmisc.cpp \
//     cpp/extracted/drawmisc_w32_td/drawmiscstub.cpp \
//     rust/target/release/libcnc_drawmisc_w32_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_drawmisc_w32_td_diff
#include "drawmisc.h"
#include "stdint.h"
#include "stdio.h"
#include "stdlib.h"
#include "string.h"
#include "sys/mman.h"

// Rust C ABI (cnc_drawmisc_w32_td_* in rust/cnc_drawmisc_w32_td/src/lib.rs).
extern "C" {
void cnc_drawmisc_w32_td_buffer_draw_line(void *this_object, int sx, int sy, int dx, int dy, unsigned char color);
void cnc_drawmisc_w32_td_buffer_fill_rect(void *thisptr, int sx, int sy, int dx, int dy, unsigned char color);
void cnc_drawmisc_w32_td_buffer_clear(void *this_object, unsigned char color);
int cnc_drawmisc_w32_td_linear_blit_to_linear(void *this_object, void *dest, int x_pixel, int y_pixel, int dest_x0, int dest_y0, int pixel_width, int pixel_height, int trans);
int cnc_drawmisc_w32_td_linear_scale_to_linear(void *this_object, void *dest, int src_x, int src_y, int dst_x, int dst_y, int src_width, int src_height, int dst_width, int dst_height, int trans, char *remap);
void cnc_drawmisc_w32_td_init_stamps(unsigned int icondata);
void cnc_drawmisc_w32_td_buffer_draw_stamp(void const *this_object, void const *icondata, int icon, int x_pixel, int y_pixel, void const *remap);
void cnc_drawmisc_w32_td_buffer_draw_stamp_clip(void const *this_object, void const *icondata, int icon, int x_pixel, int y_pixel, void const *remap, int min_x, int min_y, int max_x, int max_y);
void cnc_drawmisc_w32_td_buffer_remap(void *this_object, int sx, int sy, int width, int height, void *remap);
unsigned int cnc_drawmisc_w32_td_apply_xor_delta(char *target, char *delta);
void cnc_drawmisc_w32_td_apply_xor_delta_to_page_or_viewport(void *target, void *delta, int width, int nextrow, int copy);
void *cnc_drawmisc_w32_td_build_fading_table(void const *palette, void const *dest, int color, int frac);
void cnc_drawmisc_w32_td_set_palette_range(void *palette);
int cnc_drawmisc_w32_td_bump_color(void *pal, int color, int desired);
void cnc_drawmisc_w32_td_buffer_put_pixel(void *this_object, int x_pixel, int y_pixel, unsigned char color);
int cnc_drawmisc_w32_td_clip_rect(int *x, int *y, int *w, int *h, int width, int height);
int cnc_drawmisc_w32_td_confine_rect(int *x, int *y, int w, int h, int width, int height);
unsigned int cnc_drawmisc_w32_td_lcw_uncompress(void *source, void *dest, unsigned int length_);
int cnc_drawmisc_w32_td_buffer_to_page(int x_pixel, int y_pixel, int pixel_width, int pixel_height, void *src, void *dest);
int cnc_drawmisc_w32_td_buffer_get_pixel(void *this_object, int x_pixel, int y_pixel);
void cnc_drawmisc_w32_td_set_stamp_globals(unsigned int last, unsigned int stamp, unsigned int trans, unsigned int map, unsigned int width, unsigned int height, unsigned int size, unsigned int count);
unsigned int cnc_drawmisc_w32_td_stamp_global(int which);
int cnc_drawmisc_w32_td_current_palette_byte(int index);
void cnc_drawmisc_w32_td_reset_palette_state();
unsigned long cnc_drawmisc_w32_td_set_dd_palette_calls();
unsigned long cnc_drawmisc_w32_td_set_dd_palette_last();
}

// C++-linkage stamp globals defined in drawmisc.cpp (not in drawmisc.h).
extern unsigned int LastIconset;
extern unsigned int StampPtr;
extern unsigned int IsTrans;

namespace {

int failures = 0;
long checks = 0;

void check(bool ok, char const *what, long index) {
	checks++;
	if (!ok) {
		printf("FAIL %s (case %ld)\n", what, index);
		failures++;
	}
}

uint32_t rng_state = 0x2545F491u;
uint32_t rnd() {
	rng_state ^= rng_state * 8192u;
	rng_state ^= rng_state / 131072u;
	rng_state ^= rng_state * 32u;
	return rng_state;
}

int rnd_range(int lo, int hi) {
	uint32_t span = (uint32_t)(hi - lo + 1);
	return lo + (int)(rnd() % span);
}

unsigned char *alloc32(size_t len) {
	void *p = mmap(NULL, len, 3, 0x22 | 0x40, -1, 0);
	if (p == MAP_FAILED) {
		printf("mmap32 failed\n");
		std::exit(2);
	}
	return (unsigned char *)p;
}

struct Vp {
	unsigned char *buf;
	size_t len;
	GraphicViewPortClass vp;
};

Vp make_vp(int width, int height, int xadd, int pitch, bool random_fill) {
	Vp v;
	v.len = 65536;
	v.buf = alloc32(v.len);
	if (random_fill) {
		for (size_t i = 0; i != v.len; i++) v.buf[i] = (unsigned char)rnd();
	} else {
		memset(v.buf, 0, v.len);
	}
	memset(&v.vp, 0, sizeof(v.vp));
	v.vp.Offset = (cnc_long)(uint32_t)(uintptr_t)v.buf;
	v.vp.Width = width;
	v.vp.Height = height;
	v.vp.XAdd = xadd;
	v.vp.Pitch = pitch;
	return v;
}

void copy_vp(Vp const &src, Vp &dst) {
	memcpy(dst.buf, src.buf, src.len);
	dst.vp = src.vp;
	dst.vp.Offset = (cnc_long)(uint32_t)(uintptr_t)dst.buf;
}

void check_buf(unsigned char const *a, unsigned char const *b, size_t len, char const *what, long index) {
	checks++;
	if (memcmp(a, b, len) != 0) {
		size_t i = 0;
		while (i != len && a[i] == b[i]) i++;
		printf("FAIL %s (case %ld, first diff at %lu: %u vs %u)\n", what, index, (unsigned long)i, a[i], b[i]);
		failures++;
	}
}

void test_pixels() {
	Vp a = make_vp(13, 11, 3, 2, true);
	Vp b;
	b.buf = alloc32(a.len);
	b.len = a.len;
	copy_vp(a, b);
	for (long i = 0; i != 300; i++) {
		int x = rnd_range(-3, 16);
		int y = rnd_range(-3, 14);
		unsigned char c = (unsigned char)rnd();
		Buffer_Put_Pixel(&a.vp, x, y, c);
		cnc_drawmisc_w32_td_buffer_put_pixel(&b.vp, x, y, c);
		int ga = Buffer_Get_Pixel(&a.vp, x, y);
		int gb = cnc_drawmisc_w32_td_buffer_get_pixel(&b.vp, x, y);
		check(ga == gb, "get_pixel", i);
	}
	check_buf(a.buf, b.buf, a.len, "put_pixel", 0);
	// FillRect and Clear grids.
	for (long i = 0; i != 200; i++) {
		copy_vp(a, b);
		int x1 = rnd_range(-20, 20);
		int y1 = rnd_range(-20, 20);
		int x2 = rnd_range(-20, 20);
		int y2 = rnd_range(-20, 20);
		unsigned char c = (unsigned char)rnd();
		Buffer_Fill_Rect(&a.vp, x1, y1, x2, y2, c);
		cnc_drawmisc_w32_td_buffer_fill_rect(&b.vp, x1, y1, x2, y2, c);
		check_buf(a.buf, b.buf, a.len, "fill_rect", i);
	}
	for (long i = 0; i != 20; i++) {
		copy_vp(a, b);
		unsigned char c = (unsigned char)rnd();
		Buffer_Clear(&a.vp, c);
		cnc_drawmisc_w32_td_buffer_clear(&b.vp, c);
		check_buf(a.buf, b.buf, a.len, "clear", i);
	}
}

void test_lines() {
	Vp a = make_vp(31, 23, 5, 3, false);
	Vp b;
	b.buf = alloc32(a.len);
	b.len = a.len;
	for (long i = 0; i != 400; i++) {
		memset(a.buf, 0, a.len);
		copy_vp(a, b);
		int x1 = rnd_range(-40, 70);
		int y1 = rnd_range(-40, 60);
		int x2 = rnd_range(-40, 70);
		int y2 = rnd_range(-40, 60);
		unsigned char c = (unsigned char)(1 + rnd() % 255);
		Buffer_Draw_Line(&a.vp, x1, y1, x2, y2, c);
		cnc_drawmisc_w32_td_buffer_draw_line(&b.vp, x1, y1, x2, y2, c);
		check_buf(a.buf, b.buf, a.len, "draw_line", i);
	}
	// Axis-aligned and degenerate lines.
	static const int cases[][4] = {
		{0, 0, 30, 0}, {30, 0, 0, 0}, {5, 5, 5, 5}, {5, 5, 5, 22},
		{22, 5, 5, 5}, {0, 22, 30, 0}, {30, 22, 0, 0}, {-5, -5, 40, 30},
		{40, 30, -5, -5}, {15, -10, 15, 40}, {-10, 11, 40, 11},
	};
	for (long i = 0; i != 11; i++) {
		memset(a.buf, 0, a.len);
		copy_vp(a, b);
		Buffer_Draw_Line(&a.vp, cases[i][0], cases[i][1], cases[i][2], cases[i][3], 200);
		cnc_drawmisc_w32_td_buffer_draw_line(&b.vp, cases[i][0], cases[i][1], cases[i][2], cases[i][3], 200);
		check_buf(a.buf, b.buf, a.len, "draw_line_fixed", i);
	}
}

void test_blit() {
	for (long i = 0; i != 250; i++) {
		Vp sa = make_vp(rnd_range(4, 40), rnd_range(4, 30), rnd_range(0, 6), rnd_range(0, 4), true);
		Vp sb;
		sb.buf = alloc32(sa.len);
		sb.len = sa.len;
		copy_vp(sa, sb);
		Vp da = make_vp(rnd_range(4, 40), rnd_range(4, 30), rnd_range(0, 6), rnd_range(0, 4), true);
		Vp db;
		db.buf = alloc32(da.len);
		db.len = da.len;
		copy_vp(da, db);
		int xp = rnd_range(-10, 30);
		int yp = rnd_range(-10, 25);
		int dx0 = rnd_range(-10, 30);
		int dy0 = rnd_range(-10, 25);
		int pw = rnd_range(0, 45);
		int ph = rnd_range(0, 35);
		int trans = (rnd() % 2) ? 1 : 0;
		int ra = Linear_Blit_To_Linear(&sa.vp, &da.vp, xp, yp, dx0, dy0, pw, ph, trans);
		int rb = cnc_drawmisc_w32_td_linear_blit_to_linear(&sb.vp, &db.vp, xp, yp, dx0, dy0, pw, ph, trans);
		check(ra == rb, "blit_return", i);
		check_buf(sa.buf, sb.buf, sa.len, "blit_src", i);
		check_buf(da.buf, db.buf, da.len, "blit_dst", i);
	}
	// Overlapping same-buffer blits exercise forward/backward paths.
	for (long i = 0; i != 120; i++) {
		Vp a = make_vp(32, 24, 4, 0, true);
		Vp b;
		b.buf = alloc32(a.len);
		b.len = a.len;
		copy_vp(a, b);
		int dx0 = rnd_range(-20, 20);
		int dy0 = rnd_range(-15, 15);
		int pw = rnd_range(1, 30);
		int ph = rnd_range(1, 20);
		int trans = (rnd() % 2) ? 1 : 0;
		int ra = Linear_Blit_To_Linear(&a.vp, &a.vp, 0, 0, dx0, dy0, pw, ph, trans);
		int rb = cnc_drawmisc_w32_td_linear_blit_to_linear(&b.vp, &b.vp, 0, 0, dx0, dy0, pw, ph, trans);
		check(ra == rb, "blit_overlap_return", i);
		check_buf(a.buf, b.buf, a.len, "blit_overlap", i);
	}
}

void test_scale() {
	unsigned char remap[256];
	for (int i = 0; i != 256; i++) remap[i] = (unsigned char)(255 - i);
	for (long i = 0; i != 250; i++) {
		Vp sa = make_vp(rnd_range(4, 40), rnd_range(4, 30), rnd_range(0, 6), rnd_range(0, 4), true);
		Vp sb;
		sb.buf = alloc32(sa.len);
		sb.len = sa.len;
		copy_vp(sa, sb);
		Vp da = make_vp(rnd_range(4, 40), rnd_range(4, 30), rnd_range(0, 6), rnd_range(0, 4), true);
		Vp db;
		db.buf = alloc32(da.len);
		db.len = da.len;
		copy_vp(da, db);
		int sx = rnd_range(-8, 25);
		int sy = rnd_range(-8, 20);
		int dx = rnd_range(-8, 25);
		int dy = rnd_range(-8, 20);
		int sw = rnd_range(1, 35);
		int sh = rnd_range(1, 25);
		int dw = rnd_range(1, 35);
		int dh = rnd_range(1, 25);
		int trans = (rnd() % 2) ? 1 : 0;
		char *rm = (rnd() % 2) ? (char *)remap : NULL;
		int ra = Linear_Scale_To_Linear(&sa.vp, &da.vp, sx, sy, dx, dy, sw, sh, dw, dh, trans, rm);
		int rb = cnc_drawmisc_w32_td_linear_scale_to_linear(&sb.vp, &db.vp, sx, sy, dx, dy, sw, sh, dw, dh, trans, rm);
		check(ra == rb, "scale_return", i);
		check_buf(sa.buf, sb.buf, sa.len, "scale_src", i);
		check_buf(da.buf, db.buf, da.len, "scale_dst", i);
	}
}

struct IconSet {
	unsigned char *buf;
	size_t len;
};

IconSet make_iconset(int width, int height, int count, bool transparent, bool use_map) {
	IconSet s;
	s.len = 65536;
	s.buf = alloc32(s.len);
	memset(s.buf, 0, s.len);
	IControl_Type *ctl = (IControl_Type *)s.buf;
	memset(ctl, 0, sizeof(*ctl));
	ctl->Width = (short)width;
	ctl->Height = (short)height;
	ctl->Count = (short)count;
	ctl->Icons = 256;
	ctl->TransFlag = 256 + 8192;
	if (use_map) {
		ctl->Map = 256 + 16384;
		for (int i = 0; i != count; i++) s.buf[256 + 16384 + i] = (unsigned char)(count - 1 - i);
	} else {
		ctl->Map = (cnc_long)(uint32_t)(0u - (uint32_t)(uintptr_t)s.buf);
	}
	for (int i = 0; i != 8192; i++) s.buf[256 + i] = (unsigned char)rnd();
	for (int i = 0; i != count; i++) s.buf[256 + 8192 + i] = transparent ? 1 : 0;
	return s;
}

void reset_stamp_globals_cpp() {
	LastIconset = 0;
	StampPtr = 0;
	IsTrans = 0;
	MapPtr = 0;
	IconWidth = 0;
	IconHeight = 0;
	IconSize = 0;
	IconCount = 0;
}

void test_stamps() {
	for (long i = 0; i != 160; i++) {
		int iw = rnd_range(1, 20);
		bool transp = (rnd() % 2) != 0;
		int ih = transp ? rnd_range(1, 20) : rnd_range(4, 20);
		int count = rnd_range(1, 6);
		bool use_map = (rnd() % 2) != 0;
		IconSet sa = make_iconset(iw, ih, count, transp, use_map);
		IconSet sb;
		sb.len = sa.len;
		sb.buf = alloc32(sb.len);
		memcpy(sb.buf, sa.buf, sa.len);
		// Map field is an absolute wrap only in the no-map case; fix sb's
		// wrap for its own base address.
		if (!use_map) {
			IControl_Type *ctl = (IControl_Type *)sb.buf;
			ctl->Map = (cnc_long)(uint32_t)(0u - (uint32_t)(uintptr_t)sb.buf);
		}
		Vp da = make_vp(40, 30, 3, 2, true);
		Vp db;
		db.buf = alloc32(da.len);
		db.len = da.len;
		copy_vp(da, db);
		unsigned char remap[256];
		for (int k = 0; k != 256; k++) remap[k] = (unsigned char)rnd();
		void const *rm = (rnd() % 2) ? (void const *)remap : NULL;
		int icon = rnd_range(0, count + 1);
		int xp = rnd_range(0, 20);
		int yp = rnd_range(0, 10);
		reset_stamp_globals_cpp();
		cnc_drawmisc_w32_td_set_stamp_globals(0, 0, 0, 0, 0, 0, 0, 0);
		Buffer_Draw_Stamp(&da.vp, sa.buf, icon, xp, yp, rm);
		cnc_drawmisc_w32_td_buffer_draw_stamp(&db.vp, sb.buf, icon, xp, yp, rm);
		check_buf(da.buf, db.buf, da.len, "stamp", i);
		for (int g = 0; g != 8; g++) {
			unsigned int ga = 0;
			unsigned int gb = cnc_drawmisc_w32_td_stamp_global(g);
			switch (g) {
				case 0: ga = LastIconset; break;
				case 1: ga = StampPtr; break;
				case 2: ga = IsTrans; break;
				case 3: ga = MapPtr; break;
				case 4: ga = IconWidth; break;
				case 5: ga = IconHeight; break;
				case 6: ga = IconSize; break;
				default: ga = IconCount; break;
			}
			// StampPtr/IsTrans/MapPtr embed the buffer base, which
			// differs between copies; compare offsets instead.
			if (g == 1 || g == 2 || g == 3) {
				unsigned int base_a = (uint32_t)(uintptr_t)sa.buf;
				unsigned int base_b = (uint32_t)(uintptr_t)sb.buf;
				check((ga == 0 && gb == 0) || (ga - base_a) == (gb - base_b), "stamp_global_off", i * 8 + g);
			} else if (g == 0) {
				check(ga != 0 && gb != 0, "stamp_global_last_set", i);
			} else {
				check(ga == gb, "stamp_global", i * 8 + g);
			}
		}
	}
	for (long i = 0; i != 160; i++) {
		int iw = rnd_range(1, 20);
		int ih = rnd_range(1, 20);
		int count = rnd_range(1, 6);
		bool transp = (rnd() % 2) != 0;
		bool use_map = (rnd() % 2) != 0;
		IconSet sa = make_iconset(iw, ih, count, transp, use_map);
		IconSet sb;
		sb.len = sa.len;
		sb.buf = alloc32(sb.len);
		memcpy(sb.buf, sa.buf, sa.len);
		if (!use_map) {
			IControl_Type *ctl = (IControl_Type *)sb.buf;
			ctl->Map = (cnc_long)(uint32_t)(0u - (uint32_t)(uintptr_t)sb.buf);
		}
		Vp da = make_vp(40, 30, 3, 2, true);
		Vp db;
		db.buf = alloc32(da.len);
		db.len = da.len;
		copy_vp(da, db);
		unsigned char remap[256];
		for (int k = 0; k != 256; k++) remap[k] = (unsigned char)rnd();
		void const *rm = (rnd() % 2) ? (void const *)remap : NULL;
		int icon = rnd_range(0, count + 1);
		int xp = rnd_range(-15, 35);
		int yp = rnd_range(-15, 25);
		int minx = rnd_range(0, 20);
		int miny = rnd_range(0, 20);
		int maxw = rnd_range(1, 30);
		int maxh = rnd_range(1, 25);
		reset_stamp_globals_cpp();
		cnc_drawmisc_w32_td_set_stamp_globals(0, 0, 0, 0, 0, 0, 0, 0);
		Buffer_Draw_Stamp_Clip(&da.vp, sa.buf, icon, xp, yp, rm, minx, miny, maxw, maxh);
		cnc_drawmisc_w32_td_buffer_draw_stamp_clip(&db.vp, sb.buf, icon, xp, yp, rm, minx, miny, maxw, maxh);
		if (memcmp(da.buf, db.buf, da.len) != 0) printf("stamp_clip case %ld iw %d ih %d count %d transp %d map %d icon %d xp %d yp %d minx %d miny %d maxw %d maxh %d rm %d\n", i, iw, ih, count, (int)transp, (int)use_map, icon, xp, yp, minx, miny, maxw, maxh, rm != NULL ? 1 : 0);
		check_buf(da.buf, db.buf, da.len, "stamp_clip", i);
	}
}

void test_remap_topage() {
	for (long i = 0; i != 150; i++) {
		Vp a = make_vp(rnd_range(4, 30), rnd_range(4, 25), rnd_range(0, 5), rnd_range(0, 3), true);
		Vp b;
		b.buf = alloc32(a.len);
		b.len = a.len;
		copy_vp(a, b);
		unsigned char remap[256];
		for (int k = 0; k != 256; k++) remap[k] = (unsigned char)rnd();
		int sx = rnd_range(-10, 25);
		int sy = rnd_range(-10, 20);
		int w = rnd_range(0, 35);
		int h = rnd_range(0, 30);
		Buffer_Remap(&a.vp, sx, sy, w, h, remap);
		cnc_drawmisc_w32_td_buffer_remap(&b.vp, sx, sy, w, h, remap);
		check_buf(a.buf, b.buf, a.len, "remap", i);
	}
	for (long i = 0; i != 150; i++) {
		Vp a = make_vp(rnd_range(4, 30), rnd_range(4, 25), rnd_range(0, 5), rnd_range(0, 3), true);
		Vp b;
		b.buf = alloc32(a.len);
		b.len = a.len;
		copy_vp(a, b);
		unsigned char src[4096];
		for (int k = 0; k != 4096; k++) src[k] = (unsigned char)rnd();
		int xp = rnd_range(-10, 25);
		int yp = rnd_range(-10, 20);
		int pw = rnd_range(0, 35);
		int ph = rnd_range(0, 30);
		int ra = Buffer_To_Page(xp, yp, pw, ph, src, &a.vp);
		int rb = cnc_drawmisc_w32_td_buffer_to_page(xp, yp, pw, ph, src, &b.vp);
		check(ra == rb, "to_page_return", i);
		check_buf(a.buf, b.buf, a.len, "to_page", i);
	}
	// NULL src returns 0 on both sides.
	{
		Vp a = make_vp(8, 8, 0, 0, false);
		int ra = Buffer_To_Page(0, 0, 4, 4, NULL, &a.vp);
		int rb = cnc_drawmisc_w32_td_buffer_to_page(0, 0, 4, 4, NULL, &a.vp);
		check(ra == 0 && rb == 0, "to_page_null", 0);
	}
}

// Build a random valid XOR-delta stream. Returns stream length.
int build_delta_stream(unsigned char *out, int cap) {
	int n = 0;
	int ops = rnd_range(1, 12);
	for (int i = 0; i != ops; i++) {
		int kind = (int)(rnd() % 6);
		if (kind == 0) {
			int cnt = rnd_range(1, 127);
			out[n++] = (unsigned char)cnt;
			for (int k = 0; k != cnt; k++) out[n++] = (unsigned char)rnd();
		} else if (kind == 1) {
			int cnt = rnd_range(1, 255);
			out[n++] = 0;
			out[n++] = (unsigned char)cnt;
			out[n++] = (unsigned char)rnd();
		} else if (kind == 2) {
			out[n++] = (unsigned char)(0x80 + rnd_range(1, 127));
		} else if (kind == 3) {
			int cnt = rnd_range(1, 200);
			out[n++] = 0x80;
			out[n++] = (unsigned char)(cnt & 0xFF);
			out[n++] = (unsigned char)((cnt / 256) & 0xFF);
		} else if (kind == 4) {
			int cnt = rnd_range(1, 200);
			int word = 0x8000 + cnt;
			out[n++] = 0x80;
			out[n++] = (unsigned char)(word & 0xFF);
			out[n++] = (unsigned char)((word / 256) & 0xFF);
			for (int k = 0; k != cnt; k++) out[n++] = (unsigned char)rnd();
		} else {
			int cnt = rnd_range(1, 200);
			int word = 0xC000 + cnt;
			out[n++] = 0x80;
			out[n++] = (unsigned char)(word & 0xFF);
			out[n++] = (unsigned char)((word / 256) & 0xFF);
			out[n++] = (unsigned char)rnd();
		}
		if (n > cap - 4096) break;
	}
	out[n++] = 0x80;
	out[n++] = 0;
	out[n++] = 0;
	return n;
}

void test_deltas() {
	static unsigned char stream[65536];
	static unsigned char ta[65536];
	static unsigned char tb[65536];
	for (long i = 0; i != 200; i++) {
		int slen = build_delta_stream(stream, 60000);
		(void)slen;
		for (int k = 0; k != 65536; k++) ta[k] = (unsigned char)rnd();
		memcpy(tb, ta, 65536);
		unsigned int ra = Apply_XOR_Delta((char *)ta, (char *)stream);
		unsigned int rb = cnc_drawmisc_w32_td_apply_xor_delta((char *)tb, (char *)stream);
		check(ra == rb, "xor_delta_return", i);
		check_buf(ta, tb, 65536, "xor_delta", i);
	}
	for (long i = 0; i != 200; i++) {
		int slen = build_delta_stream(stream, 60000);
		(void)slen;
		for (int k = 0; k != 65536; k++) ta[k] = (unsigned char)rnd();
		memcpy(tb, ta, 65536);
		int width = rnd_range(1, 40);
		int nextrow = rnd_range(0, 50);
		int copy = (rnd() % 2) ? 1 : 0;
		Apply_XOR_Delta_To_Page_Or_Viewport(ta, stream, width, nextrow, copy);
		cnc_drawmisc_w32_td_apply_xor_delta_to_page_or_viewport(tb, stream, width, nextrow, copy);
		check_buf(ta, tb, 65536, "xor_delta_page", i);
	}
}

// Build a random valid LCW stream producing out[]; returns stream length
// and produced count via pointer.
int build_lcw_stream(unsigned char *out, unsigned char *produced, int *produced_len) {
	int n = 0;
	int plen = 0;
	int ops = rnd_range(1, 10);
	for (int i = 0; i != ops; i++) {
		int kind = (int)(rnd() % 5);
		if (kind == 0) {
			int cnt = rnd_range(1, 63);
			out[n++] = (unsigned char)(0x80 + cnt);
			for (int k = 0; k != cnt; k++) {
				unsigned char v = (unsigned char)rnd();
				out[n++] = v;
				produced[plen++] = v;
			}
		} else if (kind == 1) {
			int cnt = rnd_range(1, 5000);
			unsigned char v = (unsigned char)rnd();
			out[n++] = 0xFE;
			out[n++] = (unsigned char)(cnt & 0xFF);
			out[n++] = (unsigned char)((cnt / 256) & 0xFF);
			out[n++] = v;
			for (int k = 0; k != cnt; k++) produced[plen++] = v;
		} else if (kind == 2 && plen >= 1) {
			int cnt = rnd_range(3, 10);
			int back = rnd_range(1, plen > 4095 ? 4095 : plen);
			int off = back;
			out[n++] = (unsigned char)(((cnt - 3) * 16) + (off / 256));
			out[n++] = (unsigned char)(off & 0xFF);
			for (int k = 0; k != cnt; k++) {
				produced[plen] = produced[plen - back];
				plen++;
			}
		} else if (kind == 3 && plen >= 1) {
			int cnt = rnd_range(3, 40);
			int off = (plen >= cnt) ? rnd_range(0, plen - cnt) : rnd_range(0, plen - 1);
			out[n++] = (unsigned char)(0xC0 + (cnt - 3));
			out[n++] = (unsigned char)(off & 0xFF);
			out[n++] = (unsigned char)((off / 256) & 0xFF);
			for (int k = 0; k != cnt; k++) produced[plen++] = produced[off + k];
		} else {
			int cnt = rnd_range(1, 2000);
			unsigned char v = (unsigned char)rnd();
			out[n++] = 0xFE;
			out[n++] = (unsigned char)(cnt & 0xFF);
			out[n++] = (unsigned char)((cnt / 256) & 0xFF);
			out[n++] = v;
			for (int k = 0; k != cnt; k++) produced[plen++] = v;
		}
	}
	out[n++] = 0x80;
	*produced_len = plen;
	return n;
}

void test_lcw() {
	static unsigned char stream[65536];
	static unsigned char expected[262144];
	static unsigned char da[262144];
	static unsigned char db[262144];
	for (long i = 0; i != 200; i++) {
		int plen = 0;
		int slen = build_lcw_stream(stream, expected, &plen);
		(void)slen;
		memset(da, 0xAB, sizeof(da));
		memset(db, 0xAB, sizeof(db));
		unsigned int budget = (unsigned int)plen;
		if ((rnd() % 3) == 0 && plen > 4) budget = (unsigned int)(plen / 2);
		unsigned int ra = LCW_Uncompress(stream, da, budget);
		unsigned int rb = cnc_drawmisc_w32_td_lcw_uncompress(stream, db, budget);
		check(ra == rb, "lcw_return", i);
		if (memcmp(da, db, sizeof(da)) != 0) printf("lcw case %ld plen %d budget %u slen %d\n", i, plen, budget, slen);
		check_buf(da, db, sizeof(da), "lcw", i);
	}
}

void test_fading_bump() {
	static unsigned char pal[768];
	static unsigned char da[256];
	static unsigned char db[256];
	for (long i = 0; i != 60; i++) {
		for (int k = 0; k != 768; k++) pal[k] = (unsigned char)rnd();
		memset(da, 0xEE, sizeof(da));
		memset(db, 0xEE, sizeof(db));
		int color = rnd_range(0, 255);
		int frac = rnd_range(0, 600);
		void *ra = Build_Fading_Table(pal, da, color, frac);
		void *rb = cnc_drawmisc_w32_td_build_fading_table(pal, db, color, frac);
		check(ra == (void *)da && rb == (void *)db, "fading_return", i);
		check_buf(da, db, 256, "fading", i);
	}
	{
		void *ra = Build_Fading_Table(NULL, da, 0, 0);
		void *rb = cnc_drawmisc_w32_td_build_fading_table(NULL, db, 0, 0);
		check(ra == (void *)da && rb == (void *)db, "fading_null_pal", 0);
		ra = Build_Fading_Table(pal, NULL, 0, 0);
		rb = cnc_drawmisc_w32_td_build_fading_table(pal, NULL, 0, 0);
		check(ra == NULL && rb == NULL, "fading_null_dest", 0);
	}
	for (long i = 0; i != 300; i++) {
		unsigned char pa[768];
		unsigned char pb[768];
		for (int k = 0; k != 768; k++) pa[k] = (unsigned char)rnd();
		memcpy(pb, pa, 768);
		int color = rnd_range(0, 255);
		int desired = rnd_range(0, 255);
		int ra = Bump_Color(pa, color, desired);
		int rb = cnc_drawmisc_w32_td_bump_color(pb, color, desired);
		check(ra == rb, "bump_return", i);
		check_buf(pa, pb, 768, "bump", i);
	}
}

void test_clip_confine() {
	for (long i = 0; i != 400; i++) {
		int xa = rnd_range(-150, 250);
		int ya = rnd_range(-150, 250);
		int wa = rnd_range(-20, 200);
		int ha = rnd_range(-20, 200);
		int xb = xa, yb = ya, wb = wa, hb = ha;
		int width = rnd_range(0, 200);
		int height = rnd_range(0, 200);
		int ra = Clip_Rect(&xa, &ya, &wa, &ha, width, height);
		int rb = cnc_drawmisc_w32_td_clip_rect(&xb, &yb, &wb, &hb, width, height);
		check(ra == rb && xa == xb && ya == yb && wa == wb && ha == hb, "clip_rect", i);
	}
	for (long i = 0; i != 400; i++) {
		int xa = rnd_range(-150, 250);
		int ya = rnd_range(-150, 250);
		int xb = xa, yb = ya;
		int w = rnd_range(-20, 200);
		int h = rnd_range(-20, 200);
		int width = rnd_range(0, 200);
		int height = rnd_range(0, 200);
		int ra = Confine_Rect(&xa, &ya, w, h, width, height);
		int rb = cnc_drawmisc_w32_td_confine_rect(&xb, &yb, w, h, width, height);
		check(ra == rb && xa == xb && ya == yb, "confine_rect", i);
	}
}

void test_palette() {
	static unsigned char pal[768];
	for (long i = 0; i != 20; i++) {
		for (int k = 0; k != 768; k++) pal[k] = (unsigned char)rnd();
		memset(CurrentPalette, 0xEE, 768);
		CNC_DrawMisc_SetDDPaletteCalls = 0;
		CNC_DrawMisc_LastPalette = NULL;
		cnc_drawmisc_w32_td_reset_palette_state();
		Set_Palette_Range(pal);
		cnc_drawmisc_w32_td_set_palette_range(pal);
		check(CNC_DrawMisc_SetDDPaletteCalls == 1, "palette_cpp_calls", i);
		check(cnc_drawmisc_w32_td_set_dd_palette_calls() == 1, "palette_rs_calls", i);
		check((void *)CNC_DrawMisc_LastPalette == (void *)pal, "palette_cpp_last", i);
		check(cnc_drawmisc_w32_td_set_dd_palette_last() == (unsigned long)(uintptr_t)pal, "palette_rs_last", i);
		bool same = true;
		for (int k = 0; k != 768; k++) {
			if (CurrentPalette[k] != (unsigned char)cnc_drawmisc_w32_td_current_palette_byte(k)) same = false;
		}
		check(same, "palette_bytes", i);
	}
}

} // namespace

int main() {
	test_pixels();
	test_lines();
	test_blit();
	test_scale();
	test_stamps();
	test_remap_topage();
	test_deltas();
	test_lcw();
	test_fading_bump();
	test_clip_confine();
	test_palette();
	printf("drawmisc_w32_td_diff: %ld checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}
