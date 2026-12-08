#!/usr/bin/env python3
"""Give a hoisted pipe/straw base class dynamic dispatch through the chain.

cpp2rust flattens base-class fields into derived structs and leaves `Straw` /
`Pipe` forwarding their work to `ChainTo` / `ChainFrom` with a *static* base
call:

    (*self.ChainTo).Put(source, length)   // C++ says: ChainTo->Put(...)

In C++ that is a virtual call, so the segment standing downstream runs its own
override -- which is the entire point of the pipe family. Without dispatch, a
`Base64Pipe` linked behind a `CRCPipe` silently runs the base implementation
and neither converts nor accumulates anything, and the only symptom is a test
that expects data to have moved and finds it has not.

The fix is a per-instance tag plus a dispatcher, generated here from the set of
derived types found in the translation:

  1. a `Kind: <Base>Kind` field is appended to the base struct (so every derived
     type, whose hoisted prefix is already identical, has it too);
  2. every base method that forwards through `ChainTo` is rewritten to call the
     generated `kind_dispatch_<method>` on `(*self.ChainTo)`;
  3. `kind_dispatch_<method>` matches on `(*p).Kind` and invokes the matching
     derived implementation, falling back to the base for the base itself;
  4. each derived `construct` writes its own `Kind` so the tag is correct;
     a zero-initialised segment has `Kind == 0`, the base, by construction.

Usage:
    patch_pipe_dispatch.py SRC DEST BASE:derived,derived2,... [--methods Put,Flush]

`--methods` defaults to the base methods whose body mentions `ChainTo`.
The derived shim used for dispatch is `derived::<method>_shim` if present,
otherwise `derived::<Method>`; both are declared as needed.
"""
import re
import sys
from pathlib import Path


def impl_block(text, ty):
    """Return (start, end) of the body braces of `impl <ty> { ... }`.

    The impl block need not start a physical line -- cpp2rust's wrapping
    varies -- so find it by brace matching from any occurrence.
    """
    for m in re.finditer(r"impl\s+" + re.escape(ty) + r"\s*\{", text):
        start = m.end() - 1
        depth = 0
        for i in range(start, len(text)):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    return start, i
        break
    raise SystemExit("no impl block for " + ty)


def body_of(text, ty):
    s, e = impl_block(text, ty)
    return text[s + 1:e - 1]


def patch(text, base, derived_list, methods):
    kind_ty = base + "Kind"

    # --- 1. struct field -------------------------------------------------
    m = re.search(r"(^pub\s+struct\s+" + re.escape(base) + r"\s*\{)", text, re.M)
    if not m:
        raise SystemExit("no struct " + base)
    close = text.index("}", m.end())
    struct_body = text[m.end():close]
    if re.search(r"\bKind\s*:", struct_body):
        raise SystemExit(base + " already has a Kind field")
    field = ("    /// Dispatch tag: which implementation actually backs this"
             " segment.\n    pub Kind: " + kind_ty + ",\n")
    text = (text[:close].rstrip()
            + ("\n    " if not struct_body.rstrip().endswith("\n") else "\n")
            + field + text[close:])

    # Every derived type shares the base prefix, so it needs the same field at
    # the same offset -- otherwise the base prefix cast used by the dispatcher
    # reads past the end of the base. Insert it immediately after the last
    # hoisted base field (`ChainFrom`, the base's own field list).
    hoisted = re.findall(r"^\s*pub (\w+)\s*: [^\n]+$", struct_body, re.M)
    base_fields = [f for f in hoisted]
    for d in derived_list:
        dm = re.search(r"(^pub\s+struct\s+" + re.escape(d) + r"\s*\{)", text, re.M)
        if not dm:
            raise SystemExit("no struct " + d)
        dclose = text.index("}", dm.end())
        dbody = text[dm.end():dclose]
        if re.search(r"\bKind\s*:", dbody):
            continue
        # find the last line of the hoisted prefix: the base's field list in
        # order, all of which appear at the top of the derived struct.
        lines = dbody.split("\n")
        last = None
        for f in base_fields:
            name = f.split(":", 1)[0].strip().lstrip("pub ").strip()
            for i, l in enumerate(lines):
                if re.match(r"\s*pub\s+" + re.escape(name) + r"\s*:", l):
                    last = i
        if last is None:
            raise SystemExit("no hoisted prefix found in " + d)
        lines.insert(last + 1,
                     "\n    /// Dispatch tag (base prefix): which implementation"
                     " actually backs this segment.\n    pub Kind: " + kind_ty + ",")
        dbody = "\n".join(lines)
        text = text[:dm.end()] + dbody + text[dclose:]

    # --- 2. rewrite the base's forwarding calls -------------------------
    base_body = body_of(text, base)
    new_base_body = base_body
    for meth in methods:
        new_base_body = new_base_body.replace(
            "(unsafe { (*self.ChainTo)." + meth + "() })",
            "(unsafe { " + base.lower() + "_dispatch_" + meth
            + "((self.ChainTo)) })",
        )
        new_base_body = new_base_body.replace(
            "(unsafe { (*self.ChainTo)." + meth + "(source, length) })",
            "(unsafe { " + base.lower() + "_dispatch_" + meth
            + "((self.ChainTo), source, length) })",
        )
        # generic fallback: `(*self.ChainTo).<meth>(ARGS)`. cpp2rust's spacing
        # varies run to run (`( * self . ChainTo ) . Put ( ... )`), so the
        # pattern is whitespace-tolerant.
        def _repl(mo):
            return base.lower() + "_dispatch_" + meth + "((self.ChainTo)" + (
                ", " + mo.group(1) if mo.group(1) else "") + ")"

        new_base_body = re.sub(
            r"\(\s*\*\s*self\s*\.\s*ChainTo\s*\)\s*\.\s*"
            + re.escape(meth) + r"\s*\(([^)]*)\)",
            lambda mo, _t=new_base_body: _repl(mo), new_base_body)
    assert new_base_body != base_body, "no forwarding call rewrites applied"
    s, e = impl_block(text, base)
    text = text[:s] + new_base_body + text[e:]

    # --- 3. dispatcher ---------------------------------------------------
    lines = []
    lines.append("/// Which implementation a %s segment actually runs. Generated from" % base)
    lines.append("/// the derived types present in this closure; variant 0 is the base,")
    lines.append("/// which is what a zero-initialised segment gets.")
    lines.append("#[derive(Clone, Copy, PartialEq, Eq, Debug)]")
    lines.append("#[allow(dead_code)]")
    lines.append("pub enum " + kind_ty + " {")
    for i, d in enumerate([base] + derived_list):
        lines.append("    %s = %d," % (d, i))
    lines.append("}")
    lines.append("impl Default for " + kind_ty + " {")
    lines.append("    fn default() -> Self {")
    lines.append("        " + kind_ty + "::" + base)
    lines.append("    }")
    lines.append("}")
    lines.append("")

    # Argument shapes per method name, from the original C++ signatures.
    args = {
        "Put": ("source: *const c_void, length: i32", "source, length"),
        "Get": ("source: *mut c_void, length: i32", "source, length"),
        "Flush": ("", ""),
    }
    for meth in methods:
        sig, call_args = args.get(meth, ("source: *const c_void, length: i32",
                                        "source, length"))
        dname = base.lower() + "_dispatch_" + meth
        lines.append("/// Virtual dispatch for `%s::%s` through the chain." % (base, meth))
        lines.append("/// Generated -- do not edit by hand."),
        lines.append("#[allow(unused_variables)]")
        lines.append("pub unsafe fn %s(p: *mut %s%s) -> i32 {"
                     % (dname, base, ", " + sig if sig else ""))
        lines.append("    unsafe {")
        lines.append("        match (*p).Kind {")
        for d in [base] + derived_list:
            if d == base:
                lines.append("            %s::%s => %s::%s(&mut *(p as *mut %s)%s),"
                             % (kind_ty, base, base, meth, base,
                                ", " + call_args if call_args else ""))
            else:
                # prefer an explicit shim if the wrapper provided one
                lines.append("            %s::%s => %s::%s_shim(&mut *(p as *mut %s)%s),"
                             % (kind_ty, d, d, meth, d,
                                ", " + call_args if call_args else ""))
        lines.append("        }")
        lines.append("    }")
        lines.append("}")
    dispatch_src = "\n".join(lines) + "\n"

    # --- 4. derived construct writes its Kind ---------------------------
    for d in derived_list:
        ds, de = impl_block(text, d)
        dbody = text[ds:de]
        if kind_ty + "_" + d not in dbody:
            # append the tag write as the first statement of construct()
            dconstruct = re.search(
                r"pub\s+unsafe\s+fn\s+construct\s*\([^)]*\)\s*\{", dbody)
            if dconstruct:
                at = dconstruct.end()
                write = "\n        (&raw mut (*(*this)).Kind)"
                dbody = (dbody[:at] + write + dbody[at:])
                # the write form: `(&raw mut (*this).Kind).write(Kind_D);`
                dbody = dbody.replace(
                    "(&raw mut (*(*this)).Kind)",
                    "(&raw mut (*this).Kind).write(%s::%s);" % (kind_ty, d), 1)
                text = text[:ds] + dbody + text[de:]
            else:
                # No `construct`: cpp2rust emits one only for a class with an
                # explicit constructor, and the normalizer strips a default one.
                # The tag then needs an explicit shim, which the crate wrapper
                # calls from its `new()`.
                tag_arm = (
                    "\n    /// Dispatch tag, installed by the wrapper's `new()`.\n"
                    "    pub unsafe fn set_kind_shim(this: *mut Self) {\n"
                    "        (&raw mut (*this).Kind).write(%s::%s);\n"
                    "    }" % (kind_ty, d))
                text = text[:de] + tag_arm + text[de:]

    text = text.replace("pub unsafe fn __cpp2rust_init_globals() {",
                        dispatch_src + "\npub unsafe fn __cpp2rust_init_globals() {")
    return text


def main():
    argv = sys.argv[1:]
    if len(argv) < 3:
        print(__doc__)
        return 2
    src, dest = Path(argv[0]), Path(argv[1])
    spec = argv[2]
    base, _, rest = spec.partition(":")
    derived = [d for d in rest.split(",") if d]
    methods = []
    if "--methods" in argv:
        methods = [m for m in argv[argv.index("--methods") + 1].split(",") if m]
    text = src.read_text()
    if not methods:
        # auto-detect: base methods whose body forwards through ChainTo
        found = re.findall(
            r"(?:pub\s+)?unsafe\s+fn\s+(\w+)\s*\(", body_of(text, base))
        methods = [m for m in found if m.startswith(("Put", "Flush", "Get"))]
    assert methods, "no methods to dispatch for " + base
    text = patch(text, base, derived, methods)
    dest.write_text(text)
    print("%s -> %s (%d bytes, dispatch for %s over %s)"
          % (src, dest, len(text), ",".join(methods), ",".join(derived)))
    return 0


if __name__ == "__main__":
    sys.exit(main())