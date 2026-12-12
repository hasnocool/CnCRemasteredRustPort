#!/usr/bin/env bash
# Re-translate cpp/extracted/tracker (`Detach_This_From_All`).
# Closure: tracker.cpp, tracker.h, and trackerstub.h -- the de-virtualised ten
# object collections, the map/logic pair, the one-argument chronal vortex, both
# trigger collections, `As_TriggerType` and `Target_Legal`.
# `trackerstub.cpp` is the harness's second TU and is not translated.
#
# `tools/prepare_tracker.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, both TUs compile to 0 errors under
# the compile_commands flags, every closure name is reached, and the stub
# carries the shipped `TARGET` (`long`), the two RTTI constants (26, 27), the
# `Build_Target` shift (24), and the one-argument vortex call.
#
# `tools/patch_tracker_output.py` is the second post-step: it rebinds the
# `extern` globals to the crate's model accessors, wires `Target_Legal` /
# `As_TriggerType`, and replaces cpp2rust's `Box::from_raw` for `delete tp` with
# the destructor-only model call. The raw output is kept under
# rust/cnc_tracker/generated/.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_tracker.py" cpp/extracted/tracker
find "$root/cpp/extracted/tracker" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/tracker
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/tracker", "file": "tracker.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","tracker.cpp","-o","tracker.o"]}]
JSON2
rm -f tracker.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o tracker.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/tracker/tracker.raw.rs /tmp/cnc_tracker.1.rs
python3 tools/patch_tracker_output.py /tmp/cnc_tracker.1.rs /tmp/cnc_tracker.2.rs
cp /tmp/cnc_tracker.2.rs rust/cnc_tracker/src/generated.rs
cp cpp/extracted/tracker/tracker.raw.rs rust/cnc_tracker/generated/tracker.raw.rs
rm -f cpp/extracted/tracker/compile_commands.json cpp/extracted/tracker/tracker.raw.rs cpp/extracted/tracker/tracker.o
echo "done"
