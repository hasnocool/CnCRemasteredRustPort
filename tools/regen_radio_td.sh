#!/usr/bin/env bash
# Re-translate cpp/extracted/radio_td (`RadioClass`, Tiberian Dawn twin).
# Closure: radio.cpp plus radio.h, which reaches the object model through
# radiostub.h (the flattened `MissionClass`, the message enum, `GameActive` and
# `LParam`), and radiostub.cpp for the globals and the two save/load pointer
# fixups whose bodies live in IOOBJ.CPP.
#
# `tools/prepare_radio_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at `radio.h`, no umbrella include left, the enum
# name-for-name against TIBERIANDAWN/DEFINES.H (RADIO_COUNT=35), the table's 33
# strings, the single `LastMessage`, the closure present and the Red Alert
# twin's `Old[3]`/`RADIO_CANT`/`RADIO_ALL_DONE` absent, and 0 compile errors.
#
# `tools/patch_radio_td_output.py` is the second post-step. It asserts the
# shipped shape (the flattened struct, the four methods, both inherited bodies,
# every enumerator value, and the 33-of-35 table) before it:
#
#   * lowers the two undeclared globals (`GameActive_0`, `LParam_1`) and defines
#     them;
#   * restores the implicit `TechnoClass`/`RadioClass` upcast in
#     `Contact_With_Whom` and the base `this` upcasts;
#   * re-emits the shipped inline constructor the normaliser dropped;
#   * publishes the flattened fields and methods the crate drives.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_radio_td.py" cpp/extracted/radio_td
find "$root/cpp/extracted/radio_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/radio_td
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-isystem", os.path.join(root, "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["radio.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f radio.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o radio.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/radio_td/radio.raw.rs /tmp/cnc_radio_td.1.rs
python3 tools/patch_radio_td_output.py /tmp/cnc_radio_td.1.rs /tmp/cnc_radio_td.2.rs
cp /tmp/cnc_radio_td.2.rs rust/cnc_radio_td/src/generated.rs
mkdir -p rust/cnc_radio_td/generated
cp cpp/extracted/radio_td/radio.raw.rs rust/cnc_radio_td/generated/radio_td.raw.rs
rm -f cpp/extracted/radio_td/compile_commands.json cpp/extracted/radio_td/radio.raw.rs cpp/extracted/radio_td/radio.o
echo "done"
