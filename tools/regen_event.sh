#!/usr/bin/env bash
# Re-translate cpp/extracted/event (the Red Alert EventClass constructors
# and static tables).
#
# `EVENT.CPP` includes `function.h`, the umbrella over the whole game
# (457 own live lines). The only object-model reach, `EventClass::Execute`,
# is a dispatch into houses/technos/map/session; the pre-pass carves it
# out and it stays in the C++ core. Everything translated is the twelve
# constructors and the EventLength/EventNames tables, over stub scalar
# types, `SpecialClass`, target wrappers and the `PlayerPtr`/`Frame`
# globals (`eventstub.h`).
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_event.py" cpp/extracted/event
find "$root/cpp/extracted/event" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/event
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/event", "file": "event.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","event.cpp","-o","event.o"]}]
JSON2
rm -f event.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o event.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/event/event.raw.rs /tmp/cnc_event.1.rs
python3 tools/patch_event_output.py /tmp/cnc_event.1.rs /tmp/cnc_event.2.rs
mkdir -p rust/cnc_event/generated
cp /tmp/cnc_event.2.rs rust/cnc_event/src/generated.rs
cp cpp/extracted/event/event.raw.rs rust/cnc_event/generated/event.raw.rs
rm -f cpp/extracted/event/compile_commands.json cpp/extracted/event/event.raw.rs cpp/extracted/event/event.o
echo "done"
