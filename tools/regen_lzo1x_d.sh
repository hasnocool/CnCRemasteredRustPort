#!/usr/bin/env bash
# Re-translate cpp/extracted/lzo1x_d (REDALERT/LZO1X_D.CPP, the LZO1X
# decompressor) into rust/cnc_lzo1x_d.
#
# The extraction carries the documented state-machine pre-pass (the
# original jumps forward into nested loops with goto). No patch step is
# needed beyond normalize_cpp2rust.py; the goto! assertion below guards
# the pre-pass. cpp/harness/lzo1x_d_diff.cpp runs the ORIGINAL goto-based
# vendor source as its reference.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_lzo1x_d.py" cpp/extracted/lzo1x_d
find "$root/cpp/extracted/lzo1x_d" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/lzo1x_d
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/lzo1x_d", "file": "lzo1x_d.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","lzo1x_d.cpp","-o","lzo1x_d.cpp.o"]}]
JSON2
rm -f lzo1x_d.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o lzo1x_d.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/lzo1x_d/lzo1x_d.raw.rs /tmp/cnc_lzo1x_d.1.rs
if grep -q 'goto!' /tmp/cnc_lzo1x_d.1.rs; then
    echo "/tmp/cnc_lzo1x_d.1.rs still contains goto! -- the state-machine pre-pass regressed" >&2
    exit 1
fi
mkdir -p rust/cnc_lzo1x_d/src rust/cnc_lzo1x_d/generated
cp /tmp/cnc_lzo1x_d.1.rs rust/cnc_lzo1x_d/src/generated.rs
cp cpp/extracted/lzo1x_d/lzo1x_d.raw.rs rust/cnc_lzo1x_d/generated/lzo1x_d.raw.rs
rm -f cpp/extracted/lzo1x_d/compile_commands.json cpp/extracted/lzo1x_d/lzo1x_d.raw.rs cpp/extracted/lzo1x_d/lzo1x_d.cpp.o
echo "done"
