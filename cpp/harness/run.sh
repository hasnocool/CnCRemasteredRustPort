#!/usr/bin/env bash
# Build every translated Rust crate, then link each one with its C++ reference
# and compare the two implementations.
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"

export PATH="$HOME/.cargo/bin:$PATH"
BIN_DIR="${HARNESS_BIN_DIR:-/tmp}"
export BIN_DIR
mkdir -p "$BIN_DIR"

# The summary tail needs the suite trailers after the last one prints, so the
# whole run is captured to a log and the counting pass runs once the tee
# finishes writing it. The tee's exit is the signal that the file holds every
# line -- which is the difference between the row's checks total and the 59,263
# a partial read would give.
summary_log="$(mktemp)"
trap 'rm -f "$summary_log"' EXIT
# The run's own stderr, saved before the tee takes over stdout. The tail
# writes to it, so its line is not fed back into the tee and counted again.
exec 9>&2
# Everything the suites above printed goes through the tee: into the file the
# tail counts, and back out to the terminal, in that order.
exec > >(tee "$summary_log")
summary_tee=$!

# ---- parallel compile / deferred run driver -------------------------------
job_max="${HARNESS_JOBS:-$(nproc)}"
bg_pids=()

bg_compile() {
  "$@" </dev/null &
  bg_pids+=("$!")
  if [ "${#bg_pids[@]}" -ge "$job_max" ]; then
    wait "${bg_pids[0]}"
    bg_pids=("${bg_pids[@]:1}")
  fi
}

defer_runs=()
defer_run() { defer_runs+=("$1"$'\t'"$2"); }

flush_runs() {
  local pid
  for pid in "${bg_pids[@]}"; do wait "$pid"; done
  bg_pids=()
  local entry marker bin
  for entry in "${defer_runs[@]}"; do
    marker="${entry%%$'\t'*}"
    bin="${entry#*$'\t'}"
    printf '%s\n' "$marker"
    "$bin"
  done
  defer_runs=()
}


echo "==> building Rust staticlibs"
(cd rust && cargo build --release --quiet)

echo "==> preparing HSV reference source"
tools/prepare_hsv_reference.sh
echo "==> preparing RGB reference source"
tools/prepare_rgb_reference.sh

echo "==> compiling HSV differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/hsv \
  cpp/harness/hsv_diff.cpp \
  /tmp/patched_hsv.cpp \
  cpp/extracted/hsv/rgb.cpp \
  rust/target/release/libcnc_hsv.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_hsv_diff

echo "==> compiling RGB differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/rgb \
  cpp/harness/rgb_diff.cpp \
  "${RGB_REFERENCE:-/tmp/patched_rgb.cpp}" \
  rust/target/release/libcnc_rgb.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_rgb_diff

echo "==> compiling Palette differential harness"
bg_compile clang++ -std=c++14 -O2 -w \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/palette \
  cpp/harness/palette_diff.cpp \
  cpp/extracted/palette/palettec.cpp cpp/extracted/palette/rgb.cpp \
  rust/target/release/libcnc_palette.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_palette_diff

echo "==> compiling LZO1X differential harness"
# The reference is the ORIGINAL goto-based source; the -D renames give its
# functions distinct symbols so both sides link into one binary.
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -I/tmp/opencode/cnc/ra -Icpp/harness \
  -Dlzo1x_1_compress=lzo1x_1_compress_orig \
  -Dlzo1x_decompress=lzo1x_decompress_orig \
  cpp/harness/lzo_diff.cpp \
  /tmp/opencode/cnc/ra/lzo1x_c.cpp /tmp/opencode/cnc/ra/lzo1x_d.cpp \
  rust/target/release/libcnc_lzo1xc.a rust/target/release/libcnc_lzo1xd.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lzo_diff

echo "==> preparing LZOPipe reference source"
# The original allocates the LZO dictionary with `new char [64*1024]`, the
# 32-bit size of 16384 pointers. On this 64-bit host the compressor writes
# 16384 * 8 bytes, so the reference gets the same pointer-size-aware constant
# the extraction uses.
python3 - <<'PY'
import pathlib
src = pathlib.Path("/tmp/opencode/cnc/ra/lzopipe.cpp").read_text()
src = src.replace('''#include	"lzopipe.h"
#include	"lzo.h"''', '''#include	"lzopipe.h"
#include	"lzo.h"
#include	"lzo1x.h"''', 1)
src = src.replace("new char [64*1024]",
                  "new char [LZO1X_MEM_COMPRESS]	/* 64-bit-host adaptation */")
pathlib.Path("/tmp/patched_lzopipe.cpp").write_text(src)
print("patched reference written")
PY

echo "==> compiling LZOPipe differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -I/tmp/opencode/cnc/ra -Icpp/harness \
  -Dlzo1x_1_compress=lzo1x_1_compress_orig \
  -Dlzo1x_decompress=lzo1x_decompress_orig \
  cpp/harness/lzopipe_diff.cpp \
  /tmp/patched_lzopipe.cpp /tmp/opencode/cnc/ra/lzo1x_c.cpp \
  /tmp/opencode/cnc/ra/lzo1x_d.cpp /tmp/opencode/cnc/ra/straw.cpp \
  /tmp/opencode/cnc/ra/pipe.cpp \
  rust/target/release/libcnc_lzopipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lzopipe_diff

echo "==> compiling SHAPipe differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/shapipe \
  cpp/harness/shapipe_diff.cpp \
  cpp/extracted/shapipe/shapipe.cpp cpp/extracted/shapipe/sha.cpp \
  cpp/extracted/shapipe/pipe.cpp cpp/extracted/shapipe/xpipe.cpp \
  cpp/extracted/shapipe/buff.cpp \
  rust/target/release/libcnc_shapipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_shapipe_diff

defer_run "==> running SHAPipe" $BIN_DIR/cnc_shapipe_diff

echo "==> preparing LZOStraw reference source"
python3 - <<'PY'
import pathlib
src = pathlib.Path("/tmp/opencode/cnc/ra/lzostraw.cpp").read_text()
src = src.replace('#include\t"lzostraw.h"\n#include\t"lzo.h"', '#include\t"lzostraw.h"\n#include\t"lzo.h"\n#include\t"lzo1x.h"', 1)
src = src.replace("new char [64*1024]", "new char [LZO1X_MEM_COMPRESS]")
pathlib.Path("/tmp/patched_lzostraw.cpp").write_text(src)
print("patched reference written")
PY

echo "==> compiling LZOStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -I/tmp/opencode/cnc/ra \
  -Dlzo1x_1_compress=lzo1x_1_compress_orig \
  -Dlzo1x_decompress=lzo1x_decompress_orig \
  cpp/harness/lzostraw_diff.cpp \
  /tmp/patched_lzostraw.cpp /tmp/opencode/cnc/ra/lzo1x_c.cpp \
  /tmp/opencode/cnc/ra/lzo1x_d.cpp /tmp/opencode/cnc/ra/straw.cpp \
  rust/target/release/libcnc_lzostraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lzostraw_diff

defer_run "==> running LZOStraw" $BIN_DIR/cnc_lzostraw_diff

echo "==> compiling Straw/Pipe differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/straw -Icpp/extracted/pipe \
  cpp/harness/straw_pipe_diff.cpp \
  cpp/extracted/straw/straw.cpp cpp/extracted/pipe/pipe.cpp \
  rust/target/release/libcnc_straw.a rust/target/release/libcnc_pipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_sp_diff

echo "==> compiling data-table differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  cpp/harness/data_tables_diff.cpp \
  cpp/extracted/dtable/dtable.cpp cpp/extracted/itable/itable.cpp \
  rust/target/release/libcnc_dtable.a rust/target/release/libcnc_itable.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_dt_diff

echo "==> compiling CRCStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/crcstraw \
  cpp/harness/crcstraw_diff.cpp \
  cpp/extracted/crcstraw/crcstraw.cpp cpp/extracted/crcstraw/crc.cpp \
  cpp/extracted/crcstraw/straw.cpp \
  rust/target/release/libcnc_crcstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_crcstraw_diff

echo "==> compiling CRCPipe differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/crcpipe \
  cpp/harness/crcpipe_diff.cpp \
  cpp/extracted/crcpipe/crcpipe.cpp cpp/extracted/crcpipe/crc.cpp \
  cpp/extracted/crcpipe/pipe.cpp \
  rust/target/release/libcnc_crcpipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_crcpipe_diff

echo "==> compiling Base64Straw differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/b64straw \
  cpp/harness/b64straw_diff.cpp \
  cpp/extracted/b64straw/b64straw.cpp cpp/extracted/b64straw/base64.cpp \
  cpp/extracted/b64straw/straw.cpp \
  rust/target/release/libcnc_b64straw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_b64straw_diff

echo "==> compiling Base64Pipe differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/b64pipe \
  cpp/harness/b64pipe_diff.cpp \
  cpp/extracted/b64pipe/b64pipe.cpp cpp/extracted/b64pipe/base64.cpp \
  cpp/extracted/b64pipe/pipe.cpp \
  rust/target/release/libcnc_b64pipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_b64pipe_diff

echo "==> compiling BlowStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/blwstraw \
  cpp/harness/blwstraw_diff.cpp \
  cpp/extracted/blwstraw/blwstraw.cpp cpp/extracted/blwstraw/blowfish.cpp \
  cpp/extracted/blwstraw/straw.cpp \
  rust/target/release/libcnc_blwstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_blwstraw_diff

echo "==> compiling BlowPipe differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/blowpipe \
  cpp/harness/blowpipe_diff.cpp \
  cpp/extracted/blowpipe/blowpipe.cpp cpp/extracted/blowpipe/blowfish.cpp \
  cpp/extracted/blowpipe/pipe.cpp \
  rust/target/release/libcnc_blowpipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_blowpipe_diff

echo "==> compiling LCWStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/lcwstraw \
  cpp/harness/lcwstraw_diff.cpp \
  cpp/extracted/lcwstraw/lcwstraw.cpp cpp/extracted/lcwstraw/lcw.cpp \
  cpp/extracted/lcwstraw/straw.cpp \
  rust/target/release/libcnc_lcwstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lcwstraw_diff

echo "==> compiling LCWPipe differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/lcwpipe \
  cpp/harness/lcwpipe_diff.cpp \
  cpp/extracted/lcwpipe/lcwpipe.cpp cpp/extracted/lcwpipe/lcw.cpp \
  cpp/extracted/lcwpipe/pipe.cpp \
  rust/target/release/libcnc_lcwpipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lcwpipe_diff

echo "==> compiling MP differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/mp \
  cpp/harness/mp_diff.cpp \
  cpp/extracted/mp/mp.cpp cpp/extracted/mp/straw.cpp \
  rust/target/release/libcnc_mp.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_mp_diff

echo "==> compiling SHA differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED \
  -Icpp/extracted/sha \
  cpp/harness/sha_diff.cpp \
  cpp/extracted/sha/sha.cpp \
  rust/target/release/libcnc_sha.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_sha_diff

echo "==> compiling rect differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
  -Icpp/extracted/rect \
  cpp/harness/rect_diff.cpp \
  cpp/extracted/rect/rect.cpp \
  rust/target/release/libcnc_rect.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_rect_diff

echo "==> compiling blowfish differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
  -Icpp/extracted/blowfish \
  cpp/harness/blowfish_diff.cpp \
  cpp/extracted/blowfish/blowfish.cpp \
  rust/target/release/libcnc_blowfish.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_blowfish_diff

echo "==> compiling lcwuncmp differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
   \
  cpp/harness/lcwuncmp_diff.cpp \
  cpp/extracted/lcwuncmp/lcwuncmp.cpp \
  rust/target/release/libcnc_lcwuncmp.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lcwuncmp_diff

echo "==> compiling Base64 differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  cpp/harness/base64_diff.cpp \
  CnC_Remastered_Collection/REDALERT/BASE64.CPP \
  -Icpp/extracted/base64 \
  rust/target/release/libcnc_base64.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_base64_diff

echo "==> compiling CRC differential harness"
bg_compile clang++ -std=c++14 -O2 -fwrapv -Wall -Wextra \
  -DTRUE_FALSE_DEFINED \
  cpp/harness/crc_diff.cpp \
  cpp/extracted/crc/crc.cpp \
  -Icpp/extracted/crc \
  rust/target/release/libcnc_crc.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_crc_diff

echo "==> compiling LCW differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  cpp/harness/lcw_diff.cpp \
  cpp/extracted/lcw/lcw.cpp \
  rust/target/release/libcnc_lcw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lcw_diff

echo "==> compiling Random differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED \
  cpp/harness/random_diff.cpp \
  cpp/extracted/random/random.cpp \
  -Icpp/extracted/random \
  rust/target/release/libcnc_random.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_random_diff

echo "==> compiling Fixed-point differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED \
  cpp/harness/fixed_diff.cpp \
  cpp/extracted/fixed/fixed.cpp \
  -Icpp/extracted/fixed \
  rust/target/release/libcnc_fixed.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_fixed_diff

defer_run "==> running HSV" $BIN_DIR/cnc_hsv_diff

defer_run "==> running RGB" $BIN_DIR/cnc_rgb_diff

defer_run "==> running Palette" $BIN_DIR/cnc_palette_diff

defer_run "==> running LZO1X" $BIN_DIR/cnc_lzo_diff

defer_run "==> running LZOPipe" $BIN_DIR/cnc_lzopipe_diff

echo "==> compiling LZOStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -I/tmp/opencode/cnc/ra \
  -Dlzo1x_1_compress=lzo1x_1_compress_orig \
  -Dlzo1x_decompress=lzo1x_decompress_orig \
  cpp/harness/lzostraw_diff.cpp \
  /tmp/patched_lzostraw.cpp /tmp/opencode/cnc/ra/lzo1x_c.cpp \
  /tmp/opencode/cnc/ra/lzo1x_d.cpp /tmp/opencode/cnc/ra/straw.cpp \
  rust/target/release/libcnc_lzostraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lzostraw_diff

defer_run "==> running LZOStraw" $BIN_DIR/cnc_lzostraw_diff

echo "==> preparing LZW reference sources"
# The LZW closures use the trimmed xstraw/xpipe (BufferStraw/BufferPipe
# only -- the File variants need FileClass, which was the original E0038
# blocker); the checked-in trims are in cpp/extracted/lzwpipe, so this
# merely stages them under the /tmp name the harness compiles.
cp cpp/extracted/lzwpipe/xstraw.cpp /tmp/patched_xstraw.cpp
cp cpp/extracted/lzwpipe/xpipe.cpp /tmp/patched_xpipe.cpp

echo "==> compiling LZWPipe differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -I/tmp/opencode/cnc/ra -Icpp/extracted/lzwpipe -Icpp/win32shim \
  cpp/harness/lzwpipe_diff.cpp \
  /tmp/opencode/cnc/ra/lzwpipe.cpp /tmp/opencode/cnc/ra/lzw.cpp \
  /tmp/opencode/cnc/ra/buff.cpp \
  /tmp/patched_xstraw.cpp /tmp/patched_xpipe.cpp \
  /tmp/opencode/cnc/ra/straw.cpp /tmp/opencode/cnc/ra/pipe.cpp \
  rust/target/release/libcnc_lzwpipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lzwpipe_diff

defer_run "==> running LZWPipe" $BIN_DIR/cnc_lzwpipe_diff

echo "==> compiling LZWStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -I/tmp/opencode/cnc/ra -Icpp/extracted/lzwstraw -Icpp/win32shim \
  cpp/harness/lzwstraw_diff.cpp \
  /tmp/opencode/cnc/ra/lzwstraw.cpp /tmp/opencode/cnc/ra/lzw.cpp \
  /tmp/opencode/cnc/ra/buff.cpp \
  /tmp/patched_xstraw.cpp /tmp/patched_xpipe.cpp \
  /tmp/opencode/cnc/ra/straw.cpp /tmp/opencode/cnc/ra/pipe.cpp \
  rust/target/release/libcnc_lzwstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_lzwstraw_diff

defer_run "==> running LZWStraw" $BIN_DIR/cnc_lzwstraw_diff

echo "==> compiling SHAStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/shastraw \
  cpp/harness/shastraw_diff.cpp \
  cpp/extracted/shastraw/shastraw.cpp cpp/extracted/shastraw/sha.cpp \
  cpp/extracted/shastraw/straw.cpp cpp/extracted/shastraw/xstraw.cpp \
  cpp/extracted/shastraw/buff.cpp \
  rust/target/release/libcnc_shastraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_shastraw_diff

defer_run "==> running SHAStraw" $BIN_DIR/cnc_shastraw_diff

echo "==> compiling RandomStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -Icpp/extracted/rndstraw \
  cpp/harness/rndstraw_diff.cpp \
  cpp/extracted/rndstraw/rndstraw.cpp cpp/extracted/rndstraw/random.cpp \
  cpp/extracted/rndstraw/sha.cpp cpp/extracted/rndstraw/straw.cpp \
  rust/target/release/libcnc_rndstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_rndstraw_diff

defer_run "==> running RandomStraw" $BIN_DIR/cnc_rndstraw_diff

defer_run "==> running Straw/Pipe" $BIN_DIR/cnc_sp_diff

defer_run "==> running data tables" $BIN_DIR/cnc_dt_diff

defer_run "==> running CRCStraw" $BIN_DIR/cnc_crcstraw_diff

defer_run "==> running CRCPipe" $BIN_DIR/cnc_crcpipe_diff

defer_run "==> running Base64Straw diff" $BIN_DIR/cnc_b64straw_diff

defer_run "==> running Base64Pipe diff" $BIN_DIR/cnc_b64pipe_diff

defer_run "==> running BlowStraw diff" $BIN_DIR/cnc_blwstraw_diff

defer_run "==> running BlowPipe diff" $BIN_DIR/cnc_blowpipe_diff

defer_run "==> running LCWStraw diff" $BIN_DIR/cnc_lcwstraw_diff

defer_run "==> running LCWPipe diff" $BIN_DIR/cnc_lcwpipe_diff

defer_run "==> running MP" $BIN_DIR/cnc_mp_diff

defer_run "==> running SHA" $BIN_DIR/cnc_sha_diff

defer_run "==> running Rect" $BIN_DIR/cnc_rect_diff

defer_run "==> running Blowfish" $BIN_DIR/cnc_blowfish_diff

defer_run "==> running LCW (uncmp)" $BIN_DIR/cnc_lcwuncmp_diff

defer_run "==> running Base64" $BIN_DIR/cnc_base64_diff

defer_run "==> running CRC" $BIN_DIR/cnc_crc_diff

defer_run "==> running LCW" $BIN_DIR/cnc_lcw_diff

defer_run "==> running Random" $BIN_DIR/cnc_random_diff

defer_run "==> running Fixed-point" $BIN_DIR/cnc_fixed_diff

echo "==> compiling PKStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/pk \
  cpp/harness/pkstraw_diff.cpp \
  cpp/extracted/pk/pkstraw.cpp cpp/extracted/pk/pk.cpp cpp/extracted/pk/mp.cpp \
  cpp/extracted/pk/int.cpp \
  cpp/extracted/pk/blowfish.cpp cpp/extracted/pk/blwstraw.cpp \
  cpp/extracted/pk/rndstraw.cpp cpp/extracted/pk/random.cpp \
  cpp/extracted/pk/sha.cpp cpp/extracted/pk/straw.cpp \
  rust/target/release/libcnc_pkstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_pkstraw_diff

defer_run "==> running PKStraw" $BIN_DIR/cnc_pkstraw_diff

echo "==> compiling PKPipe differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/pk \
  cpp/harness/pkpipe_diff.cpp \
  cpp/extracted/pk/pkpipe.cpp cpp/extracted/pk/pk.cpp cpp/extracted/pk/mp.cpp \
  cpp/extracted/pk/int.cpp \
  cpp/extracted/pk/blowfish.cpp cpp/extracted/pk/blowpipe.cpp \
  cpp/extracted/pk/rndstraw.cpp cpp/extracted/pk/random.cpp \
  cpp/extracted/pk/sha.cpp cpp/extracted/pk/pipe.cpp \
  cpp/extracted/pk/straw.cpp cpp/extracted/pk/buff.cpp cpp/extracted/pk/xpipe.cpp \
  rust/target/release/libcnc_pkpipe.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_pkpipe_diff

defer_run "==> running PKPipe" $BIN_DIR/cnc_pkpipe_diff

echo "==> compiling CacheStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/cstraw -Icpp/harness \
  cpp/harness/cstraw_diff.cpp \
  cpp/extracted/cstraw/cstraw.cpp cpp/extracted/cstraw/straw.cpp \
  cpp/extracted/cstraw/buff.cpp cpp/extracted/cstraw/xstraw.cpp \
  rust/target/release/libcnc_cstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_cstraw_diff

defer_run "==> running CacheStraw" $BIN_DIR/cnc_cstraw_diff

echo "==> compiling FieldClass differential harness"
# `strtrim` is the MISCASM.CPP helper the reader trims with, and `Int::Error` is
# the static `int.h` declares and nothing defines; both are supplied inline in
# the harness so the reference links against the same closure the translation
# was made from.
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/field \
  -isystem cpp/win32shim \
  cpp/harness/field_diff.cpp \
  cpp/extracted/field/field.cpp \
  rust/target/release/libcnc_field.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_field_diff

defer_run "==> running FieldClass" $BIN_DIR/cnc_field_diff

echo "==> compiling INIClass differential harness"
# `strtrim` is the MISCASM.CPP helper the reader trims with, and `Int::Error` is
# the static `int.h` declares and nothing defines; both are supplied inline in
# the harness so the reference links against the same closure the translation
# was made from.
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/ini -Icpp/harness \
  cpp/harness/ini_diff.cpp \
  cpp/extracted/ini/ini.cpp cpp/extracted/ini/readline.cpp \
  cpp/extracted/ini/straw.cpp cpp/extracted/ini/pipe.cpp \
  cpp/extracted/ini/xstraw.cpp cpp/extracted/ini/xpipe.cpp \
  cpp/extracted/ini/b64straw.cpp cpp/extracted/ini/b64pipe.cpp \
  cpp/extracted/ini/base64.cpp cpp/extracted/ini/pk.cpp \
  cpp/extracted/ini/fixed.cpp cpp/extracted/ini/crc.cpp \
  cpp/extracted/ini/buff.cpp cpp/extracted/ini/mp.cpp cpp/extracted/ini/int.cpp \
  rust/target/release/libcnc_ini.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_ini_diff

defer_run "==> running INIClass" $BIN_DIR/cnc_ini_diff

echo "==> compiling Buffer differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/buff \
  cpp/harness/buff_diff.cpp \
  cpp/extracted/buff/buff.cpp \
  rust/target/release/libcnc_buff.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_buff_diff

defer_run "==> running Buffer" $BIN_DIR/cnc_buff_diff

echo "==> compiling the shape-buffer differential harness"
# `shape.cpp` has no header of its own -- the globals and the setter are
# `extern "C"` in the .cpp -- so the harness declares them itself.
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/shape \
  cpp/harness/shape_diff.cpp \
  cpp/extracted/shape/shape.cpp \
  rust/target/release/libcnc_shape.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_shape_diff

defer_run "==> running the shape buffer" $BIN_DIR/cnc_shape_diff

echo "==> compiling the MixFileClass differential harness"
# `mixfile.cpp` reads through `FileStub`/`FileStubStraw` (the POSIX stand-in for
# the shipped file object's four-level FileClass chain) rather than the file
# layer, and the flags and the index are private in the shipped class -- which
# the harness lifts for this unit alone, since the Rust side exposes them.
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
  -Icpp/extracted/mixfile -Icpp/win32shim -Icpp/harness \
  cpp/harness/mixfile_diff.cpp \
  cpp/extracted/mixfile/mixfile.cpp cpp/extracted/mixfile/buff.cpp \
  cpp/extracted/mixfile/crc.cpp cpp/extracted/mixfile/random.cpp \
  cpp/extracted/mixfile/rndstraw.cpp cpp/extracted/mixfile/blowfish.cpp \
  cpp/extracted/mixfile/blwstraw.cpp cpp/extracted/mixfile/pk.cpp \
  cpp/extracted/mixfile/pkstraw.cpp cpp/extracted/mixfile/mp.cpp \
  cpp/extracted/mixfile/int.cpp cpp/extracted/mixfile/sha.cpp \
  cpp/extracted/mixfile/shastraw.cpp cpp/extracted/mixfile/straw.cpp \
  rust/target/release/libcnc_mixfile.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_mixfile_diff

defer_run "==> running MixFileClass" $BIN_DIR/cnc_mixfile_diff

echo "==> compiling the PacketClass differential harness"
# `packet.cpp` walks the field list through its `friend` access to `FieldClass`,
# and the count, the id and the head are private in the shipped class -- which
# the harness lifts for this unit alone, since the Rust side exposes them.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/packet -Icpp/win32shim -Icpp/harness \
  cpp/harness/packet_diff.cpp \
  cpp/extracted/packet/packet.cpp cpp/extracted/packet/field.cpp \
  rust/target/release/libcnc_packet.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_packet_diff

defer_run "==> running PacketClass" $BIN_DIR/cnc_packet_diff

echo "==> compiling the RAMFileClass differential harness"
# `ramfile.cpp`'s `FileClass` base is a pure ABC, and with it in place cpp2rust
# drops all twelve method bodies; `tools/prepare_ramfile.py` de-virtualises the
# class, and both halves compile that same header. The class's own logic is
# untouched, and the object's self-allocated buffer is freed with the length the
# constructor allocated it with.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/ramfile -Icpp/win32shim \
  cpp/harness/ramfile_diff.cpp \
  cpp/extracted/ramfile/ramfile.cpp \
  rust/target/release/libcnc_ramfile.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_ramfile_diff

defer_run "==> running RAMFileClass" $BIN_DIR/cnc_ramfile_diff

echo "==> compiling the BufferIOFileClass differential harness"
# `bfiofile.cpp`'s own logic is complete but written against the base's raw
# primitives, which live in RAWFILE.CPP over the DOS file API. `bfiostub.h`
# spells that base over stdio, non-virtual, so all of it lands in the closure
# and the module's seven qualified `RawFileClass::` calls keep their spelling.
# Both halves compile that same extraction, so what is compared is the module's
# own logic: the cache, the commit, the buffering. `Cache` with a caller-supplied
# pointer is not driven, because the shipped function marks that buffer as
# allocated and `Free` would release memory the harness owns.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/bfiofile -Icpp/win32shim \
  cpp/harness/bfiofile_diff.cpp \
  cpp/extracted/bfiofile/bfiofile.cpp \
  rust/target/release/libcnc_bfiofile.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_bfiofile_diff

defer_run "==> running BufferIOFileClass" $BIN_DIR/cnc_bfiofile_diff

echo "==> compiling the BufferStraw/FileStraw and BufferPipe/FilePipe differential harness"
# `xstraw.cpp`/`xpipe.cpp`'s `Buffer` halves were already inside every
# straw/pipe closure; the `File` halves were dropped, because `wwfile.h`'s
# `FileClass` is a pure abstract base with no bodies -- the original E0038
# blocker. `xstub.h` spells it over stdio non-virtual, so cpp2rust emits it and
# the module's `File->Read(...)`/`File->Open(...)` calls resolve. Both halves
# compile that same extraction, so what is compared is the four classes' own
# logic. A zero-length buffer is not driven: the shipped `Get` reads `slen`
# bytes out of it, which aborts in both languages.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/xstraw -Icpp/win32shim \
  cpp/harness/xstraw_diff.cpp \
  cpp/extracted/xstraw/xstraw.cpp \
  cpp/extracted/xstraw/xpipe.cpp \
  cpp/extracted/xstraw/straw.cpp \
  cpp/extracted/xstraw/pipe.cpp \
  cpp/extracted/xstraw/buff.cpp \
  rust/target/release/libcnc_xstraw.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_xstraw_diff

defer_run "==> running BufferStraw/FileStraw and BufferPipe/FilePipe" $BIN_DIR/cnc_xstraw_diff

echo "==> compiling the BMP8 differential harness"
# `bmp8.cpp`'s reading and palette transform are the module; everything after
# `GetDC` is the Windows GDI, which `bmp8stub.h` spells over stdio and a
# recorder: `ReadFile` records each request and the bytes, `CreatePalette`
# records the 256 entries, `CreateDIBitmap` records the info header. Both halves
# compile the same extraction, so what is compared is `BMP8::Init`'s own logic.
# The Win32 structs are packed, because `BITMAPFILEHEADER` is 14 bytes wide and
# an unpacked spelling puts `bfOffBits` at offset 12 rather than 10. And the
# shipped `~BMP8` spells `hBitmap` where the class declares `hBMP`, so the file
# as shipped does not compile; the pre-pass corrects it and both halves compile
# the corrected file.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED \
  -Icpp/extracted/bmp8 -Icpp/win32shim \
  cpp/harness/bmp8_diff.cpp \
  cpp/extracted/bmp8/bmp8.cpp \
  cpp/extracted/bmp8/bmp8stub.cpp \
  rust/target/release/libcnc_bmp8.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_bmp8_diff

defer_run "==> running BMP8" $BIN_DIR/cnc_bmp8_diff

echo "==> compiling the FlasherClass differential harness"
# `flasher.cpp` includes `function.h`, the umbrella that pulls in the whole object
# model -- but the unit needs three symbols from it: `HOUSE_COUNT` (20, the count
# of `Defines.H`'s `HousesType` enumerators) and the `NoInitClass` tag, plus the
# module's own header. `flasherstub.h` supplies those two, and both halves compile
# the same extraction. `MonoClass`/`Debug_Dump` are behind `#ifdef CHEAT_KEYS`,
# which nothing defines, so they never reach the translation unit -- which is
# verified against the preprocessed output, not assumed.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/flasher -Icpp/win32shim \
  cpp/harness/flasher_diff.cpp \
  cpp/extracted/flasher/flasher.cpp \
  rust/target/release/libcnc_flasher.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_flasher_diff

defer_run "==> running FlasherClass" $BIN_DIR/cnc_flasher_diff

echo "==> compiling the FacingClass differential harness"
# `facing.cpp` includes `function.h`, but measured the umbrella was supplying far
# less than the survey recorded: after the preprocessor the unit is 40 live lines
# whose only external names are `DirType`, `Facing32`, `min`, `ABS` and
# `NoInitClass`. Four of those are spelled from headers that *are* in the tree
# (`FACE.H`, `CONST.CPP`'s live table, `JSHELL.H`'s `min`, `FTIMER.H`); `ABS` is
# defined nowhere in the tree and reaches this unit only through the missing
# vendor `<wwlib32.h>`, so it is spelled as the macro its one use site has to mean
# -- and that deviation is disclosed in facingstub.h, in prepare_facing.py, in the
# case study and in the disposition table. Both halves compile the same spelling,
# so what is compared is FacingClass's own logic against a shared helper.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/facing -Icpp/win32shim \
  cpp/harness/facing_diff.cpp \
  cpp/extracted/facing/facing.cpp \
  cpp/extracted/facing/facingstub.cpp \
  rust/target/release/libcnc_facing.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_facing_diff

defer_run "==> running FacingClass" $BIN_DIR/cnc_facing_diff

echo "==> compiling the FuseClass differential harness"
# `fuse.cpp` includes `function.h`, but measured the umbrella was supplying nine
# names rather than the object model: `COORDINATE` (pinned to 32 bits, because
# Win32's `unsigned long` is 32 and this host's is 64, and the union offsets are
# Win32's), the coordinate unions, `Distance` from `COORD.CPP`'s live body,
# `max`/`min`, `ICON_LEPTON_W`, `Coord_X`/`Coord_Y`, and `NoInitClass`. The rest
# of `COORD.CPP` -- `Move_Point`, `calcx`, `calcy` -- is MSVC inline assembly
# that no compiler on this host parses (`error: expected '}'` at the first
# instruction), so only the one live function is brought along. `FileClass` is the
# E0038 blocker, spelled non-virtual and inline over stdio as `xstub.h` spells it.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/fuse -Icpp/win32shim \
  cpp/harness/fuse_diff.cpp \
  cpp/extracted/fuse/fuse.cpp \
  cpp/extracted/fuse/fusestub.cpp \
  rust/target/release/libcnc_fuse.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_fuse_diff

defer_run "==> running FuseClass" $BIN_DIR/cnc_fuse_diff

echo "==> compiling the Choose_Side differential harness"
# `intro.cpp` includes `function.h`, but measured the umbrella was supplying two
# symbols rather than the object model: `HousesType` (DEFINES.H's enum, verbatim,
# with HOUSE_GOOD == 8 measured by walking it -- HOUSE_NONE is -1 and the eight
# enumerators before it are 0..7) and `Whom` (EXTERNS.H's `extern`, in introstub.cpp
# so both halves share one definition). The module has no other observable than
# the global it assigns, so the harness compares the constants *before* comparing
# any behaviour -- that constant is the behaviour.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/intro -Icpp/win32shim \
  cpp/harness/intro_diff.cpp \
  cpp/extracted/intro/intro.cpp \
  cpp/extracted/intro/introstub.cpp \
  rust/target/release/libcnc_intro.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_intro_diff

defer_run "==> running Choose_Side" $BIN_DIR/cnc_intro_diff

echo "==> compiling the Tiberian Dawn Choose_Side differential harness"
# `intro.cpp` includes `function.h`, but measured the umbrella was supplying four
# names rather than the object model: `HousesType` and `ScenarioPlayerType` (both
# `DEFINES.H`'s, verbatim) and `Whom`/`ScenPlayer` (`EXTERNS.H`'s). **This is not
# the Red Alert unit**: TD assigns *two* globals and its `HOUSE_GOOD` is 0, not
# the Red Alert 8 -- `HOUSE_NONE` is -1 and `HOUSE_GOOD` immediately follows it.
# Both constants are checked on both sides before any behaviour is compared,
# because a value carrying over from the Red Alert crate would assign a
# multi-player house and nothing else would notice.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/intro_td -Icpp/win32shim \
  cpp/harness/intro_td_diff.cpp \
  cpp/extracted/intro_td/intro.cpp \
  cpp/extracted/intro_td/introstub.cpp \
  rust/target/release/libcnc_intro_td.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_intro_td_diff

defer_run "==> running Choose_Side (Tiberian Dawn)" $BIN_DIR/cnc_intro_td_diff

echo "==> compiling the IPX95 differential harness"
# `ipx95.cpp` includes `function.h`, but measured the umbrella was supplying two
# *spellings* rather than the object model: `BOOL` and `__stdcall`. And it is a
# complete unit, not a slice --- the shipped source defines exactly the five
# `IPX_*` wrappers plus the ten `extern "C"` stubs that stand in for the Win95 IPX
# API, and all fifteen survive. The file's own comment says what it is: "Stub in
# old IPX here ST - 12/20/2018" -- the path the game takes when the IPX protocol
# is unavailable, compiled in. Both halves compile the same extraction, so what is
# compared is the module's answers, and because the module answers every question
# with a constant the comparison is constant-for-constant.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/ipx95 -Icpp/win32shim \
  cpp/harness/ipx95_diff.cpp \
  cpp/extracted/ipx95/ipx95.cpp \
  rust/target/release/libcnc_ipx95.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_ipx95_diff

defer_run "==> running IPX95" $BIN_DIR/cnc_ipx95_diff

echo "==> compiling the Desired_Facing differential harness"
# `face.cpp` includes `function.h`, but measured the umbrella contributes nothing
# this unit uses: the 67 live lines reach only what FACE.H itself declares. So the
# pre-pass drops the umbrella and adds the header the shipped file already had --
# no stub, because there is nothing to stub. The harness sweeps a 2401-pair grid
# through both functions, which is how it caught an ABI defect: an `extern "C" fn
# -> u8` leaves the upper bits of the return register unguaranteed, and the
# harness reads `int`, so a facing the shipped function truncates to 0 was
# reaching it as 256.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/face -Icpp/win32shim \
  cpp/harness/face_diff.cpp \
  cpp/extracted/face/face.cpp \
  rust/target/release/libcnc_face.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_face_diff

defer_run "==> running Desired_Facing" $BIN_DIR/cnc_face_diff

echo "==> compiling the DoorClass differential harness"
# `DOOR.CPP` is a door's state machine -- closed, opening, open, closing -- driven by
# a `StageClass` whose clock is the game's frame counter. It was blocked by two
# things, both solved: `FTIMER.H` carries a genuine C++ defect (a derived template
# reaching a dependent base's `Started`/`Timer` unqualified -- 18 errors, all of the
# same shape, repaired by qualifying exactly the 16 lines the compiler names), and
# `JSHELL.H` reaches `<conio.h>` -- the DOS console header -- for `getch`/`kbhit`
# the module never uses, so `doorstub.h` supplies `FrameTimerClass` and `Frame`
# instead.
#
# The harness sweeps every rate/stage pair through both open and close, and pins the
# shipped quirks it finds: `Stages` is `stages - 1` (one fewer frame than asked for),
# a door asked for one stage lands open and shows frame **-1**, and `Close_Door()`
# re-arms the countdown timer so the descent starts one frame in.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/door -Icpp/win32shim \
  cpp/harness/door_diff.cpp \
  cpp/extracted/door/door.cpp \
  cpp/extracted/door/doorstub.cpp \
  rust/target/release/libcnc_door.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_door_diff

defer_run "==> running DoorClass" $BIN_DIR/cnc_door_diff

echo "==> compiling the coordinate-system differential harness"
# `COORD.CPP` was recorded as blocked by MSVC inline assembly, and the wall was
# misdiagnosed: `calcx`/`calcy` are the shipped instruction sequence, every step a
# 16-bit integer operation with a 16-bit truncation, so they are a pure integer
# expression. The harness runs the real instructions through GNU inline assembly and
# compares them against the re-spelling -- 67,708,864 pairs, 0 mismatches -- and the
# detail that made it look un-portable is pinned: `cwd` writes DX only, AX is
# unchanged, and EAX's upper half is the zero `movzx` put there, so the answer is
# the **zero extended** 16 bits.
#
# It then sweeps the coordinate grid (the packed widths), the cell grid, the lepton
# distance, every facing through both point movers, both spillage lists and the
# scatter -- which is where the two layout bugs the harness caught showed up: a
# coordinate spelled 8 bytes wide instead of 4, and the cell's two 7-bit bitfields
# spelled 8 bits apart.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/coord -Icpp/win32shim \
  cpp/harness/coord_diff.cpp \
  cpp/extracted/coord/coord.cpp \
  rust/target/release/libcnc_coord.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_coord_diff

defer_run "==> running the coordinate system" $BIN_DIR/cnc_coord_diff

echo "==> compiling the FlyClass differential harness"
# `FLY.CPP` is the vector physics a flying object does every frame: accumulate
# leptons, extract a whole pixel's worth, move the coordinate. It was recorded as
# blocked by MSVC inline assembly, and the recorded reason was right about the wall
# and wrong about its cause -- `calcx`/`calcy` are a pure integer expression, so
# the call routes onto `cnc_coord`, which already migrates them.
#
# The harness sweeps `div` over every numerator, the throttle over every setting
# and ceiling, the accumulator over forty frames at every ceiling, the edge over
# three speed/ceiling/Y combinations, and every facing -- and it pins the two
# shipped quirks: the accumulator's carry wrapping back past the pixel on frame 5,
# and the throttle rounding a half *up*, so speed 128 gives the whole ceiling while
# speed 127 gives nothing at all.
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra \
  -DTRUE_FALSE_DEFINED -Icpp/extracted/fly -Icpp/win32shim \
  cpp/harness/fly_diff.cpp \
  cpp/extracted/fly/fly.cpp \
  cpp/extracted/coord/coord.cpp \
  rust/target/release/libcnc_fly.a \
  rust/target/release/libcnc_coord.a \
  -lpthread -ldl -lm \
  -o $BIN_DIR/cnc_fly_diff

defer_run "==> running FlyClass" $BIN_DIR/cnc_fly_diff

echo "==> compiling FacingClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/facing_td -Icpp/win32shim cpp/harness/facing_td_diff.cpp cpp/extracted/facing_td/facing.cpp cpp/extracted/facing_td/facingstub.cpp rust/target/release/libcnc_facing_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_facing_td_diff
defer_run "==> running FacingClass (Tiberian Dawn)" $BIN_DIR/cnc_facing_td_diff
echo "==> compiling the coordinate-system (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/coord_td -Icpp/win32shim cpp/harness/coord_td_diff.cpp cpp/extracted/coord_td/coord.cpp rust/target/release/libcnc_coord_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_coord_td_diff
defer_run "==> running the coordinate system (Tiberian Dawn)" $BIN_DIR/cnc_coord_td_diff
echo "==> compiling DoorClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -Icpp/extracted/door_td -isystem cpp/win32shim cpp/harness/door_td_diff.cpp cpp/extracted/door_td/door.cpp rust/target/release/libcnc_door_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_door_td_diff
defer_run "==> running DoorClass (Tiberian Dawn)" $BIN_DIR/cnc_door_td_diff
echo "==> compiling the FlasherClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/flasher_td -Icpp/win32shim cpp/harness/flasher_td_diff.cpp cpp/extracted/flasher_td/flasher.cpp rust/target/release/libcnc_flasher_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_flasher_td_diff
defer_run "==> running FlasherClass (Tiberian Dawn)" $BIN_DIR/cnc_flasher_td_diff
echo "==> compiling FlyClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/fly_td -Icpp/win32shim cpp/harness/fly_td_diff.cpp cpp/extracted/fly_td/fly.cpp cpp/extracted/fly_td/flystub.cpp rust/target/release/libcnc_fly_td.a rust/target/release/libcnc_coord.a -lpthread -ldl -lm -o $BIN_DIR/cnc_fly_td_diff
defer_run "==> running FlyClass (Tiberian Dawn)" $BIN_DIR/cnc_fly_td_diff
echo "==> compiling FuseClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/fuse_td -Icpp/win32shim cpp/harness/fuse_td_diff.cpp cpp/extracted/fuse_td/fuse.cpp cpp/extracted/fuse_td/fusestub.cpp rust/target/release/libcnc_fuse_td.a rust/target/release/libcnc_coord.a -lpthread -ldl -lm -o $BIN_DIR/cnc_fuse_td_diff
defer_run "==> running FuseClass (Tiberian Dawn)" $BIN_DIR/cnc_fuse_td_diff
echo "==> compiling MixFileClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -I cpp/extracted/mixfile_td -I cpp/harness -isystem cpp/win32shim cpp/harness/mixfile_td_diff.cpp cpp/extracted/mixfile_td/mixfile.cpp cpp/extracted/mixfile_td/link.cpp cpp/extracted/mixfile_td/mixfilestub.cpp rust/target/release/libcnc_mixfile_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mixfile_td_diff
defer_run "==> running MixFileClass (Tiberian Dawn)" $BIN_DIR/cnc_mixfile_td_diff
echo "==> compiling IPX95 (RA copy) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipx95_ra -Icpp/win32shim cpp/harness/ipx95_ra_diff.cpp cpp/extracted/ipx95_ra/ipx95.cpp rust/target/release/libcnc_ipx95_ra.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipx95_ra_diff
defer_run "==> running IPX95 (RA copy)" $BIN_DIR/cnc_ipx95_ra_diff

# The COM initialiser's two ABI entry points are gated behind this feature so
# the crate's own tests link without the stub's OLE symbols; the harness needs
# them in the archive, so it gets its own feature-enabled build.
(cd rust && cargo build --release --quiet -p cnc_cominit --features differential-harness)
echo "==> compiling ComInit differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/cominit -Icpp/win32shim cpp/harness/cominit_diff.cpp cpp/extracted/cominit/cominit.cpp cpp/extracted/cominit/cominitstub.cpp rust/target/release/libcnc_cominit.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cominit_diff
defer_run "==> running ComInit" $BIN_DIR/cnc_cominit_diff

echo "==> compiling WOL_GSUP differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/wol_gsup -Icpp/win32shim cpp/harness/wol_gsup_diff.cpp cpp/extracted/wol_gsup/wol_gsup.cpp rust/target/release/libcnc_wol_gsup.a -lpthread -ldl -lm -o $BIN_DIR/cnc_wol_gsup_diff
defer_run "==> running WOL_GSUP" $BIN_DIR/cnc_wol_gsup_diff

echo "==> compiling ADPCM (SOS ADPCM decoder) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/adpcm -Icpp/win32shim cpp/harness/adpcm_diff.cpp cpp/extracted/adpcm/adpcm.cpp rust/target/release/libcnc_adpcm.a -lpthread -ldl -lm -o $BIN_DIR/cnc_adpcm_diff
defer_run "==> running ADPCM (SOS ADPCM decoder)" $BIN_DIR/cnc_adpcm_diff

echo "==> compiling RandomClass differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/rand -Icpp/win32shim cpp/harness/rand_diff.cpp cpp/extracted/rand/rand.cpp rust/target/release/libcnc_rand.a -lpthread -ldl -lm -o $BIN_DIR/cnc_rand_diff
defer_run "==> running RandomClass" $BIN_DIR/cnc_rand_diff

echo "==> compiling RandomClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/rand_td -Icpp/win32shim cpp/harness/rand_td_diff.cpp cpp/extracted/rand_td/rand.cpp rust/target/release/libcnc_rand_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_rand_td_diff
defer_run "==> running RandomClass (Tiberian Dawn)" $BIN_DIR/cnc_rand_td_diff

echo "==> compiling the 2KEYFRAM differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/2keyfram -Icpp/win32shim cpp/harness/2keyfram_diff.cpp cpp/extracted/2keyfram/2keyfram.cpp cpp/extracted/2keyfram/2keyframstub.cpp rust/target/release/libcnc_2keyfram.a -lpthread -ldl -lm -o $BIN_DIR/cnc_2keyfram_diff
defer_run "==> running 2KEYFRAM" $BIN_DIR/cnc_2keyfram_diff

echo "==> compiling KeyFrame (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/keyframe_td -Icpp/win32shim cpp/harness/keyframe_td_diff.cpp cpp/extracted/keyframe_td/keyframe.cpp rust/target/release/libcnc_keyframe_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_keyframe_td_diff
defer_run "==> running KeyFrame (Tiberian Dawn)" $BIN_DIR/cnc_keyframe_td_diff

echo "==> compiling Profile (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/profile_td -Icpp/win32shim cpp/harness/profile_td_diff.cpp cpp/extracted/profile_td/profile.cpp rust/target/release/libcnc_profile_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_profile_td_diff
defer_run "==> running Profile (Tiberian Dawn)" $BIN_DIR/cnc_profile_td_diff

echo "==> compiling CONST (game constant tables) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/const -Icpp/win32shim cpp/harness/const_diff.cpp cpp/extracted/const/const.cpp rust/target/release/libcnc_const.a -lpthread -ldl -lm -o $BIN_DIR/cnc_const_diff
defer_run "==> running CONST (game constant tables)" $BIN_DIR/cnc_const_diff

echo "==> compiling GetCPU differential harness"
bg_compile bash -c 'clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/getcpu -Icpp/win32shim -DDetect_MMX_Availability=Ref_Detect_MMX_Availability -DCPUType=Ref_CPUType -DVendorID=Ref_VendorID -c cpp/extracted/getcpu/getcpu.cpp -o /tmp/getcpu_ref.o && clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/getcpu -Icpp/win32shim cpp/harness/getcpu_diff.cpp /tmp/getcpu_ref.o rust/target/release/libcnc_getcpu.a -lpthread -ldl -lm -o $BIN_DIR/cnc_getcpu_diff'
defer_run "==> running GetCPU" $BIN_DIR/cnc_getcpu_diff

echo "==> compiling Westwood Online string table differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DENGLISH -Icpp/extracted/wolstrng -Icpp/win32shim cpp/harness/wolstrng_diff.cpp cpp/extracted/wolstrng/wolstrng.cpp rust/target/release/libcnc_wolstrng.a -lpthread -ldl -lm -o $BIN_DIR/cnc_wolstrng_diff
defer_run "==> running Westwood Online string table" $BIN_DIR/cnc_wolstrng_diff
echo "==> compiling WWKeyboardClass (KEY.CPP) differential harness"
bg_compile clang++ -std=c++14 -O2 -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/key -isystem cpp/win32shim cpp/harness/key_diff.cpp cpp/extracted/key/key.cpp rust/target/release/libcnc_key.a -lpthread -ldl -lm -o $BIN_DIR/cnc_key_diff
defer_run "==> running WWKeyboardClass (KEY.CPP)" $BIN_DIR/cnc_key_diff

echo "==> compiling LZWStraw differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/lzwotraw cpp/harness/lzwotraw_diff.cpp cpp/extracted/lzwotraw/lzwotraw.cpp cpp/extracted/lzwotraw/lzo1x_c.cpp cpp/extracted/lzwotraw/lzo1x_d.cpp cpp/extracted/lzwotraw/straw.cpp rust/target/release/libcnc_lzwotraw.a -lpthread -ldl -lm -o $BIN_DIR/cnc_lzwotraw_diff
defer_run "==> running LZWStraw" $BIN_DIR/cnc_lzwotraw_diff

echo "==> compiling READLINE differential harness"
bg_compile clang++ -std=c++14 -O2 -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/readline -isystem cpp/win32shim cpp/harness/readline_diff.cpp cpp/extracted/readline/readline.cpp cpp/extracted/readline/xstraw.cpp cpp/extracted/readline/straw.cpp rust/target/release/libcnc_readline.a -lpthread -ldl -lm -o $BIN_DIR/cnc_readline_diff
defer_run "==> running READLINE" $BIN_DIR/cnc_readline_diff
echo "==> compiling TextLabel (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -Wno-varargs -DTRUE_FALSE_DEFINED -Icpp/extracted/txtlabel_td cpp/harness/txtlabel_td_diff.cpp cpp/extracted/txtlabel_td/txtlabel.cpp rust/target/release/libcnc_txtlabel_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_txtlabel_td_diff
defer_run "==> running TextLabel (Tiberian Dawn)" $BIN_DIR/cnc_txtlabel_td_diff
echo "==> compiling the CheckBox (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/checkbox_td -Icpp/win32shim cpp/harness/checkbox_td_diff.cpp cpp/extracted/checkbox_td/checkbox.cpp cpp/extracted/checkbox_td/checkboxstub.cpp rust/target/release/libcnc_checkbox_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_checkbox_td_diff
defer_run "==> running CheckBox (Tiberian Dawn)" $BIN_DIR/cnc_checkbox_td_diff
echo "==> compiling UDPADDR differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/udpaddr -Icpp/win32shim cpp/harness/udpaddr_diff.cpp cpp/extracted/udpaddr/udpaddr.cpp rust/target/release/libcnc_udpaddr.a -lpthread -ldl -lm -o $BIN_DIR/cnc_udpaddr_diff
defer_run "==> running UDPADDR" $BIN_DIR/cnc_udpaddr_diff
echo "==> compiling the ENDING differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/ending -Icpp/win32shim cpp/harness/ending_diff.cpp cpp/extracted/ending/ending.cpp rust/target/release/libcnc_ending.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ending_diff
defer_run "==> running ENDING" $BIN_DIR/cnc_ending_diff
echo "==> compiling Connect differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWWLIB32_H -Icpp/extracted/connect cpp/harness/connect_diff.cpp cpp/extracted/connect/connect.cpp cpp/extracted/connect/connectstub.cpp rust/target/release/libcnc_connect.a -lpthread -ldl -lm -o $BIN_DIR/cnc_connect_diff
defer_run "==> running ConnectionClass" $BIN_DIR/cnc_connect_diff
echo "==> compiling the ShapeButton (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/shapebtn_td -Icpp/win32shim cpp/harness/shapebtn_td_diff.cpp cpp/extracted/shapebtn_td/shapebtn.cpp cpp/extracted/shapebtn_td/shapebtnstub.cpp rust/target/release/libcnc_shapebtn_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_shapebtn_td_diff
defer_run "==> running ShapeButton (Tiberian Dawn)" $BIN_DIR/cnc_shapebtn_td_diff
  echo "==> compiling the Toggle (Red Alert) differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/toggle -Icpp/win32shim cpp/harness/toggle_diff.cpp cpp/extracted/toggle/toggle.cpp cpp/extracted/toggle/togglestub.cpp rust/target/release/libcnc_toggle.a -lpthread -ldl -lm -o $BIN_DIR/cnc_toggle_diff
  defer_run "==> running Toggle (Red Alert)" $BIN_DIR/cnc_toggle_diff
echo "==> compiling the Toggle (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/toggle_td -Icpp/win32shim cpp/harness/toggle_td_diff.cpp cpp/extracted/toggle_td/toggle.cpp cpp/extracted/toggle_td/togglestub.cpp rust/target/release/libcnc_toggle_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_toggle_td_diff
defer_run "==> running Toggle (Tiberian Dawn)" $BIN_DIR/cnc_toggle_td_diff
echo "==> compiling ShapeButton (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/shapebtn cpp/harness/shapebtn_diff.cpp cpp/extracted/shapebtn/shapebtn.cpp cpp/extracted/shapebtn/shapebtnstub.cpp rust/target/release/libcnc_shapebtn.a -lpthread -ldl -lm -o $BIN_DIR/cnc_shapebtn_diff
defer_run "==> running ShapeButton (Red Alert)" $BIN_DIR/cnc_shapebtn_diff
  echo "==> compiling the CheckList (Tiberian Dawn) differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/cheklist_td -Icpp/win32shim cpp/harness/cheklist_td_diff.cpp cpp/extracted/cheklist_td/cheklist.cpp cpp/extracted/cheklist_td/chekliststub.cpp rust/target/release/libcnc_cheklist_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cheklist_td_diff
  defer_run "==> running CheckList (Tiberian Dawn)" $BIN_DIR/cnc_cheklist_td_diff
  echo "==> compiling the Description dialog differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/descdlg -Icpp/win32shim cpp/harness/descdlg_diff.cpp cpp/extracted/descdlg/descdlg.cpp cpp/extracted/descdlg/descdlgstub.cpp rust/target/release/libcnc_descdlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_descdlg_diff
  defer_run "==> running Description dialog" $BIN_DIR/cnc_descdlg_diff
echo "==> compiling TextLabel (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/txtlabel cpp/harness/txtlabel_diff.cpp cpp/extracted/txtlabel/txtlabel.cpp rust/target/release/libcnc_txtlabel.a -lpthread -ldl -lm -o $BIN_DIR/cnc_txtlabel_diff
defer_run "==> running TextLabel (Red Alert)" $BIN_DIR/cnc_txtlabel_diff
  echo "==> compiling the Rules (Tiberian Dawn) differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/rules_td -Icpp/win32shim cpp/harness/rules_td_diff.cpp cpp/extracted/rules_td/rules.cpp rust/target/release/libcnc_rules_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_rules_td_diff
  defer_run "==> running Rules (Tiberian Dawn)" $BIN_DIR/cnc_rules_td_diff
  echo "==> compiling the Control (Tiberian Dawn) differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/control_td -Icpp/win32shim cpp/harness/control_td_diff.cpp cpp/extracted/control_td/control.cpp cpp/extracted/control_td/controlstub.cpp rust/target/release/libcnc_control_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_control_td_diff
  defer_run "==> running Control (Tiberian Dawn)" $BIN_DIR/cnc_control_td_diff
echo "==> compiling Carry (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DCARRY_HARNESS -Icpp/extracted/carry cpp/harness/carry_diff.cpp cpp/extracted/carry/carry.cpp cpp/extracted/carry/carrystub.cpp rust/target/release/libcnc_carry.a -lpthread -ldl -lm -o $BIN_DIR/cnc_carry_diff
defer_run "==> running Carry (Red Alert)" $BIN_DIR/cnc_carry_diff
  echo "==> compiling the Control (Red Alert) differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/control -Icpp/win32shim cpp/harness/control_diff.cpp cpp/extracted/control/control.cpp cpp/extracted/control/controlstub.cpp rust/target/release/libcnc_control.a -lpthread -ldl -lm -o $BIN_DIR/cnc_control_diff
  defer_run "==> running Control (Red Alert)" $BIN_DIR/cnc_control_diff
  echo "==> compiling the Credits (Tiberian Dawn) differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/credits_td -Icpp/win32shim cpp/harness/credits_td_diff.cpp cpp/extracted/credits_td/credits.cpp cpp/extracted/credits_td/creditsstub.cpp rust/target/release/libcnc_credits_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_credits_td_diff
  defer_run "==> running Credits (Tiberian Dawn)" $BIN_DIR/cnc_credits_td_diff
echo "==> compiling the Confirmation dialog differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/confdlg cpp/harness/confdlg_diff.cpp cpp/extracted/confdlg/confdlg.cpp rust/target/release/libcnc_confdlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_confdlg_diff
defer_run "==> running Confirmation dialog" $BIN_DIR/cnc_confdlg_diff
echo "==> compiling Bar (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/bar cpp/harness/bar_diff.cpp cpp/extracted/bar/bar.cpp rust/target/release/libcnc_bar.a -lpthread -ldl -lm -o $BIN_DIR/cnc_bar_diff
defer_run "==> running Bar (Red Alert)" $BIN_DIR/cnc_bar_diff
  echo "==> compiling the CheckBox (Red Alert) differential harness"
  bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/checkbox -Icpp/win32shim cpp/harness/checkbox_diff.cpp cpp/extracted/checkbox/checkbox.cpp cpp/extracted/checkbox/checkboxstub.cpp rust/target/release/libcnc_checkbox.a -lpthread -ldl -lm -o $BIN_DIR/cnc_checkbox_diff
  defer_run "==> running CheckBox (Red Alert)" $BIN_DIR/cnc_checkbox_diff
  echo "==> compiling the Tiberian Dawn description dialog differential harness"
  bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/descdlg_td cpp/harness/descdlg_td_diff.cpp cpp/extracted/descdlg_td/descdlg.cpp cpp/extracted/descdlg_td/descdlgstub.cpp rust/target/release/libcnc_descdlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_descdlg_td_diff
  defer_run "==> running the Tiberian Dawn description dialog" $BIN_DIR/cnc_descdlg_td_diff

echo "==> compiling CCPtr differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/ccptr cpp/harness/ccptr_diff.cpp cpp/extracted/ccptr/ccptr.cpp cpp/extracted/ccptr/ccptrstub.cpp rust/target/release/libcnc_ccptr.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccptr_diff
defer_run "==> running CCPtr" $BIN_DIR/cnc_ccptr_diff

echo "==> compiling Turret differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/turret -Icpp/win32shim cpp/harness/turret_diff.cpp cpp/extracted/turret/turret.cpp cpp/extracted/turret/turretstub.cpp rust/target/release/libcnc_turret.a -lpthread -ldl -lm -o $BIN_DIR/cnc_turret_diff
defer_run "==> running Turret" $BIN_DIR/cnc_turret_diff

echo "==> compiling Tracker differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/tracker cpp/harness/tracker_diff.cpp cpp/extracted/tracker/tracker.cpp cpp/extracted/tracker/trackerstub.cpp rust/target/release/libcnc_tracker.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tracker_diff
defer_run "==> running Tracker" $BIN_DIR/cnc_tracker_diff

echo "==> compiling Abstract (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/abstract_td -Icpp/win32shim cpp/harness/abstract_td_diff.cpp cpp/extracted/abstract_td/abstract.cpp cpp/extracted/abstract_td/abstractstub.cpp rust/target/release/libcnc_abstract_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_abstract_td_diff
defer_run "==> running Abstract (Tiberian Dawn)" $BIN_DIR/cnc_abstract_td_diff

echo "==> compiling Layer (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/layer -Icpp/win32shim cpp/harness/layer_diff.cpp cpp/extracted/layer/layer.cpp cpp/extracted/layer/layerstub.cpp rust/target/release/libcnc_layer.a -lpthread -ldl -lm -o $BIN_DIR/cnc_layer_diff
defer_run "==> running Layer (Red Alert)" $BIN_DIR/cnc_layer_diff

echo "==> compiling Layer (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/layer_td -Icpp/win32shim cpp/harness/layer_td_diff.cpp cpp/extracted/layer_td/layer.cpp cpp/extracted/layer_td/layerstub.cpp rust/target/release/libcnc_layer_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_layer_td_diff
defer_run "==> running Layer (Tiberian Dawn)" $BIN_DIR/cnc_layer_td_diff

echo "==> compiling Cargo (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/cargo cpp/harness/cargo_diff.cpp cpp/extracted/cargo/cargo.cpp rust/target/release/libcnc_cargo.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cargo_diff
defer_run "==> running Cargo (Red Alert)" $BIN_DIR/cnc_cargo_diff

echo "==> compiling Cargo (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/cargo_td cpp/harness/cargo_td_diff.cpp cpp/extracted/cargo_td/cargo.cpp rust/target/release/libcnc_cargo_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cargo_td_diff
defer_run "==> running Cargo (Tiberian Dawn)" $BIN_DIR/cnc_cargo_td_diff

echo "==> compiling TarCom (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/tarcom_td -Icpp/win32shim cpp/harness/tarcom_td_diff.cpp cpp/extracted/tarcom_td/tarcom.cpp cpp/extracted/tarcom_td/tarcomstub.cpp rust/target/release/libcnc_tarcom_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tarcom_td_diff
defer_run "==> running TarCom (Tiberian Dawn)" $BIN_DIR/cnc_tarcom_td_diff

echo "==> compiling Crate differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/crate -Icpp/win32shim cpp/harness/crate_diff.cpp cpp/extracted/crate/crate.cpp cpp/extracted/crate/cratestub.cpp rust/target/release/libcnc_crate.a -lpthread -ldl -lm -o $BIN_DIR/cnc_crate_diff
defer_run "==> running Crate" $BIN_DIR/cnc_crate_diff

echo "==> compiling Warhead differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/warhead -Icpp/win32shim cpp/harness/warhead_diff.cpp cpp/extracted/warhead/warhead.cpp rust/target/release/libcnc_warhead.a -lpthread -ldl -lm -o $BIN_DIR/cnc_warhead_diff
defer_run "==> running Warhead" $BIN_DIR/cnc_warhead_diff

echo "==> compiling Abstract (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/abstract -Icpp/win32shim cpp/harness/abstract_diff.cpp cpp/extracted/abstract/abstract.cpp cpp/extracted/abstract/abstractstub.cpp rust/target/release/libcnc_abstract.a -lpthread -ldl -lm -o $BIN_DIR/cnc_abstract_diff
defer_run "==> running Abstract (Red Alert)" $BIN_DIR/cnc_abstract_diff

echo "==> compiling Drop differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -Icpp/extracted/drop -Icpp/win32shim cpp/harness/drop_diff.cpp cpp/extracted/drop/drop.cpp cpp/extracted/drop/dropstub.cpp rust/target/release/libcnc_drop.a -lpthread -ldl -lm -o $BIN_DIR/cnc_drop_diff
defer_run "==> running Drop" $BIN_DIR/cnc_drop_diff

echo "==> compiling Template differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DNDEBUG -Icpp/extracted/template -Icpp/win32shim cpp/harness/template_diff.cpp cpp/extracted/template/template.cpp cpp/extracted/template/templatestub.cpp rust/target/release/libcnc_template.a -lpthread -ldl -lm -o $BIN_DIR/cnc_template_diff
defer_run "==> running Template" $BIN_DIR/cnc_template_diff

echo "==> compiling UnitTracker (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/utracker_td -Icpp/win32shim cpp/harness/utracker_td_diff.cpp cpp/extracted/utracker_td/utracker.cpp rust/target/release/libcnc_utracker_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_utracker_td_diff
defer_run "==> running UnitTracker (Tiberian Dawn)" $BIN_DIR/cnc_utracker_td_diff

echo "==> compiling Radio (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/radio_td -Icpp/win32shim cpp/harness/radio_td_diff.cpp cpp/extracted/radio_td/radio.cpp cpp/extracted/radio_td/radiostub.cpp rust/target/release/libcnc_radio_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_radio_td_diff
defer_run "==> running Radio (Tiberian Dawn)" $BIN_DIR/cnc_radio_td_diff

echo "==> compiling Tab (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/tab_td -Icpp/win32shim cpp/harness/tab_td_diff.cpp cpp/extracted/tab_td/tab.cpp cpp/extracted/tab_td/tabstub.cpp rust/target/release/libcnc_tab_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tab_td_diff
defer_run "==> running Tab (Tiberian Dawn)" $BIN_DIR/cnc_tab_td_diff

echo "==> compiling Scroll differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -fno-access-control -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/scroll -Icpp/win32shim cpp/harness/scroll_diff.cpp cpp/extracted/scroll/scroll.cpp cpp/extracted/scroll/scrollstub.cpp rust/target/release/libcnc_scroll.a -lpthread -ldl -lm -o $BIN_DIR/cnc_scroll_diff
defer_run "==> running Scroll" $BIN_DIR/cnc_scroll_diff

echo "==> compiling Static button differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/statbtn cpp/harness/statbtn_diff.cpp cpp/extracted/statbtn/statbtn.cpp cpp/extracted/statbtn/statbtnstub.cpp rust/target/release/libcnc_statbtn.a -lpthread -ldl -lm -o $BIN_DIR/cnc_statbtn_diff
defer_run "==> running Static button" $BIN_DIR/cnc_statbtn_diff

echo "==> compiling Special dialog (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/special_td -Icpp/win32shim cpp/harness/special_td_diff.cpp cpp/extracted/special_td/special.cpp cpp/extracted/special_td/specialstub.cpp rust/target/release/libcnc_special_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_special_td_diff
defer_run "==> running Special dialog (Tiberian Dawn)" $BIN_DIR/cnc_special_td_diff

echo "==> compiling Color list differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/colrlist -Icpp/win32shim cpp/harness/colrlist_diff.cpp cpp/extracted/colrlist/colrlist.cpp cpp/extracted/colrlist/colrliststub.cpp rust/target/release/libcnc_colrlist.a -lpthread -ldl -lm -o $BIN_DIR/cnc_colrlist_diff
defer_run "==> running Color list" $BIN_DIR/cnc_colrlist_diff

echo "==> compiling Color list (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -fno-lifetime-dse -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/colrlist_td -Icpp/win32shim cpp/harness/colrlist_td_diff.cpp cpp/extracted/colrlist_td/colrlist.cpp cpp/extracted/colrlist_td/colrliststub.cpp rust/target/release/libcnc_colrlist_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_colrlist_td_diff
defer_run "==> running Color list (Tiberian Dawn)" $BIN_DIR/cnc_colrlist_td_diff

echo "==> compiling Null connection differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/nullconn -Icpp/win32shim cpp/harness/nullconn_diff.cpp cpp/extracted/nullconn/nullconn.cpp rust/target/release/libcnc_nullconn.a -lpthread -ldl -lm -o $BIN_DIR/cnc_nullconn_diff
defer_run "==> running Null connection" $BIN_DIR/cnc_nullconn_diff

echo "==> compiling Radio (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/radio -Icpp/win32shim cpp/harness/radio_diff.cpp cpp/extracted/radio/radio.cpp cpp/extracted/radio/radiostub.cpp rust/target/release/libcnc_radio.a -lpthread -ldl -lm -o $BIN_DIR/cnc_radio_diff
defer_run "==> running Radio (Red Alert)" $BIN_DIR/cnc_radio_diff

echo "==> compiling Building data differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DNDEBUG -Icpp/extracted/bbdata -Icpp/win32shim cpp/harness/bbdata_diff.cpp cpp/extracted/bbdata/bbdata.cpp rust/target/release/libcnc_bbdata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_bbdata_diff
defer_run "==> running Building data" $BIN_DIR/cnc_bbdata_diff

echo "==> compiling Dial8 (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -Wno-unused-parameter -Icpp/extracted/dial8_td cpp/harness/dial8_td_diff.cpp cpp/extracted/dial8_td/dial8.cpp cpp/extracted/dial8_td/dial8stub.cpp rust/target/release/libcnc_dial8_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dial8_td_diff
defer_run "==> running Dial8 (Tiberian Dawn)" $BIN_DIR/cnc_dial8_td_diff

echo "==> compiling Dial8 (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/dial8 -Icpp/win32shim cpp/harness/dial8_diff.cpp cpp/extracted/dial8/dial8.cpp cpp/extracted/dial8/dial8stub.cpp rust/target/release/libcnc_dial8.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dial8_diff
defer_run "==> running Dial8 (Red Alert)" $BIN_DIR/cnc_dial8_diff

echo "==> compiling Tab (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/tab -Icpp/win32shim cpp/harness/tab_diff.cpp cpp/extracted/tab/tab.cpp cpp/extracted/tab/tabstub.cpp rust/target/release/libcnc_tab.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tab_diff
defer_run "==> running Tab (Red Alert)" $BIN_DIR/cnc_tab_diff

echo "==> compiling House data (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/hdata_td cpp/harness/hdata_td_diff.cpp cpp/extracted/hdata_td/hdata.cpp cpp/extracted/hdata_td/hdatastub.cpp rust/target/release/libcnc_hdata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_hdata_td_diff
defer_run "==> running House data (Tiberian Dawn)" $BIN_DIR/cnc_hdata_td_diff

echo "==> compiling Weapon differential harness"
bg_compile clang++ -std=c++14 -O2 -fno-lifetime-dse -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/weapon -Icpp/win32shim cpp/harness/weapon_diff.cpp cpp/extracted/weapon/weapon.cpp rust/target/release/libcnc_weapon.a -lpthread -ldl -lm -o $BIN_DIR/cnc_weapon_diff
defer_run "==> running Weapon" $BIN_DIR/cnc_weapon_diff

echo "==> compiling Logic (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/logic_td -Icpp/win32shim cpp/harness/logic_td_diff.cpp cpp/extracted/logic_td/logic.cpp cpp/extracted/logic_td/logicstub.cpp rust/target/release/libcnc_logic_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_logic_td_diff
defer_run "==> running Logic (Tiberian Dawn)" $BIN_DIR/cnc_logic_td_diff

echo "==> compiling Text button (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -Wno-delete-non-abstract-non-virtual-dtor -DTRUE_FALSE_DEFINED -Icpp/extracted/textbtn -Icpp/win32shim cpp/harness/textbtn_diff.cpp cpp/extracted/textbtn/textbtn.cpp cpp/extracted/textbtn/textbtnstub.cpp rust/target/release/libcnc_textbtn.a -lpthread -ldl -lm -o $BIN_DIR/cnc_textbtn_diff
defer_run "==> running Text button (Red Alert)" $BIN_DIR/cnc_textbtn_diff

echo "==> compiling Mouse (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/mouse_td -Icpp/win32shim cpp/harness/mouse_td_diff.cpp cpp/extracted/mouse_td/mouse.cpp cpp/extracted/mouse_td/mousestub.cpp rust/target/release/libcnc_mouse_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mouse_td_diff
defer_run "==> running Mouse (Tiberian Dawn)" $BIN_DIR/cnc_mouse_td_diff

echo "==> compiling Smudge differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/smudge -Icpp/win32shim cpp/harness/smudge_diff.cpp cpp/extracted/smudge/smudge.cpp cpp/extracted/smudge/smudgestub.cpp rust/target/release/libcnc_smudge.a -lpthread -ldl -lm -o $BIN_DIR/cnc_smudge_diff
defer_run "==> running Smudge" $BIN_DIR/cnc_smudge_diff

echo "==> compiling Text button (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/textbtn_td cpp/harness/textbtn_td_diff.cpp cpp/extracted/textbtn_td/textbtn.cpp cpp/extracted/textbtn_td/textbtnstub.cpp rust/target/release/libcnc_textbtn_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_textbtn_td_diff
defer_run "==> running Text button (Tiberian Dawn)" $BIN_DIR/cnc_textbtn_td_diff

echo "==> compiling Overlay differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DNDEBUG -Icpp/extracted/overlay cpp/harness/overlay_diff.cpp cpp/extracted/overlay/overlay.cpp cpp/extracted/overlay/overlaystub.cpp rust/target/release/libcnc_overlay.a -lpthread -ldl -lm -o $BIN_DIR/cnc_overlay_diff
defer_run "==> running Overlay" $BIN_DIR/cnc_overlay_diff

echo "==> compiling Super (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/super_td cpp/harness/super_td_diff.cpp cpp/extracted/super_td/super.cpp cpp/extracted/super_td/superstub.cpp rust/target/release/libcnc_super_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_super_td_diff
defer_run "==> running Super (Tiberian Dawn)" $BIN_DIR/cnc_super_td_diff

echo "==> compiling Super (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/super cpp/harness/super_diff.cpp cpp/extracted/super/super.cpp cpp/extracted/super/superstub.cpp rust/target/release/libcnc_super.a -lpthread -ldl -lm -o $BIN_DIR/cnc_super_diff
defer_run "==> running Super (Red Alert)" $BIN_DIR/cnc_super_diff

echo "==> compiling Mouse (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/mouse -isystem cpp/win32shim cpp/harness/mouse_diff.cpp cpp/extracted/mouse/mouse.cpp cpp/extracted/mouse/mousestub.cpp rust/target/release/libcnc_mouse.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mouse_diff
defer_run "==> running Mouse (Red Alert)" $BIN_DIR/cnc_mouse_diff

echo "==> compiling Link differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/link cpp/harness/link_diff.cpp cpp/extracted/link/link.cpp rust/target/release/libcnc_link.a -lpthread -ldl -lm -o $BIN_DIR/cnc_link_diff
defer_run "==> running Link" $BIN_DIR/cnc_link_diff

echo "==> compiling Combat (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/combat -Icpp/win32shim cpp/harness/combat_diff.cpp cpp/extracted/combat/combat.cpp cpp/extracted/combat/combatstub.cpp rust/target/release/libcnc_combat.a -lpthread -ldl -lm -o $BIN_DIR/cnc_combat_diff
defer_run "==> running Combat (Red Alert)" $BIN_DIR/cnc_combat_diff

echo "==> compiling Combat (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/combat_td -Icpp/win32shim cpp/harness/combat_td_diff.cpp cpp/extracted/combat_td/combat.cpp cpp/extracted/combat_td/combatstub.cpp rust/target/release/libcnc_combat_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_combat_td_diff
defer_run "==> running Combat (Tiberian Dawn)" $BIN_DIR/cnc_combat_td_diff

echo "==> compiling the Expansion dialogs (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/expand_td -Icpp/win32shim cpp/harness/expand_td_diff.cpp cpp/extracted/expand_td/expand.cpp cpp/extracted/expand_td/expandstub.cpp rust/target/release/libcnc_expand_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_expand_td_diff
defer_run "==> running the Expansion dialogs (Tiberian Dawn)" $BIN_DIR/cnc_expand_td_diff

echo "==> compiling the Game controls dialog (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/gamedlg_td -Icpp/win32shim cpp/harness/gamedlg_td_diff.cpp cpp/extracted/gamedlg_td/gamedlg.cpp cpp/extracted/gamedlg_td/gamedlgstub.cpp rust/target/release/libcnc_gamedlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gamedlg_td_diff
defer_run "==> running the Game controls dialog (Tiberian Dawn)" $BIN_DIR/cnc_gamedlg_td_diff

echo "==> compiling Help (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/help -Icpp/win32shim cpp/harness/help_diff.cpp cpp/extracted/help/help.cpp cpp/extracted/help/helpstub.cpp rust/target/release/libcnc_help.a -lpthread -ldl -lm -o $BIN_DIR/cnc_help_diff
defer_run "==> running Help (Red Alert)" $BIN_DIR/cnc_help_diff

echo "==> compiling Help (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/help_td -Icpp/win32shim cpp/harness/help_td_diff.cpp cpp/extracted/help_td/help.cpp cpp/extracted/help_td/helpstub.cpp rust/target/release/libcnc_help_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_help_td_diff
defer_run "==> running Help (Tiberian Dawn)" $BIN_DIR/cnc_help_td_diff

echo "==> compiling JShell (Tiberian Dawn) differential harness"
# The stub's Uncompress_Data reaches the separately extracted LCW_Uncompress
# (REDALERT/LCWUNCMP.CPP), so that translation unit links in too.
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/jshell_td -Icpp/win32shim cpp/harness/jshell_td_diff.cpp cpp/extracted/jshell_td/jshell.cpp cpp/extracted/jshell_td/jshellstub.cpp cpp/extracted/lcwuncmp/lcwuncmp.cpp rust/target/release/libcnc_jshell_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_jshell_td_diff
defer_run "==> running JShell (Tiberian Dawn)" $BIN_DIR/cnc_jshell_td_diff

echo "==> compiling Map selection differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/mapsel -Icpp/win32shim cpp/harness/mapsel_diff.cpp cpp/extracted/mapsel/mapsel.cpp cpp/extracted/mapsel/mapselstub.cpp rust/target/release/libcnc_mapsel.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapsel_diff
defer_run "==> running Map selection" $BIN_DIR/cnc_mapsel_diff

echo "==> compiling Slider (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/slider -Icpp/win32shim cpp/harness/slider_diff.cpp cpp/extracted/slider/slider.cpp cpp/extracted/slider/sliderstub.cpp rust/target/release/libcnc_slider.a -lpthread -ldl -lm -o $BIN_DIR/cnc_slider_diff
defer_run "==> running Slider (Red Alert)" $BIN_DIR/cnc_slider_diff

echo "==> compiling Slider (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/slider_td -Icpp/win32shim cpp/harness/slider_td_diff.cpp cpp/extracted/slider_td/slider.cpp cpp/extracted/slider_td/sliderstub.cpp rust/target/release/libcnc_slider_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_slider_td_diff
defer_run "==> running Slider (Tiberian Dawn)" $BIN_DIR/cnc_slider_td_diff

echo "==> compiling the Visual options dialog (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/visudlg -Icpp/win32shim cpp/harness/visudlg_diff.cpp cpp/extracted/visudlg/visudlg.cpp cpp/extracted/visudlg/visudlgstub.cpp rust/target/release/libcnc_visudlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_visudlg_diff
defer_run "==> running the Visual options dialog (Red Alert)" $BIN_DIR/cnc_visudlg_diff

echo "==> compiling the Visual options dialog (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/visudlg_td -Icpp/win32shim cpp/harness/visudlg_td_diff.cpp cpp/extracted/visudlg_td/visudlg.cpp cpp/extracted/visudlg_td/visudlgstub.cpp rust/target/release/libcnc_visudlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_visudlg_td_diff
defer_run "==> running the Visual options dialog (Tiberian Dawn)" $BIN_DIR/cnc_visudlg_td_diff

echo "==> compiling the UDP transport (Red Alert) differential harness"
# The C++ side links the shipped WSPUDP.CPP bodies over the de-virtualized
# stub header; wspudp_translate.cpp is the cpp2rust input alone, not a link
# unit (it defines the same class members as the shipped file).
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/wspudp -Icpp/win32shim cpp/harness/wspudp_diff.cpp cpp/extracted/wspudp/wspudp.cpp cpp/extracted/wspudp/wspudpstub.cpp rust/target/release/libcnc_wspudp.a -lpthread -ldl -lm -o $BIN_DIR/cnc_wspudp_diff
defer_run "==> running the UDP transport (Red Alert)" $BIN_DIR/cnc_wspudp_diff

echo "==> compiling CCMPath differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -Wno-self-assign -DTRUE_FALSE_DEFINED -Icpp/extracted/ccmpath cpp/harness/ccmpath_diff.cpp cpp/extracted/ccmpath/ccmpath.cpp rust/target/release/libcnc_ccmpath.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccmpath_diff
defer_run "==> running CCMPath (compiled-out MPATH path)" $BIN_DIR/cnc_ccmpath_diff

echo "==> compiling the interpolation palette (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -Icpp/extracted/interpal_td cpp/harness/interpal_td_diff.cpp cpp/extracted/interpal_td/interpal.cpp rust/target/release/libcnc_interpal_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_interpal_td_diff
defer_run "==> running the interpolation palette (Tiberian Dawn)" $BIN_DIR/cnc_interpal_td_diff

echo "==> compiling the Palette class (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/palettec cpp/harness/palettec_diff.cpp cpp/extracted/palettec/palettec.cpp cpp/extracted/palettec/rgb.cpp cpp/extracted/palettec/palettecstub.cpp rust/target/release/libcnc_palettec.a -lpthread -ldl -lm -o $BIN_DIR/cnc_palettec_diff
defer_run "==> running the Palette class (Red Alert)" $BIN_DIR/cnc_palettec_diff

echo "==> compiling Power (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/power_td cpp/harness/power_td_diff.cpp cpp/extracted/power_td/power.cpp cpp/extracted/power_td/powerstub.cpp rust/target/release/libcnc_power_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_power_td_diff
defer_run "==> running Power (Tiberian Dawn)" $BIN_DIR/cnc_power_td_diff

echo "==> compiling the Sound dialog (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/sounddlg cpp/harness/sounddlg_diff.cpp cpp/extracted/sounddlg/sounddlg.cpp cpp/extracted/sounddlg/sounddlgstub.cpp rust/target/release/libcnc_sounddlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sounddlg_diff
defer_run "==> running the Sound dialog (Red Alert)" $BIN_DIR/cnc_sounddlg_diff

echo "==> compiling the Sound dialog (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/sounddlg_td cpp/harness/sounddlg_td_diff.cpp cpp/extracted/sounddlg_td/sounddlg.cpp cpp/extracted/sounddlg_td/sounddlgstub.cpp rust/target/release/libcnc_sounddlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sounddlg_td_diff
defer_run "==> running the Sound dialog (Tiberian Dawn)" $BIN_DIR/cnc_sounddlg_td_diff

echo "==> compiling Packet (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -Icpp/extracted/packet_td -Icpp/win32shim -Icpp/harness cpp/harness/packet_td_diff.cpp cpp/extracted/packet_td/packet.cpp cpp/extracted/packet_td/field.cpp rust/target/release/libcnc_packet_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_packet_td_diff
defer_run "==> running Packet (Tiberian Dawn)" $BIN_DIR/cnc_packet_td_diff

echo "==> compiling Field (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -Icpp/extracted/field_td -Icpp/win32shim -Icpp/harness cpp/harness/field_td_diff.cpp cpp/extracted/field_td/field.cpp rust/target/release/libcnc_field_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_field_td_diff
defer_run "==> running Field (Tiberian Dawn)" $BIN_DIR/cnc_field_td_diff

echo "==> compiling Link (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Icpp/extracted/link_td -Icpp/harness cpp/harness/link_td_diff.cpp cpp/extracted/link_td/link.cpp rust/target/release/libcnc_link_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_link_td_diff
defer_run "==> running Link (Tiberian Dawn)" $BIN_DIR/cnc_link_td_diff

echo "==> compiling Edit (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -fno-access-control -Icpp/extracted/edit cpp/harness/edit_diff.cpp cpp/extracted/edit/edit.cpp cpp/extracted/edit/editstub.cpp rust/target/release/libcnc_edit.a -lpthread -ldl -lm -o $BIN_DIR/cnc_edit_diff
defer_run "==> running Edit (Red Alert)" $BIN_DIR/cnc_edit_diff

echo "==> compiling Edit (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -fno-access-control -Icpp/extracted/edit_td cpp/harness/edit_td_diff.cpp cpp/extracted/edit_td/edit.cpp cpp/extracted/edit_td/editstub.cpp rust/target/release/libcnc_edit_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_edit_td_diff
defer_run "==> running Edit (Tiberian Dawn)" $BIN_DIR/cnc_edit_td_diff

echo "==> compiling Connection (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWWLIB32_H -Icpp/extracted/connect_td cpp/harness/connect_td_diff.cpp cpp/extracted/connect_td/connect.cpp cpp/extracted/connect_td/connectstub.cpp rust/target/release/libcnc_connect_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_connect_td_diff
defer_run "==> running Connection (Tiberian Dawn)" $BIN_DIR/cnc_connect_td_diff

echo "==> compiling Scroll (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -fno-access-control -Icpp/extracted/scroll_td cpp/harness/scroll_td_diff.cpp cpp/extracted/scroll_td/scroll.cpp cpp/extracted/scroll_td/scrollstub.cpp rust/target/release/libcnc_scroll_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_scroll_td_diff
defer_run "==> running Scroll (Tiberian Dawn)" $BIN_DIR/cnc_scroll_td_diff

echo "==> compiling the Check list (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/cheklist cpp/harness/cheklist_diff.cpp cpp/extracted/cheklist/cheklist.cpp cpp/extracted/cheklist/chekliststub.cpp rust/target/release/libcnc_cheklist.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cheklist_diff
defer_run "==> running the Check list (Red Alert)" $BIN_DIR/cnc_cheklist_diff

echo "==> compiling the Confirmation dialog (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/confdlg_td cpp/harness/confdlg_td_diff.cpp cpp/extracted/confdlg_td/confdlg.cpp cpp/extracted/confdlg_td/confdlgstub.cpp rust/target/release/libcnc_confdlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_confdlg_td_diff
defer_run "==> running the Confirmation dialog (Tiberian Dawn)" $BIN_DIR/cnc_confdlg_td_diff

echo "==> compiling Credits (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/credits cpp/harness/credits_diff.cpp cpp/extracted/credits/credits.cpp cpp/extracted/credits/creditsstub.cpp rust/target/release/libcnc_credits.a -lpthread -ldl -lm -o $BIN_DIR/cnc_credits_diff
defer_run "==> running Credits (Red Alert)" $BIN_DIR/cnc_credits_diff

echo "==> compiling Stub (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Dmain=cnc_stub_cpp_main -Icpp/extracted/stub cpp/harness/stub_diff.cpp cpp/extracted/stub/stub.cpp rust/target/release/libcnc_stub.a -lpthread -ldl -lm -o $BIN_DIR/cnc_stub_diff
defer_run "==> running Stub (Red Alert)" $BIN_DIR/cnc_stub_diff

echo "==> compiling Int (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/int cpp/harness/int_diff.cpp cpp/extracted/int/int.cpp rust/target/release/libcnc_int.a -lpthread -ldl -lm -o $BIN_DIR/cnc_int_diff
defer_run "==> running Int (Red Alert)" $BIN_DIR/cnc_int_diff

echo "==> compiling Stats (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/stats_td cpp/harness/stats_td_diff.cpp cpp/extracted/stats_td/stats.cpp cpp/extracted/stats_td/statsstub.cpp rust/target/release/libcnc_stats_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_stats_td_diff
defer_run "==> running Stats (Tiberian Dawn)" $BIN_DIR/cnc_stats_td_diff

echo "==> compiling Template (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/template_td cpp/harness/template_td_diff.cpp cpp/extracted/template_td/template.cpp cpp/extracted/template_td/templatestub.cpp rust/target/release/libcnc_template_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_template_td_diff
defer_run "==> running Template (Tiberian Dawn)" $BIN_DIR/cnc_template_td_diff

echo "==> compiling Overlay (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/overlay_td cpp/harness/overlay_td_diff.cpp cpp/extracted/overlay_td/overlay.cpp cpp/extracted/overlay_td/overlaystub.cpp rust/target/release/libcnc_overlay_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_overlay_td_diff
defer_run "==> running Overlay (Tiberian Dawn)" $BIN_DIR/cnc_overlay_td_diff

echo "==> compiling CC data (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/cdata_td cpp/harness/cdata_td_diff.cpp cpp/extracted/cdata_td/cdata.cpp cpp/extracted/cdata_td/cdatastub.cpp rust/target/release/libcnc_cdata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cdata_td_diff
defer_run "==> running CC data (Tiberian Dawn)" $BIN_DIR/cnc_cdata_td_diff

echo "==> compiling CC data (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/cdata cpp/harness/cdata_diff.cpp cpp/extracted/cdata/cdata.cpp cpp/extracted/cdata/cdatastub.cpp rust/target/release/libcnc_cdata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cdata_diff
defer_run "==> running CC data (Red Alert)" $BIN_DIR/cnc_cdata_diff

echo "==> compiling Anim data (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/adata_td cpp/harness/adata_td_diff.cpp cpp/extracted/adata_td/adata.cpp cpp/extracted/adata_td/adatastub.cpp rust/target/release/libcnc_adata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_adata_td_diff
defer_run "==> running Anim data (Tiberian Dawn)" $BIN_DIR/cnc_adata_td_diff

echo "==> compiling Building data (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/bdata cpp/harness/bdata_diff.cpp cpp/extracted/bdata/bdata.cpp cpp/extracted/bdata/bdatastub.cpp rust/target/release/libcnc_bdata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_bdata_diff
defer_run "==> running Building data (Red Alert)" $BIN_DIR/cnc_bdata_diff

echo "==> compiling Heap (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/heap cpp/harness/heap_diff.cpp cpp/extracted/heap/heap.cpp rust/target/release/libcnc_heap.a -lpthread -ldl -lm -o $BIN_DIR/cnc_heap_diff
defer_run "==> running Heap (Red Alert)" $BIN_DIR/cnc_heap_diff

echo "==> compiling Logic (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/logic cpp/harness/logic_diff.cpp cpp/extracted/logic/logic.cpp cpp/extracted/logic/logicstub.cpp rust/target/release/libcnc_logic.a -lpthread -ldl -lm -o $BIN_DIR/cnc_logic_diff
defer_run "==> running Logic (Red Alert)" $BIN_DIR/cnc_logic_diff

echo "==> compiling IPX global conn (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipxgconn_td -Icpp/win32shim cpp/harness/ipxgconn_td_diff.cpp cpp/extracted/ipxgconn_td/ipxconn.cpp cpp/extracted/ipxgconn_td/ipxgconn.cpp cpp/extracted/ipxgconn_td/ipxgconnstub.cpp rust/target/release/libcnc_ipxgconn_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxgconn_td_diff
defer_run "==> running IPX global conn (Tiberian Dawn)" $BIN_DIR/cnc_ipxgconn_td_diff

echo "==> compiling IPX global conn (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipxgconn -Icpp/win32shim cpp/harness/ipxgconn_diff.cpp cpp/extracted/ipxgconn/ipxconn.cpp cpp/extracted/ipxgconn/ipxgconn.cpp cpp/extracted/ipxgconn/ipxgconnstub.cpp rust/target/release/libcnc_ipxgconn.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxgconn_diff
defer_run "==> running IPX global conn (Red Alert)" $BIN_DIR/cnc_ipxgconn_diff

echo "==> compiling Target (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/target_td cpp/harness/target_td_diff.cpp cpp/extracted/target_td/target.cpp cpp/extracted/target_td/targetstub.cpp rust/target/release/libcnc_target_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_target_td_diff
defer_run "==> running Target (Tiberian Dawn)" $BIN_DIR/cnc_target_td_diff

echo "==> compiling Base (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/base cpp/harness/base_diff.cpp cpp/extracted/base/base.cpp cpp/extracted/base/basestub.cpp rust/target/release/libcnc_base.a -lpthread -ldl -lm -o $BIN_DIR/cnc_base_diff
defer_run "==> running Base (Red Alert)" $BIN_DIR/cnc_base_diff

echo "==> compiling Base (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/base_td -Icpp/extracted/profile_td -Icpp/win32shim cpp/harness/base_td_diff.cpp cpp/extracted/base_td/base.cpp cpp/extracted/base_td/basestub.cpp cpp/extracted/profile_td/profile.cpp rust/target/release/libcnc_base_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_base_td_diff
defer_run "==> running Base (Tiberian Dawn)" $BIN_DIR/cnc_base_td_diff

echo "==> compiling Building data (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/bdata_td cpp/harness/bdata_td_diff.cpp cpp/extracted/bdata_td/bdata.cpp cpp/extracted/bdata_td/bdatastub.cpp rust/target/release/libcnc_bdata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_bdata_td_diff
defer_run "==> running Building data (Tiberian Dawn)" $BIN_DIR/cnc_bdata_td_diff

echo "==> compiling Factory (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/factory cpp/harness/factory_diff.cpp cpp/extracted/factory/factory.cpp cpp/extracted/factory/factorystub.cpp rust/target/release/libcnc_factory.a -lpthread -ldl -lm -o $BIN_DIR/cnc_factory_diff
defer_run "==> running Factory (Red Alert)" $BIN_DIR/cnc_factory_diff

echo "==> compiling TriggerType (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/trigtype cpp/harness/trigtype_diff.cpp cpp/extracted/trigtype/trigtype.cpp cpp/extracted/trigtype/trigtypestub.cpp rust/target/release/libcnc_trigtype.a -lpthread -ldl -lm -o $BIN_DIR/cnc_trigtype_diff
defer_run "==> running TriggerType (Red Alert)" $BIN_DIR/cnc_trigtype_diff

echo "==> compiling House (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/house_td cpp/harness/house_td_diff.cpp cpp/extracted/house_td/house.cpp cpp/extracted/house_td/housestub.cpp rust/target/release/libcnc_house_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_house_td_diff
defer_run "==> running House (Tiberian Dawn)" $BIN_DIR/cnc_house_td_diff

echo "==> compiling House (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/house cpp/harness/house_diff.cpp cpp/extracted/house/house.cpp cpp/extracted/house/housestub.cpp rust/target/release/libcnc_house.a -lpthread -ldl -lm -o $BIN_DIR/cnc_house_diff
defer_run "==> running House (Red Alert)" $BIN_DIR/cnc_house_diff

echo "==> compiling the score screen (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/score_td -Icpp/win32shim cpp/harness/score_td_diff.cpp cpp/extracted/score_td/score.cpp cpp/extracted/score_td/scorestub.cpp rust/target/release/libcnc_score_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_score_td_diff
defer_run "==> running the score screen (Tiberian Dawn)" $BIN_DIR/cnc_score_td_diff

echo "==> compiling the score screen differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/score -Icpp/win32shim cpp/harness/score_diff.cpp cpp/extracted/score/score.cpp cpp/extracted/score/scorestub.cpp rust/target/release/libcnc_score.a -lpthread -ldl -lm -o $BIN_DIR/cnc_score_diff
defer_run "==> running the score screen" $BIN_DIR/cnc_score_diff

echo "==> compiling Techno (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/techno_td cpp/harness/techno_td_diff.cpp cpp/extracted/techno_td/techno.cpp cpp/extracted/techno_td/technostub.cpp rust/target/release/libcnc_techno_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_techno_td_diff
defer_run "==> running Techno (Tiberian Dawn)" $BIN_DIR/cnc_techno_td_diff

echo "==> compiling Building (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/building_td cpp/harness/building_td_diff.cpp cpp/extracted/building_td/building.cpp cpp/extracted/building_td/buildingstub.cpp rust/target/release/libcnc_building_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_building_td_diff
defer_run "==> running Building (Tiberian Dawn)" $BIN_DIR/cnc_building_td_diff

echo "==> compiling Techno (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -Wno-non-pod-varargs -DTRUE_FALSE_DEFINED -Icpp/extracted/techno cpp/harness/techno_diff.cpp cpp/extracted/techno/techno.cpp cpp/extracted/techno/technostub.cpp rust/target/release/libcnc_techno.a -lpthread -ldl -lm -o $BIN_DIR/cnc_techno_diff
defer_run "==> running Techno (Red Alert)" $BIN_DIR/cnc_techno_diff

echo "==> compiling Unit (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/unit_td -Icpp/win32shim cpp/harness/unit_td_diff.cpp cpp/extracted/unit_td/unit.cpp cpp/extracted/unit_td/unitstub.cpp rust/target/release/libcnc_unit_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_unit_td_diff
defer_run "==> running Unit (Tiberian Dawn)" $BIN_DIR/cnc_unit_td_diff

echo "==> compiling Aircraft (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/aircraft_td cpp/harness/aircraft_td_diff.cpp cpp/extracted/aircraft_td/aircraft.cpp cpp/extracted/aircraft_td/aircraftstub.cpp rust/target/release/libcnc_aircraft_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_aircraft_td_diff
defer_run "==> running Aircraft (Tiberian Dawn)" $BIN_DIR/cnc_aircraft_td_diff

echo "==> compiling Unit (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -Wno-non-pod-varargs -DTRUE_FALSE_DEFINED -Icpp/extracted/unit -Icpp/win32shim cpp/harness/unit_diff.cpp cpp/extracted/unit/unit.cpp cpp/extracted/unit/unitstub.cpp rust/target/release/libcnc_unit.a -lpthread -ldl -lm -o $BIN_DIR/cnc_unit_diff
defer_run "==> running Unit (Red Alert)" $BIN_DIR/cnc_unit_diff

echo "==> compiling Infantry (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/infantry_td -Icpp/win32shim cpp/harness/infantry_td_diff.cpp cpp/extracted/infantry_td/infantry.cpp cpp/extracted/infantry_td/infantrystub.cpp rust/target/release/libcnc_infantry_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_infantry_td_diff
defer_run "==> running Infantry (Tiberian Dawn)" $BIN_DIR/cnc_infantry_td_diff

echo "==> compiling Cell (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/cell_td cpp/harness/cell_td_diff.cpp cpp/extracted/cell_td/cell.cpp cpp/extracted/cell_td/cellstub.cpp rust/target/release/libcnc_cell_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cell_td_diff
defer_run "==> running Cell (Tiberian Dawn)" $BIN_DIR/cnc_cell_td_diff

echo "==> compiling Aircraft (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -Wno-non-pod-varargs -DTRUE_FALSE_DEFINED -Icpp/extracted/aircraft -Icpp/win32shim cpp/harness/aircraft_diff.cpp cpp/extracted/aircraft/aircraft.cpp cpp/extracted/aircraft/aircraftstub.cpp rust/target/release/libcnc_aircraft.a -lpthread -ldl -lm -o $BIN_DIR/cnc_aircraft_diff
defer_run "==> running Aircraft (Red Alert)" $BIN_DIR/cnc_aircraft_diff

echo "==> compiling Infantry (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -Wno-non-pod-varargs -DTRUE_FALSE_DEFINED -Icpp/extracted/infantry -Icpp/win32shim cpp/harness/infantry_diff.cpp cpp/extracted/infantry/infantry.cpp cpp/extracted/infantry/infantrystub.cpp rust/target/release/libcnc_infantry.a -lpthread -ldl -lm -o $BIN_DIR/cnc_infantry_diff
defer_run "==> running Infantry (Red Alert)" $BIN_DIR/cnc_infantry_diff

echo "==> compiling Profile (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/profile -Icpp/win32shim cpp/harness/profile_diff.cpp cpp/extracted/profile/profile.cpp rust/target/release/libcnc_profile.a -lpthread -ldl -lm -o $BIN_DIR/cnc_profile_diff
defer_run "==> running Profile (Red Alert)" $BIN_DIR/cnc_profile_diff

echo "==> compiling Stats (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/stats cpp/harness/stats_diff.cpp cpp/extracted/stats/stats.cpp cpp/extracted/stats/statsstub.cpp rust/target/release/libcnc_stats.a -lpthread -ldl -lm -o $BIN_DIR/cnc_stats_diff
defer_run "==> running Stats (Red Alert)" $BIN_DIR/cnc_stats_diff

echo "==> compiling Message list differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/msglist -Icpp/win32shim cpp/harness/msglist_diff.cpp cpp/extracted/msglist/msglist.cpp cpp/extracted/msglist/msgliststub.cpp rust/target/release/libcnc_msglist.a -lpthread -ldl -lm -o $BIN_DIR/cnc_msglist_diff
defer_run "==> running Message list" $BIN_DIR/cnc_msglist_diff

echo "==> compiling Rules differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/rules -isystem cpp/win32shim cpp/harness/rules_diff.cpp cpp/extracted/rules/rules.cpp cpp/extracted/rules/rulesstub.cpp cpp/extracted/rules/fixed.cpp rust/target/release/libcnc_rules.a -lpthread -ldl -lm -o $BIN_DIR/cnc_rules_diff
defer_run "==> running Rules" $BIN_DIR/cnc_rules_diff

echo "==> compiling LZW differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/lzw cpp/harness/lzw_diff.cpp cpp/extracted/lzw/lzw.cpp cpp/extracted/lzw/buff.cpp cpp/extracted/lzw/straw.cpp cpp/extracted/lzw/pipe.cpp cpp/extracted/lzw/xstraw.cpp cpp/extracted/lzw/xpipe.cpp rust/target/release/libcnc_lzw.a -lpthread -ldl -lm -o $BIN_DIR/cnc_lzw_diff
defer_run "==> running LZW" $BIN_DIR/cnc_lzw_diff

echo "==> compiling Event differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/event cpp/harness/event_diff.cpp cpp/extracted/event/event.cpp rust/target/release/libcnc_event.a -lpthread -ldl -lm -o $BIN_DIR/cnc_event_diff
defer_run "==> running Event" $BIN_DIR/cnc_event_diff

echo "==> compiling Debug (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/debug_td -isystem cpp/win32shim cpp/harness/debug_td_diff.cpp cpp/extracted/debug_td/debug.cpp cpp/extracted/debug_td/debugtdstub.cpp rust/target/release/libcnc_debug_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_debug_td_diff
defer_run "==> running Debug (Tiberian Dawn)" $BIN_DIR/cnc_debug_td_diff

echo "==> compiling Vector (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/vector_td -Icpp/win32shim cpp/harness/vector_td_diff.cpp cpp/extracted/vector_td/vector.cpp cpp/extracted/vector_td/vectorstub.cpp rust/target/release/libcnc_vector_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_vector_td_diff
defer_run "==> running Vector (Tiberian Dawn)" $BIN_DIR/cnc_vector_td_diff

echo "==> compiling Trigger (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/trigger_td -isystem cpp/win32shim cpp/harness/trigger_td_diff.cpp cpp/extracted/trigger_td/trigger.cpp cpp/extracted/trigger_td/triggerstub.cpp rust/target/release/libcnc_trigger_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_trigger_td_diff
defer_run "==> running Trigger (Tiberian Dawn)" $BIN_DIR/cnc_trigger_td_diff

echo "==> compiling Event (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/event_td -isystem cpp/win32shim cpp/harness/event_td_diff.cpp cpp/extracted/event_td/event.cpp cpp/extracted/event_td/eventstub.cpp rust/target/release/libcnc_event_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_event_td_diff
defer_run "==> running Event (Tiberian Dawn)" $BIN_DIR/cnc_event_td_diff

echo "==> compiling MonoC differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/monoc -isystem cpp/win32shim cpp/harness/monoc_diff.cpp cpp/extracted/monoc/monoc.cpp cpp/extracted/monoc/monocstub.cpp rust/target/release/libcnc_monoc.a -lpthread -ldl -lm -o $BIN_DIR/cnc_monoc_diff
defer_run "==> running MonoC" $BIN_DIR/cnc_monoc_diff

echo "==> compiling Target differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/target cpp/harness/target_diff.cpp cpp/extracted/target/target.cpp cpp/extracted/target/targetstub.cpp rust/target/release/libcnc_target.a -lpthread -ldl -lm -o $BIN_DIR/cnc_target_diff
defer_run "==> running Target" $BIN_DIR/cnc_target_diff

echo "==> compiling Game Options differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/goptions -Icpp/win32shim cpp/harness/goptions_diff.cpp cpp/extracted/goptions/goptions.cpp cpp/extracted/goptions/goptionsstub.cpp rust/target/release/libcnc_goptions.a -lpthread -ldl -lm -o $BIN_DIR/cnc_goptions_diff
defer_run "==> running Game Options" $BIN_DIR/cnc_goptions_diff

echo "==> compiling Game Options (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/goptions_td -Icpp/win32shim cpp/harness/goptions_td_diff.cpp cpp/extracted/goptions_td/goptions.cpp cpp/extracted/goptions_td/goptionsstub.cpp rust/target/release/libcnc_goptions_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_goptions_td_diff
defer_run "==> running Game Options (Tiberian Dawn)" $BIN_DIR/cnc_goptions_td_diff

echo "==> compiling List differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/list -isystem cpp/win32shim cpp/harness/list_diff.cpp cpp/extracted/list/list.cpp cpp/extracted/list/liststub.cpp rust/target/release/libcnc_list.a -lpthread -ldl -lm -o $BIN_DIR/cnc_list_diff
defer_run "==> running List" $BIN_DIR/cnc_list_diff

echo "==> compiling List (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/list_td -isystem cpp/win32shim -DTIBERIANDAWN_EXPORTS cpp/harness/list_td_diff.cpp cpp/extracted/list_td/list.cpp cpp/extracted/list_td/liststub.cpp rust/target/release/libcnc_list_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_list_td_diff
defer_run "==> running List (Tiberian Dawn)" $BIN_DIR/cnc_list_td_diff

echo "==> compiling RawFile differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/rawfile -isystem cpp/win32shim cpp/harness/rawfile_diff.cpp cpp/extracted/rawfile/rawfile.cpp rust/target/release/libcnc_rawfile.a -lpthread -ldl -lm -o $BIN_DIR/cnc_rawfile_diff
defer_run "==> running RawFile" $BIN_DIR/cnc_rawfile_diff

echo "==> compiling Special differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/special -Icpp/win32shim cpp/harness/special_diff.cpp cpp/extracted/special/special.cpp cpp/extracted/special/specialstub.cpp rust/target/release/libcnc_special.a -lpthread -ldl -lm -o $BIN_DIR/cnc_special_diff
defer_run "==> running Special" $BIN_DIR/cnc_special_diff

echo "==> compiling Expansion differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/expand -Icpp/win32shim cpp/harness/expand_diff.cpp cpp/extracted/expand/expand.cpp cpp/extracted/expand/expandstub.cpp rust/target/release/libcnc_expand.a -lpthread -ldl -lm -o $BIN_DIR/cnc_expand_diff
defer_run "==> running Expansion" $BIN_DIR/cnc_expand_diff

echo "==> compiling Globals differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/globals -isystem cpp/win32shim cpp/harness/globals_diff.cpp cpp/extracted/globals/globals.cpp cpp/extracted/globals/fixed.cpp rust/target/release/libcnc_globals.a -lpthread -ldl -lm -o $BIN_DIR/cnc_globals_diff
defer_run "==> running Globals" $BIN_DIR/cnc_globals_diff

echo "==> compiling Globals (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/globals_td -isystem cpp/win32shim cpp/harness/globals_td_diff.cpp cpp/extracted/globals_td/globals.cpp rust/target/release/libcnc_globals_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_globals_td_diff
defer_run "==> running Globals (Tiberian Dawn)" $BIN_DIR/cnc_globals_td_diff

echo "==> compiling _wsproto differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/_wsproto -isystem cpp/win32shim cpp/harness/_wsproto_diff.cpp cpp/extracted/_wsproto/_wsproto.cpp rust/target/release/libcnc__wsproto.a -lpthread -ldl -lm -o $BIN_DIR/cnc__wsproto_diff
defer_run "==> running _wsproto" $BIN_DIR/cnc__wsproto_diff

echo "==> compiling IPX95 (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ipx95_td -isystem cpp/win32shim cpp/harness/ipx95_td_diff.cpp cpp/extracted/ipx95_td/ipx95_td.cpp rust/target/release/libcnc_ipx95_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipx95_td_diff
defer_run "==> running IPX95 (Tiberian Dawn)" $BIN_DIR/cnc_ipx95_td_diff

echo "==> compiling LZO1X decompress differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/lzo1x_d -Icpp/extracted/lzo1x_c -Dlzo1x_1_compress=lzo1x_1_compress_orig -Dlzo1x_decompress=lzo1x_decompress_orig cpp/harness/lzo1x_d_diff.cpp CnC_Remastered_Collection/REDALERT/LZO1X_C.CPP CnC_Remastered_Collection/REDALERT/LZO1X_D.CPP rust/target/release/libcnc_lzo1x_d.a -lpthread -ldl -lm -o $BIN_DIR/cnc_lzo1x_d_diff
defer_run "==> running LZO1X decompress" $BIN_DIR/cnc_lzo1x_d_diff

echo "==> compiling LZO1X compress differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -I/tmp/opencode/cnc/ra -Dlzo1x_1_compress=lzo1x_1_compress_orig cpp/harness/lzo1x_c_diff.cpp /tmp/opencode/cnc/ra/lzo1x_c.cpp rust/target/release/libcnc_lzo1x_c.a -lpthread -ldl -lm -o $BIN_DIR/cnc_lzo1x_c_diff
defer_run "==> running LZO1X compress" $BIN_DIR/cnc_lzo1x_c_diff

echo "==> compiling IPX differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipx -DIPX_SPX_Installed=IPX_SPX_Installed_orig cpp/harness/ipx_diff.cpp cpp/extracted/ipx/ipx.cpp rust/target/release/libcnc_ipx.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipx_diff
defer_run "==> running IPX" $BIN_DIR/cnc_ipx_diff

echo "==> compiling IPX (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipx_td -DIPX_SPX_Installed=IPX_SPX_Installed_orig cpp/harness/ipx_td_diff.cpp cpp/extracted/ipx_td/ipx.cpp cpp/extracted/ipx_td/ipxstub.cpp rust/target/release/libcnc_ipx_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipx_td_diff
defer_run "==> running IPX (Tiberian Dawn)" $BIN_DIR/cnc_ipx_td_diff

echo "==> compiling IPX manager differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipxmgr -isystem cpp/win32shim cpp/harness/ipxmgr_diff.cpp cpp/extracted/ipxmgr/ipxmgr.cpp cpp/extracted/ipxmgr/ipxmgrstub.cpp rust/target/release/libcnc_ipxmgr.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxmgr_diff
defer_run "==> running IPX manager" $BIN_DIR/cnc_ipxmgr_diff

echo "==> compiling IPX manager (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipxmgr_td -isystem cpp/win32shim cpp/harness/ipxmgr_td_diff.cpp cpp/extracted/ipxmgr_td/ipxmgr_td.cpp cpp/extracted/ipxmgr_td/ipxmgrstub.cpp rust/target/release/libcnc_ipxmgr_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxmgr_td_diff
defer_run "==> running IPX manager (Tiberian Dawn)" $BIN_DIR/cnc_ipxmgr_td_diff

echo "==> compiling IOMap differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/iomap -isystem cpp/win32shim cpp/harness/iomap_diff.cpp cpp/extracted/iomap/iomap.cpp cpp/extracted/iomap/iomapstub.cpp rust/target/release/libcnc_iomap.a -lpthread -ldl -lm -o $BIN_DIR/cnc_iomap_diff
defer_run "==> running IOMap" $BIN_DIR/cnc_iomap_diff

echo "==> compiling IOMap (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/iomap_td -isystem cpp/win32shim cpp/harness/iomap_td_diff.cpp cpp/extracted/iomap_td/iomap.cpp cpp/extracted/iomap_td/iomapstub.cpp rust/target/release/libcnc_iomap_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_iomap_td_diff
defer_run "==> running IOMap (Tiberian Dawn)" $BIN_DIR/cnc_iomap_td_diff

echo "==> compiling Map differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero -DTRUE_FALSE_DEFINED -Icpp/extracted/map -isystem cpp/win32shim cpp/harness/map_diff.cpp cpp/extracted/map/map.cpp cpp/extracted/map/mapstub.cpp rust/target/release/libcnc_map.a -lpthread -ldl -lm -o $BIN_DIR/cnc_map_diff
defer_run "==> running Map" $BIN_DIR/cnc_map_diff

echo "==> compiling Map (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero -DTRUE_FALSE_DEFINED -Icpp/extracted/map_td -isystem cpp/win32shim cpp/harness/map_td_diff.cpp cpp/extracted/map_td/map_td.cpp cpp/extracted/map_td/mapstub.cpp rust/target/release/libcnc_map_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_map_td_diff
defer_run "==> running Map (Tiberian Dawn)" $BIN_DIR/cnc_map_td_diff

echo "==> compiling Turret (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/turret_td -isystem cpp/win32shim cpp/harness/turret_td_diff.cpp cpp/extracted/turret_td/turret.cpp cpp/extracted/turret_td/turretstub.cpp rust/target/release/libcnc_turret_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_turret_td_diff
defer_run "==> running Turret (Tiberian Dawn)" $BIN_DIR/cnc_turret_td_diff

echo "==> compiling Terrain differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/terrain -isystem cpp/win32shim cpp/harness/terrain_diff.cpp cpp/extracted/terrain/terrain.cpp cpp/extracted/terrain/terrainstub.cpp rust/target/release/libcnc_terrain.a -lpthread -ldl -lm -o $BIN_DIR/cnc_terrain_diff
defer_run "==> running Terrain" $BIN_DIR/cnc_terrain_diff

echo "==> compiling Terrain (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/terrain_td -isystem cpp/win32shim cpp/harness/terrain_td_diff.cpp cpp/extracted/terrain_td/terrain.cpp cpp/extracted/terrain_td/terrainstub.cpp rust/target/release/libcnc_terrain_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_terrain_td_diff
defer_run "==> running Terrain (Tiberian Dawn)" $BIN_DIR/cnc_terrain_td_diff

echo "==> compiling Reinforcements differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/reinf -isystem cpp/win32shim cpp/harness/reinf_diff.cpp cpp/extracted/reinf/reinf.cpp cpp/extracted/reinf/reinfstub.cpp rust/target/release/libcnc_reinf.a -lpthread -ldl -lm -o $BIN_DIR/cnc_reinf_diff
defer_run "==> running Reinforcements" $BIN_DIR/cnc_reinf_diff

echo "==> compiling Reinforcements (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/reinf_td -isystem cpp/win32shim cpp/harness/reinf_td_diff.cpp cpp/extracted/reinf_td/reinf.cpp cpp/extracted/reinf_td/reinfstub.cpp rust/target/release/libcnc_reinf_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_reinf_td_diff
defer_run "==> running Reinforcements (Tiberian Dawn)" $BIN_DIR/cnc_reinf_td_diff

echo "==> compiling Factory (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/factory_td cpp/harness/factory_td_diff.cpp cpp/extracted/factory_td/factory.cpp cpp/extracted/factory_td/factorystub.cpp rust/target/release/libcnc_factory_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_factory_td_diff
defer_run "==> running Factory (Tiberian Dawn)" $BIN_DIR/cnc_factory_td_diff

echo "==> compiling Bullet differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/bullet cpp/harness/bullet_diff.cpp cpp/extracted/bullet/bullet.cpp cpp/extracted/bullet/bulletstub.cpp rust/target/release/libcnc_bullet.a -lpthread -ldl -lm -o $BIN_DIR/cnc_bullet_diff
defer_run "==> running Bullet" $BIN_DIR/cnc_bullet_diff

echo "==> compiling Bullet (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/bullet_td cpp/harness/bullet_td_diff.cpp cpp/extracted/bullet_td/bullet_td.cpp cpp/extracted/bullet_td/bulletstub.cpp rust/target/release/libcnc_bullet_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_bullet_td_diff
defer_run "==> running Bullet (Tiberian Dawn)" $BIN_DIR/cnc_bullet_td_diff

echo "==> compiling Anim differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -DTRUE_FALSE_DEFINED -Icpp/extracted/anim cpp/harness/anim_diff.cpp cpp/extracted/anim/anim.cpp cpp/extracted/anim/animstub.cpp rust/target/release/libcnc_anim.a -lpthread -ldl -lm -o $BIN_DIR/cnc_anim_diff
defer_run "==> running Anim" $BIN_DIR/cnc_anim_diff

echo "==> compiling Anim (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/anim_td -isystem cpp/win32shim cpp/harness/anim_td_diff.cpp cpp/extracted/anim_td/anim_td.cpp cpp/extracted/anim_td/animstub.cpp rust/target/release/libcnc_anim_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_anim_td_diff
defer_run "==> running Anim (Tiberian Dawn)" $BIN_DIR/cnc_anim_td_diff

echo "==> compiling AircraftType (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/aadata_td -isystem cpp/win32shim cpp/harness/aadata_td_diff.cpp cpp/extracted/aadata_td/aadata_td.cpp cpp/extracted/aadata_td/aadatatdstub.cpp rust/target/release/libcnc_aadata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_aadata_td_diff
defer_run "==> running AircraftType (Tiberian Dawn)" $BIN_DIR/cnc_aadata_td_diff

echo "==> compiling TeamType (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/teamtype_td -isystem cpp/win32shim cpp/harness/teamtype_td_diff.cpp cpp/extracted/teamtype_td/teamtype_td.cpp cpp/extracted/teamtype_td/teamtypestub.cpp rust/target/release/libcnc_teamtype_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_teamtype_td_diff
defer_run "==> running TeamType (Tiberian Dawn)" $BIN_DIR/cnc_teamtype_td_diff

echo "==> compiling TeamType differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/teamtype -isystem cpp/win32shim cpp/harness/teamtype_diff.cpp cpp/extracted/teamtype/teamtype.cpp cpp/extracted/teamtype/teamtypestub.cpp rust/target/release/libcnc_teamtype.a -lpthread -ldl -lm -o $BIN_DIR/cnc_teamtype_diff
defer_run "==> running TeamType" $BIN_DIR/cnc_teamtype_diff

echo "==> compiling SaveLoad (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/saveload_td -isystem cpp/win32shim cpp/harness/saveload_td_diff.cpp cpp/extracted/saveload_td/saveload_td.cpp cpp/extracted/saveload_td/saveloadstub.cpp rust/target/release/libcnc_saveload_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_saveload_td_diff
defer_run "==> running SaveLoad (Tiberian Dawn)" $BIN_DIR/cnc_saveload_td_diff

echo "==> compiling SaveLoad differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/saveload -isystem cpp/win32shim cpp/harness/saveload_diff.cpp cpp/extracted/saveload/saveload.cpp cpp/extracted/saveload/saveloadstub.cpp rust/target/release/libcnc_saveload.a -lpthread -ldl -lm -o $BIN_DIR/cnc_saveload_diff
defer_run "==> running SaveLoad" $BIN_DIR/cnc_saveload_diff

echo "==> compiling SidebarGlyphx differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/sidebarglyphx -isystem cpp/win32shim cpp/harness/sidebarglyphx_diff.cpp cpp/extracted/sidebarglyphx/sidebarglyphx.cpp cpp/extracted/sidebarglyphx/sidebarglyphxstub.cpp rust/target/release/libcnc_sidebarglyphx.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sidebarglyphx_diff
defer_run "==> running SidebarGlyphx" $BIN_DIR/cnc_sidebarglyphx_diff

echo "==> compiling SidebarGlyphx (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/sidebarglyphx_td -isystem cpp/win32shim cpp/harness/sidebarglyphx_td_diff.cpp cpp/extracted/sidebarglyphx_td/sidebarglyphx_td.cpp cpp/extracted/sidebarglyphx_td/sidebarglyphxstub.cpp rust/target/release/libcnc_sidebarglyphx_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sidebarglyphx_td_diff
defer_run "==> running SidebarGlyphx (Tiberian Dawn)" $BIN_DIR/cnc_sidebarglyphx_td_diff

echo "==> compiling Sidebar differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/sidebar -isystem cpp/win32shim cpp/harness/sidebar_diff.cpp cpp/extracted/sidebar/sidebar.cpp cpp/extracted/sidebar/sidebarstub.cpp rust/target/release/libcnc_sidebar.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sidebar_diff
defer_run "==> running Sidebar" $BIN_DIR/cnc_sidebar_diff

echo "==> compiling Sidebar (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/sidebar_td -isystem cpp/win32shim cpp/harness/sidebar_td_diff.cpp cpp/extracted/sidebar_td/sidebar_td.cpp cpp/extracted/sidebar_td/sidebarstub.cpp rust/target/release/libcnc_sidebar_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sidebar_td_diff
defer_run "==> running Sidebar (Tiberian Dawn)" $BIN_DIR/cnc_sidebar_td_diff

echo "==> compiling Startup differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -Icpp/extracted/startup -isystem cpp/win32shim cpp/harness/startup_diff.cpp cpp/extracted/startup/startup.cpp cpp/extracted/startup/startupstub.cpp rust/target/release/libcnc_startup.a -lpthread -ldl -lm -o $BIN_DIR/cnc_startup_diff
defer_run "==> running Startup" $BIN_DIR/cnc_startup_diff

echo "==> compiling Startup (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/startup_td -isystem cpp/win32shim cpp/harness/startup_td_diff.cpp cpp/extracted/startup_td/startup.cpp cpp/extracted/startup_td/startupstub.cpp rust/target/release/libcnc_startup_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_startup_td_diff
defer_run "==> running Startup (Tiberian Dawn)" $BIN_DIR/cnc_startup_td_diff

echo "==> compiling MPlayer differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -Icpp/extracted/mplayer -isystem cpp/win32shim cpp/harness/mplayer_diff.cpp cpp/extracted/mplayer/mplayer.cpp cpp/extracted/mplayer/mplayerstub.cpp rust/target/release/libcnc_mplayer.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mplayer_diff
defer_run "==> running MPlayer" $BIN_DIR/cnc_mplayer_diff

echo "==> compiling MPlayer (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -Icpp/extracted/mplayer_td -isystem cpp/win32shim cpp/harness/mplayer_td_diff.cpp cpp/extracted/mplayer_td/mplayer_td.cpp cpp/extracted/mplayer_td/mplayerstub.cpp rust/target/release/libcnc_mplayer_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mplayer_td_diff
defer_run "==> running MPlayer (Tiberian Dawn)" $BIN_DIR/cnc_mplayer_td_diff

echo "==> compiling MapSel (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mapsel_td -isystem cpp/win32shim cpp/harness/mapsel_td_diff.cpp cpp/extracted/mapsel_td/mapsel_td.cpp cpp/extracted/mapsel_td/mapsel_tdstub.cpp rust/target/release/libcnc_mapsel_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapsel_td_diff
defer_run "==> running MapSel (Tiberian Dawn)" $BIN_DIR/cnc_mapsel_td_diff

echo "==> compiling Radar differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/radar -isystem cpp/win32shim cpp/harness/radar_diff.cpp cpp/extracted/radar/radar.cpp cpp/extracted/radar/radarstub.cpp rust/target/release/libcnc_radar.a -lpthread -ldl -lm -o $BIN_DIR/cnc_radar_diff
defer_run "==> running Radar" $BIN_DIR/cnc_radar_diff

echo "==> compiling Radar (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/radar_td -isystem cpp/win32shim cpp/harness/radar_td_diff.cpp cpp/extracted/radar_td/radar_td.cpp cpp/extracted/radar_td/radarstub.cpp rust/target/release/libcnc_radar_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_radar_td_diff
defer_run "==> running Radar (Tiberian Dawn)" $BIN_DIR/cnc_radar_td_diff

echo "==> compiling FindPath differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/findpath -isystem cpp/win32shim cpp/harness/findpath_diff.cpp cpp/extracted/findpath/findpath.cpp cpp/extracted/findpath/findpathstub.cpp rust/target/release/libcnc_findpath.a -lpthread -ldl -lm -o $BIN_DIR/cnc_findpath_diff
defer_run "==> running FindPath" $BIN_DIR/cnc_findpath_diff

echo "==> compiling FindPath (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/findpath_td -isystem cpp/win32shim cpp/harness/findpath_td_diff.cpp cpp/extracted/findpath_td/findpath_td.cpp cpp/extracted/findpath_td/findpathstub.cpp rust/target/release/libcnc_findpath_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_findpath_td_diff
defer_run "==> running FindPath (Tiberian Dawn)" $BIN_DIR/cnc_findpath_td_diff

echo "==> compiling INI (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ini_td -isystem cpp/win32shim cpp/harness/ini_td_diff.cpp cpp/extracted/ini_td/ini.cpp cpp/extracted/ini_td/inistub.cpp rust/target/release/libcnc_ini_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ini_td_diff
defer_run "==> running INI (Tiberian Dawn)" $BIN_DIR/cnc_ini_td_diff

echo "==> compiling IOObj differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ioobj -isystem cpp/win32shim cpp/harness/ioobj_diff.cpp cpp/extracted/ioobj/ioobj.cpp cpp/extracted/ioobj/ioobjstub.cpp rust/target/release/libcnc_ioobj.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ioobj_diff
defer_run "==> running IOObj" $BIN_DIR/cnc_ioobj_diff

echo "==> compiling IOObj (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ioobj_td -isystem cpp/win32shim cpp/harness/ioobj_td_diff.cpp cpp/extracted/ioobj_td/ioobj_td.cpp cpp/extracted/ioobj_td/ioobjstub.cpp rust/target/release/libcnc_ioobj_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ioobj_td_diff
defer_run "==> running IOObj (Tiberian Dawn)" $BIN_DIR/cnc_ioobj_td_diff

echo "==> compiling ComBuf differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/combuf -isystem cpp/win32shim cpp/harness/combuf_diff.cpp cpp/extracted/combuf/combuf.cpp cpp/extracted/combuf/combufstub.cpp rust/target/release/libcnc_combuf.a -lpthread -ldl -lm -o $BIN_DIR/cnc_combuf_diff
defer_run "==> running ComBuf" $BIN_DIR/cnc_combuf_diff

echo "==> compiling ComBuf (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/combuf_td -isystem cpp/win32shim cpp/harness/combuf_td_diff.cpp cpp/extracted/combuf_td/combuf.cpp cpp/extracted/combuf_td/combufstub.cpp rust/target/release/libcnc_combuf_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_combuf_td_diff
defer_run "==> running ComBuf (Tiberian Dawn)" $BIN_DIR/cnc_combuf_td_diff

echo "==> compiling WinStub differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -Icpp/extracted/winstub -isystem cpp/win32shim cpp/harness/winstub_diff.cpp cpp/extracted/winstub/winstub.cpp cpp/extracted/winstub/winstubstub.cpp rust/target/release/libcnc_winstub.a -lpthread -ldl -lm -o $BIN_DIR/cnc_winstub_diff
defer_run "==> running WinStub" $BIN_DIR/cnc_winstub_diff

echo "==> compiling WinStub (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -Icpp/extracted/winstub_td -isystem cpp/win32shim cpp/harness/winstub_td_diff.cpp cpp/extracted/winstub_td/winstub.cpp cpp/extracted/winstub_td/winstubstub.cpp rust/target/release/libcnc_winstub_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_winstub_td_diff
defer_run "==> running WinStub (Tiberian Dawn)" $BIN_DIR/cnc_winstub_td_diff

echo "==> compiling CCDDE differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/ccdde -isystem cpp/win32shim cpp/harness/ccdde_diff.cpp cpp/extracted/ccdde/ccdde.cpp cpp/extracted/ccdde/ccddestub.cpp rust/target/release/libcnc_ccdde.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccdde_diff
defer_run "==> running CCDDE" $BIN_DIR/cnc_ccdde_diff

echo "==> compiling CCDDE (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -Icpp/extracted/ccdde_td -isystem cpp/win32shim cpp/harness/ccdde_td_diff.cpp cpp/extracted/ccdde_td/ccdde_td.cpp cpp/extracted/ccdde_td/ccddestub_td.cpp rust/target/release/libcnc_ccdde_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccdde_td_diff
defer_run "==> running CCDDE (Tiberian Dawn)" $BIN_DIR/cnc_ccdde_td_diff

echo "==> compiling DDE differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/dde -isystem cpp/win32shim cpp/harness/dde_diff.cpp cpp/extracted/dde/dde.cpp cpp/extracted/dde/ddestub.cpp rust/target/release/libcnc_dde.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dde_diff
defer_run "==> running DDE" $BIN_DIR/cnc_dde_diff

echo "==> compiling DDE (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -Icpp/extracted/dde_td -isystem cpp/win32shim cpp/harness/dde_td_diff.cpp cpp/extracted/dde_td/dde_td.cpp cpp/extracted/dde_td/ddestub_td.cpp rust/target/release/libcnc_dde_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dde_td_diff
defer_run "==> running DDE (Tiberian Dawn)" $BIN_DIR/cnc_dde_td_diff

echo "==> compiling MPLIB differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mplib -isystem cpp/win32shim cpp/harness/mplib_diff.cpp cpp/extracted/mplib/mplib.cpp cpp/extracted/mplib/mplibstub.cpp rust/target/release/libcnc_mplib.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mplib_diff
defer_run "==> running MPLIB" $BIN_DIR/cnc_mplib_diff

echo "==> compiling W95TRACE differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/w95trace -Icpp/measure_stubs -isystem cpp/win32shim cpp/harness/w95trace_diff.cpp cpp/extracted/w95trace/w95trace.cpp cpp/extracted/w95trace/w95tracestub.cpp rust/target/release/libcnc_w95trace.a -lpthread -ldl -lm -o $BIN_DIR/cnc_w95trace_diff
defer_run "==> running W95TRACE" $BIN_DIR/cnc_w95trace_diff

echo "==> compiling XPIPE differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/xpipe -isystem cpp/win32shim cpp/harness/xpipe_diff.cpp cpp/extracted/xpipe/xpipe.cpp cpp/extracted/xpipe/pipe.cpp cpp/extracted/xpipe/buff.cpp rust/target/release/libcnc_xpipe.a -lpthread -ldl -lm -o $BIN_DIR/cnc_xpipe_diff
defer_run "==> running XPIPE" $BIN_DIR/cnc_xpipe_diff

echo "==> compiling Init differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/init -isystem cpp/win32shim cpp/harness/init_diff.cpp cpp/extracted/init/init.cpp cpp/extracted/init/initstub.cpp rust/target/release/libcnc_init.a -lpthread -ldl -lm -o $BIN_DIR/cnc_init_diff
defer_run "==> running Init" $BIN_DIR/cnc_init_diff

echo "==> compiling Init (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/init_td -isystem cpp/win32shim cpp/harness/init_td_diff.cpp cpp/extracted/init_td/init_td.cpp cpp/extracted/init_td/initstub.cpp rust/target/release/libcnc_init_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_init_td_diff
defer_run "==> running Init (Tiberian Dawn)" $BIN_DIR/cnc_init_td_diff

echo "==> compiling Team differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/team -isystem cpp/win32shim cpp/harness/team_diff.cpp cpp/extracted/team/team.cpp cpp/extracted/team/teamstub.cpp rust/target/release/libcnc_team.a -lpthread -ldl -lm -o $BIN_DIR/cnc_team_diff
defer_run "==> running Team" $BIN_DIR/cnc_team_diff

echo "==> compiling Team (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -mms-bitfields -DTRUE_FALSE_DEFINED -Icpp/extracted/team_td -isystem cpp/win32shim cpp/harness/team_td_diff.cpp cpp/extracted/team_td/team_td.cpp cpp/extracted/team_td/teamstub.cpp rust/target/release/libcnc_team_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_team_td_diff
defer_run "==> running Team (Tiberian Dawn)" $BIN_DIR/cnc_team_td_diff

echo "==> compiling NetDlg differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/netdlg -isystem cpp/win32shim cpp/harness/netdlg_diff.cpp cpp/extracted/netdlg/netdlg.cpp rust/target/release/libcnc_netdlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_netdlg_diff
defer_run "==> running NetDlg" $BIN_DIR/cnc_netdlg_diff

echo "==> compiling NetDlg (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -Icpp/extracted/netdlg_td -isystem cpp/win32shim cpp/harness/netdlg_td_diff.cpp cpp/extracted/netdlg_td/netdlgstub_td.cpp rust/target/release/libcnc_netdlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_netdlg_td_diff
defer_run "==> running NetDlg (Tiberian Dawn)" $BIN_DIR/cnc_netdlg_td_diff

echo "==> compiling Tcpip differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/tcpip cpp/harness/tcpip_diff.cpp cpp/extracted/tcpip/tcpip.cpp cpp/extracted/tcpip/tcpipstub.cpp rust/target/release/libcnc_tcpip.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tcpip_diff
defer_run "==> running Tcpip" $BIN_DIR/cnc_tcpip_diff

echo "==> compiling Tcpip (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/tcpip_td cpp/harness/tcpip_td_diff.cpp cpp/extracted/tcpip_td/tcpip.cpp cpp/extracted/tcpip_td/tcpipstub.cpp rust/target/release/libcnc_tcpip_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tcpip_td_diff
defer_run "==> running Tcpip (Tiberian Dawn)" $BIN_DIR/cnc_tcpip_td_diff

echo "==> compiling Internet differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/internet cpp/harness/internet_diff.cpp cpp/extracted/internet/internet.cpp cpp/extracted/internet/internetstub.cpp rust/target/release/libcnc_internet.a -lpthread -ldl -lm -o $BIN_DIR/cnc_internet_diff
defer_run "==> running Internet" $BIN_DIR/cnc_internet_diff

echo "==> compiling Internet (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -ftrivial-auto-var-init=zero -Icpp/extracted/internet_td cpp/harness/internet_td_diff.cpp cpp/extracted/internet_td/internet.cpp cpp/extracted/internet_td/internetstub.cpp rust/target/release/libcnc_internet_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_internet_td_diff
defer_run "==> running Internet (Tiberian Dawn)" $BIN_DIR/cnc_internet_td_diff

echo "==> compiling NullDlg differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/nulldlg -isystem cpp/win32shim cpp/harness/nulldlg_diff.cpp cpp/extracted/nulldlg/nulldlg.cpp rust/target/release/libcnc_nulldlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_nulldlg_diff
defer_run "==> running NullDlg" $BIN_DIR/cnc_nulldlg_diff

echo "==> compiling NullDlg (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/nulldlg_td -isystem cpp/win32shim cpp/harness/nulldlg_td_diff.cpp cpp/extracted/nulldlg_td/nulldlg_td.cpp cpp/extracted/nulldlg_td/nulldlgtdstub.cpp rust/target/release/libcnc_nulldlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_nulldlg_td_diff
defer_run "==> running NullDlg (Tiberian Dawn)" $BIN_DIR/cnc_nulldlg_td_diff

echo "==> compiling Display differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/display -isystem cpp/win32shim cpp/harness/display_diff.cpp cpp/extracted/display/display.cpp cpp/extracted/display/displaystub.cpp rust/target/release/libcnc_display.a -lpthread -ldl -lm -o $BIN_DIR/cnc_display_diff
defer_run "==> running Display" $BIN_DIR/cnc_display_diff

echo "==> compiling Display (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/display_td -isystem cpp/win32shim cpp/harness/display_td_diff.cpp cpp/extracted/display_td/display_td.cpp cpp/extracted/display_td/displaystub.cpp rust/target/release/libcnc_display_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_display_td_diff
defer_run "==> running Display (Tiberian Dawn)" $BIN_DIR/cnc_display_td_diff

echo "==> compiling Scenario differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/scenario -isystem cpp/win32shim cpp/harness/scenario_diff.cpp cpp/extracted/scenario/scenario.cpp cpp/extracted/scenario/scenstub.cpp cpp/extracted/scenario/fixed.cpp rust/target/release/libcnc_scenario.a -lpthread -ldl -lm -o $BIN_DIR/cnc_scenario_diff
defer_run "==> running Scenario" $BIN_DIR/cnc_scenario_diff

echo "==> compiling Scenario (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/scenario_td -isystem cpp/win32shim cpp/harness/scenario_td_diff.cpp cpp/extracted/scenario_td/scenario.cpp cpp/extracted/scenario_td/scenstub.cpp rust/target/release/libcnc_scenario_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_scenario_td_diff
defer_run "==> running Scenario (Tiberian Dawn)" $BIN_DIR/cnc_scenario_td_diff

echo "==> compiling Object (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/object_td -isystem cpp/win32shim cpp/harness/object_td_diff.cpp cpp/extracted/object_td/object.cpp cpp/extracted/object_td/objectstub.cpp rust/target/release/libcnc_object_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_object_td_diff
defer_run "==> running Object (Tiberian Dawn)" $BIN_DIR/cnc_object_td_diff

echo "==> compiling MonoClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/monoc_td -isystem cpp/win32shim cpp/harness/monoc_td_diff.cpp cpp/extracted/monoc_td/monoc.cpp cpp/extracted/monoc_td/monocstub.cpp rust/target/release/libcnc_monoc_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_monoc_td_diff
defer_run "==> running MonoClass (Tiberian Dawn)" $BIN_DIR/cnc_monoc_td_diff

echo "==> compiling RawFile (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/rawfile_td -isystem cpp/win32shim cpp/harness/rawfile_td_diff.cpp cpp/extracted/rawfile_td/rawfile.cpp rust/target/release/libcnc_rawfile_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_rawfile_td_diff
defer_run "==> running RawFile (Tiberian Dawn)" $BIN_DIR/cnc_rawfile_td_diff

echo "==> compiling Vessel differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/vessel -isystem cpp/win32shim cpp/harness/vessel_diff.cpp cpp/extracted/vessel/vessel.cpp cpp/extracted/vessel/vesselstub.cpp rust/target/release/libcnc_vessel.a -lpthread -ldl -lm -o $BIN_DIR/cnc_vessel_diff
defer_run "==> running Vessel" $BIN_DIR/cnc_vessel_diff

echo "==> compiling WSPIPX differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/wspipx -isystem cpp/win32shim cpp/harness/wspipx_diff.cpp cpp/extracted/wspipx/wspipx.cpp cpp/extracted/wspipx/wspipxstub.cpp rust/target/release/libcnc_wspipx.a -lpthread -ldl -lm -o $BIN_DIR/cnc_wspipx_diff
defer_run "==> running WSPIPX" $BIN_DIR/cnc_wspipx_diff

echo "==> compiling TEvent differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/tevent -isystem cpp/win32shim cpp/harness/tevent_diff.cpp cpp/extracted/tevent/tevent.cpp cpp/extracted/tevent/teventstub.cpp rust/target/release/libcnc_tevent.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tevent_diff
defer_run "==> running TEvent" $BIN_DIR/cnc_tevent_diff

echo "==> compiling TAction differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/taction -isystem cpp/win32shim cpp/harness/taction_diff.cpp cpp/extracted/taction/taction.cpp cpp/extracted/taction/tactionstub.cpp rust/target/release/libcnc_taction.a -lpthread -ldl -lm -o $BIN_DIR/cnc_taction_diff
defer_run "==> running TAction" $BIN_DIR/cnc_taction_diff

echo "==> compiling Vortex differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/vortex -isystem cpp/win32shim cpp/harness/vortex_diff.cpp cpp/extracted/vortex/vortex.cpp cpp/extracted/vortex/vortexstub.cpp rust/target/release/libcnc_vortex.a -lpthread -ldl -lm -o $BIN_DIR/cnc_vortex_diff
defer_run "==> running Vortex" $BIN_DIR/cnc_vortex_diff

echo "==> compiling MCI Movie differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mcimovie -isystem cpp/win32shim cpp/harness/mcimovie_diff.cpp cpp/extracted/mcimovie/mcimovie.cpp cpp/extracted/mcimovie/mcimoviestub.cpp rust/target/release/libcnc_mcimovie.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mcimovie_diff
defer_run "==> running MCI Movie" $BIN_DIR/cnc_mcimovie_diff

echo "==> compiling MCI differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mci -isystem cpp/win32shim cpp/harness/mci_diff.cpp cpp/extracted/mci/mci.cpp cpp/extracted/mci/mcistub.cpp rust/target/release/libcnc_mci.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mci_diff
defer_run "==> running MCI" $BIN_DIR/cnc_mci_diff

echo "==> compiling INI Code differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/inicode -isystem cpp/win32shim cpp/harness/inicode_diff.cpp cpp/extracted/inicode/inicode.cpp cpp/extracted/inicode/inicodestub.cpp rust/target/release/libcnc_inicode.a -lpthread -ldl -lm -o $BIN_DIR/cnc_inicode_diff
defer_run "==> running INI Code" $BIN_DIR/cnc_inicode_diff

echo "==> compiling Queue (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/queue -isystem cpp/win32shim cpp/harness/queue_diff.cpp cpp/extracted/queue/queue.cpp cpp/extracted/queue/queuestub.cpp rust/target/release/libcnc_queue.a -lpthread -ldl -lm -o $BIN_DIR/cnc_queue_diff
defer_run "==> running Queue (Red Alert)" $BIN_DIR/cnc_queue_diff

echo "==> compiling Queue (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/queue_td -isystem cpp/win32shim cpp/harness/queue_td_diff.cpp cpp/extracted/queue_td/queue.cpp cpp/extracted/queue_td/queuestub.cpp rust/target/release/libcnc_queue_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_queue_td_diff
defer_run "==> running Queue (Tiberian Dawn)" $BIN_DIR/cnc_queue_td_diff

echo "==> compiling MAPEDSEL differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapedsel -isystem cpp/win32shim cpp/harness/mapedsel_diff.cpp cpp/extracted/mapedsel/mapedsel.cpp cpp/extracted/mapedsel/mapedselstub.cpp rust/target/release/libcnc_mapedsel.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedsel_diff
defer_run "==> running MAPEDSEL" $BIN_DIR/cnc_mapedsel_diff

echo "==> compiling MPGSET differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mpgset -isystem cpp/win32shim cpp/harness/mpgset_diff.cpp cpp/extracted/mpgset/mpgset.cpp cpp/extracted/mpgset/mpgsetstub.cpp rust/target/release/libcnc_mpgset.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mpgset_diff
defer_run "==> running MPGSET" $BIN_DIR/cnc_mpgset_diff

echo "==> compiling Conquer differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/conquer -isystem cpp/win32shim cpp/harness/conquer_diff.cpp cpp/extracted/conquer/conquer.cpp cpp/extracted/conquer/conquerstub.cpp rust/target/release/libcnc_conquer.a -lpthread -ldl -lm -o $BIN_DIR/cnc_conquer_diff
defer_run "==> running Conquer" $BIN_DIR/cnc_conquer_diff

echo "==> compiling Conquer (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/conquer_td -isystem cpp/win32shim cpp/harness/conquer_td_diff.cpp cpp/extracted/conquer_td/conquer_td.cpp cpp/extracted/conquer_td/conquer_tdstub.cpp rust/target/release/libcnc_conquer_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_conquer_td_diff
defer_run "==> running Conquer (Tiberian Dawn)" $BIN_DIR/cnc_conquer_td_diff

echo "==> compiling MAPEDTM differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapedtm -isystem cpp/win32shim cpp/harness/mapedtm_diff.cpp cpp/extracted/mapedtm/mapedtm.cpp cpp/extracted/mapedtm/mapedtmstub.cpp rust/target/release/libcnc_mapedtm.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedtm_diff
defer_run "==> running MAPEDTM" $BIN_DIR/cnc_mapedtm_diff

echo "==> compiling TENMGR differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/tenmgr -isystem cpp/win32shim cpp/harness/tenmgr_diff.cpp cpp/extracted/tenmgr/tenmgr.cpp cpp/extracted/tenmgr/tenmgrstub.cpp rust/target/release/libcnc_tenmgr.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tenmgr_diff
defer_run "==> running TENMGR" $BIN_DIR/cnc_tenmgr_diff

echo "==> compiling Foot (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/foot_td -isystem cpp/win32shim cpp/harness/foot_td_diff.cpp cpp/extracted/foot_td/foot.cpp cpp/extracted/foot_td/footstub.cpp rust/target/release/libcnc_foot_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_foot_td_diff
defer_run "==> running Foot (Tiberian Dawn)" $BIN_DIR/cnc_foot_td_diff

echo "==> compiling Foot (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/foot -isystem cpp/win32shim cpp/harness/foot_diff.cpp cpp/extracted/foot/foot.cpp cpp/extracted/foot/footstub.cpp rust/target/release/libcnc_foot.a -lpthread -ldl -lm -o $BIN_DIR/cnc_foot_diff
defer_run "==> running Foot (Red Alert)" $BIN_DIR/cnc_foot_diff

echo "==> compiling Drive (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/drive_td -isystem cpp/win32shim cpp/harness/drive_td_diff.cpp cpp/extracted/drive_td/drive.cpp cpp/extracted/drive_td/drivestub.cpp rust/target/release/libcnc_drive_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_drive_td_diff
defer_run "==> running Drive (Tiberian Dawn)" $BIN_DIR/cnc_drive_td_diff

echo "==> compiling Drive (Red Alert) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/drive -isystem cpp/win32shim cpp/harness/drive_diff.cpp cpp/extracted/drive/drive.cpp cpp/extracted/drive/drivestub.cpp rust/target/release/libcnc_drive.a -lpthread -ldl -lm -o $BIN_DIR/cnc_drive_diff
defer_run "==> running Drive (Red Alert)" $BIN_DIR/cnc_drive_diff

echo "==> compiling MiscAsm differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/miscasm -isystem cpp/win32shim cpp/harness/miscasm_diff.cpp cpp/extracted/miscasm/miscasm.cpp cpp/extracted/miscasm/miscasmstub.cpp rust/target/release/libcnc_miscasm.a -lpthread -ldl -lm -o $BIN_DIR/cnc_miscasm_diff
defer_run "==> running MiscAsm" $BIN_DIR/cnc_miscasm_diff

echo "==> compiling MiscAsm (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/miscasm_td -isystem cpp/win32shim cpp/harness/miscasm_td_diff.cpp cpp/extracted/miscasm_td/miscasm_td.cpp cpp/extracted/miscasm_td/miscasmtdstub.cpp rust/target/release/libcnc_miscasm_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_miscasm_td_diff
defer_run "==> running MiscAsm (Tiberian Dawn)" $BIN_DIR/cnc_miscasm_td_diff

echo "==> compiling MapEdSel (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedsel_td -isystem cpp/win32shim cpp/harness/mapedsel_td_diff.cpp cpp/extracted/mapedsel_td/mapedsel_td.cpp cpp/extracted/mapedsel_td/mapedseltdstub.cpp rust/target/release/libcnc_mapedsel_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedsel_td_diff
defer_run "==> running MapEdSel TD" $BIN_DIR/cnc_mapedsel_td_diff

echo "==> compiling Session differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/session -isystem cpp/win32shim cpp/harness/session_diff.cpp cpp/extracted/session/session.cpp cpp/extracted/session/sessionstub.cpp rust/target/release/libcnc_session.a -lpthread -ldl -lm -o $BIN_DIR/cnc_session_diff
defer_run "==> running Session" $BIN_DIR/cnc_session_diff

echo "==> compiling MapEdPlc differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapedplc -isystem cpp/win32shim cpp/harness/mapedplc_diff.cpp cpp/extracted/mapedplc/mapedplc.cpp cpp/extracted/mapedplc/mapedplcstub.cpp rust/target/release/libcnc_mapedplc.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedplc_diff
defer_run "==> running MapEdPlc" $BIN_DIR/cnc_mapedplc_diff

echo "==> compiling BuffGlbl (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/buffglbl_w32 -isystem cpp/win32shim cpp/harness/buffglbl_w32_diff.cpp cpp/extracted/buffglbl_w32/buffglbl.cpp rust/target/release/libcnc_buffglbl_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_buffglbl_w32_diff
defer_run "==> running BuffGlbl (WIN32LIB)" $BIN_DIR/cnc_buffglbl_w32_diff

echo "==> compiling DrawRect (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/drawrect_w32 -isystem cpp/win32shim cpp/harness/drawrect_w32_diff.cpp cpp/extracted/drawrect_w32/drawrect.cpp cpp/extracted/drawrect_w32/drawrectstub.cpp rust/target/release/libcnc_drawrect_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_drawrect_w32_diff
defer_run "==> running DrawRect (WIN32LIB)" $BIN_DIR/cnc_drawrect_w32_diff

echo "==> compiling Delay (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/delay_w32 -isystem cpp/win32shim cpp/harness/delay_w32_diff.cpp cpp/extracted/delay_w32/delay.cpp cpp/extracted/delay_w32/delaystub.cpp rust/target/release/libcnc_delay_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_delay_w32_diff
defer_run "==> running Delay (WIN32LIB)" $BIN_DIR/cnc_delay_w32_diff

echo "==> compiling SetFont (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/set_font_w32 -isystem cpp/win32shim cpp/harness/set_font_w32_diff.cpp cpp/extracted/set_font_w32/set_font.cpp cpp/extracted/set_font_w32/set_fontstub.cpp rust/target/release/libcnc_set_font_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_set_font_w32_diff
defer_run "==> running SetFont (WIN32LIB)" $BIN_DIR/cnc_set_font_w32_diff

echo "==> compiling DipTabL (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/diptabl_w32 -isystem cpp/win32shim cpp/harness/diptabl_w32_diff.cpp cpp/extracted/diptabl_w32/diptabl.cpp rust/target/release/libcnc__diptabl_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc__diptabl_w32_diff
defer_run "==> running DipTabL (WIN32LIB)" $BIN_DIR/cnc__diptabl_w32_diff

echo "==> compiling TimerDown (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/timerdwn_w32 -isystem cpp/win32shim cpp/harness/timerdwn_w32_diff.cpp cpp/extracted/timerdwn_w32/timerdwn.cpp cpp/extracted/timerdwn_w32/timerdwnstub.cpp rust/target/release/libcnc_timerdwn_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_timerdwn_w32_diff
defer_run "==> running TimerDown (WIN32LIB)" $BIN_DIR/cnc_timerdwn_w32_diff

echo "==> compiling Buffer (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/buffer_w32 -isystem cpp/win32shim cpp/harness/buffer_w32_diff.cpp cpp/extracted/buffer_w32/buffer.cpp rust/target/release/libcnc_buffer_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_buffer_w32_diff
defer_run "==> running Buffer (WIN32LIB)" $BIN_DIR/cnc_buffer_w32_diff

echo "==> compiling Timer (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/timer_w32 -isystem cpp/win32shim cpp/harness/timer_w32_diff.cpp cpp/extracted/timer_w32/timer.cpp cpp/extracted/timer_w32/timerstub.cpp rust/target/release/libcnc_timer_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_timer_w32_diff
defer_run "==> running Timer (WIN32LIB)" $BIN_DIR/cnc_timer_w32_diff

echo "==> compiling Alloc (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/alloc_w32 -isystem cpp/win32shim cpp/harness/alloc_w32_diff.cpp cpp/extracted/alloc_w32/alloc.cpp rust/target/release/libcnc_alloc_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_alloc_w32_diff
defer_run "==> running Alloc (WIN32LIB)" $BIN_DIR/cnc_alloc_w32_diff

echo "==> compiling GetShape (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/getshape_w32 -isystem cpp/win32shim cpp/harness/getshape_w32_diff.cpp cpp/extracted/getshape_w32/getshape.cpp rust/target/release/libcnc_getshape_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_getshape_w32_diff
defer_run "==> running GetShape (WIN32LIB)" $BIN_DIR/cnc_getshape_w32_diff

echo "==> compiling Palette (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/palette_w32 -isystem cpp/win32shim cpp/harness/palette_w32_diff.cpp cpp/extracted/palette_w32/palette.cpp cpp/extracted/palette_w32/palettestub.cpp rust/target/release/libcnc_palette_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_palette_w32_diff
defer_run "==> running Palette (WIN32LIB)" $BIN_DIR/cnc_palette_w32_diff

echo "==> compiling Load (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/load_w32 -isystem cpp/win32shim cpp/harness/load_w32_diff.cpp cpp/extracted/load_w32/load.cpp cpp/extracted/load_w32/loadstub.cpp rust/target/release/libcnc_load_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_load_w32_diff
defer_run "==> running Load (WIN32LIB)" $BIN_DIR/cnc_load_w32_diff

echo "==> compiling WritePCX (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/writepcx_w32 -isystem cpp/win32shim cpp/harness/writepcx_w32_diff.cpp cpp/extracted/writepcx_w32/writepcx.cpp cpp/extracted/writepcx_w32/writepcxstub.cpp rust/target/release/libcnc_writepcx_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_writepcx_w32_diff
defer_run "==> running WritePCX (WIN32LIB)" $BIN_DIR/cnc_writepcx_w32_diff

echo "==> compiling IFF (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero -DTRUE_FALSE_DEFINED -Icpp/extracted/iff_w32 -isystem cpp/win32shim cpp/harness/iff_w32_diff.cpp cpp/extracted/iff_w32/iff.cpp cpp/extracted/iff_w32/iffstub.cpp rust/target/release/libcnc_iff_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_iff_w32_diff
defer_run "==> running IFF (WIN32LIB)" $BIN_DIR/cnc_iff_w32_diff

echo "==> compiling Dipthong (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/dipthong_w32 -isystem cpp/win32shim cpp/harness/dipthong_w32_diff.cpp cpp/extracted/dipthong_w32/dipthong.cpp cpp/extracted/dipthong_w32/dipthongstub.cpp rust/target/release/libcnc_dipthong_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dipthong_w32_diff
defer_run "==> running Dipthong (WIN32LIB)" $BIN_DIR/cnc_dipthong_w32_diff

echo "==> compiling IconSet (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/iconset_w32 -isystem cpp/win32shim cpp/harness/iconset_w32_diff.cpp cpp/extracted/iconset_w32/iconset.cpp cpp/extracted/iconset_w32/iconsetstub.cpp rust/target/release/libcnc_iconset_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_iconset_w32_diff
defer_run "==> running IconSet (WIN32LIB)" $BIN_DIR/cnc_iconset_w32_diff

echo "==> compiling BuffGlbl (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/buffglbl_w32_td -isystem cpp/win32shim cpp/harness/buffglbl_w32_td_diff.cpp cpp/extracted/buffglbl_w32_td/buffglbl.cpp rust/target/release/libcnc_buffglbl_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_buffglbl_w32_td_diff
defer_run "==> running BuffGlbl (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_buffglbl_w32_td_diff

echo "==> compiling DrawRect (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/drawrect_w32_td -isystem cpp/win32shim cpp/harness/drawrect_w32_td_diff.cpp cpp/extracted/drawrect_w32_td/drawrect.cpp cpp/extracted/drawrect_w32_td/drawrectstub.cpp rust/target/release/libcnc_drawrect_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_drawrect_w32_td_diff
defer_run "==> running DrawRect (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_drawrect_w32_td_diff

echo "==> compiling SetFont (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/set_font_w32_td -isystem cpp/win32shim cpp/harness/set_font_w32_td_diff.cpp cpp/extracted/set_font_w32_td/set_font.cpp cpp/extracted/set_font_w32_td/set_fontstub.cpp rust/target/release/libcnc_set_font_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_set_font_w32_td_diff
defer_run "==> running Set_Font (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_set_font_w32_td_diff

echo "==> compiling DipTabL (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/diptabl_w32_td -isystem cpp/win32shim cpp/harness/diptabl_w32_td_diff.cpp cpp/extracted/diptabl_w32_td/diptabl.cpp rust/target/release/libcnc__diptabl_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc__diptabl_w32_td_diff
defer_run "==> running Diptabl (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc__diptabl_w32_td_diff

echo "==> compiling TimerDown (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/timerdwn_w32_td -isystem cpp/win32shim cpp/harness/timerdwn_w32_td_diff.cpp cpp/extracted/timerdwn_w32_td/timerdwn.cpp cpp/extracted/timerdwn_w32_td/timerdwnstub.cpp rust/target/release/libcnc_timerdwn_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_timerdwn_w32_td_diff
defer_run "==> running TimerDwn (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_timerdwn_w32_td_diff

echo "==> compiling Buffer (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/buffer_w32_td -isystem cpp/win32shim cpp/harness/buffer_w32_td_diff.cpp cpp/extracted/buffer_w32_td/buffer.cpp rust/target/release/libcnc_buffer_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_buffer_w32_td_diff
defer_run "==> running Buffer (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_buffer_w32_td_diff

echo "==> compiling Timer (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/timer_w32_td -isystem cpp/win32shim cpp/harness/timer_w32_td_diff.cpp cpp/extracted/timer_w32_td/timer.cpp cpp/extracted/timer_w32_td/timerstub.cpp rust/target/release/libcnc_timer_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_timer_w32_td_diff
defer_run "==> running Timer (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_timer_w32_td_diff

echo "==> compiling Alloc (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/alloc_w32_td -isystem cpp/win32shim cpp/harness/alloc_w32_td_diff.cpp cpp/extracted/alloc_w32_td/alloc.cpp rust/target/release/libcnc_alloc_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_alloc_w32_td_diff
defer_run "==> running Alloc (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_alloc_w32_td_diff

echo "==> compiling GetShape (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/getshape_w32_td -isystem cpp/win32shim cpp/harness/getshape_w32_td_diff.cpp cpp/extracted/getshape_w32_td/getshape.cpp rust/target/release/libcnc_getshape_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_getshape_w32_td_diff
defer_run "==> running GetShape (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_getshape_w32_td_diff

echo "==> compiling Palette (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/palette_w32_td -isystem cpp/win32shim cpp/harness/palette_w32_td_diff.cpp cpp/extracted/palette_w32_td/palette.cpp cpp/extracted/palette_w32_td/palettestub.cpp rust/target/release/libcnc_palette_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_palette_w32_td_diff
defer_run "==> running Palette (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_palette_w32_td_diff

echo "==> compiling Load (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/load_w32_td -isystem cpp/win32shim cpp/harness/load_w32_td_diff.cpp cpp/extracted/load_w32_td/load.cpp cpp/extracted/load_w32_td/loadstub.cpp rust/target/release/libcnc_load_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_load_w32_td_diff
defer_run "==> running Load (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_load_w32_td_diff

echo "==> compiling WritePCX (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/writepcx_w32_td -isystem cpp/win32shim cpp/harness/writepcx_w32_td_diff.cpp cpp/extracted/writepcx_w32_td/writepcx.cpp cpp/extracted/writepcx_w32_td/writepcxstub.cpp rust/target/release/libcnc_writepcx_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_writepcx_w32_td_diff
defer_run "==> running WritePCX (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_writepcx_w32_td_diff

echo "==> compiling IFF (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero -DTRUE_FALSE_DEFINED -Icpp/extracted/iff_w32_td -isystem cpp/win32shim cpp/harness/iff_w32_td_diff.cpp cpp/extracted/iff_w32_td/iff.cpp cpp/extracted/iff_w32_td/iffstub.cpp rust/target/release/libcnc_iff_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_iff_w32_td_diff
defer_run "==> running IFF (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_iff_w32_td_diff

echo "==> compiling Dipthong (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/dipthong_w32_td -isystem cpp/win32shim cpp/harness/dipthong_w32_td_diff.cpp cpp/extracted/dipthong_w32_td/dipthong.cpp cpp/extracted/dipthong_w32_td/dipthongstub.cpp rust/target/release/libcnc_dipthong_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dipthong_w32_td_diff
defer_run "==> running Dipthong (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_dipthong_w32_td_diff

echo "==> compiling IconSet (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/iconset_w32_td -isystem cpp/win32shim cpp/harness/iconset_w32_td_diff.cpp cpp/extracted/iconset_w32_td/iconset.cpp cpp/extracted/iconset_w32_td/iconsetstub.cpp rust/target/release/libcnc_iconset_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_iconset_w32_td_diff
defer_run "==> running IconSet (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_iconset_w32_td_diff

echo "==> compiling Font (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/font_w32_td -isystem cpp/win32shim cpp/harness/font_w32_td_diff.cpp cpp/extracted/font_w32_td/font.cpp cpp/extracted/font_w32_td/fontstub.cpp rust/target/release/libcnc_font_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_font_w32_td_diff
defer_run "==> running Font (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_font_w32_td_diff

echo "==> compiling LoadPal (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/loadpal_w32_td -isystem cpp/win32shim cpp/harness/loadpal_w32_td_diff.cpp cpp/extracted/loadpal_w32_td/loadpal.cpp cpp/extracted/loadpal_w32_td/loadpalstub.cpp rust/target/release/libcnc_loadpal_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_loadpal_w32_td_diff
defer_run "==> running LoadPal (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_loadpal_w32_td_diff

echo "==> compiling RegionSz (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/regionsz_w32_td -isystem cpp/win32shim cpp/harness/regionsz_w32_td_diff.cpp cpp/extracted/regionsz_w32_td/regionsz.cpp rust/target/release/libcnc_regionsz_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_regionsz_w32_td_diff
defer_run "==> running RegionSz (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_regionsz_w32_td_diff

echo "==> compiling NewDel (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/newdel_w32_td -isystem cpp/win32shim cpp/harness/newdel_w32_td_diff.cpp cpp/extracted/newdel_w32_td/newdel.cpp cpp/extracted/newdel_w32_td/newdelstub.cpp rust/target/release/libcnc_newdel_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_newdel_w32_td_diff
defer_run "==> running NewDel (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_newdel_w32_td_diff

echo "==> compiling MorphPal (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/morphpal_w32_td -isystem cpp/win32shim cpp/harness/morphpal_w32_td_diff.cpp cpp/extracted/morphpal_w32_td/morphpal.cpp cpp/extracted/morphpal_w32_td/morphpalstub.cpp rust/target/release/libcnc_morphpal_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_morphpal_w32_td_diff
defer_run "==> running MorphPal (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_morphpal_w32_td_diff

echo "==> compiling Keyboard (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/keyboard_w32_td -isystem cpp/win32shim cpp/harness/keyboard_w32_td_diff.cpp cpp/extracted/keyboard_w32_td/keyboard.cpp cpp/extracted/keyboard_w32_td/keyboardstub.cpp rust/target/release/libcnc_keyboard_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_keyboard_w32_td_diff
defer_run "==> running Keyboard (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_keyboard_w32_td_diff

echo "==> compiling MapEdit differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapedit -isystem cpp/win32shim cpp/harness/mapedit_diff.cpp cpp/extracted/mapedit/mapedit.cpp cpp/extracted/mapedit/mapeditstub.cpp rust/target/release/libcnc_mapedit.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedit_diff
defer_run "==> running MapEdit" $BIN_DIR/cnc_mapedit_diff

echo "==> compiling MapEdPlc (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedplc_td -isystem cpp/win32shim cpp/harness/mapedplc_td_diff.cpp cpp/extracted/mapedplc_td/mapedplc_td.cpp cpp/extracted/mapedplc_td/mapedplctdstub.cpp rust/target/release/libcnc_mapedplc_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedplc_td_diff
defer_run "==> running MapEdPlc TD" $BIN_DIR/cnc_mapedplc_td_diff

echo "==> compiling Mem (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mem_w32_td -isystem cpp/win32shim cpp/harness/mem_w32_td_diff.cpp cpp/extracted/mem_w32_td/mem.cpp cpp/extracted/mem_w32_td/memstub.cpp rust/target/release/libcnc_mem_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mem_w32_td_diff
defer_run "==> running Mem (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_mem_w32_td_diff

echo "==> compiling WSA (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/wsa_w32_td -isystem cpp/win32shim cpp/harness/wsa_w32_td_diff.cpp cpp/extracted/wsa_w32_td/wsa.cpp cpp/extracted/wsa_w32_td/wsastub.cpp rust/target/release/libcnc_wsa_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_wsa_w32_td_diff
defer_run "==> running WSA (Tiberian Dawn WIN32LIB)" $BIN_DIR/cnc_wsa_w32_td_diff

echo "==> compiling GBuffer (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gbuffer_w32 -isystem cpp/win32shim cpp/harness/gbuffer_w32_diff.cpp cpp/extracted/gbuffer_w32/gbuffer.cpp cpp/extracted/gbuffer_w32/gbufferstub.cpp rust/target/release/libcnc_gbuffer_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gbuffer_w32_diff
defer_run "==> running GBuffer (WIN32LIB)" $BIN_DIR/cnc_gbuffer_w32_diff

echo "==> compiling Font (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/font_w32 -isystem cpp/win32shim cpp/harness/font_w32_diff.cpp cpp/extracted/font_w32/font.cpp cpp/extracted/font_w32/fontstub.cpp rust/target/release/libcnc_font_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_font_w32_diff
defer_run "==> running Font (WIN32LIB)" $BIN_DIR/cnc_font_w32_diff

echo "==> compiling IRAndom (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/irandom_w32 -isystem cpp/win32shim cpp/harness/irandom_w32_diff.cpp cpp/extracted/irandom_w32/irandom.cpp rust/target/release/libcnc_irandom_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_irandom_w32_diff
defer_run "==> running IRAndom (WIN32LIB)" $BIN_DIR/cnc_irandom_w32_diff

echo "==> compiling TimerIni (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/timerini_w32 -isystem cpp/win32shim cpp/harness/timerini_w32_diff.cpp cpp/extracted/timerini_w32/timerini.cpp cpp/extracted/timerini_w32/timerinistub.cpp rust/target/release/libcnc_timerini_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_timerini_w32_diff
defer_run "==> running TimerIni (WIN32LIB)" $BIN_DIR/cnc_timerini_w32_diff

echo "==> compiling MouseWW (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mouseww_w32 -isystem cpp/win32shim cpp/harness/mouseww_w32_diff.cpp cpp/extracted/mouseww_w32/mouseww.cpp cpp/extracted/mouseww_w32/mousewwstub.cpp rust/target/release/libcnc_mouseww_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mouseww_w32_diff
defer_run "==> running MouseWW (WIN32LIB)" $BIN_DIR/cnc_mouseww_w32_diff

echo "==> compiling Windows (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/windows_w32 -isystem cpp/win32shim cpp/harness/windows_w32_diff.cpp cpp/extracted/windows_w32/windows.cpp cpp/extracted/windows_w32/windowsstub.cpp rust/target/release/libcnc_windows_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_windows_w32_diff
defer_run "==> running Windows (WIN32LIB)" $BIN_DIR/cnc_windows_w32_diff

echo "==> compiling DDraw (WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ddraw_w32 -isystem cpp/win32shim cpp/harness/ddraw_w32_diff.cpp cpp/extracted/ddraw_w32/ddraw.cpp cpp/extracted/ddraw_w32/ddrawstub.cpp rust/target/release/libcnc_ddraw_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ddraw_w32_diff
defer_run "==> running DDraw (WIN32LIB)" $BIN_DIR/cnc_ddraw_w32_diff

echo "==> compiling IRAndom (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/irandom_w32_td -isystem cpp/win32shim cpp/harness/irandom_w32_td_diff.cpp cpp/extracted/irandom_w32_td/irandom.cpp rust/target/release/libcnc_irandom_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_irandom_w32_td_diff
defer_run "==> running IRAndom TD" $BIN_DIR/cnc_irandom_w32_td_diff

echo "==> compiling TimerIni (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/timerini_w32_td -isystem cpp/win32shim cpp/harness/timerini_w32_td_diff.cpp cpp/extracted/timerini_w32_td/timerini.cpp cpp/extracted/timerini_w32_td/timerinistub.cpp rust/target/release/libcnc_timerini_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_timerini_w32_td_diff
defer_run "==> running TimerIni TD" $BIN_DIR/cnc_timerini_w32_td_diff

echo "==> compiling GBuffer (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gbuffer_w32_td -isystem cpp/win32shim cpp/harness/gbuffer_w32_td_diff.cpp cpp/extracted/gbuffer_w32_td/gbuffer.cpp cpp/extracted/gbuffer_w32_td/gbufferstub.cpp rust/target/release/libcnc_gbuffer_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gbuffer_w32_td_diff
defer_run "==> running GBuffer TD" $BIN_DIR/cnc_gbuffer_w32_td_diff

echo "==> compiling Windows (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/windows_w32_td -isystem cpp/win32shim cpp/harness/windows_w32_td_diff.cpp cpp/extracted/windows_w32_td/windows.cpp cpp/extracted/windows_w32_td/windowsstub.cpp rust/target/release/libcnc_windows_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_windows_w32_td_diff
defer_run "==> running Windows TD" $BIN_DIR/cnc_windows_w32_td_diff

echo "==> compiling DDraw (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ddraw_w32_td -isystem cpp/win32shim cpp/harness/ddraw_w32_td_diff.cpp cpp/extracted/ddraw_w32_td/ddraw.cpp cpp/extracted/ddraw_w32_td/ddrawstub.cpp rust/target/release/libcnc_ddraw_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ddraw_w32_td_diff
defer_run "==> running DDraw TD" $BIN_DIR/cnc_ddraw_w32_td_diff

echo "==> compiling MouseWW (Tiberian Dawn WIN32LIB) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mouseww_w32_td -isystem cpp/win32shim cpp/harness/mouseww_w32_td_diff.cpp cpp/extracted/mouseww_w32_td/mouseww.cpp cpp/extracted/mouseww_w32_td/mousewwstub.cpp rust/target/release/libcnc_mouseww_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mouseww_w32_td_diff
defer_run "==> running MouseWW TD" $BIN_DIR/cnc_mouseww_w32_td_diff

echo "==> compiling DLLInterfaceEditor differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -Icpp/extracted/dllinterfaceeditor cpp/harness/dllinterfaceeditor_diff.cpp cpp/extracted/dllinterfaceeditor/dllinterfaceeditor.cpp cpp/extracted/dllinterfaceeditor/dllinterfaceeditorstub.cpp rust/target/release/libcnc_dllinterfaceeditor.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dllinterfaceeditor_diff
defer_run "==> running DLLInterfaceEditor" $BIN_DIR/cnc_dllinterfaceeditor_diff

echo "==> compiling DLLInterfaceEditor (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/dllinterfaceeditor_td cpp/harness/dllinterfaceeditor_td_diff.cpp cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditor_td.cpp cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditorstub_td.cpp rust/target/release/libcnc_dllinterfaceeditor_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dllinterfaceeditor_td_diff
defer_run "==> running DLLInterfaceEditor (Tiberian Dawn)" $BIN_DIR/cnc_dllinterfaceeditor_td_diff

echo "==> compiling MAPEDTM (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedtm_td -isystem cpp/win32shim cpp/harness/mapedtm_td_diff.cpp cpp/extracted/mapedtm_td/mapedtm_td.cpp cpp/extracted/mapedtm_td/mapedtmtdstub.cpp rust/target/release/libcnc_mapedtm_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedtm_td_diff
defer_run "==> running MAPEDTM_TD" $BIN_DIR/cnc_mapedtm_td_diff

echo "==> compiling MAPEDIT (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedit_td -isystem cpp/win32shim cpp/harness/mapedit_td_diff.cpp cpp/extracted/mapedit_td/mapedit_td.cpp cpp/extracted/mapedit_td/mapedittdstub.cpp rust/target/release/libcnc_mapedit_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapedit_td_diff
defer_run "==> running MAPEDIT_TD" $BIN_DIR/cnc_mapedit_td_diff

echo "==> compiling MAPEDDLG differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapeddlg -isystem cpp/win32shim cpp/harness/mapeddlg_diff.cpp cpp/extracted/mapeddlg/mapeddlg.cpp cpp/extracted/mapeddlg/mapeddlgstub.cpp rust/target/release/libcnc_mapeddlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapeddlg_diff
defer_run "==> running MAPEDDLG" $BIN_DIR/cnc_mapeddlg_diff

echo "==> compiling MAPEDDLG (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapeddlg_td -isystem cpp/win32shim cpp/harness/mapeddlg_td_diff.cpp cpp/extracted/mapeddlg_td/mapeddlg_td.cpp cpp/extracted/mapeddlg_td/mapeddlgtdstub.cpp rust/target/release/libcnc_mapeddlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mapeddlg_td_diff
defer_run "==> running MAPEDDLG_TD" $BIN_DIR/cnc_mapeddlg_td_diff

# ---- triple-review wiring: 65 previously unwired harnesses -------------------
# Each entry below was trial-compiled and run standalone before wiring;
# flags follow the twin/manual entry for the same family (see per-entry
# comments where a define or shim was needed).
echo "==> compiling Adata differential harness"
# -DNDEBUG: the RA unit's RawFileClass probe is #ifndef NDEBUG only;
# the RA stub has no RawFileClass (the TD stub does).
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DNDEBUG -Icpp/extracted/adata -isystem cpp/win32shim cpp/harness/adata_diff.cpp cpp/extracted/adata/adata.cpp cpp/extracted/adata/adatastub.cpp rust/target/release/libcnc_adata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_adata_diff
defer_run "==> running Adata" $BIN_DIR/cnc_adata_diff

echo "==> compiling Audio differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/audio -isystem cpp/win32shim cpp/harness/audio_diff.cpp cpp/extracted/audio/audio.cpp cpp/extracted/audio/audiostreamstub.cpp rust/target/release/libcnc_audio.a -lpthread -ldl -lm -o $BIN_DIR/cnc_audio_diff
defer_run "==> running Audio" $BIN_DIR/cnc_audio_diff

echo "==> compiling Audio (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/audio_td -isystem cpp/win32shim cpp/harness/audio_td_diff.cpp cpp/extracted/audio_td/audio.cpp cpp/extracted/audio_td/audiostreamstub.cpp rust/target/release/libcnc_audio_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_audio_td_diff
defer_run "==> running Audio (Tiberian Dawn)" $BIN_DIR/cnc_audio_td_diff

echo "==> compiling Bbdata (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/bbdata_td -isystem cpp/win32shim cpp/harness/bbdata_td_diff.cpp cpp/extracted/bbdata_td/bbdata.cpp cpp/extracted/bbdata_td/bbdatastub.cpp rust/target/release/libcnc_bbdata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_bbdata_td_diff
defer_run "==> running Bbdata (Tiberian Dawn)" $BIN_DIR/cnc_bbdata_td_diff

echo "==> compiling Ccfile differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/ccfile -isystem cpp/win32shim cpp/harness/ccfile_diff.cpp cpp/extracted/ccfile/ccfile.cpp cpp/extracted/ccfile/ccfilestub.cpp rust/target/release/libcnc_ccfile.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccfile_diff
defer_run "==> running Ccfile" $BIN_DIR/cnc_ccfile_diff

echo "==> compiling Ccfile (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/ccfile_td -isystem cpp/win32shim cpp/harness/ccfile_td_diff.cpp cpp/extracted/ccfile_td/ccfile.cpp cpp/extracted/ccfile_td/ccfilestub.cpp rust/target/release/libcnc_ccfile_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccfile_td_diff
defer_run "==> running Ccfile (Tiberian Dawn)" $BIN_DIR/cnc_ccfile_td_diff

echo "==> compiling Ccini differential harness"
# ccini.cpp links against the cnc_ini database closure copied into
# cpp/extracted/ccini (buff/ini/straw/pipe/xpipe/sha/...), so the
# whole extracted directory compiles into the harness.
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ccini -isystem cpp/win32shim cpp/harness/ccini_diff.cpp cpp/extracted/ccini/b64pipe.cpp cpp/extracted/ccini/b64straw.cpp cpp/extracted/ccini/base64.cpp cpp/extracted/ccini/buff.cpp cpp/extracted/ccini/ccini.cpp cpp/extracted/ccini/ccinistub.cpp cpp/extracted/ccini/crc.cpp cpp/extracted/ccini/fixed.cpp cpp/extracted/ccini/ini.cpp cpp/extracted/ccini/int.cpp cpp/extracted/ccini/mp.cpp cpp/extracted/ccini/pipe.cpp cpp/extracted/ccini/pk.cpp cpp/extracted/ccini/random.cpp cpp/extracted/ccini/readline.cpp cpp/extracted/ccini/rndstraw.cpp cpp/extracted/ccini/sha.cpp cpp/extracted/ccini/shapipe.cpp cpp/extracted/ccini/straw.cpp cpp/extracted/ccini/xpipe.cpp cpp/extracted/ccini/xstraw.cpp rust/target/release/libcnc_ccini.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccini_diff
defer_run "==> running Ccini" $BIN_DIR/cnc_ccini_diff

echo "==> compiling Ccten differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ccten -isystem cpp/win32shim cpp/harness/ccten_diff.cpp cpp/extracted/ccten/ccten.cpp rust/target/release/libcnc_ccten.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ccten_diff
defer_run "==> running Ccten" $BIN_DIR/cnc_ccten_diff

echo "==> compiling Cdfile differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/cdfile -isystem cpp/win32shim cpp/harness/cdfile_diff.cpp cpp/extracted/cdfile/cdfile.cpp rust/target/release/libcnc_cdfile.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cdfile_diff
defer_run "==> running Cdfile" $BIN_DIR/cnc_cdfile_diff

echo "==> compiling Cdfile (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/cdfile_td -isystem cpp/win32shim cpp/harness/cdfile_td_diff.cpp cpp/extracted/cdfile_td/cdfile.cpp cpp/extracted/cdfile_td/cdfilestub.cpp rust/target/release/libcnc_cdfile_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cdfile_td_diff
defer_run "==> running Cdfile (Tiberian Dawn)" $BIN_DIR/cnc_cdfile_td_diff

echo "==> compiling Const (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/const_td -isystem cpp/win32shim cpp/harness/const_td_diff.cpp cpp/extracted/const_td/const.cpp rust/target/release/libcnc_const_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_const_td_diff
defer_run "==> running Const (Tiberian Dawn)" $BIN_DIR/cnc_const_td_diff

echo "==> compiling Dialog differential harness"
# RA DIALOG.CPP calls unqualified min/max (shipped windows.h macros);
# dialogstub.h defines neither, so force-include the harness shim.
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -include cpp/harness/minmax_shim.h -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/dialog -isystem cpp/win32shim cpp/harness/dialog_diff.cpp cpp/extracted/dialog/dialog.cpp cpp/extracted/dialog/dialogstub.cpp rust/target/release/libcnc_dialog.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dialog_diff
defer_run "==> running Dialog" $BIN_DIR/cnc_dialog_diff

echo "==> compiling Dialog (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/dialog_td -isystem cpp/win32shim cpp/harness/dialog_td_diff.cpp cpp/extracted/dialog_td/dialog.cpp cpp/extracted/dialog_td/dialogstub.cpp rust/target/release/libcnc_dialog_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dialog_td_diff
defer_run "==> running Dialog (Tiberian Dawn)" $BIN_DIR/cnc_dialog_td_diff

echo "==> compiling Ending (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ending_td -isystem cpp/win32shim cpp/harness/ending_td_diff.cpp cpp/extracted/ending_td/ending.cpp cpp/extracted/ending_td/ending_tdstub.cpp rust/target/release/libcnc_ending_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ending_td_diff
defer_run "==> running Ending (Tiberian Dawn)" $BIN_DIR/cnc_ending_td_diff

echo "==> compiling Gadget differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gadget -isystem cpp/win32shim cpp/harness/gadget_diff.cpp cpp/extracted/gadget/gadget.cpp cpp/extracted/gadget/gadgetstub.cpp rust/target/release/libcnc_gadget.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gadget_diff
defer_run "==> running Gadget" $BIN_DIR/cnc_gadget_diff

echo "==> compiling Gadget (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gadget_td -isystem cpp/win32shim cpp/harness/gadget_td_diff.cpp cpp/extracted/gadget_td/gadget.cpp cpp/extracted/gadget_td/gadgetstub.cpp rust/target/release/libcnc_gadget_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gadget_td_diff
defer_run "==> running Gadget (Tiberian Dawn)" $BIN_DIR/cnc_gadget_td_diff

echo "==> compiling Gamedlg differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gamedlg -isystem cpp/win32shim cpp/harness/gamedlg_diff.cpp cpp/extracted/gamedlg/gamedlg.cpp cpp/extracted/gamedlg/gamedlgstub.cpp rust/target/release/libcnc_gamedlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gamedlg_diff
defer_run "==> running Gamedlg" $BIN_DIR/cnc_gamedlg_diff

echo "==> compiling Gauge differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gauge -isystem cpp/win32shim cpp/harness/gauge_diff.cpp cpp/extracted/gauge/gauge.cpp cpp/extracted/gauge/gaugestub.cpp rust/target/release/libcnc_gauge.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gauge_diff
defer_run "==> running Gauge" $BIN_DIR/cnc_gauge_diff

echo "==> compiling Gauge (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gauge_td -isystem cpp/win32shim cpp/harness/gauge_td_diff.cpp cpp/extracted/gauge_td/gauge.cpp cpp/extracted/gauge_td/gaugestub.cpp rust/target/release/libcnc_gauge_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gauge_td_diff
defer_run "==> running Gauge (Tiberian Dawn)" $BIN_DIR/cnc_gauge_td_diff

echo "==> compiling Gscreen differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gscreen -isystem cpp/win32shim cpp/harness/gscreen_diff.cpp cpp/extracted/gscreen/gscreen.cpp cpp/extracted/gscreen/gscreenstub.cpp rust/target/release/libcnc_gscreen.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gscreen_diff
defer_run "==> running Gscreen" $BIN_DIR/cnc_gscreen_diff

echo "==> compiling Gscreen (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/gscreen_td -isystem cpp/win32shim cpp/harness/gscreen_td_diff.cpp cpp/extracted/gscreen_td/gscreen.cpp cpp/extracted/gscreen_td/gscreenstub.cpp rust/target/release/libcnc_gscreen_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_gscreen_td_diff
defer_run "==> running Gscreen (Tiberian Dawn)" $BIN_DIR/cnc_gscreen_td_diff

echo "==> compiling Hdata differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/hdata -isystem cpp/win32shim cpp/harness/hdata_diff.cpp cpp/extracted/hdata/hdata.cpp cpp/extracted/hdata/hdatastub.cpp rust/target/release/libcnc_hdata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_hdata_diff
defer_run "==> running Hdata" $BIN_DIR/cnc_hdata_diff

echo "==> compiling Heap (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/heap_td -isystem cpp/win32shim cpp/harness/heap_td_diff.cpp cpp/extracted/heap_td/heap.cpp rust/target/release/libcnc_heap_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_heap_td_diff
defer_run "==> running Heap (Tiberian Dawn)" $BIN_DIR/cnc_heap_td_diff

echo "==> compiling Idata differential harness"
# -DWIN32 -DNDEBUG: Dimensions is #ifdef WIN32 (14x20 shipped) and
# the RawFileClass probe is #ifndef NDEBUG only (RA stub lacks it).
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DWIN32 -DNDEBUG -Icpp/extracted/idata -isystem cpp/win32shim cpp/harness/idata_diff.cpp cpp/extracted/idata/idata.cpp cpp/extracted/idata/idatastub.cpp rust/target/release/libcnc_idata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_idata_diff
defer_run "==> running Idata" $BIN_DIR/cnc_idata_diff

echo "==> compiling Idata (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/idata_td -isystem cpp/win32shim cpp/harness/idata_td_diff.cpp cpp/extracted/idata_td/idata.cpp cpp/extracted/idata_td/idatastub.cpp rust/target/release/libcnc_idata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_idata_td_diff
defer_run "==> running Idata (Tiberian Dawn)" $BIN_DIR/cnc_idata_td_diff

echo "==> compiling Interpal differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/interpal -isystem cpp/win32shim cpp/harness/interpal_diff.cpp cpp/extracted/interpal/interpal.cpp rust/target/release/libcnc_interpal.a -lpthread -ldl -lm -o $BIN_DIR/cnc_interpal_diff
defer_run "==> running Interpal" $BIN_DIR/cnc_interpal_diff

echo "==> compiling Ipxaddr differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ipxaddr -isystem cpp/win32shim cpp/harness/ipxaddr_diff.cpp cpp/extracted/ipxaddr/ipxaddr.cpp rust/target/release/libcnc_ipxaddr.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxaddr_diff
defer_run "==> running Ipxaddr" $BIN_DIR/cnc_ipxaddr_diff

echo "==> compiling Ipxaddr (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/ipxaddr_td -isystem cpp/win32shim cpp/harness/ipxaddr_td_diff.cpp cpp/extracted/ipxaddr_td/ipxaddr.cpp rust/target/release/libcnc_ipxaddr_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxaddr_td_diff
defer_run "==> running Ipxaddr (Tiberian Dawn)" $BIN_DIR/cnc_ipxaddr_td_diff

echo "==> compiling Ipxconn differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipxconn -isystem cpp/win32shim cpp/harness/ipxconn_diff.cpp cpp/extracted/ipxconn/ipxconn.cpp cpp/extracted/ipxconn/ipxconnstub.cpp rust/target/release/libcnc_ipxconn.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxconn_diff
defer_run "==> running Ipxconn" $BIN_DIR/cnc_ipxconn_diff

echo "==> compiling Ipxconn (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/ipxconn_td -isystem cpp/win32shim cpp/harness/ipxconn_td_diff.cpp cpp/extracted/ipxconn_td/ipxconn.cpp cpp/extracted/ipxconn_td/ipxconnstub.cpp rust/target/release/libcnc_ipxconn_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_ipxconn_td_diff
defer_run "==> running Ipxconn (Tiberian Dawn)" $BIN_DIR/cnc_ipxconn_td_diff

echo "==> compiling Jshell differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/jshell -isystem cpp/win32shim cpp/harness/jshell_diff.cpp cpp/extracted/jshell/jshell.cpp cpp/extracted/jshell/jshellstub.cpp cpp/extracted/lcwuncmp/lcwuncmp.cpp rust/target/release/libcnc_jshell.a -lpthread -ldl -lm -o $BIN_DIR/cnc_jshell_diff
defer_run "==> running Jshell" $BIN_DIR/cnc_jshell_diff

echo "==> compiling Keyboard differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/keyboard -isystem cpp/win32shim cpp/harness/keyboard_diff.cpp cpp/extracted/keyboard/keyboard.cpp rust/target/release/libcnc_keyboard.a -lpthread -ldl -lm -o $BIN_DIR/cnc_keyboard_diff
defer_run "==> running Keyboard" $BIN_DIR/cnc_keyboard_diff

echo "==> compiling Loaddlg differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/loaddlg -isystem cpp/win32shim cpp/harness/loaddlg_diff.cpp cpp/extracted/loaddlg/loaddlg.cpp cpp/extracted/loaddlg/loaddlgstub.cpp rust/target/release/libcnc_loaddlg.a -lpthread -ldl -lm -o $BIN_DIR/cnc_loaddlg_diff
defer_run "==> running Loaddlg" $BIN_DIR/cnc_loaddlg_diff

echo "==> compiling Loaddlg (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/loaddlg_td -isystem cpp/win32shim cpp/harness/loaddlg_td_diff.cpp cpp/extracted/loaddlg_td/loaddlg.cpp cpp/extracted/loaddlg_td/loaddlgstub.cpp rust/target/release/libcnc_loaddlg_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_loaddlg_td_diff
defer_run "==> running Loaddlg (Tiberian Dawn)" $BIN_DIR/cnc_loaddlg_td_diff

echo "==> compiling Menus differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/menus -isystem cpp/win32shim cpp/harness/menus_diff.cpp cpp/extracted/menus/menus.cpp cpp/extracted/menus/menusstub.cpp rust/target/release/libcnc_menus.a -lpthread -ldl -lm -o $BIN_DIR/cnc_menus_diff
defer_run "==> running Menus" $BIN_DIR/cnc_menus_diff

echo "==> compiling Menus (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/menus_td -isystem cpp/win32shim cpp/harness/menus_td_diff.cpp cpp/extracted/menus_td/menus.cpp cpp/extracted/menus_td/menusstub.cpp rust/target/release/libcnc_menus_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_menus_td_diff
defer_run "==> running Menus (Tiberian Dawn)" $BIN_DIR/cnc_menus_td_diff

echo "==> compiling Mission differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mission -isystem cpp/win32shim cpp/harness/mission_diff.cpp cpp/extracted/mission/mission.cpp cpp/extracted/mission/missionstub.cpp rust/target/release/libcnc_mission.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mission_diff
defer_run "==> running Mission" $BIN_DIR/cnc_mission_diff

echo "==> compiling Mission (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mission_td -isystem cpp/win32shim cpp/harness/mission_td_diff.cpp cpp/extracted/mission_td/mission.cpp cpp/extracted/mission_td/missionstub.cpp rust/target/release/libcnc_mission_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mission_td_diff
defer_run "==> running Mission (Tiberian Dawn)" $BIN_DIR/cnc_mission_td_diff

echo "==> compiling Mpmgrd differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/mpmgrd -isystem cpp/win32shim cpp/harness/mpmgrd_diff.cpp cpp/extracted/mpmgrd/mpmgrd.cpp cpp/extracted/mpmgrd/mpmgrdstub.cpp rust/target/release/libcnc_mpmgrd.a -lpthread -ldl -lm -o $BIN_DIR/cnc_mpmgrd_diff
defer_run "==> running Mpmgrd" $BIN_DIR/cnc_mpmgrd_diff

echo "==> compiling Msgbox differential harness"
# RA MSGBOX.CPP calls unqualified min/max and leaves retval unassigned
# on the no-button path; shim supplies the macros and zero-init pins
# the uninitialised stack slot (same device as the Map harness).
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -ftrivial-auto-var-init=zero -include cpp/harness/minmax_shim.h -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/msgbox -isystem cpp/win32shim cpp/harness/msgbox_diff.cpp cpp/extracted/msgbox/msgbox.cpp cpp/extracted/msgbox/msgboxstub.cpp rust/target/release/libcnc_msgbox.a -lpthread -ldl -lm -o $BIN_DIR/cnc_msgbox_diff
defer_run "==> running Msgbox" $BIN_DIR/cnc_msgbox_diff

echo "==> compiling Msgbox (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/msgbox_td -isystem cpp/win32shim cpp/harness/msgbox_td_diff.cpp cpp/extracted/msgbox_td/msgbox.cpp cpp/extracted/msgbox_td/msgboxstub.cpp rust/target/release/libcnc_msgbox_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_msgbox_td_diff
defer_run "==> running Msgbox (Tiberian Dawn)" $BIN_DIR/cnc_msgbox_td_diff

echo "==> compiling Msglist (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/msglist_td -isystem cpp/win32shim cpp/harness/msglist_td_diff.cpp cpp/extracted/msglist_td/msglist.cpp cpp/extracted/msglist_td/msgliststub.cpp rust/target/release/libcnc_msglist_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_msglist_td_diff
defer_run "==> running Msglist (Tiberian Dawn)" $BIN_DIR/cnc_msglist_td_diff

echo "==> compiling Noseqcon differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/noseqcon -isystem cpp/win32shim cpp/harness/noseqcon_diff.cpp cpp/extracted/noseqcon/noseqcon.cpp cpp/extracted/noseqcon/noseqconstub.cpp rust/target/release/libcnc_noseqcon.a -lpthread -ldl -lm -o $BIN_DIR/cnc_noseqcon_diff
defer_run "==> running Noseqcon" $BIN_DIR/cnc_noseqcon_diff

echo "==> compiling Noseqcon (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/noseqcon_td -isystem cpp/win32shim cpp/harness/noseqcon_td_diff.cpp cpp/extracted/noseqcon_td/noseqcon.cpp cpp/extracted/noseqcon_td/noseqconstub.cpp rust/target/release/libcnc_noseqcon_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_noseqcon_td_diff
defer_run "==> running Noseqcon (Tiberian Dawn)" $BIN_DIR/cnc_noseqcon_td_diff

echo "==> compiling Odata differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/odata -isystem cpp/win32shim cpp/harness/odata_diff.cpp cpp/extracted/odata/odata.cpp cpp/extracted/odata/odatastub.cpp rust/target/release/libcnc_odata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_odata_diff
defer_run "==> running Odata" $BIN_DIR/cnc_odata_diff

echo "==> compiling Odata (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/odata_td -isystem cpp/win32shim cpp/harness/odata_td_diff.cpp cpp/extracted/odata_td/odata.cpp cpp/extracted/odata_td/odatastub.cpp rust/target/release/libcnc_odata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_odata_td_diff
defer_run "==> running Odata (Tiberian Dawn)" $BIN_DIR/cnc_odata_td_diff

echo "==> compiling Options differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -mms-bitfields -DTRUE_FALSE_DEFINED -Icpp/extracted/options -isystem cpp/win32shim cpp/harness/options_diff.cpp cpp/extracted/options/options.cpp rust/target/release/libcnc_options.a -lpthread -ldl -lm -o $BIN_DIR/cnc_options_diff
defer_run "==> running Options" $BIN_DIR/cnc_options_diff

echo "==> compiling Options (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -mms-bitfields -DTRUE_FALSE_DEFINED -Icpp/extracted/options_td -isystem cpp/win32shim cpp/harness/options_td_diff.cpp cpp/extracted/options_td/options.cpp cpp/extracted/options_td/optionsstub.cpp rust/target/release/libcnc_options_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_options_td_diff
defer_run "==> running Options (Tiberian Dawn)" $BIN_DIR/cnc_options_td_diff

echo "==> compiling Pk differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/pk -isystem cpp/win32shim cpp/harness/pk_diff.cpp cpp/extracted/pk/pk.cpp cpp/extracted/pk/int.cpp cpp/extracted/pk/mp.cpp cpp/extracted/pk/straw.cpp rust/target/release/libcnc_pk.a -lpthread -ldl -lm -o $BIN_DIR/cnc_pk_diff
defer_run "==> running Pk" $BIN_DIR/cnc_pk_diff

echo "==> compiling Power differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/power -isystem cpp/win32shim cpp/harness/power_diff.cpp cpp/extracted/power/power.cpp cpp/extracted/power/powerstub.cpp rust/target/release/libcnc_power.a -lpthread -ldl -lm -o $BIN_DIR/cnc_power_diff
defer_run "==> running Power" $BIN_DIR/cnc_power_diff

echo "==> compiling Sdata differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/sdata -isystem cpp/win32shim cpp/harness/sdata_diff.cpp cpp/extracted/sdata/sdata.cpp cpp/extracted/sdata/sdatastub.cpp rust/target/release/libcnc_sdata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sdata_diff
defer_run "==> running Sdata" $BIN_DIR/cnc_sdata_diff

echo "==> compiling Sdata (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/sdata_td -isystem cpp/win32shim cpp/harness/sdata_td_diff.cpp cpp/extracted/sdata_td/sdata.cpp cpp/extracted/sdata_td/sdatastub.cpp rust/target/release/libcnc_sdata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sdata_td_diff
defer_run "==> running Sdata (Tiberian Dawn)" $BIN_DIR/cnc_sdata_td_diff

echo "==> compiling Smudge (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/smudge_td -isystem cpp/win32shim cpp/harness/smudge_td_diff.cpp cpp/extracted/smudge_td/smudge.cpp cpp/extracted/smudge_td/smudgestub.cpp rust/target/release/libcnc_smudge_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_smudge_td_diff
defer_run "==> running Smudge (Tiberian Dawn)" $BIN_DIR/cnc_smudge_td_diff

echo "==> compiling Sprite differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DWIN32 -Icpp/extracted/sprite -isystem cpp/win32shim cpp/harness/sprite_diff.cpp cpp/extracted/sprite/sprite.cpp cpp/extracted/sprite/spritestub.cpp rust/target/release/libcnc_sprite.a -lpthread -ldl -lm -o $BIN_DIR/cnc_sprite_diff
defer_run "==> running Sprite" $BIN_DIR/cnc_sprite_diff

echo "==> compiling Tdata differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/tdata -isystem cpp/win32shim cpp/harness/tdata_diff.cpp cpp/extracted/tdata/tdata.cpp cpp/extracted/tdata/tdatastub.cpp rust/target/release/libcnc_tdata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tdata_diff
defer_run "==> running Tdata" $BIN_DIR/cnc_tdata_diff

echo "==> compiling Tdata (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/tdata_td -isystem cpp/win32shim cpp/harness/tdata_td_diff.cpp cpp/extracted/tdata_td/tdata.cpp cpp/extracted/tdata_td/tdatastub.cpp rust/target/release/libcnc_tdata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_tdata_td_diff
defer_run "==> running Tdata (Tiberian Dawn)" $BIN_DIR/cnc_tdata_td_diff

echo "==> compiling Theme differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/theme -isystem cpp/win32shim cpp/harness/theme_diff.cpp cpp/extracted/theme/theme.cpp cpp/extracted/theme/themestub.cpp rust/target/release/libcnc_theme.a -lpthread -ldl -lm -o $BIN_DIR/cnc_theme_diff
defer_run "==> running Theme" $BIN_DIR/cnc_theme_diff

echo "==> compiling Theme (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/theme_td -isystem cpp/win32shim cpp/harness/theme_td_diff.cpp cpp/extracted/theme_td/theme.cpp cpp/extracted/theme_td/themestub.cpp rust/target/release/libcnc_theme_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_theme_td_diff
defer_run "==> running Theme (Tiberian Dawn)" $BIN_DIR/cnc_theme_td_diff

echo "==> compiling Trigger differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/trigger -isystem cpp/win32shim cpp/harness/trigger_diff.cpp cpp/extracted/trigger/trigger.cpp cpp/extracted/trigger/triggerstub.cpp rust/target/release/libcnc_trigger.a -lpthread -ldl -lm -o $BIN_DIR/cnc_trigger_diff
defer_run "==> running Trigger" $BIN_DIR/cnc_trigger_diff

echo "==> compiling Udata differential harness"
# -DNDEBUG: the RA unit's RawFileClass probe is #ifndef NDEBUG only;
# the RA stub has no RawFileClass (the TD stub does).
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -DNDEBUG -Icpp/extracted/udata -isystem cpp/win32shim cpp/harness/udata_diff.cpp cpp/extracted/udata/udata.cpp cpp/extracted/udata/udatastub.cpp rust/target/release/libcnc_udata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_udata_diff
defer_run "==> running Udata" $BIN_DIR/cnc_udata_diff

echo "==> compiling Udata (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/udata_td -isystem cpp/win32shim cpp/harness/udata_td_diff.cpp cpp/extracted/udata_td/udata.cpp cpp/extracted/udata_td/udatastub.cpp rust/target/release/libcnc_udata_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_udata_td_diff
defer_run "==> running Udata (Tiberian Dawn)" $BIN_DIR/cnc_udata_td_diff

echo "==> compiling Utracker differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/utracker -isystem cpp/win32shim cpp/harness/utracker_diff.cpp cpp/extracted/utracker/utracker.cpp rust/target/release/libcnc_utracker.a -lpthread -ldl -lm -o $BIN_DIR/cnc_utracker_diff
defer_run "==> running Utracker" $BIN_DIR/cnc_utracker_diff

echo "==> compiling Vdata differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/vdata -isystem cpp/win32shim cpp/harness/vdata_diff.cpp cpp/extracted/vdata/vdata.cpp cpp/extracted/vdata/vdatastub.cpp rust/target/release/libcnc_vdata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_vdata_diff
defer_run "==> running Vdata" $BIN_DIR/cnc_vdata_diff

echo "==> compiling Vector differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/vector -isystem cpp/win32shim cpp/harness/vector_diff.cpp cpp/extracted/vector/vector.cpp cpp/extracted/vector/vectorstub.cpp rust/target/release/libcnc_vector.a -lpthread -ldl -lm -o $BIN_DIR/cnc_vector_diff
defer_run "==> running Vector" $BIN_DIR/cnc_vector_diff

echo "==> compiling Wsproto differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/wsproto -isystem cpp/win32shim cpp/harness/wsproto_diff.cpp cpp/extracted/wsproto/wsproto.cpp cpp/extracted/wsproto/wsprotostub.cpp rust/target/release/libcnc_wsproto.a -lpthread -ldl -lm -o $BIN_DIR/cnc_wsproto_diff
defer_run "==> running Wsproto" $BIN_DIR/cnc_wsproto_diff


# ---- triple-review gap crates: new per-crate harnesses -----------------------
echo "==> compiling DiffTable differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED cpp/harness/dtable_diff.cpp cpp/extracted/dtable/dtable.cpp rust/target/release/libcnc_dtable.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dtable_diff
defer_run "==> running DiffTable" $BIN_DIR/cnc_dtable_diff

echo "==> compiling IndexTable differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED cpp/harness/itable_diff.cpp cpp/extracted/itable/itable.cpp rust/target/release/libcnc_itable.a -lpthread -ldl -lm -o $BIN_DIR/cnc_itable_diff
defer_run "==> running IndexTable" $BIN_DIR/cnc_itable_diff

echo "==> compiling AircraftType differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/aadata -isystem cpp/win32shim cpp/harness/aadata_diff.cpp cpp/extracted/aadata/aadata.cpp cpp/extracted/aadata/aadatasub.cpp rust/target/release/libcnc_aadata.a -lpthread -ldl -lm -o $BIN_DIR/cnc_aadata_diff
defer_run "==> running AircraftType" $BIN_DIR/cnc_aadata_diff

echo "==> compiling Building differential harness"
bg_compile clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED -Icpp/extracted/building -isystem cpp/win32shim cpp/harness/building_diff.cpp cpp/extracted/building/building.cpp cpp/extracted/building/buildingstub.cpp rust/target/release/libcnc_building.a -lpthread -ldl -lm -o $BIN_DIR/cnc_building_diff
defer_run "==> running Building" $BIN_DIR/cnc_building_diff

echo "==> compiling Object differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/object -isystem cpp/win32shim cpp/harness/object_diff.cpp cpp/extracted/object/object.cpp cpp/extracted/object/objectstub.cpp rust/target/release/libcnc_object.a -lpthread -ldl -lm -o $BIN_DIR/cnc_object_diff
defer_run "==> running Object" $BIN_DIR/cnc_object_diff

echo "==> compiling Dllinterface differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -Icpp/extracted/dllinterface -isystem cpp/win32shim cpp/harness/dllinterface_diff.cpp cpp/extracted/dllinterface/dllinterface.cpp cpp/extracted/dllinterface/dllinterfacestub.cpp rust/target/release/libcnc_dllinterface.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dllinterface_diff
defer_run "==> running Dllinterface" $BIN_DIR/cnc_dllinterface_diff

echo "==> compiling Dllinterface (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -Icpp/extracted/dllinterface_td -isystem cpp/win32shim cpp/harness/dllinterface_td_diff.cpp cpp/extracted/dllinterface_td/dllinterface_td.cpp cpp/extracted/dllinterface_td/dllinterfacestub_td.cpp rust/target/release/libcnc_dllinterface_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_dllinterface_td_diff
defer_run "==> running Dllinterface (Tiberian Dawn)" $BIN_DIR/cnc_dllinterface_td_diff

echo "==> compiling Drawmisc (Win32) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/drawmisc_w32 -isystem cpp/win32shim cpp/harness/drawmisc_w32_diff.cpp cpp/extracted/drawmisc_w32/drawmisc.cpp cpp/extracted/drawmisc_w32/drawmiscstub.cpp rust/target/release/libcnc_drawmisc_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_drawmisc_w32_diff
defer_run "==> running Drawmisc (Win32)" $BIN_DIR/cnc_drawmisc_w32_diff

echo "==> compiling Drawmisc (Win32, Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/drawmisc_w32_td -isystem cpp/win32shim cpp/harness/drawmisc_w32_td_diff.cpp cpp/extracted/drawmisc_w32_td/drawmisc.cpp cpp/extracted/drawmisc_w32_td/drawmiscstub.cpp rust/target/release/libcnc_drawmisc_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_drawmisc_w32_td_diff
defer_run "==> running Drawmisc (Win32, Tiberian Dawn)" $BIN_DIR/cnc_drawmisc_w32_td_diff

echo "==> compiling Winhide (Win32) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/winhide_w32 -isystem cpp/win32shim cpp/harness/winhide_w32_diff.cpp cpp/extracted/winhide_w32/winhide.cpp cpp/extracted/winhide_w32/winhidestub.cpp rust/target/release/libcnc_winhide_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_winhide_w32_diff
defer_run "==> running Winhide (Win32)" $BIN_DIR/cnc_winhide_w32_diff

echo "==> compiling Winhide (Win32, Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/winhide_w32_td -isystem cpp/win32shim cpp/harness/winhide_w32_td_diff.cpp cpp/extracted/winhide_w32_td/winhide.cpp cpp/extracted/winhide_w32_td/winhidestub.cpp rust/target/release/libcnc_winhide_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_winhide_w32_td_diff
defer_run "==> running Winhide (Win32, Tiberian Dawn)" $BIN_DIR/cnc_winhide_w32_td_diff

echo "==> compiling Loadfont (Win32) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/loadfont_w32 -isystem cpp/win32shim cpp/harness/loadfont_w32_diff.cpp cpp/extracted/loadfont_w32/loadfont.cpp cpp/extracted/loadfont_w32/loadfontstub.cpp rust/target/release/libcnc_loadfont_w32.a -lpthread -ldl -lm -o $BIN_DIR/cnc_loadfont_w32_diff
defer_run "==> running Loadfont (Win32)" $BIN_DIR/cnc_loadfont_w32_diff

echo "==> compiling Loadfont (Win32, Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -Icpp/extracted/loadfont_w32_td -isystem cpp/win32shim cpp/harness/loadfont_w32_td_diff.cpp cpp/extracted/loadfont_w32_td/loadfont.cpp cpp/extracted/loadfont_w32_td/loadfontstub.cpp rust/target/release/libcnc_loadfont_w32_td.a -lpthread -ldl -lm -o $BIN_DIR/cnc_loadfont_w32_td_diff
defer_run "==> running Loadfont (Win32, Tiberian Dawn)" $BIN_DIR/cnc_loadfont_w32_td_diff

echo "==> compiling Cell differential harness"
bg_compile clang++ -std=c++14 -O2 -w -fms-extensions -Wno-non-pod-varargs -DTRUE_FALSE_DEFINED -Icpp/extracted/cell -Icpp/win32shim cpp/harness/cell_diff.cpp cpp/extracted/cell/cell.cpp cpp/extracted/cell/cellstub.cpp rust/target/release/libcnc_cell.a -lpthread -ldl -lm -o $BIN_DIR/cnc_cell_diff
defer_run "==> running Cell" $BIN_DIR/cnc_cell_diff

# Gap-crate harness written but NOT wired (documented blocker; see the
# file's header for the full evidence):
#   support_diff.cpp -- cnc_support is Rust-only glue; no shipped C++
#                       counterpart exists to compare against (waiver).

flush_runs

# ---- the summary the contracts quote ---------------------------------------
# `TODO.md`'s harness row quotes "N of N suites at 0, M checks" from this
# script, so this script has to print it. It never did: the string was typed
# into the file by hand, and the only way the row could be right was luck.
#
# It is a tail, and that is the whole point. `set -euo pipefail` makes the
# first failing suite abort this script before it runs, so a failing suite
# cannot reach a summary that says "at 0": the summary is the last thing a
# green run does, not a per-suite accumulator. (That is also why the failure
# scenario cannot be shown by running this script -- the tail is never reached
# -- so the tail is proven separately, on the log the failing run captured:
# `tools/harness_summary.sh <log>`, which runs this same counter. That is the
# isolated invocation the failure scenario asks for.)
#
# Two spellings of the per-suite trailer are in use and both are counted: the
# `all ok: N checks, 0 failures` / `FAILURES: N checks, M failures` form that
# 32 of the 54 suites print, and the bare `N checks, M failures` form the
# other 22 print. A tail counting only the prefixed spelling would report 32
# of 54 and 59,263 checks, regenerating the row's 7,508,353 down to 59,263 --
# the exact drift this exists to kill. Each suite's own trailer is untouched.
#
# The counting rules live once, in `tools/harness_summary.sh`, and read a log:
# either this run's own stream, teed into a private file, or a captured file
# the isolated invocation reads. Both callers are the same counter.

# Close the pipe's write end, then wait for the tee to observe the EOF and
# exit. Its exit is the signal that the file holds every line, so the counting
# pass below reads a complete log rather than a partial one -- which is the
# difference between the row's checks total and the 59,263 a partial read
# would give.
exec 1>&-
wait "$summary_tee" 2>/dev/null || true

# The tail: reads the file (not the stream, which has no EOF to end on), and
# writes to the saved stderr.
bash "$root/tools/harness_summary.sh" < "$summary_log" >&9
exit $?
