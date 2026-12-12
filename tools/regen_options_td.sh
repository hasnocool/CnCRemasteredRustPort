#!/usr/bin/env bash
# Re-translate cpp/extracted/options_td (`OptionsClass`, the Tiberian Dawn
# options store).
#
# The unit is the options store: the constructor's defaults, the eight
# settings, `Load_Settings`/`Save_Settings`, `Set`, `Normalize_Delay` and the
# palette fixup (`OPTIONS.CPP`). `optionsstub.h` carries the COORDA.ASM
# conversions verbatim, the `Bound` clamp, the timer pair, the sound/palette
# layer, `CCFileClass`, the INI staging-buffer calls, `Obfuscate` and the
# `SpecialClass` bits.
# `tools/patch_options_td_output.py` asserts the shipped values and call sites,
# restores the constructor the normaliser drops and routes the closure.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_options_td.py" cpp/extracted/options_td
find "$root/cpp/extracted/options_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/options_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/options_td", "file": "options.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","options.cpp","-o","options.o"]}]
JSON2
rm -f options.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o options.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/options_td/options.raw.rs /tmp/cnc_options_td.1.rs --bitfields cpp/extracted/options_td/bitfields.json
python3 tools/patch_options_td_output.py /tmp/cnc_options_td.1.rs /tmp/cnc_options_td.2.rs
cp /tmp/cnc_options_td.2.rs rust/cnc_options_td/src/generated.rs
mkdir -p rust/cnc_options_td/generated
cp cpp/extracted/options_td/options.raw.rs rust/cnc_options_td/generated/options_td.raw.rs
rm -f cpp/extracted/options_td/compile_commands.json cpp/extracted/options_td/options.raw.rs cpp/extracted/options_td/options.o
echo "done"
