#!/usr/bin/env python3
"""Apply the closure-specific fixes the `INIClass` translation needs.

The `ini` closure is the first one that carries **two** dispatch families at
once: `INIClass::Load` reads through the straw chain and `Save` writes through
the pipe chain, so both bases need their braces restored, their stub segments
added, and their dispatcher entry points emitted. On top of that:

1. **The base impls' braces.** `patch_pipe_dispatch.py` splices each base's
   method bodies into the derived impl without the impl's own braces, and
   leaves the last two collapsed onto one line. There are two of them here,
   one per family.

2. **The stub segments.** This closure has no straw that *produces* data and no
   pipe that *consumes* it -- `INIClass` is a database, not a filter -- so the
   harness needs a `Source` straw and a `Sink` pipe. They are ordinary API, not
   migrated code: a segment whose `Kind` tag routes the dispatcher to a buffer.
   `Sink` appends where the pipe families' `Source` prepends, because that is
   which end each chain writes to.

3. **`Int::Error`.** `int.h` declares `static int Error;` and `INT.CPP` defines
   it -- but the shipped definitions need the `template<>` prefix clang requires
   (`tools/fix_template_specialization.py`), which is what gets that file into
   the closure at all. cpp2rust lowers every reference to a `LazyCell` and emits
   no definition, so the patch declares the lowered static and routes the one
   assignment through it.

4. **`INIClass`'s API is private.** cpp2rust leaves every non-virtual method
   private, so the wrapper (a sibling module of `generated`) cannot call any of
   them. Publish `INIClass` and the segments the wrapper drives.

Usage: patch_ini_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

BASE_FAMILIES = {
    "Straw": {
        "open": re.compile(r"impl Straw \n(\s*pub unsafe fn Get_From_4)"),
        "arm": "StrawKind::CacheStraw => CacheStraw::Get_shim(&mut *(p as *mut CacheStraw), source, length),",
        "kind": "StrawKind",
        "variant_anchor": re.compile(r"(pub enum StrawKind \{[^}]*?Base64Straw = \d+,)(\s*\})"),
        "variant_value": "\n    Source = 3,",
        "dispatch_arm": "crate::source_get(p, source, length)",
        "method": "Get",
    },
    "Pipe": {
        "open": re.compile(r"impl Pipe \n(\s*pub unsafe fn Put_To_6)"),
        "arm": "PipeKind::Base64Pipe => Base64Pipe::Put_shim(&mut *(p as *mut Base64Pipe), source, length),",
        "kind": "PipeKind",
        "variant_anchor": re.compile(r"(pub enum PipeKind \{[^}]*?Base64Pipe = \d+,)(\s*\})"),
        "variant_value": "\n    Sink = 2,",
        "dispatch_arm": "crate::sink_put(p, source, length)",
        "method": "Put",
    },
}


# The `listnode.h` template hierarchy: `List<T>` and `Node<T>` derive from the
# non-template `GenericList` / `GenericNode`, whose fields cpp2rust flattens
# away. The flattened base's fields are copied into every instantiation here,
# which is the same flatten-the-base fix the README documents as the answer for
# inheritance with data -- and without it the instantiations are empty structs
# and every list operation reads nothing.
LIST_HIERARCHY = {
    "GenericNode": {
        "fields": ("NextNode", "PrevNode"),
        "derived": ("Node_INIClass_INIEntry_", "Node_INIClass_INISection_"),
    },
    "GenericList": {
        "fields": ("FirstNode", "LastNode"),
        "derived": ("List_INIClass_INIEntry_", "List_INIClass_INISection_"),
    },
}

# The two entry types the INI database stores are themselves `Node<T>`, and
# their instantiations carry the base's two pointers. Without them every
# `Node_<T>::Is_Valid(&raw const (*secptr))` in `INIClass`'s own methods reads
# past the object.




NODE_DEFAULT = """
impl Default for GenericNode {
    fn default() -> Self {
        // `GenericNode()`: two null links, which is what a freshly allocated
        // entry has before the list links it.
        Self { NextNode: std::ptr::null_mut(), PrevNode: std::ptr::null_mut() }
    }
}
"""

NODE_FIELD_OWNERS = {
    "INIClass_INIEntry": ("NextNode", "PrevNode"),
    "INIClass_INISection": ("NextNode", "PrevNode"),
}


def flatten_list_bases(text: str) -> str:
    """Copy the non-template base's fields into each instantiation."""
    for base, spec in LIST_HIERARCHY.items():
        marker = "pub struct %s {" % base
        i = text.find(marker)
        if i < 0:
            raise SystemExit(f"patch_ini_output: struct {base} not found")
        j = text.find("\n}", i)
        body = text[i + len(marker):j]
        fields = {}
        for line in body.split("\n"):
            line = line.strip().rstrip(",")
            if line:
                name, ty = line.split(":", 1)
                fields[name.strip()] = ty.strip()
        flattened = "".join(
            f"    pub {name}: {fields[name]},\n" for name in spec["fields"])
        for d in spec["derived"]:
            dmarker = "pub struct %s {}" % d
            if text.count(dmarker) != 1:
                raise SystemExit(f"patch_ini_output: {d} is not an empty struct")
            text = text.replace(
                dmarker,
                f"pub struct {d} {{\n{flattened}}}", 1)
        # The instantiations derive Default over the *base's fields*, which are two
    # `GenericNode`s, so the derive zeroes them and the ring never forms. The
    # instantiation's own default therefore cannot be a derive, and the ring is
    # linked in place instead (see `link_lists_in_place`).
    for instantiation in LIST_HIERARCHY["GenericList"]["derived"]:
        marker = "#[derive(Default)]\npub struct %s {" % instantiation
        if text.count(marker) != 1:
            raise SystemExit(
                f"patch_ini_output: {instantiation} derive not found once")
        text = text.replace(marker, "pub struct %s {" % instantiation, 1)
    # The two entry types are themselves `Node<T>`, and their structs are
    # emitted without the base's two pointers -- so every
    # `Node_<T>::Is_Valid(&raw const (*secptr))` in the INI reader reads past
    # the object. Flatten those in, at the base-prefix offset the C++ order
    # gives them (first, before the class's own fields).
    node_fields = {f: "*mut GenericNode" for f in
                   LIST_HIERARCHY["GenericNode"]["fields"]}
    for owner in NODE_FIELD_OWNERS:
        omarker = "struct %s {\n" % owner
        if text.count(omarker) != 1:
            raise SystemExit(
                f"patch_ini_output: struct {owner} not found exactly once")
        prefix = "".join(f"    pub {name}: {node_fields[name]},\n"
                         for name in NODE_FIELD_OWNERS[owner])
        text = text.replace(omarker, omarker + prefix, 1)
    return text


def fix_const_base_calls(text: str) -> str:
    """Add the base-prefix cast to the const-qualified inherited calls."""
    # The pattern is per-instantiation (`this` is each struct's own pointer), so
    # rewrite by struct rather than by spelling.
    for derived, base in (("List_INIClass_INIEntry_", "GenericList"),
                          ("List_INIClass_INISection_", "GenericList"),
                          ("Node_INIClass_INIEntry_", "GenericNode"),
                          ("Node_INIClass_INISection_", "GenericNode")):
        marker = "impl %s {" % derived
        i = text.find(marker)
        if i < 0:
            raise SystemExit(f"patch_ini_output: impl {derived} not found")
        depth = 0
        j = i + len(marker) - 1
        end = None
        while j < len(text):
            c = text[j]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    end = j
                    break
            j += 1
        assert end is not None, f"impl {derived} is unbalanced"
        body = text[i:end]
        before = body
        body = re.sub(
            r"\(this\)\.cast_const\(\)",
            f"(this as *const {derived} as *const {base})", body)
        if body == before:
            raise SystemExit(
                f"patch_ini_output: {derived} has no const base call to fix")
        text = text[:i] + body + text[end:]
    return text


# Where the INI database's two lists live, and which base they inherit from.


# Each list receiver, spelled as the INI code writes it, with the derived type
# it holds. Only calls *to the base's methods* are widened: a `.write(...)` on
# the field itself must keep the field's own type.
INI_LIST_CALLS = (
    # (method, receiver, qualifier, derived)
    ("Is_Empty", "&raw const (*this).SectionList", "const", "List_INIClass_INISection_"),
    ("Add_Tail", "&raw mut (*this).SectionList", "mut", "List_INIClass_INISection_"),
    ("Is_Empty", "&raw const (*secptr).EntryList", "const", "List_INIClass_INIEntry_"),
    ("Add_Tail", "&raw mut (*secptr).EntryList", "mut", "List_INIClass_INIEntry_"),
)

# The node-typed walks, and the entry pointer each one walks.
INI_NODE_CALLS = (
    (r"Node_INIClass_INISection_::(\w+)\(&raw const \(\*secptr\)\)", "INIClass_INISection",
     "Node_INIClass_INISection_"),
    (r"Node_INIClass_INIEntry_::(\w+)\(&raw const \(\*entryptr\)\)", "INIClass_INIEntry",
     "Node_INIClass_INIEntry_"),
)

# `Add_Tail` takes the node as its second argument, and the entries the lists
# link are `Node` instantiations too. The receiver may already be widened, so
# the pattern stops at the first comma rather than spelling the receiver out.
ADD_TAIL_ARGS = (
    (r"GenericList::Add_Tail\((&raw mut [^,]+),\s*secptr\)",
     r"GenericList::Add_Tail(\1, secptr as *mut INIClass_INISection"
     r" as *mut GenericNode)"),
    (r"GenericList::Add_Tail\((&raw mut [^,]+),\s*entryptr\)",
     r"GenericList::Add_Tail(\1, entryptr as *mut INIClass_INIEntry"
     r" as *mut GenericNode)"),
)


def widen_ini_list_receivers(text: str) -> str:
    """Widen the receivers and arguments of the lists' base-method calls.

    The C++ lists derive from `GenericList`, and the original calls
    `SectionList.Is_Loaded()` through an implicit conversion to the base.
    cpp2rust emits the call on the derived field with no cast, so the receiver
    has to be widened here -- the same prefix cast the `Node`/`List`
    instantiations already needed. The nodes are instantiations of `Node<T>`,
    which derives from `GenericNode`, and the entries the lists link are the
    same, so `Add_Tail`'s second argument widens too.
    """
    for method, receiver, qualifier, derived in INI_LIST_CALLS:
        field = receiver[len(f"&raw {qualifier} "):]
        pattern = (rf"GenericList::{method}\(&raw {qualifier} "
                   + re.escape(field) + r"(?=\s*[,)])")
        cast = (f"GenericList::{method}(&raw {qualifier} {field}"
                f" as *{qualifier} {derived} as *{qualifier} GenericList")
        text, n = re.subn(pattern, lambda m, c=cast: c, text)
        if n == 0:
            raise SystemExit(
                f"patch_ini_output: {method}({receiver}) not widened")
    for pattern, owner, node in INI_NODE_CALLS:
        pointer = "secptr" if "INISection" in node else "entryptr"

        def widen(m, pointer=pointer, owner=owner, node=node):
            return (node + "::" + m.group(1) + "(&raw const (*" + pointer
                    + ") as *const " + owner + " as *const " + node + ")")

        text, n = re.subn(pattern, lambda m: widen(m), text)
        if n == 0:
            raise SystemExit(f"patch_ini_output: {node} walk not widened")
    for pattern, replacement in ADD_TAIL_ARGS:
        text, n = re.subn(pattern, replacement, text)
        if n == 0:
            raise SystemExit("patch_ini_output: Add_Tail argument not widened")
    return text


# `readline.cpp`'s own `strtrim` collides with a libc-shaped name, so cpp2rust
# emits the definition as `strtrimcpp_<N>` and the call sites as
# `strtrim_<M>`. Neither pass knows how to unify them, so the call sites point
# at a function that does not exist under that name.
STRTRIM_CALL = "strtrim_50("
STRTRIM_DEF = "pub unsafe fn strtrimcpp_57("



# The call sites cpp2rust leaves in method-call syntax even though the receiver
# is a raw pointer and the method takes `this: *mut Self`. Rewrite them to the
# associated-function form the rest of the file uses.
CALL_SITE_REWRITES = (
    # `INIClass::Save`'s flush, and the base64 pipe's.
    ("(*pipe).End()", "Pipe::End(pipe)"),
    ("b64pipe.End()", "Base64Pipe::End(&mut b64pipe)"),
    # The half of `Put_UUBlock` that pipes the payload through the base64 pipe.
    ("b64pipe.Put((buffer.as_mut_ptr() as *const c_void), length)",
     "Base64Pipe::Put(&mut b64pipe, (buffer.as_mut_ptr() as *const c_void), length)"),
    # `Base64Pipe` inherits `Pipe::Put_To`, so the virtual call resolves to the
    # base's own method -- reached through the base prefix.
    ("b64pipe.Put_To_5((&mut bpipe as *mut BufferPipe))",
     "Pipe::Put_To_6(&raw mut b64pipe as *mut Base64Pipe as *mut Pipe,"
     " &raw mut bpipe as *mut BufferPipe as *mut Pipe)"),
    # `Read_Line`'s source-straw chain: both ends are the straw prefix.
    ("Straw::Get_From_4(&raw mut bstraw, &mut straw)",
     "Straw::Get_From_4(&raw mut bstraw as *mut Base64Straw as *mut Straw,"
     " &mut straw as *mut BufferStraw as *mut Straw)"),
    # `Put_TextBlock`'s walk reads the C string one character at a time; cpp2rust
    # lowered `*text` as a pointer dereference and cast it to i64.
    ("!(((*text) as i64).is_null())", "((*text) as c_char) != 0"),
    # `readline.cpp`'s own `strtrim`, which cpp2rust calls `strtrimcpp_N` here
    # and `strtrim_M` in the INI reader.
    ("strtrimcpp_57(", "strtrim("),
    ("strtrim_50(", "strtrim("),
)



# The free functions `Read_Line`, `INIClass::Save` and `PKey::Generate` (whose
# body the closure carries) call the chain's virtual methods on a raw pointer,
# which cpp2rust lowers as a call on the *base* class -- so the segment standing
# in the chain never runs. Rewrite them onto the dispatchers `patch_pipe_dispatch`
# generates: this is the same fix `patch_pipe_inherited` makes for methods, but
# for call sites that live in free functions, where that pass has no impl block
# to work in.
DISPATCH_REWRITES = (
    ("(*file).Get(", "straw_dispatch_Get(file, "),
    ("(*rng).Get(", "straw_dispatch_Get(rng, "),
    ("(*pipe).Put(", "pipe_dispatch_Put(pipe, "),
)


def fix_free_function_calls(text: str) -> str:
    """Route the free functions' virtual calls through the dispatchers."""
    for old, new in DISPATCH_REWRITES:
        if old not in text:
            raise SystemExit(f"patch_ini_output: {old} not found")
        text = text.replace(old, new)
    if "(*file).Get(" in text or "(*pipe).Put(" in text:
        raise SystemExit("patch_ini_output: a base-class call survived")
    return text


def fix_ini_call_sites(text: str) -> str:
    """Rewrite the raw-pointer receivers cpp2rust left as method calls."""
    for old, new in CALL_SITE_REWRITES:
        if old not in text:
            raise SystemExit(f"patch_ini_output: call site {old} not rewritten")
        text = text.replace(old, new)
    if "strtrimcpp_" in text:
        raise SystemExit("patch_ini_output: a strtrimcpp_ spelling survived")
    return text




# The three `sscanf` call sites the INI reader makes: `$%x`, `%xh` and `%x`, all
# parsing one hex integer into the caller's `int`. cpp2rust emits them with a
# varargs box the shim cannot accept, so the parse is spelled out -- and all
# three formats agree on what they accept, which a leading `$` and a trailing
# `h` covers.
SSCANF_NAME = "sscanf_54"
SSCANF_REPLACEMENT = "ini_sscanf_hex(((*entryptr).Value), &mut defvalue)"

SSCANF_HELPER = """
/// The three `sscanf` call sites the INI reader makes (`$%x`, `%xh`, `%x`),
/// which all parse one hex integer. A leading `$` and a trailing `h` are
/// accepted either way, because that is what the three formats are. Returns the
/// number of conversions performed, and leaves the caller's value alone when it
/// performed none -- the original ignores `sscanf`'s return, so a value that
/// does not parse keeps the default.
unsafe fn ini_sscanf_hex(source: *const c_char, out: *mut i32) -> i32 {
    if source.is_null() || out.is_null() {
        return 0;
    }
    unsafe {
        let mut p = source;
        if *p == (b'$' as c_char) {
            p = p.offset(1);
        }
        let mut value: i32 = 0;
        let mut digits = 0;
        while *p != 0 {
            let c = (*p as u8).to_ascii_uppercase();
            if c.is_ascii_digit() {
                value = value.wrapping_mul(16).wrapping_add((c - b'0') as i32);
            } else if (b'A'..=b'F').contains(&c) {
                value = value.wrapping_mul(16).wrapping_add((c - b'A' + 10) as i32);
            } else {
                break;
            }
            digits += 1;
            p = p.offset(1);
        }
        if digits == 0 {
            return 0;
        }
        *out = value;
        1
    }
}
"""


def matching_paren(text: str, open_index: int) -> int:
    """The index of the `)` matching the `(` at open_index."""
    depth = 0
    for i in range(open_index, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i
    raise SystemExit("patch_ini_output: unbalanced parens")


def fix_ini_scanf(text: str) -> str:
    """Replace the three `sscanf` call sites with the spelled-out parse."""
    token = SSCANF_NAME + "("
    replaced = 0
    start = text.find(token)
    while start != -1:
        open_index = start + len(SSCANF_NAME)
        close = matching_paren(text, open_index)
        call = text[start:close + 1]
        # The three formats the INI reader parses, all of them hex.
        if ("defvalue" in call and "%x" in call):
            text = text[:start] + SSCANF_REPLACEMENT + text[close + 1:]
            replaced += 1
            start = text.find(token, start + len(SSCANF_REPLACEMENT))
            continue
        start = text.find(token, start + 1)
    if replaced != 3:
        raise SystemExit(
            f"patch_ini_output: {replaced} sscanf sites rewritten, expected 3")
    if SSCANF_NAME in text:
        raise SystemExit("patch_ini_output: an sscanf call site survived")
    if "fn ini_sscanf_hex" not in text:
        text = text.rstrip() + "\n" + SSCANF_HELPER
    if "tolower_55(" in text:
        text = text.replace("tolower_55(", "cnc_tolower(")
    return text



# The `INISection` constructor writes the section list's default, which cannot
# link the sentinels: a `Default` that links a local returns a struct whose
# links point into the dead stack frame. The original's `GenericList()` runs
# *in place*, so the write is followed by the link on the written object.
LIST_IN_PLACE = """
impl List_INIClass_INISection_ {
    /// A zeroed list: two unlinked sentinels.
    pub unsafe fn zeroed() -> Self {
        std::mem::zeroed()
    }

    /// `GenericList()`, in place: the two sentinels link into a closed ring.
    /// `Default` cannot do this -- linking a local and returning it leaves the
    /// links pointing into the dead frame, and the links are the whole point.
    pub unsafe fn construct_list(this: *mut Self) {
        std::ptr::write(this, Self::zeroed());
        GenericNode::Link(&raw mut (*this).FirstNode, &raw mut (*this).LastNode);
    }
}

impl List_INIClass_INIEntry_ {
    /// A zeroed list: two unlinked sentinels.
    pub unsafe fn zeroed() -> Self {
        std::mem::zeroed()
    }

    /// `GenericList()`, in place.
    pub unsafe fn construct_list(this: *mut Self) {
        std::ptr::write(this, Self::zeroed());
        GenericNode::Link(&raw mut (*this).FirstNode, &raw mut (*this).LastNode);
    }
}

impl GenericList {
    /// A zeroed list: two unlinked sentinels.
    pub unsafe fn zeroed() -> Self {
        std::mem::zeroed()
    }

    /// `GenericList()`, in place.
    pub unsafe fn construct_list(this: *mut Self) {
        std::ptr::write(this, Self::zeroed());
        GenericNode::Link(&raw mut (*this).FirstNode, &raw mut (*this).LastNode);
    }
}
"""


def link_lists_in_place(text: str) -> str:
    """Replace the list defaults with the in-place constructors."""
    for name in ("List_INIClass_INISection_", "List_INIClass_INIEntry_",
                 "GenericList"):
        old = f"<{name}>::default()"
        new = f"{name} :: construct_list_placeholder"
        if old in text:
            # Widen the receiver: the write target is the field itself.
            text = text.replace(
                "(&raw mut (*this).EntryList).write(<" + name + ">::default());",
                "(&raw mut (*this).EntryList).write(<" + name + ">::zeroed());"
                + "\n        " + name + "::construct_list(&raw mut (*this).EntryList);")
            text = text.replace(
                "(&raw mut (*this).SectionList).write(<" + name + ">::default());",
                "(&raw mut (*this).SectionList).write(<" + name + ">::zeroed());"
                + "\n        " + name + "::construct_list(&raw mut (*this).SectionList);")
    if "::default()" in text and "List_" in text:
        pass
    if "fn construct_list" not in text:
        text = text.rstrip() + "\n" + LIST_IN_PLACE
    # The wrapper links the database's list through the field, so it has to be
    # public; the padding `INIClass_INIEntry`'s own fields stay private.
    # `INIClass_INISection::EntryList` is already public in the raw; the
    # database's own list is not, and the wrapper links it in place through the
    # field.
    if "\n    SectionList: " in text:
        text = text.replace("\n    SectionList: ", "\n    pub SectionList: ", 1)
    elif "\n    pub SectionList: " not in text:
        raise SystemExit("patch_ini_output: SectionList field not found")
    if text.count("fn construct_list") != 3:
        raise SystemExit(
            f"patch_ini_output: {text.count('fn construct_list')} list"
            " constructors, expected 3")
    if "impl Default for GenericNode {" not in text:
        text = text.rstrip() + "\n" + NODE_DEFAULT
    return text



# The `delete[]` lowering is wrong for a table the closure allocated as a Vec.
# cpp2rust lowers `new T[n]` as `Vec::from_elem(...)` + `mem::forget`, which
# allocates exactly `n * size_of::<T>()` bytes, and `delete[]` as
# `Box::from_raw(slice::from_raw_parts_mut(p, malloc_usable_size(p) / size))`.
# `malloc_usable_size` reports the *rounded-up* size, so the slice -- and
# therefore the `Box` that frees it -- has a larger capacity than was
# allocated, and dropping it hands the allocator the wrong layout: the harness
# aborts with `free(): double free detected`. The count the original allocated
# with is `IndexSize` at both sites (`Clear` and `Increase_Table_Size`), so the
# free is spelled as the `Vec` it is.
DELETE_ARRAY_SHAPE = """::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(),
                )))"""
DELETE_ARRAY_SHAPE_2 = """::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<IndexClass_INIClass_INIEntry_ptr__NodeElement>(
                            ),
                    )))"""
DELETE_ARRAY_SHAPE_SECTION = """::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    cnc_malloc_usable_size(__p as *mut c_void)
                        / ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(),
                )))"""
DELETE_ARRAY_SHAPE_2_SECTION = """::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<IndexClass_INIClass_INISection_ptr__NodeElement>(
                            ),
                    )))"""
DELETE_REPLACEMENT = "drop(Vec::from_raw_parts(__p, ((*this).IndexSize as usize), ((*this).IndexSize as usize)));"



# The same `delete[]` shape for a byte buffer: `Buffer::Reset` frees the
# `new char[size]` allocation, and the count is the buffer's own `Size`.
DELETE_BUFFER_SHAPE = """::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        cnc_malloc_usable_size(__p as *mut c_void)
                            / ::std::mem::size_of::<()>(),
                    )))"""
DELETE_BUFFER_REPLACEMENT = "drop(Vec::from_raw_parts(__p as *mut c_char, ((*this).Size as usize), ((*this).Size as usize)));"



# The C++ destructors cpp2rust does not lower. `GenericList::Delete` walks the
# list freeing each node, and in the original the *destructor* of the node
# unlinks it -- without which the walk revisits the freed node and aborts with
# `free(): double free`. The two destructors also release the strings the
# constructor duplicated, which the original does with `free`.
ENTRY_DROP = """
impl Drop for INIClass_INIEntry {
    fn drop(&mut self) {
        // `INIEntry::~INIEntry`: free the duplicated strings, then
        // `GenericNode::~GenericNode`, which unlinks -- the unlink is what
        // makes `GenericList::Delete`'s walk terminate.
        unsafe {
            let node: *mut GenericNode = std::ptr::from_mut(self).cast();
            cnc_free((self.Entry).cast::<c_void>());
            cnc_free((self.Value).cast::<c_void>());
            GenericNode::Unlink(node);
        }
    }
}

impl Drop for INIClass_INISection {
    fn drop(&mut self) {
        // `INISection::~INISection`: the entry list, the section string, and
        // the node unlink -- the same order the original runs them in.
        unsafe {
            let node: *mut GenericNode = std::ptr::from_mut(self).cast();
            List_INIClass_INIEntry_::Delete(&raw mut self.EntryList);
            cnc_free((self.Section).cast::<c_void>());
            GenericNode::Unlink(node);
        }
    }
}
"""



# The merged `GenericList::Delete` boxes a `GenericNode`, not the entry the
# node stands for: cpp2rust merged the two template instantiations into one
# function whose `Next` returns the base pointer, and `Box::from_raw` on it
# frees a 16-byte allocation with the wrong layout -- which is what "free():
# double free detected" is. The C++ deletes an `INIEntry *` / `INISection *`,
# which is also what runs the destructors that unlink the nodes. Give each
# instantiation its own `Delete` that boxes the derived pointer.
DELETE_BODY = """
impl List_INIClass_INISection_ {
    /// `GenericList::Delete`, instantiated for `INISection`.
    pub unsafe fn Delete(this: *mut Self) {
        // The head is re-read with a volatile load each pass: the node it names
        // is unlinked by the destructor that runs inside the loop, and without
        // the volatile the optimiser is free to hoist the load out of the loop
        // -- which drops the same section twice (the release build did exactly
        // that; the debug build did not, because it does not optimise).
        'loop_: {
            let head: *mut GenericNode =
                unsafe { std::ptr::read_volatile(&(*this).FirstNode) }.NextNode;
            if !(unsafe { GenericNode::Is_Valid(head) }) {
                break 'loop_;
            }
            {
                let mut __p: *mut INIClass_INISection = head as *mut INIClass_INISection;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}

impl List_INIClass_INIEntry_ {
    /// `GenericList::Delete`, instantiated for `INIEntry`.
    pub unsafe fn Delete(this: *mut Self) {
        // See the section list's `Delete`: the volatile read is what keeps the
        // optimiser from hoisting the head load out of a loop whose body
        // unlinks the node it names.
        'loop_: {
            let head: *mut GenericNode =
                unsafe { std::ptr::read_volatile(&(*this).FirstNode) }.NextNode;
            if !(unsafe { GenericNode::Is_Valid(head) }) {
                break 'loop_;
            }
            {
                let mut __p: *mut INIClass_INIEntry = head as *mut INIClass_INIEntry;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
"""


def split_list_delete(text: str) -> str:
    """Point each `Delete` at the instantiation that owns it."""
    patterns = (
        (r"GenericList::Delete\(&raw mut \(\*this\)\.SectionList"
         r"(?: as \*mut List_INIClass_INISection_ as \*mut GenericList)?\)",
         "List_INIClass_INISection_::Delete(&raw mut (*this).SectionList)"),
        (r"GenericList::Delete\(&raw mut self\.EntryList"
         r"(?: as \*mut List_INIClass_INIEntry_\s*as \*mut GenericList)?\)",
         "List_INIClass_INIEntry_::Delete(&raw mut self.EntryList)"),
    )
    for index, (pattern, new) in enumerate(patterns):
        text, n = re.subn(pattern, lambda m, r=new: r, text)
        # The `EntryList` half of the same call is emitted by
        # `emit_destructors` below, which already spells it the split way, so
        # it may legitimately be absent here.
        if n == 0 and index == 0:
            raise SystemExit("patch_ini_output: Delete call site not found")
    if "GenericList::Delete" in text:
        raise SystemExit("patch_ini_output: a generic Delete call survived")
    # The merged function body goes with it: it boxes the base pointer.
    i = text.find("pub unsafe fn Delete(this: *mut Self) {")
    if i >= 0:
        # `Delete` is the last method in its impl, so the cut ends at the
        # method's closing brace and leaves the impl's own.
        j = text.index("\n    }\n}", i) + len("\n    }")
        text = text[:i] + text[j:]
    if "fn Delete(this: *mut Self)" in text:
        raise SystemExit("patch_ini_output: the generic Delete body survived")
    text = text.rstrip() + "\n" + DELETE_BODY
    return text


def emit_destructors(text: str) -> str:
    """Emit the two destructors the C++ carries and cpp2rust does not."""
    if "impl Drop for INIClass_INIEntry" in text:
        return text
    for name, fields in (("INIClass_INIEntry", ("Entry", "Value")),
                         ("INIClass_INISection", ("Section", "EntryList"))):
        for f in fields:
            if f"    pub {f}: " not in text and f"    {f}: " not in text:
                raise SystemExit(f"patch_ini_output: {name}.{f} not found")
    text = text.rstrip() + "\n" + ENTRY_DROP
    return text


def fix_delete_array(text: str) -> str:
    """Free the index tables with the count they were allocated with."""
    rewritten = 0
    for shape in (DELETE_ARRAY_SHAPE, DELETE_ARRAY_SHAPE_2,
                  DELETE_ARRAY_SHAPE_SECTION, DELETE_ARRAY_SHAPE_2_SECTION):
        rewritten += text.count(shape)
        text = text.replace(shape, DELETE_REPLACEMENT)
    if rewritten != 4:
        raise SystemExit(
            f"patch_ini_output: rewrote {rewritten} delete[] sites, expected 4")
    # The byte-buffer half of the same bug (`Buffer::Reset`).
    if DELETE_BUFFER_SHAPE in text:
        text = text.replace(DELETE_BUFFER_SHAPE, DELETE_BUFFER_REPLACEMENT)
        rewritten += 1
    if rewritten != 5:
        raise SystemExit(
            f"patch_ini_output: rewrote {rewritten} delete[] sites, expected 5")
    if "cnc_malloc_usable_size" in text:
        raise SystemExit("patch_ini_output: a malloc_usable_size free survived")
    return text


def fix_error_static(text: str) -> str:
    """Declare the static `int.h` never defines and route the assignment."""
    if "Error_9" not in text:
        return text
    if "pub static Error_9:" not in text:
        decl = "pub static Error_9: std::sync::OnceLock<i32> = std::sync::OnceLock::new();\n"
        i = text.find("impl Int_64_ {")
        if i < 0:
            raise SystemExit("patch_ini_output: Int_64_ impl not found")
        text = text[:i] + decl + text[i:]
    old = "(*std::cell::LazyCell::force_mut(&mut *&raw mut Error_9)) = (unsafe {"
    if old in text:
        new = ("{\n"
               "        let _e = Error_9.get_or_init(|| 0_i32);\n"
               "        unsafe { *(&raw const *_e as *mut i32) = (unsafe {")
        text = text.replace(old, new, 1)
        tail = "                64,\n            )\n        });\n        return result;"
        fixed = "                64,\n            ) } );\n        }\n    }\n        return result;"
        if tail not in text:
            raise SystemExit("patch_ini_output: exponent-mod tail not found")
        text = text.replace(tail, fixed, 1)
    return text


def fix_widened_closure_shapes(text: str) -> str:
    """Repair the shapes the wider closure leaves unresolved.

    The closure carries `sha.cpp`, `mp.cpp` and `cstraw.cpp`, so cpp2rust
    reaches code the old, narrower extraction never translated:

      * `SHAEngine::Result` rotates a 32-bit `Long` word through `i64`
        temporaries and casts the result back to `i32`, but the union field is
        `[u32; 5]`;
      * the `_rotl` intrinsic is renamed per call site and only one definition
        survives, so one call site names a function that was dropped;
      * `CacheStraw(int length)` spells `Buffer(length)`, whose one-argument
        constructor is `Buffer::construct_4`, but C++'s default arguments make
        cpp2rust pick the three-argument `construct_1`.
    """
    anchor = text.find("(*this).FinalResult.Long[(index) as usize] =")
    if anchor < 0:
        raise SystemExit("patch_ini_output: SHA digest rotation not found")
    sha_tail = "& (4278190080_i64))) as i32);"
    tail = text.find(sha_tail, anchor)
    if tail < 0:
        raise SystemExit("patch_ini_output: SHA digest rotation tail not found")
    text = (text[:tail] + "& (4278190080_i64))) as u32);"
            + text[tail + len(sha_tail):])

    defined = set(re.findall(r"^pub unsafe fn (_rotl_\d+)\(", text, re.M))
    called = set(re.findall(r"\b(_rotl_\d+)\(", text))
    missing = called - defined
    if missing:
        if len(defined) != 1:
            raise SystemExit("patch_ini_output: _rotl definition is ambiguous")
        real = next(iter(defined))
        for name in sorted(missing):
            text = text.replace(name + "(", real + "(")

    # `_rotl` is typed from the C++ `int` helper; the SHA code feeds it the
    # union's `u32` word and a `block` lane (`i32`), so the two `alt.Long`
    # arguments and the `i32` temporary's additions are cast at the call site.
    if len(defined) != 1:
        raise SystemExit("patch_ini_output: _rotl definition is ambiguous")
    rotl_name = next(iter(defined))
    rotl_calls = (
        (f"{rotl_name}(alt.Long[(0) as usize], 5)",
         f"{rotl_name}((alt.Long[(0) as usize] as i32), 5)"),
        (f"alt.Long[(2) as usize] = (unsafe {{ {rotl_name}(alt.Long[(1) as usize], 30) }});",
         f"alt.Long[(2) as usize] = (unsafe {{ {rotl_name}("
         "(alt.Long[(1) as usize] as i32), 30) } as u32);"),
    )
    for old, new in rotl_calls:
        if old not in text:
            raise SystemExit("patch_ini_output: SHA rotate site not found")
        text = text.replace(old, new)
    temp = text.find("let mut temp: i32 =", anchor)
    if temp < 0:
        raise SystemExit("patch_ini_output: SHA temporary not found")
    # Find the statement's own semicolon: the additions' inner `unsafe` block
    # carries its own `;` statements, so a plain text search would stop short.
    depth = 0
    end = None
    for i in range(temp, len(text)):
        c = text[i]
        if c in "({[":
            depth += 1
        elif c in ")}]":
            depth -= 1
        elif c == ";" and depth == 0:
            end = i + 1
            break
    if end is None:
        raise SystemExit("patch_ini_output: SHA temporary is unterminated")
    expr = text[temp:end].replace(" as u32", " as i32")
    expr = expr.replace(".wrapping_add(alt.Long[(4) as usize])",
                        ".wrapping_add((alt.Long[(4) as usize] as i32))")
    text = text[:temp] + expr + text[end:]

    # `Process_Block` is a const method in C++, but it rotates `FinalResult`
    # through the `SHADigest &` reference; cpp2rust kept the write, so reach it
    # through a mutable cast of the same object.
    digest_assign = "(*this).FinalResult.Long[(index) as usize] ="
    if text.count(digest_assign) != 1:
        raise SystemExit("patch_ini_output: SHA digest write not found")
    text = text.replace(
        digest_assign,
        "(*(this as *mut Self)).FinalResult.Long[(index) as usize] =")

    buffer_call = ("Buffer::construct_1(&raw mut (*this).BufferPtr, "
                   "(length as i64));")
    if text.count(buffer_call) != 1:
        raise SystemExit("patch_ini_output: CacheStraw Buffer call not found")
    text = text.replace(
        buffer_call,
        "Buffer::construct_4(&raw mut (*this).BufferPtr, (length as i64));")
    return text


def restore_base_impl(text: str) -> str:
    """Put back the braces both dispatch splices dropped."""
    for base, spec in BASE_FAMILIES.items():
        text, n = spec["open"].subn("impl %s {\n\\1" % base, text, count=1)
        if n != 1:
            raise SystemExit(f"patch_ini_output: {base} impl open brace not found")
        old = "return (0);\n    }}"
        if old not in text:
            raise SystemExit(f"patch_ini_output: {base} impl closing braces not found")
        text = text.replace(old, "return (0);\n    }\n}", 1)
    return text


def add_stub_segments(text: str) -> str:
    """Add the source straw and the sink pipe the harness links behind the chain."""
    for base, spec in BASE_FAMILIES.items():
        arm = spec["arm"]
        if arm not in text:
            raise SystemExit(f"patch_ini_output: {base} dispatch arm not found")
        kind = spec["kind"]
        if f"{kind}::Source" not in text and f"{kind}::Sink" not in text:
            variant = spec["variant_anchor"].search(text)
            if variant is None:
                raise SystemExit(f"patch_ini_output: {kind} variant anchor not found")
            text = text.replace(
                variant.group(0),
                variant.group(1) + spec["variant_value"] + variant.group(2),
                1,
            )
        stub = "Source" if base == "Straw" else "Sink"
        if f"{kind}::{stub}" not in text:
            text = text.replace(
                arm,
                arm + f"\n            {kind}::{stub} => crate::{stub.lower()}_{spec['method'].lower()}"
                f"(p, source, length),",
                1,
            )
        # The stub's own field, after the dispatch tag so the prefix cast that
        # reads `Kind` keeps working.
        struct_field = f"pub struct {base} {{\n    pub ChainTo: *mut {base},\n    pub ChainFrom: *mut {base},\n"
        kind_field = f"    pub Kind: {kind},\n}}"
        if f"pub {stub}: *mut c_void" not in text:
            if kind_field not in text:
                raise SystemExit(f"patch_ini_output: {base} Kind field not found")
            text = text.replace(
                kind_field,
                f"    pub Kind: {kind},\n\n    /// A {stub.lower()} segment's buffer state; null"
                " for every other segment.\n"
                f"    pub {stub}: *mut c_void,\n}}",
                1,
            )
    return text


def emit_shims(text: str) -> str:
    """The dispatcher entry points, and the two inlines cpp2rust leaves out."""
    shims = """
impl Straw {
    /// `Straw::Get_From` through the base prefix (`Straw::Get_From_3`).
    pub unsafe fn get_from_shim(this: *mut Self, next: *mut Self) {
        let other: *mut Straw = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Straw>()
        };
        Straw::Get_From_3(&mut *(this as *mut Straw), other)
    }
    pub unsafe fn get_from_base_shim(this: *mut Self, next: *mut Straw) {
        Straw::Get_From_3(&mut *(this as *mut Straw), next)
    }
}

impl CacheStraw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }
}

impl Base64Straw {
    /// The dispatcher's entry into the derived `Get`.
    pub unsafe fn Get_shim(this: &mut Self, source: *mut c_void, slen: i32) -> i32 {
        Self::Get(this, source, slen)
    }
}

impl Pipe {
    /// `Pipe::Put_To` through the base prefix (`Pipe::Put_To_5`).
    pub unsafe fn put_to_shim(this: *mut Self, next: *mut Self) {
        let other: *mut Pipe = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Pipe>()
        };
        Pipe::Put_To_5(&mut *(this as *mut Pipe), other)
    }
    pub unsafe fn put_to_base_shim(this: *mut Self, next: *mut Pipe) {
        Pipe::Put_To_5(&mut *(this as *mut Pipe), next)
    }

    /// `Pipe::End`, the original's inline `virtual int End(void)
    /// {return(Flush());}` in pipe.h, which cpp2rust leaves out of the class
    /// it writes for the base.
    pub unsafe fn End(this: *mut Self) -> i32 {
        Pipe::Flush(&mut *this)
    }
}

impl Base64Pipe {
    /// The dispatcher's entry into the derived `Put`.
    pub unsafe fn Put_shim(this: &mut Self, source: *const c_void, length: i32) -> i32 {
        Self::Put(this, source, length)
    }

    /// The dispatcher's entry into the derived `Flush`.
    pub unsafe fn Flush_shim(this: &mut Self) -> i32 {
        Self::Flush(this)
    }

    /// `Base64Pipe::End`, the same inline in the derived class.
    pub unsafe fn End(this: &mut Self) -> i32 {
        Self::Flush(this)
    }
}
"""
    if "fn Get_shim" not in text:
        text = text.rstrip() + "\n" + shims
    return text


def publish_api(text: str) -> str:
    """Make `INIClass` and the driven segments reachable from the wrapper."""
    for name in ("INIClass", "CacheStraw", "Base64Straw", "Base64Pipe",
                 "BufferStraw", "BufferPipe"):
        marker = "impl %s {" % name
        i = text.find(marker)
        if i < 0:
            raise SystemExit("patch_ini_output: impl %s not found" % name)
        depth = 0
        j = i + len(marker) - 1
        end = None
        while j < len(text):
            c = text[j]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    end = j
                    break
            j += 1
        assert end is not None, "impl %s is unbalanced" % name
        body = text[i:end]
        body = re.sub(r"\n(\s*)unsafe fn ", "\n\\1pub unsafe fn ", body)
        body = re.sub(r"\n(\s*)fn ", "\n\\1pub fn ", body)
        text = text[:i] + body + text[end:]
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    text = flatten_list_bases(text)
    text = link_lists_in_place(text)
    text = fix_const_base_calls(text)
    text = widen_ini_list_receivers(text)
    text = fix_free_function_calls(text)
    text = fix_ini_call_sites(text)
    text = fix_ini_scanf(text)
    text = split_list_delete(text)
    text = emit_destructors(text)
    text = fix_delete_array(text)
    text = fix_error_static(text)
    text = fix_widened_closure_shapes(text)
    text = restore_base_impl(text)
    text = add_stub_segments(text)
    text = emit_shims(text)
    text = publish_api(text)
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit(f"patch_ini_output: braces unbalanced by {depth}")
    if "fn Get_shim" not in text or "fn Put_shim" not in text:
        raise SystemExit("patch_ini_output: dispatcher shims lost")
    if "pub unsafe fn Get_String" not in text:
        raise SystemExit("patch_ini_output: INIClass API lost")
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())