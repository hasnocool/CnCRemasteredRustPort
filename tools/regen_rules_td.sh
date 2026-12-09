#!/usr/bin/env bash
# Re-translate cpp/extracted/rules_td (`DifficultyClass` + `RulesClass`,
# Tiberian Dawn twin).
#
# Closure: rules.cpp, its rules.h, and rulesstub.h -- the two default
# constructors plus the `DiffType`/`DIFF_COUNT` the `Diff` array member needs.
# There is no second TU: the unit touches no drawing, no table accessor and no
# virtual call.
#
# `tools/prepare_rules_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `rules.h`, the stub inserted, the extraction
# compiling to 0 errors under the compile_commands flags, every closure name and
# every shipped initialiser reached, and the stub carrying exactly `DiffType`'s
# five enumerators.
#
# `tools/patch_rules_td_output.py` is the second post-step and asserts the shape
# and every shipped constant, restoring both constructors (the normaliser drops
# them with cpp2rust's runtime trait) and rebinding the `Diff` array's element
# initialiser.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_rules_td.py" cpp/extracted/rules_td

cd cpp/extracted/rules_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/rules_td", "file": "rules.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","rules.cpp","-o","rules.o"]}]
JSON2
rm -f rules.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o rules.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/rules_td/rules.raw.rs /tmp/cnc_rules_td.1.rs
python3 tools/patch_rules_td_output.py /tmp/cnc_rules_td.1.rs /tmp/cnc_rules_td.2.rs
cp /tmp/cnc_rules_td.2.rs rust/cnc_rules_td/src/generated.rs
cp cpp/extracted/rules_td/rules.raw.rs rust/cnc_rules_td/generated/rules.raw.rs
rm -f cpp/extracted/rules_td/compile_commands.json cpp/extracted/rules_td/rules.raw.rs cpp/extracted/rules_td/rules.o
echo "done"
