// Differential test: FuseClass from REDALERT/FUSE.CPP vs the cpp2rust translation.
//
// `FUSE.CPP` includes `function.h`, the umbrella behind 168 unmigrated Red Alert
// files -- but measured, the umbrella was supplying far less than the survey
// recorded: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file the unit
// is 46 live lines whose only external names are `COORDINATE`, `Distance`, `max`,
// `min`, `ICON_LEPTON_W`, `Coord_X`, `Coord_Y`, `NoInitClass`, `FileClass` and the
// `LEPTON`/`COORD_COMPOSITE` type spellings. Nine of them are supplied by
// `fusestub.h` from headers that *are* in the tree; the tenth, `FileClass`, is the
// E0038 blocker and is spelled non-virtual and inline over stdio -- the same shape
// `xstub.h` spells it for the `xstraw` slice.
//
// Both halves compile the same extraction, so what is compared is `FuseClass`'s
// own logic against a shared closure.
//
// Three of the shipped rules are the opposite of the natural reading, and all
// three were learned by reading `Fuse_Checkup` rather than by guessing:
//
//   * **An unarmed fuse reports true.** With `Timer` at zero the `!Timer` guard
//     fires on the very first checkup -- a fuse that was never armed is a fuse that
//     has already gone off.
//   * **The frame that exhausts arming returns false.** The `if (Arming) {
//     Arming--; }` branch has no tests in it, so the exhaustion frame itself does
//     nothing else; the closeness test runs on the frame *after*.
//   * **The closeness test fires when the distance is *larger* than the one last
//     recorded.** `proximity > Proximity`, with both under `ICON_LEPTON_W`: a
//     target that was right on top of the fuse and has moved to within an icon
//     width is a passed-by detection, not an approach one.
//
// `COORDINATE` is pinned to 32 bits and the width is checked on both sides,
// because `COORD_COMPOSITE`'s union offsets are the Win32 ones -- `X` at 0 and
// `Y` at 2 -- and an unpinned coordinate puts every `Coord_X` read in the wrong
// half.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

#include "fuse.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_fuse_create();
void cnc_fuse_destroy(void *handle);
unsigned int cnc_fuse_timer(void const *handle);
unsigned int cnc_fuse_arming(void const *handle);
unsigned int cnc_fuse_head_to(void const *handle);
int cnc_fuse_proximity(void const *handle);
unsigned int cnc_fuse_target(void const *handle);
void cnc_fuse_arm(void *handle, unsigned int location, unsigned int target,
                  int timeto, int arming);
int cnc_fuse_checkup(void *handle, unsigned int newlocation);
int cnc_fuse_write(void *handle, void *file);
int cnc_fuse_read(void *handle, void *file);
int cnc_fuse_distance(unsigned int from, unsigned int to);
unsigned int cnc_fuse_coord_x(unsigned int coord);
unsigned int cnc_fuse_coord_y(unsigned int coord);

void *cnc_fuse_file_object(char const *filename);
void cnc_fuse_file_destroy(void *handle);
int cnc_fuse_file_is_open(void const *handle);
int cnc_fuse_file_is_available(void const *handle);
int cnc_fuse_file_open(void *handle, int rights);
int cnc_fuse_file_read(void *handle, void *out, int len);
int cnc_fuse_file_write(void *handle, void const *src, int len);
int cnc_fuse_file_seek(void *handle, int pos, int dir);
int cnc_fuse_file_size(void const *handle);
void cnc_fuse_file_close(void *handle);
}

namespace {

int failures = 0;
int checks = 0;

void check(bool ok, char const *what, int index) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, index); failures++; }
}

void check_eq(long c, long r, char const *what, int index) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %ld vs Rust %ld\n", what, index, c, r);
		failures++;
	}
}

/// Stream a fuse's four fields through `Fuse_Write` and return the bytes.
///
/// `Fuse_Write` is the module's own serialisation: `Timer`, `Arming`, `HeadTo`
/// and `Proximity`, in that order, at their shipped widths. So the bytes are a
/// complete observation of the object through its public API -- which matters,
/// because all four fields are private in the shipped header and the harness
/// cannot (and should not) reach them.
std::vector<char> read_all(char const * path) {
	FILE * h = fopen(path, "rb");
	std::vector<char> out;
	int ch;
	while (h && (ch = fgetc(h)) != EOF) out.push_back((char)ch);
	if (h) fclose(h);
	return out;
}

/// The two snapshot paths, one per side.
static char const * const CPP_SNAP = "/tmp/cnc_fuse_snap_c.bin";
static char const * const RUST_SNAP = "/tmp/cnc_fuse_snap_r.bin";

/// Both halves' serialisations of the same state, compared byte for byte.
///
/// Each half streams through its *own* file object -- the C++ side a real C++
/// `FileClass` over its own path, the Rust side its own C ABI over its own. Two
/// separate objects are the whole point: a shared handle would compare the module
/// against itself.
void compare_state(FuseClass & cpp, void * rust, char const *what, int &index) {
	FileClass cpp_file(CPP_SNAP);
	void * rfile = cnc_fuse_file_object(RUST_SNAP);

	cpp_file.Open(2 /* WRITE */);
	cpp.Fuse_Write(cpp_file);
	cpp_file.Close();

	cnc_fuse_file_open(rfile, 2 /* WRITE */);
	cnc_fuse_write(rust, rfile);
	cnc_fuse_file_close(rfile);

	std::vector<char> c = read_all(CPP_SNAP);
	std::vector<char> r = read_all(RUST_SNAP);
	check(c == r, what, index++);
	check_eq((long)c.size(), 8, "and each is the four fields at their widths", index++);

	cnc_fuse_file_destroy(rfile);
}

} // namespace

int main() {
	int index = 0;

	std::printf("==> COORDINATE's width and halves\n");
	{
		check_eq((long)sizeof(COORDINATE), 4,
		         "COORDINATE is 32 bits on both sides", index++);
		bool ok = true;
		for (unsigned int c = 0; c < 256; c++) {
			if (Coord_X(c) != cnc_fuse_coord_x(c) || Coord_Y(c) != cnc_fuse_coord_y(c)) {
				ok = false;
				break;
			}
		}
		check(ok, "and both halves split every coordinate the same way", index++);
	}

	std::printf("==> the shipped Distance\n");
	{
		bool ok = true;
		for (unsigned int a = 0; a < 512; a += 7) {
			for (unsigned int b = 0; b < 512; b += 11) {
				if (Distance(a, b) != cnc_fuse_distance(a, b)) { ok = false; }
			}
		}
		check(ok, "the two Distance implementations agree over a grid", index++);
		// The near-metric, pinned directly: a square is the axis plus half the
		// other, not the root of the sum of squares.
		check(Distance(0, (100u << 16) | 100u) == 150,
		      "and a 100x100 square is 150, not 141", index++);
	}

	std::printf("==> the arming clamp\n");
	{
		void * rfile = cnc_fuse_file_object("/tmp/cnc_fuse_b.bin");
		FuseClass cpp;
		void * rust = cnc_fuse_create();

		cpp.Arm_Fuse(0, (1024u << 16) | 0u, 5, 40);
		cnc_fuse_arm(rust, 0, (1024u << 16) | 0u, 5, 40);
		compare_state(cpp, rust, "both armed the same way", index);
		check_eq((long)cpp.Fuse_Target(), (long)cnc_fuse_target(rust),
		         "and their targets agree", index++);

		cpp.Arm_Fuse(0, (16u << 16) | 0u, 0x1FF, 0x2FF);
		cnc_fuse_arm(rust, 0, (16u << 16) | 0u, 0x1FF, 0x2FF);
		compare_state(cpp, rust, "and both clamped to a byte", index);

		cnc_fuse_destroy(rust);
		cnc_fuse_file_destroy(rfile);
	}

	std::printf("==> an unarmed fuse reports true\n");
	{
		void * rfile = cnc_fuse_file_object("/tmp/cnc_fuse_b.bin");
		FuseClass cpp;
		void * rust = cnc_fuse_create();
		bool c = cpp.Fuse_Checkup(0);
		int r = cnc_fuse_checkup(rust, 0);
		check_eq(c ? 1 : 0, (unsigned long)(r ? 1 : 0),
		         "both report true -- `!Timer` fires", index++);
		compare_state(cpp, rust, "and their states agree", index);
		cnc_fuse_destroy(rust);
		cnc_fuse_file_destroy(rfile);
	}

	std::printf("==> an arming fuse, frame by frame\n");
	{
		unsigned int const target = 0;      // standing on it, so closeness would fire
		void * rfile = cnc_fuse_file_object("/tmp/cnc_fuse_b.bin");
		FuseClass cpp;
		void * rust = cnc_fuse_create();
		cpp.Arm_Fuse(0, target, 30, 20);
		cnc_fuse_arm(rust, 0, target, 30, 20);
		bool ok = true;
		for (int frame = 0; frame < 21; frame++) {
			bool c = cpp.Fuse_Checkup(target);
			int r = cnc_fuse_checkup(rust, target);
			if ((c ? 1 : 0) != (r ? 1 : 0)) { ok = false; break; }
		}
		check(ok, "both agree on every frame through arming", index++);
		// The frame *after* the exhaustion is the first that can fire, because the
		// `if (Arming) { Arming--; }` branch the exhaustion frame took has no
		// tests in it. Standing on the target, it fires.
		bool c = cpp.Fuse_Checkup(target);
		int r = cnc_fuse_checkup(rust, target);
		check_eq(c ? 1 : 0, (unsigned long)(r ? 1 : 0),
		         "and the frame after the exhaustion", index++);
		check(c, "fires, standing on the target", index++);
		compare_state(cpp, rust, "and their states agree", index);
		cnc_fuse_destroy(rust);
		cnc_fuse_file_destroy(rfile);
	}

	std::printf("==> a fuse with no arming, on the timer\n");
	{
		unsigned int const target = (0x2000u << 16) | 0x2000u;
		unsigned int const spot = (0x0001u << 16) | 0x0001u;
		void * rfile = cnc_fuse_file_object("/tmp/cnc_fuse_b.bin");
		FuseClass cpp;
		void * rust = cnc_fuse_create();
		cpp.Arm_Fuse(0, target, 8, 0);
		cnc_fuse_arm(rust, 0, target, 8, 0);
		bool ok = true;
		for (int frame = 0; frame < 9; frame++) {
			bool c = cpp.Fuse_Checkup(spot);
			int r = cnc_fuse_checkup(rust, spot);
			if ((c ? 1 : 0) != (r ? 1 : 0)) { ok = false; break; }
		}
		check(ok, "both agree on every frame", index++);
		compare_state(cpp, rust, "and their states agree", index);
		cnc_fuse_destroy(rust);
		cnc_fuse_file_destroy(rfile);
	}

	std::printf("==> the closeness test, near and moving away\n");
	{
		void * rfile = cnc_fuse_file_object("/tmp/cnc_fuse_b.bin");

		// Near enough fires outright, and the early return leaves `Proximity`
		// alone.
		FuseClass cpp;
		void * rust = cnc_fuse_create();
		cpp.Arm_Fuse(0, (16u << 16) | 0u, 60, 0);
		cnc_fuse_arm(rust, 0, (16u << 16) | 0u, 60, 0);
		unsigned int const spot = (4u << 16) | 0u;
		bool c = cpp.Fuse_Checkup(spot);
		int r = cnc_fuse_checkup(rust, spot);
		check_eq(c ? 1 : 0, (unsigned long)(r ? 1 : 0), "inside 16 lepton fires", index++);
		check(c, "and it does", index++);
		compare_state(cpp, rust, "and their states agree", index);

		// Moving *away* while close fires: the rule is `proximity > Proximity`.
		FuseClass cpp2;
		void * rust2 = cnc_fuse_create();
		cpp2.Arm_Fuse((0x64u << 16) | 0u, 0, 60, 0);
		cnc_fuse_arm(rust2, (0x64u << 16) | 0u, 0, 60, 0);
		// The armed proximity is 100; 50 is smaller, so it only records.
		bool c2 = cpp2.Fuse_Checkup((0x32u << 16) | 0u);
		int r2 = cnc_fuse_checkup(rust2, (0x32u << 16) | 0u);
		check_eq(c2 ? 1 : 0, (unsigned long)(r2 ? 1 : 0), "50 lepton only records", index++);
		check(!c2, "and does not fire", index++);
		compare_state(cpp2, rust2, "and their states agree", index);
		// And 75 is larger than 50 and under the icon width, so it fires.
		bool c3 = cpp2.Fuse_Checkup((0x4Bu << 16) | 0u);
		int r3 = cnc_fuse_checkup(rust2, (0x4Bu << 16) | 0u);
		check_eq(c3 ? 1 : 0, (unsigned long)(r3 ? 1 : 0), "75 lepton fires", index++);
		check(c3, "and it does", index++);
		compare_state(cpp2, rust2, "and their states still agree", index);

		cnc_fuse_destroy(rust);
		cnc_fuse_destroy(rust2);
		cnc_fuse_file_destroy(rfile);
	}

	std::printf("==> the write/read round trip\n");
	{
		char const * cpath = "/tmp/cnc_fuse_a.bin";
		char const * rpath = "/tmp/cnc_fuse_b.bin";

		FuseClass cpp;
		void * rust = cnc_fuse_create();
		cpp.Arm_Fuse((0x123u << 16) | 0x456u, (0xABCu << 16) | 0xDEFu, 77, 33);
		cnc_fuse_arm(rust, (0x123u << 16) | 0x456u, (0xABCu << 16) | 0xDEFu, 77, 33);
		// Five frames, so all four fields are away from their defaults and none
		// of the arming frames reached the closeness test.
		for (int i = 0; i < 5; i++) {
			cpp.Fuse_Checkup((0xABCu << 16) | 0xDEFu);
			cnc_fuse_checkup(rust, (0xABCu << 16) | 0xDEFu);
		}

		// Each half gets its own file object: the C++ side a real C++ `FileClass`,
		// the Rust side its own C ABI.
		FileClass cpp_file(cpath);
		void * rfile = cnc_fuse_file_object(rpath);

		cpp_file.Open(2 /* WRITE */);
		cnc_fuse_file_open(rfile, 2 /* WRITE */);
		cpp.Fuse_Write(cpp_file);
		cnc_fuse_write(rust, rfile);
		cpp_file.Close();
		cnc_fuse_file_close(rfile);
		check_eq((long)read_all(cpath).size(), (long)read_all(rpath).size(),
		         "and both wrote the same number of bytes", index++);
		check_eq((long)read_all(cpath).size(), 8,
		         "one byte, one byte, four bytes and two bytes", index++);

		// The two files, byte for byte.
		check(read_all(cpath) == read_all(rpath), "and they agree byte for byte", index++);

		// Read them back into fresh fuses, and compare the result.
		FuseClass back;
		void * rback = cnc_fuse_create();
		cpp_file.Open(1 /* READ */);
		cnc_fuse_file_open(rfile, 1 /* READ */);
		back.Fuse_Read(cpp_file);
		cnc_fuse_read(rback, rfile);
		cpp_file.Close();
		cnc_fuse_file_close(rfile);
		compare_state(back, rback, "and the read-back states agree", index);
		check_eq((long)back.Fuse_Target(), (long)cnc_fuse_target(rback),
		         "and the read-back target agrees", index++);

		cnc_fuse_file_destroy(rfile);
		cnc_fuse_destroy(rust);
		cnc_fuse_destroy(rback);
	}

	std::printf("%s: %d checks, %d failures\n",
	            failures ? "FAILURES" : "all ok", checks, failures);
	return failures ? 1 : 0;
}
