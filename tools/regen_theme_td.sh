#!/usr/bin/env bash
# Re-translate cpp/extracted/theme_td (`ThemeClass`, Tiberian Dawn).
#
# Closure: theme.cpp, its theme.h and themestub.h -- the shipped ThemeType
# enumerator order (37 themes, THEME_LAST = THEME_BFEARED 32), the
# TXT_THEME_* ids, the deterministic Text_String/stricmp/strstr/
# Sim_Random_Pick shims, the option/play globals, Special, GameToPlay and
# Scenario. `themestub.cpp` is the harness's recorder TU and is not translated.
#
# `tools/prepare_theme_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, 0 compile errors, every closure
# name reached, the stub carrying exactly that closure (THEME_COUNT 37,
# THEME_LAST 32, THEME_NONE -1, TIMER_SECOND 60).
#
# `tools/patch_theme_td_output.py` is the second post-step and asserts the
# shape and every shipped constant, restores the constructor, promotes the
# three fields and rebinds the closure globals/calls to the crate accessors and
# recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_theme_td.py" cpp/extracted/theme_td

cd cpp/extracted/theme_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/theme_td", "file": "theme.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DTIBERIANDAWN_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","theme.cpp","-o","theme.o"]}]
JSON2
rm -f theme.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o theme.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/theme_td/theme.raw.rs /tmp/cnc_theme_td.1.rs
python3 tools/patch_theme_td_output.py /tmp/cnc_theme_td.1.rs /tmp/cnc_theme_td.2.rs
cp /tmp/cnc_theme_td.2.rs rust/cnc_theme_td/src/generated.rs
mkdir -p rust/cnc_theme_td/generated
cp cpp/extracted/theme_td/theme.raw.rs rust/cnc_theme_td/generated/theme_td.raw.rs
rm -f cpp/extracted/theme_td/compile_commands.json cpp/extracted/theme_td/theme.raw.rs cpp/extracted/theme_td/theme.o
echo "done"
