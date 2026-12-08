// Differential test: Rect from REDALERT/RECT.CPP vs the cpp2rust translation.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "rect.h"

extern "C" {
typedef struct CncRect { int32_t x, y, width, height; } CncRect;
int32_t cnc_rect_size(int32_t x, int32_t y, int32_t w, int32_t h);
int32_t cnc_rect_is_valid(int32_t x, int32_t y, int32_t w, int32_t h);
CncRect cnc_rect_intersect(int32_t ax, int32_t ay, int32_t aw, int32_t ah,
	int32_t bx, int32_t by, int32_t bw, int32_t bh,
	int32_t * out_x, int32_t * out_y);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

struct Case { int x, y, w, h; };

} // namespace

int main() {
	std::printf("Rect differential test (original C++ vs translated Rust)\n");

	Case const cases[] = {
		{0, 0, 0, 0}, {0, 0, 1, 1}, {5, 5, 10, 10}, {-3, -3, 8, 8},
		{100, 100, 1, 1}, {0, 0, -5, 5}, {0, 0, 5, -5}, {7, 9, 13, 21},
		{-100, -50, 60, 30}, {1000, 2000, 3, 4},
	};

	// Validity and size across every case.
	for (int i = 0; i < (int)(sizeof(cases) / sizeof(cases[0])); i++) {
		Rect const r(cases[i].x, cases[i].y, cases[i].w, cases[i].h);
		check(cnc_rect_is_valid(cases[i].x, cases[i].y, cases[i].w, cases[i].h)
			== (int32_t)r.Is_Valid(), "is_valid", i);
		check(cnc_rect_size(cases[i].x, cases[i].y, cases[i].w, cases[i].h)
			== r.Size(), "size", i);
	}
	std::printf("  %zu cases: validity and size  ok\n", sizeof(cases) / sizeof(cases[0]));

	// Every ordered pair: the intersection and both adjusted offsets.
	for (int i = 0; i < (int)(sizeof(cases) / sizeof(cases[0])); i++) {
		for (int j = 0; j < (int)(sizeof(cases) / sizeof(cases[0])); j++) {
			Rect a(cases[i].x, cases[i].y, cases[i].w, cases[i].h);
			Rect b(cases[j].x, cases[j].y, cases[j].w, cases[j].h);

			int cpp_x = 4096, cpp_y = 4096, rs_x = 4096, rs_y = 4096;
			Rect want(a.Intersect(b, &cpp_x, &cpp_y));
			CncRect got(cnc_rect_intersect(cases[i].x, cases[i].y, cases[i].w, cases[i].h,
				cases[j].x, cases[j].y, cases[j].w, cases[j].h, &rs_x, &rs_y));

			int index = i * 1000 + j;
			check(got.x == want.X && got.y == want.Y
				&& got.width == want.Width && got.height == want.Height,
				"intersect", index);
			check(rs_x == cpp_x && rs_y == cpp_y, "offsets", index);

			// Also check with the offsets omitted, which the original treats
			// as "leave them alone".
			Rect want2(a.Intersect(b, nullptr, nullptr));
			CncRect got2(cnc_rect_intersect(cases[i].x, cases[i].y, cases[i].w, cases[i].h,
				cases[j].x, cases[j].y, cases[j].w, cases[j].h, nullptr, nullptr));
			check(got2.x == want2.X && got2.y == want2.Y
				&& got2.width == want2.Width && got2.height == want2.Height,
				"intersect-null", index);
		}
	}
	std::printf("  %zu x %zu pairs: intersection and offsets  ok\n",
		sizeof(cases) / sizeof(cases[0]), sizeof(cases) / sizeof(cases[0]));

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}