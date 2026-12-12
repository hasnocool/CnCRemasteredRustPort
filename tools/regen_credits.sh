#!/usr/bin/env bash
# Re-translate cpp/extracted/credits (`CreditClass`, Red Alert).
# Closure: credits.cpp, its credits.h, and creditsstub.h -- the de-virtualised
# HouseClass/CDTimerClass/MouseClass stubs, the scheme table, the seen page and
# the display/sound declarations. `creditsstub.cpp` is the harness's second TU
# and is not translated.
#
# `tools/prepare_credits.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the shipped release defines, every closure name is reached, and
# the stub carries exactly that closure (`TBLACK` 0, `BLUE` 11, `BLACK` 12,
# `PCOLOR_GREY` 7, `TPF_*` 6/16/256/8192, `VOC_MONEY_UP`/`VOC_MONEY_DOWN`
# 82/83, `RESFACTOR` 2, `TICKS_PER_SECOND` 15).
#
# `tools/patch_credits_output.py` is the second post-step and asserts the
# shape and every shipped constant, restoring the constructor, rebinding the
# closure calls to the crate recorders and the shipped `Bound` clamp.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_credits.py" cpp/extracted/credits
find "$root/cpp/extracted/credits" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/credits
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/credits", "file": "credits.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","credits.cpp","-o","credits.o"]}]
JSON2
rm -f credits.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o credits.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/credits/credits.raw.rs /tmp/cnc_credits.1.rs
python3 tools/patch_credits_output.py /tmp/cnc_credits.1.rs /tmp/cnc_credits.2.rs
cp /tmp/cnc_credits.2.rs rust/cnc_credits/src/generated.rs
mkdir -p rust/cnc_credits/generated
cp cpp/extracted/credits/credits.raw.rs rust/cnc_credits/generated/credits.raw.rs
rm -f cpp/extracted/credits/compile_commands.json cpp/extracted/credits/credits.raw.rs cpp/extracted/credits/credits.o
echo "done"
