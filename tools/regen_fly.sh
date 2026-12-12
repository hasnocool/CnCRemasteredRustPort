#!/usr/bin/env bash
# Re-translate cpp/extracted/fly (`FlyClass`).
#
# This unit was recorded as blocked by MSVC inline assembly, and the recorded
# reason was right about the wall and wrong about its cause: `calcx`/`calcy`,
# which `Coord_Move` reaches, are the shipped instruction sequence -- every step a
# 16-bit integer operation -- so they are a pure integer expression. They are
# migrated in `cnc_coord`, and the call routes there from `cnc_fly`'s post-pass, so
# the body exists exactly once.
#
# `tools/prepare_fly.py` runs first and asserts the extraction is still prepared:
# the umbrella routed at the module's own header, the stub carrying the closure the
# live code reaches, and both members present.
#
# `tools/patch_fly_output.py` is the second post-step, and its assertions are the
# unit's shape: the two members, the closure's spellings and every shipped
# `MPH_*`/`IMPACT_*` value, `div` spelled from the shipped semantics, and the
# coordinate narrowed to the four bytes the shipped DOS and Windows build carries
# -- the same width `cnc_coord` asserts.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_fly.py" cpp/extracted/fly
find "$root/cpp/extracted/fly" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/fly
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/fly", "file": "fly.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","fly.cpp","-o","fly.o"]}]
JSON2
rm -f fly.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o fly.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/fly/fly.raw.rs /tmp/cnc_fly.1.rs
python3 tools/patch_fly_output.py /tmp/cnc_fly.1.rs /tmp/cnc_fly.2.rs
cp /tmp/cnc_fly.2.rs rust/cnc_fly/src/generated.rs
cp cpp/extracted/fly/fly.raw.rs rust/cnc_fly/generated/fly.raw.rs
rm -f cpp/extracted/fly/compile_commands.json cpp/extracted/fly/fly.raw.rs fly.o
echo "done"