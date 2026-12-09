#!/usr/bin/env bash
# Re-translate cpp/extracted/gauge_td (`GaugeClass`/`TriColorGaugeClass`,
# Tiberian Dawn copy).
# Closure: gauge.cpp, its gauge.h, and gaugestub.h -- the de-virtualised
# GadgetClass/ControlClass chain. `gaugestub.cpp` is the closure's state and
# display TU: the gadget statics, the cursor and the recorders. It is
# translated with the module so the Rust side owns the same state.
#
# `tools/prepare_gauge_td.py` runs first and asserts the extraction is still
# prepared: `function.h` routed at the stub, the extraction compiles to 0
# errors under the compile_commands flags for both TUs, every closure name is
# reached, and the stub carries exactly that closure (`BOXSTYLE_GREEN_DOWN` 6,
# `BOXSTYLE_GREEN_RAISED` 7, `CC_BRIGHT_GREEN` 167, `PINK`/`YELLOW`/`GREEN`
# 6/5/3, the FlagEnum bits and the key constants).
#
# `tools/patch_gauge_td_output.py` is the second post-step and asserts the
# shape, the constants and the shipped pixel arithmetic, restores the three
# base constructors, rebinds the qualified base and virtual calls the
# flattening made recursive, and exposes stable names for the translated
# closure state.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_gauge_td.py" cpp/extracted/gauge_td

cd cpp/extracted/gauge_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/gauge_td", "file": "gauge.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","gauge.cpp","-o","gauge.o"]},
 {"directory": "$root/cpp/extracted/gauge_td", "file": "gaugestub.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","gaugestub.cpp","-o","gaugestub.o"]}]
JSON2
rm -f gauge.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o gauge.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/gauge_td/gauge.raw.rs /tmp/cnc_gauge_td.1.rs
python3 tools/patch_gauge_td_output.py /tmp/cnc_gauge_td.1.rs /tmp/cnc_gauge_td.2.rs
cp /tmp/cnc_gauge_td.2.rs rust/cnc_gauge_td/src/generated.rs
cp cpp/extracted/gauge_td/gauge.raw.rs rust/cnc_gauge_td/generated/gauge_td.raw.rs
rm -f cpp/extracted/gauge_td/compile_commands.json cpp/extracted/gauge_td/gauge.raw.rs cpp/extracted/gauge_td/gauge.o cpp/extracted/gauge_td/gaugestub.o
echo "done"
