#!/usr/bin/env bash
# Re-translate cpp/extracted/scroll (`ScrollClass`, the Red Alert copy).
# Closure: scroll.cpp, its scroll.h, and scrollstub.h/scrollstub.cpp -- the
# de-virtualised HelpClass (constructor plus the recorded AI/Init_IO hooks) and
# the narrowed CDTimerClass<SystemTimerClass> the static counter is stored in.
#
# `tools/prepare_scroll.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at scroll.h, the shipped help.h gone, the
# extraction compiles to 0 errors under the compile_commands flags for both
# TUs, every closure name is reached, and the stub carries exactly that
# closure (`KN_NONE` 0, `KN_BUTTON` 0x8000, `SCROLL_DELAY` 1 under WIN32).
#
# `tools/patch_scroll_output.py` is the second post-step and asserts the shape
# and every shipped value, restoring the `ScrollClass::ScrollClass(void)` body
# the normaliser drops and rebinding the base `AI`/`Init_IO` calls the
# flattening made recursive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_scroll.py" cpp/extracted/scroll
find "$root/cpp/extracted/scroll" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/scroll
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/scroll", "file": "scroll.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","scroll.cpp","-o","scroll.o"]},
 {"directory": "$root/cpp/extracted/scroll", "file": "scrollstub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","scrollstub.cpp","-o","scrollstub.o"]}]
JSON2
rm -f scroll.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o scroll.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/scroll/scroll.raw.rs /tmp/cnc_scroll.1.rs
python3 tools/patch_scroll_output.py /tmp/cnc_scroll.1.rs /tmp/cnc_scroll.2.rs
cp /tmp/cnc_scroll.2.rs rust/cnc_scroll/src/generated.rs
mkdir -p rust/cnc_scroll/generated
cp cpp/extracted/scroll/scroll.raw.rs rust/cnc_scroll/generated/scroll.raw.rs
rm -f cpp/extracted/scroll/compile_commands.json cpp/extracted/scroll/scroll.raw.rs cpp/extracted/scroll/scroll.o cpp/extracted/scroll/scrollstub.o
echo "done"
