#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``UnitTrackerClass``
translation needs.

``TIBERIANDAWN/UTRACKER.CPP`` is 57 own live lines: the constructor that sizes
the totals array, the destructor that frees it, the two counter members, the
two byte-order passes, the clear, and the 2020 ``Get_Unit_Total`` added to the
header without an implementation until this unit's last commit.

**The width is the risk.** The shipped totals are ``long``, which is four
bytes on the Win32 target and eight on this host; the extraction pins them to
``int32_t`` and this pass asserts the translated field is ``i32`` and that the
clear loop multiplies by ``size_of::<i32>()``. An eight-byte entry would
silently change every total, the wire conversion and the buffer size.

What the translation still needs:

1. **The constructor allocation.** cpp2rust emits ``new int32_t[n]`` as a
   leaked ``Box<[i32]>``; the replacement allocates the exact layout the
   shipped ``new[]`` does, so the destructor can free it with the matching
   ``dealloc`` and a zero length stays null (the shipped ``new[]`` of a
   positive count is the only supported shape; a zero count is the harness's
   degenerate case and ``Get_Unit_Total`` already answers it through the null
   guard).
2. **The destructor.** The shipped ``delete UnitTotals`` (sic -- the array
   form ``delete[]`` is not what the source says) is translated to a drop of a
   ``Box`` whose allocation shape the rewrite above replaced, so the normalser
   drops the body entirely. It is restored as ``destructor`` with the matching
   ``dealloc``.
3. **The private flag.** ``InNetworkFormat`` has no shipped accessor; the
   differential needs to compare it, so ``In_Network_Format`` is appended as an
   observability accessor beside the class's own methods.

Usage: patch_utracker_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

ALLOC_NEW = """        let __len = unit_count.max(0) as usize;
        (*this).UnitTotals = if __len == 0 {
            std::ptr::null_mut()
        } else {
            std::alloc::alloc(std::alloc::Layout::array::<i32>(__len).unwrap()) as *mut i32
        };"""

APPENDIX = """
// ---------------------------------------------------------------------------
// The shipped destructor and the private format flag. `delete UnitTotals` (the
// source's own non-array spelling) frees the allocation the constructor made;
// `InNetworkFormat` has no shipped accessor, so the differential reads it here.
// ---------------------------------------------------------------------------

impl UnitTrackerClass {
    pub unsafe fn destructor(&mut self) {
        if !self.UnitTotals.is_null() {
            let __len = self.UnitCount.max(0) as usize;
            std::alloc::dealloc(
                self.UnitTotals as *mut u8,
                std::alloc::Layout::array::<i32>(__len).unwrap(),
            );
            self.UnitTotals = std::ptr::null_mut();
        }
    }

    pub unsafe fn In_Network_Format(this: *mut Self) -> i32 {
        (*this).InNetworkFormat
    }
}
"""

METHODS = (
    "construct",
    "Get_Unit_Count",
    "Increment_Unit_Total",
    "Decrement_Unit_Total",
    "Get_All_Totals",
    "Clear_Unit_Total",
    "To_Network_Format",
    "To_PC_Format",
    "Get_Unit_Total",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def assert_shape(text: str) -> None:
    for field, ty in (("UnitTotals", "*mut i32"),
                      ("UnitCount", "i32"),
                      ("InNetworkFormat", "i32")):
        if not re.search(r"\n\s*%s: %s," % (field, re.escape(ty)), text):
            raise SystemExit(
                "patch_utracker_td_output: the field `%s` is not `%s` (the Win32 "
                "width is not pinned)" % (field, ty))

    struct_start = text.index("pub struct UnitTrackerClass {")
    body = text[struct_start:text.index("\n}\n", struct_start)]
    if len(re.findall(r"\n\s*\w+: ", body)) != 3:
        raise SystemExit(
            "patch_utracker_td_output: UnitTrackerClass does not carry exactly "
            "the three shipped fields")

    for method in METHODS:
        if not re.search(r"pub unsafe fn %s\(" % method, text):
            raise SystemExit(
                "patch_utracker_td_output: the method `%s` is missing" % method)
    if len(re.findall(r"pub unsafe fn (?!__cpp2rust)\w+\(", text)) != len(METHODS):
        raise SystemExit(
            "patch_utracker_td_output: the translated method set changed")

    for needle, count, why in (
            ("u32::to_be", 1, "the `htonl` conversion"),
            ("u32::from_be", 1, "the `ntohl` conversion"),
            ("size_of::<i32>()", 1, "the clear's four-byte stride"),
            ("wrapping_mul", 1, "the clear's byte count"),
            (".is_null()", 1, "Get_Unit_Total's null guard"),
            ("postfix_inc", 3, "the three increment sites"),
            ("postfix_dec", 1, "the decrement site")):
        if text.count(needle) != count:
            raise SystemExit(
                "patch_utracker_td_output: %s is missing or duplicated" % why)

    if "i64" in text or "u64" in text:
        raise SystemExit(
            "patch_utracker_td_output: a 64-bit width reached the translated unit")
    if "Box::leak" in text:
        raise SystemExit(
            "patch_utracker_td_output: the raw allocation shape leaked through")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    lines = text.splitlines(keepends=True)
    allocation = [i for i, line in enumerate(lines)
                  if "UnitTotals = " in line and "from_elem(0_i32" in line]
    if len(allocation) != 1:
        raise SystemExit(
            "patch_utracker_td_output: the constructor allocation is missing or "
            "duplicated")
    lines[allocation[0]] = ALLOC_NEW + "\n"
    text = "".join(lines)

    marker = "pub unsafe fn __cpp2rust_init_globals() {}"
    if text.count(marker) != 1:
        raise SystemExit(
            "patch_utracker_td_output: the global initialiser is missing")
    text = text.replace(marker, marker + "\n" + APPENDIX)

    if "from_elem(0_i32" in text:
        raise SystemExit(
            "patch_utracker_td_output: the raw allocation shape survived")
    for needle, why in (
            ("std::alloc::alloc(std::alloc::Layout::array::<i32>(__len).unwrap())",
             "the shipped allocation is missing"),
            ("std::alloc::dealloc(", "the restored destructor is missing"),

            ("pub unsafe fn destructor(&mut self)", "the destructor shape changed"),
            ("pub unsafe fn In_Network_Format(this: *mut Self) -> i32",
             "the flag accessor is missing")):
        if needle not in text:
            raise SystemExit("patch_utracker_td_output: " + why)

    code = strip_comments(text)
    for foreign in ("function.h", "UnitTrackerClass::UnitTrackerClass"):
        if foreign in code:
            raise SystemExit(
                "patch_utracker_td_output: the foreign `%s` survived" % foreign)
    if re.search(r"(?<![\w])long(?![\w])", code):
        raise SystemExit(
            "patch_utracker_td_output: a bare `long` survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_utracker_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_utracker_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
