#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mplayer_td.py" cpp/extracted/mplayer_td
find "$root/cpp/extracted/mplayer_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mplayer_td
python3 - <<'PY'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["mplayerstub.cpp", "mplayer_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f mplayer_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mplayer_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mplayer_td/mplayer_td.raw.rs ${TMPDIR:-/tmp}/cnc_mplayer_td.1.rs
python3 tools/patch_mplayer_td_output.py ${TMPDIR:-/tmp}/cnc_mplayer_td.1.rs ${TMPDIR:-/tmp}/cnc_mplayer_td.2.rs
mkdir -p rust/cnc_mplayer_td/generated
cp ${TMPDIR:-/tmp}/cnc_mplayer_td.2.rs rust/cnc_mplayer_td/src/generated.rs
cp cpp/extracted/mplayer_td/mplayer_td.raw.rs rust/cnc_mplayer_td/generated/mplayer_td.raw.rs
rm -f cpp/extracted/mplayer_td/compile_commands.json cpp/extracted/mplayer_td/mplayer_td.raw.rs cpp/extracted/mplayer_td/mplayerstub.o cpp/extracted/mplayer_td/mplayer_td.o
echo "done"
