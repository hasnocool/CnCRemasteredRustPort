#!/usr/bin/env bash
# Re-translate cpp/extracted/profile (the Red Alert private-profile API and the
# binary serialisation helpers).
#
# `PROFILE.CPP` includes `function.h`, the umbrella over the whole object model.
# Measured: 388 own live lines and two class names. The only OO reach,
# `Read_Private_Config_Struct`, builds an `INIClass` over a `FileClass`; the
# pre-pass carves it out and it stays in the C++ core. Everything translated is
# standalone code: the six `WW*` scanner calls and the fourteen
# `Read_Bin_*` / `Write_Bin_*` helpers.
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

python3 "$root/tools/prepare_profile.py" cpp/extracted/profile

cd cpp/extracted/profile
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/profile", "file": "profile.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","profile.cpp","-o","profile.o"]}]
JSON2
rm -f profile.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o profile.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/profile/profile.raw.rs /tmp/cnc_profile.1.rs
python3 tools/patch_profile_output.py /tmp/cnc_profile.1.rs /tmp/cnc_profile.2.rs
mkdir -p rust/cnc_profile/generated
cp /tmp/cnc_profile.2.rs rust/cnc_profile/src/generated.rs
cp cpp/extracted/profile/profile.raw.rs rust/cnc_profile/generated/profile.raw.rs
rm -f cpp/extracted/profile/compile_commands.json cpp/extracted/profile/profile.raw.rs cpp/extracted/profile/profile.o
echo "done"
