#!/usr/bin/env bash
# Re-translate cpp/extracted/rand_td (the Tiberian Dawn random-number tables).
#
# `TIBERIANDAWN/RAND.CPP` is the twin of Red Alert's `RAND.CPP`: a deterministic
# 256-entry table walk (`Sim_Random`) plus the fixed-point range pick
# (`Sim_IRandom`). Two things were recorded against this unit, and both are
# solved here:
#
#   1. **The six MASM instructions behind `Fixed_To_Cardinal`**, which turned
#      out to be a pure integer expression: `mul edx`, `add eax,080h`,
#      `test eax,0FF000000h`, `jz`, `mov eax,000FFFFFFh`, `shr eax,8`. The stub
#      re-spells them statement for statement, and the harness runs the shipped
#      instructions through GNU inline assembly and compares both sides. The
#      two details a first reading gets wrong are the low-half truncation of
#      `mul edx` and the clamp *after* the `+0x80`.
#   2. **The low-byte index increment.** The shipped `((unsigned char&)
#      SimRandIndex)++` wraps at 256; cpp2rust lowers it to a whole-`i32`
#      increment, which walks off a 256-entry table. `tools/
#      patch_rand_td_output.py` re-spells the Rust side as `(index + 1) & 0xFF`.
#
# `tools/prepare_rand_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the module header, the closure exactly
# {Fixed_To_Cardinal}, and the source compiling with 0 errors.
#
# `tools/patch_rand_td_output.py` is the second post-step, and its assertions
# are the unit's shape: the fixed-point clamp's five operations, the table being
# the shipped 256-byte permutation with three positions pinned, and the one
# byte-wrap increment.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_rand_td.py" cpp/extracted/rand_td

cd cpp/extracted/rand_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/rand_td", "file": "rand.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","rand.cpp","-o","rand.o"]}]
JSON2
rm -f rand.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rand.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/rand_td/rand.raw.rs /tmp/cnc_rand_td.1.rs
python3 tools/patch_rand_td_output.py /tmp/cnc_rand_td.1.rs /tmp/cnc_rand_td.2.rs
cp /tmp/cnc_rand_td.2.rs rust/cnc_rand_td/src/generated.rs
cp cpp/extracted/rand_td/rand.raw.rs rust/cnc_rand_td/generated/rand.raw.rs
rm -f cpp/extracted/rand_td/compile_commands.json cpp/extracted/rand_td/rand.raw.rs cpp/extracted/rand_td/rand.o
echo "done"
