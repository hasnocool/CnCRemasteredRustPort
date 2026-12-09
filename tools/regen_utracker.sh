#!/usr/bin/env bash
# Re-translate cpp/extracted/utracker (`UnitTrackerClass`, Red Alert).
#
# Closure: utracker.cpp and its utracker.h over utrackerstub.h -- the C library
# and the big-endian helpers. `tools/prepare_utracker.py` routes function.h,
# drops the dead DOS `htonl`/`ntohl` fallback, pins the shipped four-byte
# `long` to `int32_t`, and asserts 0 errors. `tools/patch_utracker_output.py`
# restores the sized constructor allocation and destructor, and appends the
# private-flag accessor the differential reads.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_utracker.py" cpp/extracted/utracker

cd cpp/extracted/utracker
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/utracker", "file": "utracker.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-c","utracker.cpp","-o","utracker.o"]}]
JSON
rm -f utracker.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o utracker.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/utracker/utracker.raw.rs /tmp/cnc_utracker.1.rs
python3 tools/patch_utracker_output.py /tmp/cnc_utracker.1.rs /tmp/cnc_utracker.2.rs
cp /tmp/cnc_utracker.2.rs rust/cnc_utracker/src/generated.rs
cp cpp/extracted/utracker/utracker.raw.rs rust/cnc_utracker/generated/utracker.raw.rs
rm -f cpp/extracted/utracker/compile_commands.json cpp/extracted/utracker/utracker.raw.rs cpp/extracted/utracker/utracker.o
echo "done"
