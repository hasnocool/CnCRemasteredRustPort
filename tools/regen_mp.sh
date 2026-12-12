#!/usr/bin/env bash
# Re-translate cpp/extracted/mp with cpp2rust and regenerate the checked-in Rust.
#
# Extraction notes (already applied to the files in the repo):
#   * straw.cpp is a second translation unit, because `Straw::Get_From` is
#     defined there and only declared in straw.h.
#   * No per-module patch script: every fix this module needed went into
#     tools/normalize_cpp2rust.py and cnc_support, because each was generic
#     (the three broken `*--ptr` lowerings, libc::bsearch, the ctype predicates)
#     and recurs in the remaining modules.
#
# Requires: clang, cpp2rust (override with CPP2RUST=/path/to/cpp2rust),
# cargo/rustfmt.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
export REPO_ROOT="$root"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
if [[ ! -x "$cpp2rust" ]]; then
  echo "cpp2rust not found at $cpp2rust (set CPP2RUST=...)" >&2
  exit 1
fi

echo "==> writing compile_commands.json (two translation units)"
cd cpp/extracted/mp
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG", "-D_WINDOWS",
        "-D_USRDLL", "-DREDALERT_EXPORTS", "-I.",
        "-isystem",
        os.path.join(os.environ["REPO_ROOT"], "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["mp.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"),
    indent=1,
)
PY

echo "==> translating"
find "$root/cpp/extracted/mp" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
rm -f mp.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mp.raw.rs
cd "$root"

echo "==> normalising"
python3 tools/normalize_cpp2rust.py cpp/extracted/mp/mp.raw.rs rust/cnc_mp/src/generated.rs

echo "==> regenerating the C ABI surface"
# The C ABI exposes every XMP_* function; gen_mp_abi.py writes src/abi.rs from
# the generated signatures and asserts there are at least 50 of them.
python3 tools/gen_mp_abi.py rust/cnc_mp/src/generated.rs rust/cnc_mp/src/abi.rs.tmp
COUNT=$(grep -c '#\[no_mangle\]' rust/cnc_mp/src/abi.rs.tmp)
if [[ "$COUNT" -lt 50 ]]; then
    echo "gen_mp_abi produced only $COUNT entry points; expected >= 50" >&2
    exit 1
fi
mv rust/cnc_mp/src/abi.rs.tmp rust/cnc_mp/src/abi.rs

echo "==> archiving raw output"
cp cpp/extracted/mp/mp.raw.rs rust/cnc_mp/generated/mp.raw.rs

rm -f cpp/extracted/mp/compile_commands.json cpp/extracted/mp/mp.raw.rs
echo "done"
