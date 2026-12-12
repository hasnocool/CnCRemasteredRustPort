#!/usr/bin/env bash
# Re-translate cpp/extracted/ending_td (`GDI_Ending`, `Nod_Ending`, Tiberian
# Dawn). Closure: ending.cpp, its ending.h, and ending_tdstub.h -- the
# de-virtualised CCFileClass/CountDownTimerClass/GraphicBufferClass/
# ScorePrintClass stubs, the keyboard/mouse queue and the palette, sample,
# movie and file declarations. `ending_tdstub.cpp` is the harness's second TU
# and is not translated.
#
# `tools/prepare_ending_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the compile_commands flags, every closure name is reached, and
# the stub carries exactly that closure (`TIMER_SECOND` 60,
# `FADE_PALETTE_MEDIUM` TIMER_SECOND/4, `KN_LMOUSE` 0x1001, `KN_RLSE_BIT` 0x800,
# `MAXSCOREOBJS` 8, `TXT_SEL_TARGET` 675).
#
# `tools/patch_ending_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, rebinding the lowered extern globals to the
# crate and the closure calls to the crate recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_ending_td.py" cpp/extracted/ending_td
find "$root/cpp/extracted/ending_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/ending_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/ending_td", "file": "ending.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","ending.cpp","-o","ending.o"]}]
JSON2
rm -f ending.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o ending.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/ending_td/ending.raw.rs /tmp/cnc_ending_td.1.rs
python3 tools/patch_ending_td_output.py /tmp/cnc_ending_td.1.rs /tmp/cnc_ending_td.2.rs
cp /tmp/cnc_ending_td.2.rs rust/cnc_ending_td/src/generated.rs
cp cpp/extracted/ending_td/ending.raw.rs rust/cnc_ending_td/generated/ending.raw.rs
rm -f cpp/extracted/ending_td/compile_commands.json cpp/extracted/ending_td/ending.raw.rs cpp/extracted/ending_td/ending.o
echo "done"
