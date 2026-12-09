// Differential test: `GraphicBufferClass::Scale_Rotate` from REDALERT/SPRITE.CPP
// vs the cnc_sprite translation.
//
// The unit is one bilinear interpolation. The shipped function writes pixels
// into a `GraphicBufferClass` and returns nothing, so the whole comparison is
// the destination buffer: both sides start from the same sentinel-filled
// buffer, the same source bitmap, the same centre, scale and angle, and every
// byte is compared afterwards. The two fixed-point tables are compared
// directly for all 256 angles, because a single wrong entry would only show up
// at the angle that reads it.
//
// The cases cover both Bresenham branches (`f_deltax > f_deltay` and its
// complement), so the wide and tall bitmap shapes are both exercised, and the
// transparent-pixel path (`if (pixel)`), so a translation that writes zeroes
// would fail.
//
// Build/run manually from the repository root:
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 \
//     -Icpp/extracted/sprite cpp/harness/sprite_diff.cpp \
//     cpp/extracted/sprite/sprite.cpp cpp/extracted/sprite/spritestub.cpp \
//     rust/target/release/libcnc_sprite.a -lpthread -ldl -lm \
//     -o /tmp/cnc_sprite_diff && /tmp/cnc_sprite_diff
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "sprite.h"

extern "C" {
void cnc_sprite_init_globals();
int cnc_sprite_sine(unsigned char angle);
int cnc_sprite_cosine(unsigned char angle);
void cnc_sprite_scale_rotate(int dst_width, int dst_height, unsigned char *dst,
                             int src_width, int src_height, unsigned char const *src,
                             int pt_x, int pt_y, int scale, unsigned char angle);
}

extern int32_t _SineTab[256];
extern int32_t _CosineTab[256];

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, const char *what, long a = 0, long b = 0)
{
	checks++;
	if (!ok) {
		failures++;
		if (failures <= 40)
			std::printf("FAIL: %s (%ld vs %ld)\n", what, a, b);
	}
}

// A deterministic source pattern: a gradient with every fourth pixel zero, so
// the transparent path is exercised and the pattern is not symmetric under the
// rotations the cases use.
std::vector<unsigned char> pattern(int w, int h)
{
	std::vector<unsigned char> p(w * h);
	for (int y = 0; y < h; y++) {
		for (int x = 0; x < w; x++) {
			int v = (x * 37 + y * 61 + 11) & 0xFF;
			p[y * w + x] = (v % 4 == 0) ? 0 : (unsigned char)v;
		}
	}
	return p;
}

void one_case(int dw, int dh, int sw, int sh, int cx, int cy, int scale, unsigned char angle)
{
	std::vector<unsigned char> src = pattern(sw, sh);

	// Both sides see the same sentinel, so an untouched byte and a written zero
	// are distinguishable.
	std::vector<unsigned char> a(dw * dh, 0xA5);
	std::vector<unsigned char> b(dw * dh, 0xA5);

	BitmapClass bmp(sw, sh, src.data());
	TPoint2D pt(cx, cy);
	GraphicBufferClass gb(dw, dh, a.data());
	gb.Scale_Rotate(bmp, pt, scale, angle);

	cnc_sprite_scale_rotate(dw, dh, b.data(), sw, sh, src.data(), cx, cy, scale, angle);

	bool same = std::memcmp(a.data(), b.data(), a.size()) == 0;
	if (!same) {
		int first = 0;
		while (first < (int)a.size() && a[first] == b[first])
			first++;
		char what[160];
		std::snprintf(what, sizeof what,
		              "buffer %dx%d src %dx%d centre %d,%d scale %d angle %u",
		              dw, dh, sw, sh, cx, cy, scale, (unsigned)angle);
		check(false, what, a[first], b[first]);
	} else {
		check(true, "buffer agrees");
	}
}

} // namespace

int main()
{
	cnc_sprite_init_globals();

	// The two tables, entry for entry.
	for (int i = 0; i < 256; i++) {
		check(_SineTab[i] == cnc_sprite_sine((unsigned char)i), "sine table", _SineTab[i],
		      cnc_sprite_sine((unsigned char)i));
		check(_CosineTab[i] == cnc_sprite_cosine((unsigned char)i), "cosine table",
		      _CosineTab[i], cnc_sprite_cosine((unsigned char)i));
	}

	// Wide, tall and square sources, so both Bresenham branches run; several
	// rotations including the axes and a non-multiple of 16; several scales.
	const unsigned char angles[] = {0, 16, 32, 45, 64, 90, 128, 180, 200, 255};
	const int scales[] = {0x40, 0x80, 0x100};
	struct Shape { int w, h; } shapes[] = {{16, 4}, {4, 16}, {8, 8}, {5, 7}};

	for (unsigned s = 0; s < sizeof shapes / sizeof shapes[0]; s++) {
		for (unsigned ai = 0; ai < sizeof angles / sizeof angles[0]; ai++) {
			for (unsigned si = 0; si < sizeof scales / sizeof scales[0]; si++) {
				one_case(32, 32, shapes[s].w, shapes[s].h, 16, 16, scales[si], angles[ai]);
			}
		}
	}

	// A few off-centre placements, which move p0/p1/p2 without changing the
	// arithmetic.
	one_case(32, 32, 8, 8, 12, 16, 0x80, 32);
	one_case(32, 32, 8, 8, 20, 16, 0x80, 32);
	one_case(32, 32, 8, 8, 16, 12, 0x80, 32);
	one_case(32, 32, 8, 8, 16, 20, 0x80, 32);

	std::printf("%s: %d checks, %d failures\n",
	            failures == 0 ? "all ok" : "FAILURES", checks, failures);
	return failures == 0 ? 0 : 1;
}
