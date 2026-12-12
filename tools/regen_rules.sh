#!/usr/bin/env bash
# Re-translate cpp/extracted/rules (`RulesClass` from REDALERT/RULES.CPP).
#
# Closure: `rules.cpp`, its `rules.h`, `rulesstub.h`/`rulesstub.cpp` -- the
# typed INI getters, the type heaps, the theme table, the vortex setters, the
# ground/mission/crate tables, `Special`, `Rule` and the free name lookups --
# and `fixed.h`/`fixed.cpp`, so the ASCII constructor and the `_1_2`/`_1_4`/
# `_3_4` constants are the shipped ones.
#
# `rules.cpp` is the **last** translation unit, so the post-step's numeric
# suffixes are stable for that order.
#
# `tools/prepare_rules.py` runs first and asserts the extraction is still
# prepared: both umbrellas routed at `rulesstub.h`, the stub inserted after the
# guard, the extraction compiling to 0 errors under the exact flags, every
# member and every shipped initialiser present, the stub carrying exactly the
# closure, and both classes' fields at the shipped width.
#
# `tools/patch_rules_output.py` is the post-step: it asserts the shape and
# every shipped constant, restores the default constructor (the normaliser
# drops it with cpp2rust's runtime trait), rewrites the `Diff` array
# initialiser, fixes the fixed-valued `Get_Fixed` default argument, and maps
# the two remaining libc names onto the crate's closure.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_rules.py" cpp/extracted/rules

cd cpp/extracted/rules
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["fixed.cpp", "rulesstub.cpp", "rules.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f rules.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rules.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/rules/rules.raw.rs /tmp/cnc_rules.1.rs --bitfields cpp/extracted/rules/bitfields.json
python3 tools/patch_rules_output.py /tmp/cnc_rules.1.rs /tmp/cnc_rules.2.rs
mkdir -p rust/cnc_rules/generated
cp /tmp/cnc_rules.2.rs rust/cnc_rules/src/generated.rs
cp cpp/extracted/rules/rules.raw.rs rust/cnc_rules/generated/rules.raw.rs
rm -f cpp/extracted/rules/compile_commands.json cpp/extracted/rules/rules.raw.rs \
      cpp/extracted/rules/fixed.o cpp/extracted/rules/rulesstub.o \
      cpp/extracted/rules/rules.o
echo "done"
