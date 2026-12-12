#!/usr/bin/env bash
# Re-translate cpp/extracted/credits_td (`CreditClass`, Tiberian Dawn).
# Closure: credits.cpp, its credits.h, and creditsstub.h -- the de-virtualised
# HouseClass/TabClass/DisplayClass stubs, the seen page and the display/sound
# declarations. `creditsstub.cpp` is the harness's second TU and is not
# translated.
#
# `tools/prepare_credits_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the compile_commands flags, every closure name is reached, and
# the stub carries exactly that closure (`TBLACK` 0, `BLUE` 11, `BLACK` 12,
# `TPF_*` 9/256/16384, `VOL_1` 25, `VOC_UP`/`VOC_DOWN` 69/70).
#
# `tools/patch_credits_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, restoring the constructor, rebinding the
# closure calls to the crate recorders and the shipped `Bound` clamp.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_credits_td.py" cpp/extracted/credits_td
find "$root/cpp/extracted/credits_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/credits_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/credits_td", "file": "credits.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","credits.cpp","-o","credits.o"]}]
JSON2
rm -f credits.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o credits.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/credits_td/credits.raw.rs /tmp/cnc_credits_td.1.rs
python3 tools/patch_credits_td_output.py /tmp/cnc_credits_td.1.rs /tmp/cnc_credits_td.2.rs
cp /tmp/cnc_credits_td.2.rs rust/cnc_credits_td/src/generated.rs
cp cpp/extracted/credits_td/credits.raw.rs rust/cnc_credits_td/generated/credits.raw.rs
rm -f cpp/extracted/credits_td/compile_commands.json cpp/extracted/credits_td/credits.raw.rs cpp/extracted/credits_td/credits.o
echo "done"
