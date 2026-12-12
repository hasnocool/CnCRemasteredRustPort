#!/usr/bin/env bash
# Re-translate cpp/extracted/score_td (the Tiberian Dawn score screen).
#
# The unit is the ScoreAnimClass hierarchy, TextBlitClass,
# ScoreClass::Presentation and helpers, the infantry-men helpers and
# Multi_Score_Presentation (1233 own live lines, measured):
#
#   1. `function.h` is routed at `score.h`, which includes `scorestub.h`
#      right after its guard. The stub carries the graphic pages, the
#      countdown timers over one global tick, the house/logic/infantry
#      tables, the fake hall-of-fame file, options/theme/map/mouse/
#      keyboard and recorders for the window/animation/sound/text layer.
#   2. `tools/prepare_score_td.py` runs first and asserts the extraction is
#      still prepared: umbrella routed, stub after the guard, the members
#      present, the stub carrying exactly the closure, 0 compile errors.
#   3. `tools/patch_score_td_output.py` is the post-step. It asserts the
#      shipped values and call sites, then:
#        * flattens GraphicBufferClass/CCFileClass onto their base fields,
#        * restores the ScoreAnimClass base-constructor calls and the
#          Text_String conversion, adds the CNC_Kind discriminator and
#          replaces the virtual Update dispatch with a kind switch,
#        * routes the page/timer/house/logic/file/text/input closure onto
#          the crate's recorders and scripted fixtures.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_score_td.py" cpp/extracted/score_td
find "$root/cpp/extracted/score_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/score_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/score_td", "file": "score.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","score.cpp","-o","score.o"]}]
JSON2
rm -f score.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o score.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/score_td/score.raw.rs /tmp/cnc_score_td.1.rs
python3 tools/patch_score_td_output.py /tmp/cnc_score_td.1.rs /tmp/cnc_score_td.2.rs
cp /tmp/cnc_score_td.2.rs rust/cnc_score_td/src/generated.rs
mkdir -p rust/cnc_score_td/generated
cp cpp/extracted/score_td/score.raw.rs rust/cnc_score_td/generated/score_td.raw.rs
rm -f cpp/extracted/score_td/compile_commands.json cpp/extracted/score_td/score.raw.rs cpp/extracted/score_td/score.o
echo "done"
