#!/usr/bin/env bash
# Re-translate cpp/extracted/wolstrng (the Westwood Online string table).
#
# The unit is 188 own live lines and the live code is 187 `const char[]`
# definitions -- no function, no class, no external name. The shipped build
# defines `ENGLISH`, so the `#ifdef ENGLISH` arm is the table and the German and
# French arms below the `#else` are compiled out; they are kept in the extraction
# so that is visible.
#
# `tools/prepare_wolstrng.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the stub, the header's guard and same 187
# declarations, all 187 live entries present, the live arm reaching no external
# identifier (the closure is empty), and 0 compile errors under the shipped
# definitions.
#
# `tools/patch_wolstrng_output.py` is the second post-step, and its assertions
# are the unit's shape: every entry present exactly once, every literal exactly
# its declared array length and NUL-terminated, no `libc::` name, and no mutable
# accessor -- the shipped entries are `const char[]`, so there is no site in this
# unit that writes one. Its `--table` mode is the third step: it derives
# `rust/cnc_wolstrng/src/wolstrng_table.rs`, the 187 `(name, bytes)` pairs the
# crate's table includes, from the same normalised translation, so the bytes are
# the translator's own and nothing is retyped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_wolstrng.py" cpp/extracted/wolstrng

cd cpp/extracted/wolstrng
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/wolstrng", "file": "wolstrng.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","wolstrng.cpp","-o","wolstrng.o"]}]
JSON2
rm -f wolstrng.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o wolstrng.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/wolstrng/wolstrng.raw.rs /tmp/cnc_wolstrng.1.rs
python3 tools/patch_wolstrng_output.py /tmp/cnc_wolstrng.1.rs /tmp/cnc_wolstrng.2.rs
python3 tools/patch_wolstrng_output.py /tmp/cnc_wolstrng.1.rs rust/cnc_wolstrng/src/wolstrng_table.rs --table
cp /tmp/cnc_wolstrng.2.rs rust/cnc_wolstrng/src/generated.rs
cp cpp/extracted/wolstrng/wolstrng.raw.rs rust/cnc_wolstrng/generated/wolstrng.raw.rs
rm -f cpp/extracted/wolstrng/compile_commands.json cpp/extracted/wolstrng/wolstrng.raw.rs cpp/extracted/wolstrng/wolstrng.o
echo "done"
