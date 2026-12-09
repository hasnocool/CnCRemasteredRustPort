#!/usr/bin/env bash
# Re-translate cpp/extracted/profile_td (the Tiberian Dawn private-profile API).
#
# `PROFILE.CPP` includes `function.h`, the umbrella over the whole object model,
# but measurement says the unit reaches **zero** classes: 231 own live lines, and
# its whole closure is `NewConfigType`, `MAX_ENTRY_SIZE`, and the C-library/CRT
# helpers `memicmp`, `strupr`, `strtrim` plus the standard string/stdio calls.
# Unlike the Red Alert copy it never touches `INIClass`. The pre-pass routes the
# umbrella at `profile.h` -> `profilestub.h` and asserts the extraction compiles
# with 0 errors under the same flags this script uses.
#
# Stages, verbatim:
#   prepare -> compile_commands.json -> rm raw -> cpp2rust -> normalize -> patch
#   -> copy both files -> cleanup
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_profile_td.py" cpp/extracted/profile_td

cd cpp/extracted/profile_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/profile_td", "file": "profile.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","profile.cpp","-o","profile.o"]}]
JSON2
rm -f profile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o profile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/profile_td/profile.raw.rs /tmp/cnc_profile_td.1.rs
python3 tools/patch_profile_td_output.py /tmp/cnc_profile_td.1.rs /tmp/cnc_profile_td.2.rs
mkdir -p rust/cnc_profile_td/generated
cp /tmp/cnc_profile_td.2.rs rust/cnc_profile_td/src/generated.rs
cp cpp/extracted/profile_td/profile.raw.rs rust/cnc_profile_td/generated/profile_td.raw.rs
rm -f cpp/extracted/profile_td/compile_commands.json cpp/extracted/profile_td/profile.raw.rs cpp/extracted/profile_td/profile.o
echo "done"
