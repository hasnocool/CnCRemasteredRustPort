#!/usr/bin/env bash
# Re-translate cpp/extracted/internet_td_td (TIBERIANDAWN/INTERNET.CPP).
#
# Closure: `internetstub.cpp` (Session/Special/Options, the file and
# DDE recorders, the INI readers) and `internet.cpp` (the shipped
# bodies), in that order so the post-step's numeric suffixes are
# stable.
#
# `tools/prepare_internet_td.py` runs first and asserts the extraction
# is still prepared: the umbrellas routed, every live function
# present, and 0 compile errors in both TUs under the shipped defines.
#
# `tools/patch_internet_td_output.py` is the post-step: it reroutes `atol` and
# `strrchr` onto the crate helpers and restores the one-bit
# truncation on the two INI writes into `SpecialClass`.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_internet_td.py" cpp/extracted/internet_td
find "$root/cpp/extracted/internet_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/internet_td
python3 - <<'PY'
import json, os
root = os.getcwd()
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS",
        "-ftrivial-auto-var-init=zero",
        "-I.", "-isystem", os.path.join(root, "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["internetstub.cpp", "internet.cpp"]
json.dump(
    [{"directory": root, "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f internet.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o internet.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/internet_td/internet.raw.rs /tmp/cnc_internet_td.1.rs
python3 tools/patch_internet_td_output.py /tmp/cnc_internet_td.1.rs /tmp/cnc_internet_td.2.rs
mkdir -p rust/cnc_internet_td/generated
cp /tmp/cnc_internet_td.2.rs rust/cnc_internet_td/src/generated.rs
cp cpp/extracted/internet_td/internet.raw.rs rust/cnc_internet_td/generated/internet.raw.rs
rm -f cpp/extracted/internet_td/compile_commands.json cpp/extracted/internet_td/internet.raw.rs \
      cpp/extracted/internet_td/internetstub.o cpp/extracted/internet_td/internet.o
echo "done"
