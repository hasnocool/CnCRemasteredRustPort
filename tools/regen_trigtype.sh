#!/usr/bin/env bash
# Re-translate cpp/extracted/trigtype (`TriggerTypeClass`, Red Alert).
#
# `REDALERT/TRIGTYPE.CPP` is the trigger type: constructor/destructor, the
# pool new/delete, As_Target, Detach, Attaches_To, Read_INI, Fill_In,
# Write_INI, Build_INI_Entry, Init and From_Name. The unit includes
# `function.h`, the whole object model; measured, its live lines reach
# only `AbstractTypeClass` and `CCINIClass` besides the module itself.
#
#   1. `function.h` is routed at `trigtype.h`, which includes
#      `trigtypestub.h` after its guard. The stub de-virtualises the
#      abstract-type base, supplies the event/action token parsers and
#      `Attaches_To`, the team/trigger heaps and the INI store.
#   2. The shipped `assert` call is replaced with the release build's
#      `NDEBUG` no-op; the body stays verbatim.
#   3. `trigtypestub.cpp` is the harness's second TU and is not
#      translated: it defines the INI-format counter and the two heaps.
#
# `tools/prepare_trigtype.py` runs first and asserts the extraction is
# still prepared: the umbrella routed, the stub after the guard, both TUs
# at 0 errors, every member present, the closure reached, and the pinned
# constants.
#
# `tools/patch_trigtype_output.py` is the second post-step. It asserts
# the shipped shape before it restores the flattened base prefix and the
# default constructor, lowers `new` onto the pool, maps the remaining
# library calls onto the shim, and defines the globals.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_trigtype.py" cpp/extracted/trigtype
find "$root/cpp/extracted/trigtype" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/trigtype
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/trigtype", "file": "trigtype.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","trigtype.cpp","-o","trigtype.o"]}]
JSON2
rm -f trigtype.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o trigtype.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/trigtype/trigtype.raw.rs /tmp/cnc_trigtype.1.rs
python3 tools/patch_trigtype_output.py /tmp/cnc_trigtype.1.rs /tmp/cnc_trigtype.2.rs
cp /tmp/cnc_trigtype.2.rs rust/cnc_trigtype/src/generated.rs
cp cpp/extracted/trigtype/trigtype.raw.rs rust/cnc_trigtype/generated/trigtype.raw.rs
rm -f cpp/extracted/trigtype/compile_commands.json cpp/extracted/trigtype/trigtype.raw.rs cpp/extracted/trigtype/trigtype.o
echo "done"
