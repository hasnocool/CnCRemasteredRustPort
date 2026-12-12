#!/usr/bin/env bash
# Re-translate cpp/extracted/nullconn (REDALERT/NULLCONN.CPP).
#
# Measured: 43 own live lines, classes `ConnectionClass` and
# `NullModemConnClass`. The closure is the module's own null-modem connection
# plus the reached slice of the Red Alert `ConnectionClass`; the stub is
# de-virtualised because this module is the base's only override in this
# closure and never dispatches through it.
#
# `tools/prepare_nullconn.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at nullconn.h, wincomm gone, the stub carrying
# exactly the reached base members, the dead `#if (0)//PG` Send body preserved,
# the shipped widths pinned, and 0 compile errors. It also runs a probe pinning
# sizeof(CommHeaderType) 8, sizeof(SerialHeaderType) 6, sizeof(SerialCRCType) 4,
# Packet_Overhead_Size 18, Actual_Max_Packet = maxlen + 19 and CRC 25541.
#
# `tools/patch_nullconn_output.py` is the post-step: it flattens the base fields
# into the derived struct, merges the base constructor and `Init`, restores the
# destructor, and turns both translated staging-buffer allocations into the
# sized `std::alloc` allocations the destructor frees.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_nullconn.py" cpp/extracted/nullconn
find "$root/cpp/extracted/nullconn" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/nullconn
cat > compile_commands.json <<JSON
[{"directory": "$root/cpp/extracted/nullconn", "file": "nullconn.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-isystem","$root/cpp/win32shim","-c","nullconn.cpp","-o","nullconn.o"]}]
JSON
rm -f nullconn.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o nullconn.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/nullconn/nullconn.raw.rs /tmp/cnc_nullconn.1.rs --hierarchy cpp/extracted/nullconn/hierarchy.json
python3 tools/patch_nullconn_output.py /tmp/cnc_nullconn.1.rs /tmp/cnc_nullconn.2.rs
mkdir -p rust/cnc_nullconn/generated
cp /tmp/cnc_nullconn.2.rs rust/cnc_nullconn/src/generated.rs
cp cpp/extracted/nullconn/nullconn.raw.rs rust/cnc_nullconn/generated/nullconn.raw.rs
rm -f cpp/extracted/nullconn/compile_commands.json cpp/extracted/nullconn/nullconn.raw.rs cpp/extracted/nullconn/nullconn.o
echo "done"
