#!/usr/bin/env bash
# Re-translate cpp/extracted/nulldlg (`Select_Serial_Dialog`).
#
# Closure: nulldlg.cpp plus nulldlgstub.h -- `GameType` from `SESSION.H`,
# verbatim, the only external name the unit's single live line reaches.
# Everything else in the shipped file is inside `#if (0)//PG` and is
# excluded by the preprocessor before cpp2rust ever sees it; the extraction
# keeps those bytes verbatim and they are never translated.
#
# `tools/prepare_nulldlg.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction's line/byte
# shape unchanged, the `#if (0)` block and the live function verbatim, the
# closure names reached and no dead entry point reached in the
# preprocessed output.
#
# `tools/patch_nulldlg_output.py` is the second post-step, and its
# assertions are the unit's shape: `Select_Serial_Dialog` present, all nine
# `GameType` values at their shipped numbers (`GAME_NORMAL` is 0 -- the
# whole module is that return), and no dead body translated.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_nulldlg.py" cpp/extracted/nulldlg
find "$root/cpp/extracted/nulldlg" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/nulldlg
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

files = ["nulldlg.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f nulldlg.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o nulldlg.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/nulldlg/nulldlg.raw.rs /tmp/cnc_nulldlg.1.rs
python3 tools/patch_nulldlg_output.py /tmp/cnc_nulldlg.1.rs /tmp/cnc_nulldlg.2.rs
mkdir -p rust/cnc_nulldlg/generated rust/cnc_nulldlg/src
cp /tmp/cnc_nulldlg.2.rs rust/cnc_nulldlg/src/generated.rs
cp cpp/extracted/nulldlg/nulldlg.raw.rs rust/cnc_nulldlg/generated/nulldlg.raw.rs
rm -f cpp/extracted/nulldlg/compile_commands.json cpp/extracted/nulldlg/nulldlg.raw.rs
echo "done"
