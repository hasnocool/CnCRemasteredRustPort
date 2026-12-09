#!/usr/bin/env bash
# Re-translate cpp/extracted/theme (`ThemeClass`, Red Alert).
#
# Closure: theme.cpp, its theme.h and themestub.h -- the shipped ThemeType
# enumerator order (31 themes), the TXT_THEME_* ids, the house bit flags, the
# deterministic Text_String/stricmp/strstr/Sim_Random_Pick shims, the
# option/play globals and the solo-play state. `themestub.cpp` is the harness's
# recorder TU and is not translated.
#
# `tools/prepare_theme.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the shipped release defines, every closure name is reached, and
# the stub carries exactly that closure (THEME_COUNT 31, THEME_LAST 30,
# THEME_QUIET -3, THEME_NONE -1, TIMER_SECOND 60, HOUSEF_ALLIES 982,
# HOUSEF_SOVIET 1064).
#
# `tools/patch_theme_output.py` is the second post-step and asserts the shape
# and every shipped constant, restores the constructor, promotes the three
# fields and rebinds the closure globals/calls to the crate accessors and
# recorders.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_theme.py" cpp/extracted/theme

cd cpp/extracted/theme
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/theme", "file": "theme.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DENGLISH","-DWIN32","-DNDEBUG","-D_WINDOWS","-D_USRDLL","-DREDALERT_EXPORTS","-I.","-isystem","$root/cpp/win32shim","-c","theme.cpp","-o","theme.o"]}]
JSON2
rm -f theme.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o theme.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/theme/theme.raw.rs /tmp/cnc_theme.1.rs
python3 tools/patch_theme_output.py /tmp/cnc_theme.1.rs /tmp/cnc_theme.2.rs
cp /tmp/cnc_theme.2.rs rust/cnc_theme/src/generated.rs
mkdir -p rust/cnc_theme/generated
cp cpp/extracted/theme/theme.raw.rs rust/cnc_theme/generated/theme.raw.rs
rm -f cpp/extracted/theme/compile_commands.json cpp/extracted/theme/theme.raw.rs cpp/extracted/theme/theme.o
echo "done"
