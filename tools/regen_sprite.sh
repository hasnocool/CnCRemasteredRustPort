#!/usr/bin/env bash
# Re-translate cpp/extracted/sprite (`GraphicBufferClass::Scale_Rotate`).
#
# Closure: sprite.cpp plus sprite.h -> spritestub.h, the three plain classes the
# interpolation touches. `tools/prepare_sprite.py` runs first and asserts the
# extraction is still prepared: `<wwlib32.h>` routed at the stub, `long` pinned
# to `int32_t`, and `Scale_Rotate` plus both tables present.
#
# Two post-steps, each asserted:
#   1. normalize_cpp2rust.py  -- generic cpp2rust fixes (the two file-scope
#                                tables become `OnceLock` accessors).
#   2. patch_sprite_output.py -- the module's shape: both tables, the one
#                                member, the two stub members, public fields.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_sprite.py" cpp/extracted/sprite

cd cpp/extracted/sprite
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/sprite", "file": "sprite.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","sprite.cpp","-o","sprite.o"]},{"directory": "$root/cpp/extracted/sprite", "file": "spritestub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-DWIN32","-I.","-c","spritestub.cpp","-o","spritestub.o"]}]
JSON2
rm -f sprite.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o sprite.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/sprite/sprite.raw.rs /tmp/cnc_sprite.1.rs
python3 tools/patch_sprite_output.py /tmp/cnc_sprite.1.rs /tmp/cnc_sprite.2.rs
cp /tmp/cnc_sprite.2.rs rust/cnc_sprite/src/generated.rs
cp cpp/extracted/sprite/sprite.raw.rs rust/cnc_sprite/generated/sprite.raw.rs
rm -f cpp/extracted/sprite/compile_commands.json cpp/extracted/sprite/sprite.raw.rs
echo "done"
