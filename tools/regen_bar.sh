#!/usr/bin/env bash
# Re-translate cpp/extracted/bar (`ProgressBarClass`, the Red Alert bargraph).
#
# The unit is 71 own live lines, and it defines exactly one class. Its closure:
#
#   1. `function.h` and the redundant `fixed.h` include are routed at `bar.h`,
#      which includes `barstub.h` right after its guard. The stub carries the
#      closed `fixed` value (the two constructors, `operator unsigned`,
#      `operator * (int)`, `operator -` and `operator >=`, with the `(int, int)`
#      body verbatim from `FIXED.CPP:56-63`) and the display layer
#      (`LogicPage`'s `Fill_Rect`/`Draw_Line`, `Hide_Mouse`, `Show_Mouse`).
#   2. The display calls are declared, not defined: drawing is not this unit's
#      arithmetic. `patch_bar_output.py` routes them onto the crate's recorders
#      so the differential harness sees every painted argument.
#
# `tools/prepare_bar.py` runs first and asserts the extraction is still
# prepared: the umbrella and `fixed.h` gone, the stub after the guard, every
# member present, the stub carrying exactly the closure, and 0 compile errors
# under the exact flags.
#
# `tools/patch_bar_output.py` is the post-step. It asserts the shipped shape
# (the ten fields, the constructor's five assignments, the 1/10 update step,
# the four outline lines, the four fills) before it:
#
#   * makes `fixed` `Copy` (the shipped copy constructor is a word copy),
#   * publishes the state the wrapper reads,
#   * adds raw-bit construction/reading helpers, and
#   * routes the display layer onto the crate's recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_bar.py" cpp/extracted/bar

cd cpp/extracted/bar
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/bar", "file": "bar.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","bar.cpp","-o","bar.o"]}]
JSON2
rm -f bar.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o bar.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/bar/bar.raw.rs /tmp/cnc_bar.1.rs
python3 tools/patch_bar_output.py /tmp/cnc_bar.1.rs /tmp/cnc_bar.2.rs
cp /tmp/cnc_bar.2.rs rust/cnc_bar/src/generated.rs
mkdir -p rust/cnc_bar/generated
cp cpp/extracted/bar/bar.raw.rs rust/cnc_bar/generated/bar.raw.rs
rm -f cpp/extracted/bar/compile_commands.json cpp/extracted/bar/bar.raw.rs cpp/extracted/bar/bar.o
echo "done"
