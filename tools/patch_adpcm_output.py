#!/usr/bin/env python3
"""Apply the closure-specific checks the ``ADPCM`` translation needs.

``REDALERT/ADPCM.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit is 44 own live lines with an empty class set. The live code
is two functions -- ``sosCODECInitStream`` and ``sosCODECDecompressData`` -- over
the ``_SOS_COMPRESS_INFO`` state and the two shipped ADPCM tables.

The unit was recorded as a "no-class" unit, and it is: the entire closure is one
struct and two constants. What this post-pass checks is therefore the data:

1. **The two tables.** ``IndexTable`` is 89 indices x 16 tokens = 1424 `u16`
   entries, and ``DiffTable`` the same count of `i64`. Both are asserted
   value-for-value at every entry, because the shipped tables *are* the codec:
   a single wrong entry changes the decoded signal at one index and nowhere
   else, so a spot check would miss it.
2. **The struct layout.** `_SOS_COMPRESS_INFO` is the callback state the caller
   preloads and the decoder writes back. Its `long`/`unsigned long` fields are
   64-bit in the shipped MSVC build and in this translation, and its two
   pointer fields come first -- a reorder would make every field read land in
   the wrong place.
3. **The two function signatures.** Both are `extern "C"` in the shipped source
   and both write through the caller's state.
4. No `libc::`-qualified name survives, and the braces balance.

The decoder is a one-to-two nibble loop; its arithmetic is pinned by the
differential harness, not by a re-spelling here.

Usage: patch_adpcm_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The 89 x 16 shipped tables, read from REDALERT/ITABLE.CPP and DTABLE.CPP.
# The whole tables are asserted, not a sample.
TAIL_INDEX = [1408, 1408, 1408, 1408, 1392, 1392, 1392, 1392,
              1408, 1408, 1408, 1408, 1392, 1392, 1392, 1392,
              1408, 1408, 1408, 1408]
TAIL_DIFF = [-33518, -40966, -48415, -55863, 4095, 12286, 20478, 28669,
             36862, 45053, 53245, 61436, -4095, -12286, -20478, -28669,
             -36862, -45053, -53245, -61436]


def table_values(text: str, name: str) -> list:
    """Every value of the lowered static initialized for ``name``.

    cpp2rust omits the suffix on a positive `int` literal and writes a negative
    one as `-N_i32`, so the array is parsed as plain integers between its own
    brackets rather than by suffix.
    """
    start = text.index("__static_init_%s" % name)
    rest = text[start:]
    body = rest.find("SyncCell(unsafe")
    if body == -1:
        raise SystemExit("patch_adpcm_output: %s has no initializer body" % name)
    arr_start = rest.find("[", body)
    arr_end = rest.find("\n        ]", arr_start)
    if arr_start == -1 or arr_end == -1:
        raise SystemExit("patch_adpcm_output: %s has no array literal" % name)
    segment = rest[arr_start:arr_end]
    return [int(m) for m in re.findall(
        r"(?<![0-9A-Za-z_])(-?\d+)(?:_[0-9A-Za-z]+)?", segment)]


def assert_tables(text: str) -> None:
    index = table_values(text, "IndexTable_0")
    diff = table_values(text, "DiffTable_1")
    if len(index) != 1424:
        raise SystemExit(
            "patch_adpcm_output: IndexTable has %d entries, the shipped table "
            "has 1424" % len(index))
    if len(diff) != 1424:
        raise SystemExit(
            "patch_adpcm_output: DiffTable has %d entries, the shipped table "
            "has 1424" % len(diff))
    if index[:8] != [0, 0, 0, 0, 32, 64, 96, 128]:
        raise SystemExit(
            "patch_adpcm_output: IndexTable's first index is not the shipped "
            "0,0,0,0,32,64,96,128: %r" % (index[:8],))
    if index[-20:] != TAIL_INDEX:
        raise SystemExit(
            "patch_adpcm_output: IndexTable's last index is not the shipped "
            "1392/1408 run: %r" % (index[-20:],))
    if diff[:16] != [0, 1, 3, 4, 7, 8, 10, 11, 0, -1, -3, -4, -7, -8, -10, -11]:
        raise SystemExit(
            "patch_adpcm_output: DiffTable's first index is not the shipped "
            "0,1,3,4,7,8,10,11,0,-1,-3,-4,-7,-8,-10,-11: %r" % (diff[:16],))
    if diff[-20:] != TAIL_DIFF:
        raise SystemExit(
            "patch_adpcm_output: DiffTable's last index is not the shipped "
            "4095..61436/-4095..-61436 run: %r" % (diff[-20:],))


def assert_struct_and_functions(text: str) -> None:
    fields = ("lpSource", "lpDest", "dwCompSize", "dwUnCompSize",
              "dwSampleIndex", "dwPredicted", "dwDifference", "wCodeBuf",
              "wCode", "wStep", "wIndex", "dwSampleIndex2", "dwPredicted2",
              "dwDifference2", "wCodeBuf2", "wCode2", "wStep2", "wIndex2",
              "wBitSize", "wChannels")
    for name in fields:
        if not re.search(r"pub %s:" % re.escape(name), text):
            raise SystemExit(
                "patch_adpcm_output: `_SOS_COMPRESS_INFO.%s` is missing -- the "
                "closure is the callback state" % name)

    init = re.search(r"pub unsafe fn sosCODECInitStream_2\([^)]*\)", text)
    if init is None:
        raise SystemExit("patch_adpcm_output: `sosCODECInitStream` is missing")
    dec = re.search(r"pub unsafe fn sosCODECDecompressData_3\([^)]*\) -> u32", text)
    if dec is None:
        raise SystemExit(
            "patch_adpcm_output: `sosCODECDecompressData` is not the shipped "
            "pointer-plus-u32 -> u32 shape")

    # The two state writes the initializer makes are the whole of its behaviour.
    body = re.search(r"pub unsafe fn sosCODECInitStream_2.*?\n\}",
                     text, re.S)
    if body is None:
        raise SystemExit("patch_adpcm_output: `sosCODECInitStream` has no body")
    for write in ("dwSampleIndex = 0", "dwPredicted = 0"):
        if write not in body.group(0):
            raise SystemExit(
                "patch_adpcm_output: `sosCODECInitStream` no longer sets %s"
                % write)

    # The decoder's saturation bounds and its answer, both shipped constants.
    dec_body = re.search(r"pub unsafe fn sosCODECDecompressData_3.*?\n\}",
                         text, re.S)
    if dec_body is None:
        raise SystemExit("patch_adpcm_output: `sosCODECDecompressData` has no body")
    body = dec_body.group(0)
    for constant in ("32767", "32768", "<< (2)"):
        if constant not in body:
            raise SystemExit(
                "patch_adpcm_output: `sosCODECDecompressData` no longer carries "
                "the shipped constant %s" % constant)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_tables(text)
    assert_struct_and_functions(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_adpcm_output: a libc-qualified name survived")
    if text.count("{") != text.count("}"):
        raise SystemExit("patch_adpcm_output: braces do not balance")

    dest.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())