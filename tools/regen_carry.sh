#!/usr/bin/env bash
# Re-translate cpp/extracted/carry (`CarryoverClass`).
#
# `REDALERT/CARRY.CPP` is 64 own live lines: the record constructor and
# `Create`. The closure is the object model the two members touch:
#
#   1. `function.h` is routed at `carry.h`, which includes `carrystub.h` right
#      after its guard. The stub carries exactly the closure: the de-virtualized
#      `LinkClass` and `TechnoClass`, the four `*TypeClass` objects and their
#      one-byte `Type`, `RTTIType`/`HousesType`, `Coord_Cell`/`Cell_Coord` with
#      the shipped bodies, and `ScenarioInit`.
#   2. `COORDINATE` is pinned to `uint32_t`: the shipped `unsigned long` is four
#      bytes on Win32 and eight on this host.
#   3. `ScenarioInit` and the four `As_Reference` lookups live outside the
#      translated unit; `patch_carry_output.py` gives them Rust definitions.
#
# `tools/prepare_carry.py` runs first and asserts the extraction is still
# prepared: the umbrella routed, the stub after the guard, the pinned width,
# every member present, the stub carrying exactly the closure, and 0 compile
# errors under the exact flags.
#
# `tools/patch_carry_output.py` is the post-step. It asserts the shipped shape
# (the five members and their widths, both constructors, the four RTTI tags,
# `HOUSE_NONE`, both conversions) before it:
#
#   * flattens `LinkClass` into `CarryoverClass` (the two base pointers first);
#   * flattens `TechnoClass` into the four constructed objects, because
#     `Create` casts the base pointer back down to read `Class->Type`;
#   * restores the upcast of each `new` into the `TechnoClass *` local;
#   * defines `ScenarioInit` and the four `As_Reference` lookups;
#   * records, in `Unlimbo`, the object built and the `ScenarioInit` value at
#     that moment, so the differential harness can compare it.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_carry.py" cpp/extracted/carry

cd cpp/extracted/carry
cat > compile_commands.json <<JSON2
[{"directory": "$root/cpp/extracted/carry", "file": "carry.cpp", "arguments": ["clang","-x","c++","-std=gnu++14","-fms-extensions","-w","-DTRUE_FALSE_DEFINED","-I.","-isystem","$root/cpp/win32shim","-c","carry.cpp","-o","carry.o"]}]
JSON2
rm -f carry.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o carry.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/carry/carry.raw.rs /tmp/cnc_carry.1.rs
python3 tools/patch_carry_output.py /tmp/cnc_carry.1.rs /tmp/cnc_carry.2.rs
cp /tmp/cnc_carry.2.rs rust/cnc_carry/src/generated.rs
mkdir -p rust/cnc_carry/generated
cp cpp/extracted/carry/carry.raw.rs rust/cnc_carry/generated/carry.raw.rs
rm -f cpp/extracted/carry/compile_commands.json cpp/extracted/carry/carry.raw.rs cpp/extracted/carry/carry.o
echo "done"
