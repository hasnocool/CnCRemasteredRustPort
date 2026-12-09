// Differential test: the keyframe builder from TIBERIANDAWN/KEYFRAME.CPP vs the
// cpp2rust translation.
//
// This is the Tiberian Dawn twin, and the twin's hazard is its **constants**:
// the Red Alert copy (REDALERT/2KEYFRAM.CPP) is the same functions with
// `8000000`/`4000000` buffer sizes and a hardcoded-true
// `Check_Use_Compressed_Shapes`. A carried-over constant compiles and runs and
// is the wrong unit, so every value here is checked against the shipped one, on
// both sides.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cstdint>
#include <new>

#include "keyframe.h"

// The extraction calls these external closure units; the harness supplies the
// same stand-ins on both sides. None is reached by the inputs this harness
// drives (header readers and the invalid-input guards).
void (*Memory_Error)(void) = 0;
long Frame = 0;
void Memory_Error_Handler(void) {}
void *Alloc(unsigned int size, int) { return std::calloc(1, size); }
void *Resize_Alloc(void *ptr, unsigned int size) { return std::realloc(ptr, size); }
void GlobalMemoryStatus(LPMEMORYSTATUS lpBuffer) {
	if (lpBuffer) std::memset(lpBuffer, 0, sizeof(*lpBuffer));
}
void CCDebugString(char *) {}
void Mem_Copy(void const *source, void *dest, unsigned long n) {
	std::memcpy(dest, source, n);
}
unsigned long LCW_Uncompress(void *, void *, unsigned long) { return 0; }
unsigned int Apply_XOR_Delta(char *, char *) { return 0; }

// C ABI of the Rust translation.
extern "C" {
unsigned long long cnc_keyframe_td_build_frame(void const *dataptr,
                                               unsigned short framenumber,
                                               void *buffptr);
int cnc_keyframe_td_frame_count(void const *dataptr);
int cnc_keyframe_td_frame_x(void const *dataptr);
int cnc_keyframe_td_frame_y(void const *dataptr);
int cnc_keyframe_td_frame_width(void const *dataptr);
int cnc_keyframe_td_frame_height(void const *dataptr);
int cnc_keyframe_td_frame_palette(void const *dataptr, void *palette);
int cnc_keyframe_td_last_frame_length(void);
unsigned cnc_keyframe_td_big_shape_buffer_length(void);
unsigned cnc_keyframe_td_theater_shape_buffer_length(void);
int cnc_keyframe_td_use_big_shape_buffer(void);
void cnc_keyframe_td_disable_uncompressed_shapes(void);
void cnc_keyframe_td_enable_uncompressed_shapes(void);
void cnc_keyframe_td_check_use_compressed_shapes(void);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, char const *what) {
	checks++;
	if (!ok) { std::printf("FAIL %s (case %d)\n", what, checks); failures++; }
}

void check_eq(long long c, long long r, char const *what) {
	checks++;
	if (c != r) {
		std::printf("FAIL %s (case %d): C++ %lld vs Rust %lld\n",
		            what, checks, c, r);
		failures++;
	}
}

KeyFrameHeaderType make_header(unsigned short frames, unsigned short x,
                               unsigned short y, unsigned short width,
                               unsigned short height,
                               unsigned short largest, short flags) {
	KeyFrameHeaderType h;
	h.frames = frames; h.x = x; h.y = y; h.width = width; h.height = height;
	h.largest_frame_size = largest; h.flags = flags;
	return h;
}

} // namespace

int main()
{
	// ------------------------------------------------------------------
	std::printf("==> the Tiberian Dawn buffer constants\n");
	{
		// The shipped values: KEYFRAME.CPP:56-57 `12000*1024` and `1000*1024`.
		// Red Alert's are `8000000` and `4000000`, and a translation that
		// carried them still compiles.
		check_eq(12000LL * 1024, (long long)BigShapeBufferLength,
		         "BigShapeBufferLength is 12000*1024 (C++)");
		check_eq(1000LL * 1024, (long long)TheaterShapeBufferLength,
		         "TheaterShapeBufferLength is 1000*1024 (C++)");
		check_eq(12000LL * 1024,
		         (long long)cnc_keyframe_td_big_shape_buffer_length(),
		         "BigShapeBufferLength is 12000*1024 (Rust)");
		check_eq(1000LL * 1024,
		         (long long)cnc_keyframe_td_theater_shape_buffer_length(),
		         "TheaterShapeBufferLength is 1000*1024 (Rust)");
	}

	// ------------------------------------------------------------------
	std::printf("==> the header readers, both sides\n");
	{
		long compared = 0;
		for (unsigned frames = 0; frames <= 20; frames += 7) {
			for (unsigned x = 0; x <= 0xFFFF; x = x * 3 + 0x11) {
				for (unsigned y = 0; y <= 0xFFFF; y = y * 5 + 0x37) {
					unsigned w = (x ^ y) & 0xFFFF;
					unsigned h = (x + y) & 0xFFFF;
					KeyFrameHeaderType hdr = make_header(
						(unsigned short)frames, (unsigned short)x,
						(unsigned short)y, (unsigned short)w,
						(unsigned short)h, 1234, 0);
					void const *p = &hdr;
					check_eq(Get_Build_Frame_Count(p),
					         cnc_keyframe_td_frame_count(p),
					         "Get_Build_Frame_Count");
					check_eq(Get_Build_Frame_X(p),
					         cnc_keyframe_td_frame_x(p), "Get_Build_Frame_X");
					check_eq(Get_Build_Frame_Y(p),
					         cnc_keyframe_td_frame_y(p), "Get_Build_Frame_Y");
					check_eq(Get_Build_Frame_Width(p),
					         cnc_keyframe_td_frame_width(p),
					         "Get_Build_Frame_Width");
					check_eq(Get_Build_Frame_Height(p),
					         cnc_keyframe_td_frame_height(p),
					         "Get_Build_Frame_Height");
					compared += 5;
				}
			}
		}
		std::printf("   %ld reader comparisons\n", compared);

		// The null-pointer answer is the shipped `return(0)`.
		check_eq(Get_Build_Frame_Count(0), cnc_keyframe_td_frame_count(0),
		         "null frame count (C++ vs Rust)");
		check_eq(0, Get_Build_Frame_Count(0), "null frame count is 0 (C++)");
		check_eq(0, cnc_keyframe_td_frame_x(0), "null x is 0 (Rust)");
		check_eq(0, cnc_keyframe_td_frame_y(0), "null y is 0 (Rust)");
		check_eq(0, cnc_keyframe_td_frame_width(0), "null width is 0 (Rust)");
		check_eq(0, cnc_keyframe_td_frame_height(0), "null height is 0 (Rust)");
	}

	// ------------------------------------------------------------------
	std::printf("==> the palette reader's flag bit\n");
	{
		unsigned char palette[768];
		KeyFrameHeaderType clear = make_header(1, 0, 0, 1, 1, 1, 0);
		check_eq(Get_Build_Frame_Palette(&clear, palette),
		         cnc_keyframe_td_frame_palette(&clear, palette),
		         "palette with a clear flag (C++ vs Rust)");
		check_eq(0, (long long)Get_Build_Frame_Palette(0, palette),
		         "palette of a null block (C++)");
		check_eq(0, (long long)cnc_keyframe_td_frame_palette(0, palette),
		         "palette of a null block (Rust)");
	}

	// ------------------------------------------------------------------
	std::printf("==> Build_Frame's invalid-input guards\n");
	{
		KeyFrameHeaderType hdr = make_header(1, 0, 0, 1, 1, 1, 0);
		unsigned char out[64];
		check_eq(Build_Frame(0, 0, out),
		         cnc_keyframe_td_build_frame(0, 0, out),
		         "Build_Frame with a null block (C++ vs Rust)");
		check_eq(0, (long long)Build_Frame(0, 0, out),
		         "Build_Frame with a null block is 0 (C++)");
		check_eq(0, (long long)cnc_keyframe_td_build_frame(0, 0, out),
		         "Build_Frame with a null block is 0 (Rust)");
		check_eq(Build_Frame(&hdr, 0, 0),
		         cnc_keyframe_td_build_frame(&hdr, 0, 0),
		         "Build_Frame with a null destination (C++ vs Rust)");
		// Frame number at or past the header's count is refused.
		check_eq(Build_Frame(&hdr, 1, out),
		         cnc_keyframe_td_build_frame(&hdr, 1, out),
		         "Build_Frame with an out-of-range frame (C++ vs Rust)");
		check_eq(0, (long long)Build_Frame(&hdr, 1, out),
		         "Build_Frame with an out-of-range frame is 0 (C++)");
		check_eq(0, (long long)cnc_keyframe_td_build_frame(&hdr, 7, out),
		         "Build_Frame with frame 7 of 1 is 0 (Rust)");
		// Length is cleared before the guards.
		check_eq(Get_Last_Frame_Length(),
		         cnc_keyframe_td_last_frame_length(),
		         "Get_Last_Frame_Length after invalid Build_Frame");
		check_eq(0, (long long)Get_Last_Frame_Length(),
		         "Length is 0 after an invalid Build_Frame (C++)");
	}

	// ------------------------------------------------------------------
	std::printf("==> Disable/Enable_Uncompressed_Shapes\n");
	{
		Check_Use_Compressed_Shapes();
		cnc_keyframe_td_check_use_compressed_shapes();
		check_eq(UseBigShapeBuffer,
		         cnc_keyframe_td_use_big_shape_buffer(),
		         "the cache decision (C++ vs Rust)");
		long original = UseBigShapeBuffer;

		Disable_Uncompressed_Shapes();
		cnc_keyframe_td_disable_uncompressed_shapes();
		check_eq(0, UseBigShapeBuffer, "disable turns the cache off (C++)");
		check_eq(0, cnc_keyframe_td_use_big_shape_buffer(),
		         "disable turns the cache off (Rust)");

		Enable_Uncompressed_Shapes();
		cnc_keyframe_td_enable_uncompressed_shapes();
		check_eq(original, (long)UseBigShapeBuffer,
		         "enable restores the original decision (C++)");
		check_eq(original, (long)cnc_keyframe_td_use_big_shape_buffer(),
		         "enable restores the original decision (Rust)");
	}

	if (failures != 0) {
		std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
		return 1;
	}
	std::printf("all ok: %d checks, 0 failures\n", checks);
	return 0;
}