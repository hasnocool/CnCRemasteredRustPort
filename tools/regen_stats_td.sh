#!/usr/bin/env bash
# Re-translate cpp/extracted/stats_td (`TIBERIANDAWN/STATS.CPP`).
#
# The game's internet-statistics module. Almost all of it is inside `#if (0)`;
# the live unit is four globals (`GameTimerInUse`, `GameTimer`, `GameEndTime`,
# `PacketLater`) and three functions (`Send_Statistics_Packet` -- empty as
# compiled -- `Register_Game_Start_Time`, `Register_Game_End_Time`). Measured:
# 30 own live lines, and the only `*Class` name is `TimerClass`.
#
# `tools/prepare_stats_td.py` runs first: `function.h` is routed at
# `statstub.h` (the Tiberian Dawn `TimerClass` narrowed to the members this
# unit reaches, with the shipped `WIN32LIB/TIMER.CPP` bodies in
# `statsstub.cpp`), the three dead includes are dropped, `GameEndTime` is
# pinned to `int32_t`, and both translation units compile at 0 errors.
#
# `tools/patch_stats_td_output.py` is the second post-step: it removes the
# empty `register_static_destructor` hook the translator leaves for
# `~TimerClass(){}`.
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

python3 "$root/tools/prepare_stats_td.py" cpp/extracted/stats_td
find "$root/cpp/extracted/stats_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/stats_td
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.",
        "-c", file, "-o", file + ".o",
    ]

files = ["stats.cpp", "statsstub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f stats.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o stats.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/stats_td/stats.raw.rs /tmp/cnc_stats_td.1.rs
python3 tools/patch_stats_td_output.py /tmp/cnc_stats_td.1.rs /tmp/cnc_stats_td.2.rs
mkdir -p rust/cnc_stats_td/generated
cp /tmp/cnc_stats_td.2.rs rust/cnc_stats_td/src/generated.rs
cp cpp/extracted/stats_td/stats.raw.rs rust/cnc_stats_td/generated/stats.raw.rs
rm -f cpp/extracted/stats_td/compile_commands.json cpp/extracted/stats_td/stats.raw.rs cpp/extracted/stats_td/stats.o cpp/extracted/stats_td/statsstub.o
echo "done"
