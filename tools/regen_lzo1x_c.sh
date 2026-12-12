#!/usr/bin/env bash
# Re-translate cpp/extracted/lzo1x_c (REDALERT/LZO1X_C.CPP, LZO1X-1 compressor)
# into rust/cnc_lzo1x_c. Byte-stable from the checked-in extraction.
#
# Measured: 203 own live lines under shipped defines, no classes. The
# extraction carries the documented goto-to-state-machine pre-pass (see
# tools/prepare_lzo1x_c.py); cpp/harness/lzo1x_c_diff.cpp proves it against
# the original goto-based vendor source. No patch pass needed: the
# normalize pass output compiles as-is (verified by the parity tests).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_lzo1x_c.py" cpp/extracted/lzo1x_c
find "$root/cpp/extracted/lzo1x_c" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd "$root/cpp/extracted/lzo1x_c"
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/lzo1x_c", "file": "lzo1x_c.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","lzo1x_c.cpp","-o","lzo1x_c.cpp.o"]}]
JSON2
rm -f lzo1x_c.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lzo1x_c.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lzo1x_c/lzo1x_c.raw.rs /tmp/cnc_lzo1x_c.1.rs
if grep -q 'goto!' /tmp/cnc_lzo1x_c.1.rs; then echo "generated still contains goto!" >&2; exit 1; fi
mkdir -p rust/cnc_lzo1x_c/src rust/cnc_lzo1x_c/generated
cp /tmp/cnc_lzo1x_c.1.rs rust/cnc_lzo1x_c/src/generated.rs
cp cpp/extracted/lzo1x_c/lzo1x_c.raw.rs rust/cnc_lzo1x_c/generated/lzo1x_c.raw.rs
rm -f cpp/extracted/lzo1x_c/compile_commands.json cpp/extracted/lzo1x_c/lzo1x_c.raw.rs
echo "done"
