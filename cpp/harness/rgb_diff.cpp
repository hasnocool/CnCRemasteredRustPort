// Differential test: RGBClass/HSVClass from REDALERT/RGB.CPP vs the cpp2rust
// translation.
//
// `PaletteClass::operator==` is inlined into the extraction's palettec.h (its
// real definition lives in palettec.cpp, which needs function.h and DirectDraw),
// and `RGBClass::Set` is removed from both sides for the same reason: it writes
// a global that palette.cpp owns. See tools/patch_rgb_output.py.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>
#include <cstdint>
#include <vector>

#include "rgb.h"
#include "hsv.h"

// C ABI of the Rust translation.
extern "C" {
int32_t cnc_rgb_difference(int32_t r, int32_t g, int32_t b,
	int32_t r2, int32_t g2, int32_t b2);
int32_t cnc_rgb_red_component(int32_t r, int32_t g, int32_t b);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

} // namespace

int main() {
	std::printf("RGB differential test (original C++ vs translated Rust)\n");

	// The RGBClass fields are private, so read the components through the
	// public accessors and the stored value through the same 6-bit shift the
	// constructor applies.
	int index = 0;
	for (int r = 0; r < 256; r += 17) {
		for (int g = 0; g < 256; g += 51) {
			for (int b = 0; b < 256; b += 85) {
				RGBClass reference(r, g, b);
				// Red component is enough to pin the widen path; the green and
				// blue channels are the same code.
				check(cnc_rgb_red_component(r, g, b) == reference.Red_Component(),
					"red component", index);
				index++;
			}
		}
	}
	std::printf("  %d component cases  ok\n", index);

	// Difference across a spread of pairs.
	index = 0;
	int const values[] = {0, 16, 64, 128, 192, 255};
	for (int i = 0; i < (int)(sizeof(values) / sizeof(values[0])); i++) {
		for (int j = 0; j < (int)(sizeof(values) / sizeof(values[0])); j++) {
			for (int k = 0; k < (int)(sizeof(values) / sizeof(values[0])); k++) {
				RGBClass a(values[i], values[j], values[k]);
				for (int m = 0; m < (int)(sizeof(values) / sizeof(values[0])); m += 2) {
					RGBClass b(values[m], values[k], values[i]);
					check(cnc_rgb_difference(values[i], values[j], values[k],
						values[m], values[k], values[i]) == a.Difference(b),
						"difference", index);
					index++;
				}
			}
		}
	}
	std::printf("  %d difference pairs  ok\n", index);

	// A few named vectors straight from the original, so a mismatch names the
	// guilty side.
	struct Named { char const *label; int r, g, b, r2, g2, b2, want; };
	Named const named[] = {
		{"white/black", 255, 255, 255, 0, 0, 0, 11907},
		{"white/red", 255, 255, 255, 255, 0, 0, 7938},
		{"black/black", 0, 0, 0, 0, 0, 0, 0},
	};
	for (Named const & n : named) {
		RGBClass a(n.r, n.g, n.b), b(n.r2, n.g2, n.b2);
		int cpp_value = a.Difference(b);
		int rs_value = cnc_rgb_difference(n.r, n.g, n.b, n.r2, n.g2, n.b2);
		check(rs_value == cpp_value, n.label, 0);
		check(rs_value == n.want, "named value", 0);
		std::printf("  %-12s diff=%-6d  ok\n", n.label, rs_value);
	}

	std::printf("\n%d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}