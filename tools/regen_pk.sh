#!/usr/bin/env bash
# Re-translate the `REDALERT/PK.CPP` closure and regenerate `cnc_pk`.
#
# Extraction: `cpp/extracted/pk/` (shared with the `pkstraw`/`pkpipe` closures,
# which is why the directory is named for this unit). Closure for `PK.CPP`
# alone:
#
#   pk.cpp   -- the PKey class
#   int.cpp  -- the template statics (`Int<64>::Error` and friends)
#   mp.cpp   -- the long-precision engine PKey stores its numbers in
#   straw.cpp -- `XMP_Randomize` calls `Straw::Get`; the class body must exist
#
# `tools/prepare_pk_digits.py` is the prepare step: it pins `digit` (declared
# `unsigned long` in mp.h) to `uint32_t`, which is what the Win32 target uses
# and what every `precision * sizeof(digit)` in the engine assumes. It is
# idempotent and already applied to the checked-in extraction.
#
# Post-step: tools/patch_pk_output.py asserts the shape (digit pin, the shipped
# template statics, the complete PKey surface, and that `Generate`'s compiled
# out body was not resurrected).
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

cd cpp/extracted/pk
python3 "$root/tools/prepare_pk_digits.py" .
find "$root/cpp/extracted/pk" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I.", "-c", file, "-o", file + ".o",
    ]

files = ["pk.cpp", "int.cpp", "mp.cpp", "straw.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f pk.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o pk.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/pk/pk.raw.rs /tmp/cnc_pk.norm.rs
python3 tools/patch_pk_output.py /tmp/cnc_pk.norm.rs rust/cnc_pk/src/generated.rs
cp cpp/extracted/pk/pk.raw.rs rust/cnc_pk/generated/pk.raw.rs
rm -f cpp/extracted/pk/compile_commands.json cpp/extracted/pk/pk.raw.rs
echo "done"
