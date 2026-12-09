#!/usr/bin/env bash
# Re-translate cpp/extracted/gadget_td (`GadgetClass`, the Tiberian Dawn
# gadget system).
#
# The unit is the whole gadget class: the constructor, the click test, the
# enable/disable/focus/sticky bookkeeping, the list sweeps, the input dispatch
# and the redraw gate (`GADGET.CPP`). `gadget.h` includes `link.h`;
# `tools/prepare_gadget_td.py` routes that at `gadgetstub.h`, which carries
# `LinkClass` with the shipped `LINK.CPP` bodies and the scripted input
# source. `tools/patch_gadget_td_output.py` asserts the shipped key values and
# flag mapping, publishes the flattened surface and routes the input closure.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_gadget_td.py" cpp/extracted/gadget_td

cd cpp/extracted/gadget_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/gadget_td", "file": "gadget.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","gadget.cpp","-o","gadget.o"]}]
JSON2
rm -f gadget.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o gadget.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/gadget_td/gadget.raw.rs /tmp/cnc_gadget_td.1.rs
python3 tools/patch_gadget_td_output.py /tmp/cnc_gadget_td.1.rs /tmp/cnc_gadget_td.2.rs
cp /tmp/cnc_gadget_td.2.rs rust/cnc_gadget_td/src/generated.rs
mkdir -p rust/cnc_gadget_td/generated
cp cpp/extracted/gadget_td/gadget.raw.rs rust/cnc_gadget_td/generated/gadget_td.raw.rs
rm -f cpp/extracted/gadget_td/compile_commands.json cpp/extracted/gadget_td/gadget.raw.rs cpp/extracted/gadget_td/gadget.o
echo "done"
