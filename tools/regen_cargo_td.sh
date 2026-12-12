#!/usr/bin/env bash
# Re-translate cpp/extracted/cargo_td (`CargoClass`, the Tiberian Dawn twin).
#
# `TIBERIANDAWN/CARGO.CPP` is 39 own live lines: `Attach`, `Detach_Object` and
# `Attached_Object`. The closure the extraction carries is exactly two names:
#
#   1. `function.h` is routed at `cargo.h`, which includes `cargostub.h` right
#      after its guard. The stub is the de-virtualized object model: the
#      `ObjectClass::Next` intrusive list pointer and `FootClass` with the
#      `Limbo` call the unit makes before linking a passed object.
#   2. The stub records `FootClass::Limbo` (its shipped body lives in
#      `FOOT.CPP`) and gives each node an `Id`, so the differential harness can
#      compare the two implementations' chains without comparing addresses.
#
# `tools/prepare_cargo_td.py` runs first and asserts the extraction is still
# prepared: the umbrella routed at the module header, the stub after the guard,
# every member and shipped width present, the stub carrying exactly the
# closure, and 0 compile errors under the exact flags.
#
# `tools/patch_cargo_td_output.py` is the post-step. It asserts the shipped
# shape -- the base pointer, the two `CargoClass` members, the six methods and
# the three shipped bodies -- before it:
#
#   * flattens `ObjectClass` into `FootClass` via normalize --hierarchy
#     (the base's `Next` first; prepare_cargo_td.py writes the manifest);
#   * restores the two implicit upcasts of a `FootClass *` into the
#     `ObjectClass *` list slots;
#   * publishes `Quantity` and `CargoHold` for the Rust API;
#   * restores the inline default constructor the normaliser dropped.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_cargo_td.py" cpp/extracted/cargo_td

cd cpp/extracted/cargo_td
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/cargo_td", "file": "cargo.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","cargo.cpp","-o","cargo.o"]}]
JSON2
rm -f cargo.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o cargo.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/cargo_td/cargo.raw.rs /tmp/cnc_cargo_td.1.rs --hierarchy cpp/extracted/cargo_td/hierarchy.json
python3 tools/patch_cargo_td_output.py /tmp/cnc_cargo_td.1.rs /tmp/cnc_cargo_td.2.rs
cp /tmp/cnc_cargo_td.2.rs rust/cnc_cargo_td/src/generated.rs
mkdir -p rust/cnc_cargo_td/generated
cp cpp/extracted/cargo_td/cargo.raw.rs rust/cnc_cargo_td/generated/cargo_td.raw.rs
rm -f cpp/extracted/cargo_td/compile_commands.json cpp/extracted/cargo_td/cargo.raw.rs cpp/extracted/cargo_td/cargo.o
echo "done"
