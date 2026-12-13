"""Shared post-normalize bitfield packing steps for derived-class TUs.

Modules whose generated structs are flattened inheritance chains
(foot/techno/vessel/...) pack every ancestor's flag runs at normalize
time, but derived-struct impl sites (`self.IsActive` and kin) still
reference the unpacked fields: at normalize stage the derived structs
do not yet carry the flattened ancestor fields (the patch base-field
restore adds them), and the get_/set_ accessors live on the ancestors.

`apply_bitfield_packing` (called by a module patch AFTER its restore):
duplicates each chain ancestor's accessor impl onto every derived
struct (stripping accessors the derived struct already carries
natively), then rewrites the remaining unpacked accesses whole-text
with a backward balanced receiver scan and balanced RHS scan.

`bitfield_guards`: asserts each packed struct present in the text
carries its Bits words, every manifest field has accessors, and no
unpacked access survives.
"""
import re


def write_chain_manifest(root, leaf, leaf_fields=None):
    """Write a whole-chain bitfields.json for a derived-class TU.

    Scans every ok bitfield entry in the module headers (first
    definition wins on duplicate struct names); the TU's own `leaf`
    class keeps the plain `Bits` word name and every other single-run
    struct gets `Bits_<FirstField>` (see apply_bitfield_packing for why
    distinct word names matter in flattened derived structs). When
    `leaf_fields` is given [(name, width), ...], asserts the leaf
    entry's widths match. Returns the entries written.
    """
    import json
    import sys
    from pathlib import Path
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    entries = []
    seen = set()
    for hdr in sorted(Path(root).glob("*.h")):
        for e in scan_bitfields.scan(hdr):
            if e["status"] != "ok" or not e.get("runs") \
                    or not e.get("struct_name"):
                continue
            if e["struct_name"] in seen:
                continue
            seen.add(e["struct_name"])
            ent = dict(e)
            if ent["struct_name"] != leaf \
                    and len(ent.get("runs", [])) == 1:
                ent["word_name"] = "Bits_" + ent["fields"][0]["name"]
            entries.append(ent)
    if leaf_fields is not None:
        leaf_ent = [e for e in entries if e["struct_name"] == leaf]
        got = [(f["name"], f["width"]) for f in leaf_ent[0]["fields"]] \
            if leaf_ent else "missing"
        if got != list(leaf_fields):
            raise SystemExit(
                "write_chain_manifest: %s flag widths moved: %s"
                % (leaf, got))
    # Target-typed globals of the leaf type (`extern HouseClass
    # *PlayerPtr;`): whole-object receivers through the patch-defined
    # statics, declared as target_roots (see normalize's attributed pass).
    leaf_ent = [e for e in entries if e["struct_name"] == leaf]
    if leaf_ent:
        roots = {}
        for hdr in sorted(Path(root).glob("*.h")):
            for ty, gname in re.findall(
                    r"extern\s+(\w+)\s*\*\s*(\w+)\s*;", hdr.read_text()):
                if ty == leaf:
                    roots[gname] = ty
        if roots:
            leaf_ent[0]["target_roots"] = roots
    (Path(root) / "bitfields.json").write_text(
        json.dumps(entries, indent=2) + "\n")
    return entries


def _chain_ancestors(name, base_map):
    out = []
    cur = base_map.get(name)
    while cur:
        out.append(cur)
        cur = base_map.get(cur)
    out.reverse()
    return out


def _impl_spans(text):
    """[(start, end, owner_struct)] for every `impl X { ... }` block."""
    spans = []
    for m in re.finditer(r"impl (\w+) \{", text):
        try:
            e = text.index("\n}\n", m.start()) + 3
        except ValueError:
            continue
        spans.append((m.start(), e, m.group(1)))
    return spans


def _plain_owner_fields(text, manifest_names):
    """{struct: {plain fields}} for structs NOT in the manifest.

    A stub struct can declare a same-named plain field (e.g. the
    building TU's `SidebarClass_SidebarColumn.IsToRedraw`): accesses
    on it are not packed-field accesses and must be left alone.
    """
    out = {}
    for m in re.finditer(r"pub struct (\w+) \{([\s\S]*?)\n\}", text):
        if m.group(1) in manifest_names:
            continue
        out[m.group(1)] = set(re.findall(r"\n\s*(?:pub )?(\w+):",
                                         m.group(2)))
    return out


def _struct_body_span(text, name):
    """(body, end_after_closing_brace) for `pub struct name`, or None.

    Brace-balanced (an empty stub `pub struct X {}` must not span into
    following structs).
    """
    m = re.search(r"pub struct %s \{" % re.escape(name), text)
    if not m:
        return None
    depth = 0
    j = m.end() - 1
    while j < len(text):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return text[m.end():j], j + 1
        j += 1
    return None


def apply_bitfield_packing(text, manifest, base_map, fail,
                           extra_ancestors=None):
    def _ancestors_of(name):
        out = _chain_ancestors(name, base_map)
        # TD patches flatten extra bases (e.g. TechnoClass's FlasherClass
        # chain) that BASE does not link: merge them wherever the class
        # appears in the chain.
        if extra_ancestors:
            merged = []
            for a in out + [name]:
                merged.append(a)
                for x in extra_ancestors.get(a, ()):
                    if x not in merged:
                        merged.append(x)
            out = [a for a in merged if a != name]
        return out

    # --- duplicate ancestor accessors onto VesselClass; rewrite sites -----
    # VesselClass methods access flattened ancestor flags (`self.IsActive`
    # and kin) that normalize left unpacked (the fields only exist after
    # the restore above, and the accessors live on the ancestors). Copy
    # each chain ancestor's accessor impl onto VesselClass (field names
    # are unique within the chain) and rewrite the remaining unpacked
    # accesses whole-text (receivers include self/this, casts and
    # pointer fields; RHS scanned balanced).
    def _scan_rhs(s, i):
        dp = db = dk = 0
        j = i
        while j < len(s):
            c = s[j]
            if c == '"':
                j += 1
                while j < len(s):
                    if s[j] == "\\":
                        j += 2
                        continue
                    if s[j] == '"':
                        break
                    j += 1
            elif c == "(":
                dp += 1
            elif c == ")":
                dp -= 1
                if dp < 0:
                    return -1
            elif c == "{":
                db += 1
            elif c == "}":
                if db == 0:
                    return -1
                db -= 1
            elif c == "[":
                dk += 1
            elif c == "]":
                dk -= 1
                if dk < 0:
                    return -1
            elif c == ";" and dp == 0 and db == 0 and dk == 0:
                return j
            j += 1
        return -1

    # Strip dead plain duplicates: restore grafts can leave plain
    # copies of packed fields in derived structs that ALSO carry the
    # packed word (e.g. stub MissionClass flags grafted into
    # DriveClass next to FootClass's Bits_IsScanLimited). Keeping them
    # splits storage (word vs plain) and inflates the struct.
    _word_fields = {}
    for _ent in manifest:
        _runs = _ent.get("runs") or []
        for _run in _runs:
            if len(_runs) == 1:
                _w = _ent.get("word_name") or "Bits"
            else:
                _w = "Bits_" + _run["fields"][0]["name"]
            for _f in _run["fields"]:
                _word_fields.setdefault(_f["name"], set()).add(_w)
    for _sname in dict.fromkeys(
            m.group(1)
            for m in re.finditer(r"pub struct (\w+) \{", text)):
        _sm = re.search(r"pub struct %s \{" % re.escape(_sname), text)
        _span = _struct_body_span(text, _sname)
        if not _span:
            continue
        _body, _bend = _span
        _bfields = set(re.findall(r"\n\s*(?:pub )?(\w+):", _body))
        _dead = {f for f in _bfields
                 if _word_fields.get(f, set()) & _bfields}
        if not _dead:
            continue
        _nbody = re.sub(r"\n\s*(?:pub )?(?:%s):[^\n]*" % "|".join(sorted(_dead)), "", _body)
        text = text[:_sm.end()] + _nbody + text[_bend - 1:]

    _by_name = {e["struct_name"]: e for e in manifest}
    # Duplicate each chain ancestor's accessors onto every derived struct
    # (receivers in derived methods and through CCPtr arrows are typed by
    # the derived class; field names are unique within each chain).
    def _accessor_block(_anc, _first):
        # The normalize accessor impl for _anc is the `impl _anc` block
        # containing get_<first>; extract exactly that block (a regex
        # span from `impl _anc {` can swallow intervening method impls,
        # and get_<first> alone may first appear in another struct).
        for _m in re.finditer(r"impl %s \{" % re.escape(_anc), text):
            _e = text.index("\n}\n", _m.start()) + 3
            _blk = text[_m.start():_e]
            if re.search(r"pub fn get_%s\(" % re.escape(_first), _blk):
                return _blk
        return None

    _derived = list(base_map) + [e["struct_name"] for e in manifest
                             if e["struct_name"] not in base_map
                             and ("pub struct %s {" % e["struct_name"]) in text]
    _inserted = set()
    for _der in _derived:
        if ("pub struct %s {" % _der) not in text:
            continue
        _ancestors = [a for a in _ancestors_of(_der) if a in _by_name]
        if not _ancestors:
            continue
        _acc_blocks = []
        for _anc in _ancestors:
            _ent = _by_name[_anc]
            _first = _ent["fields"][0]["name"]
            if (_der, _first) in _inserted:
                continue
            # Skip when the derived struct already carries this accessor
            # (native impl from normalize, e.g. TechnoTypeClass itself).
            _has = False
            for _m in re.finditer(r"impl %s \{" % re.escape(_der), text):
                _e = text.index("\n}\n", _m.start()) + 3
                if re.search(r"pub fn get_%s\(" % re.escape(_first),
                             text[_m.start():_e]):
                    _has = True
                    break
            if _has:
                continue
            _blk = _accessor_block(_anc, _first)
            if _blk is None:
                fail("the %s bitfield accessors are missing" % _anc)
            _inserted.add((_der, _first))
            # Strip accessors for fields the derived struct already
            # carries natively (same-named fields on different ancestors,
            # e.g. TechnoTypeClass::IsCloakable vs UnitTypeClass's own).
            _existing = set()
            for _m in re.finditer(r"impl %s \{" % re.escape(_der), text):
                _e = text.index("\n}\n", _m.start()) + 3
                _existing.update(re.findall(r"pub fn ((?:get|set)_\w+)\(",
                                            text[_m.start():_e]))
            # Strip accessors whose run word the derived struct does not
            # carry (unflattened stubs like TarComClass declare no
            # ancestor words; duplicating onto them cannot compile).
            _span = _struct_body_span(text, _der)
            _der_fields = set(re.findall(r"\n\s*(?:pub )?(\w+):",
                                          _span[0])) if _span else set()
            _runs = _ent.get("runs") or []
            for _ri, _run in enumerate(_runs):
                if len(_runs) == 1:
                    _word = _ent.get("word_name") or "Bits"
                else:
                    _word = "Bits_" + _run["fields"][0]["name"]
                if _word not in _der_fields:
                    _existing.update("get_%s" % _f["name"]
                                     for _f in _run["fields"])
            for _f in _ent["fields"]:
                _fname = _f["name"]
                if "get_%s" % _fname in _existing:
                    _blk = re.sub(
                        r"\n    #\[inline\]\n    pub fn get_%s\(&self\)[^{]*\{[^}]*\}\n"
                        % re.escape(_fname), "\n", _blk)
                    _blk = re.sub(
                        r"\n    #\[inline\]\n    pub fn set_%s\(&mut self, value: u32\)[^{]*\{[^}]*\}\n"
                        % re.escape(_fname), "\n", _blk)
            if "pub fn get_" not in _blk:
                continue
            _acc_blocks.append(_blk.replace(
                "impl %s {" % _anc, "impl %s {" % _der, 1))
        if not _acc_blocks:
            continue
        _span = _struct_body_span(text, _der)
        if _span is None:
            continue
        _insert_at = _span[1] + (1 if text[_span[1]:_span[1] + 1] == "\n" else 0)
        text = (text[:_insert_at] + "\n".join(_acc_blocks) + "\n"
                + text[_insert_at:])

    _fields = sorted({f["name"] for e in manifest for f in e["fields"]})
    _pat = re.compile(r"\.(%s)\b" % "|".join(re.escape(f) for f in _fields))
    _ops = r"\s*(?:\|=|&=|\+=|-=|\^=|<<=|>>=|=(?![=>]))"

    def _recv_span(s, dot):
        """(start, receiver_text) for the expression ending at s[dot]=='.'.

        Walks backward balancing (), [] and {}; `(`/`[` positions that
        return the depth to zero are receiver candidates -- prefer the
        first (nearest) candidate starting with `(*` (a deref group),
        else the nearest candidate. Stops at a depth-0 operator boundary.
        """
        i = dot
        dp = db = dk = 0
        cands = []
        stop = set(";,<>!|+-/%?=&")
        while i > 0:
            c = s[i - 1]
            if dp == 0 and db == 0 and dk == 0 and c in stop:
                break
            if c == ")":
                dp += 1
            elif c == "}":
                db += 1
            elif c == "]":
                dk += 1
            elif c == "(":
                if dp == 0 and db == 0 and dk == 0:
                    cands.append(i - 1)
                else:
                    dp -= 1
                    if dp == 0 and db == 0 and dk == 0:
                        cands.append(i - 1)
            elif c == "{":
                if db == 0:
                    break
                db -= 1
            elif c == "[":
                if dk == 0:
                    cands.append(i - 1)
                else:
                    dk -= 1
                    if dp == 0 and db == 0 and dk == 0:
                        cands.append(i - 1)
            i -= 1
        start = i
        for cand in cands:
            if s[cand:cand + 2] == "(*":
                start = cand
                break
        else:
            if cands:
                start = cands[0]
        return start, s[start:dot].strip()

    def _rewrite_reads(s):
        out = []
        pos = 0
        for m in _pat.finditer(s):
            if m.start() < pos:
                continue
            if re.match(r"\s*(?:\.navigate|\(|%s)" % _ops, s[m.end():]) \
                    or re.match(r"\s*\.", s[m.end():]):
                continue
            st, recv = _recv_span(s, m.start())
            if st < pos or not recv:
                continue
            out.append(s[pos:st])
            out.append("%s.get_%s()" % (recv, m.group(1)))
            pos = m.end()
        out.append(s[pos:])
        return "".join(out)

    _spans = _impl_spans(text)
    _plain = _plain_owner_fields(text, set())

    _struct_fields_cache = {}

    def _owner_has_word(owner, field):
        if owner not in _struct_fields_cache:
            _sp = _struct_body_span(text, owner)
            _struct_fields_cache[owner] = (
                set(re.findall(r"\n\s*(?:pub )?(\w+):", _sp[0]))
                if _sp else set())
        return bool(_word_fields.get(field, set())
                    & _struct_fields_cache[owner])

    def _plain_owner_at(pos, field):
        for (s, e, owner) in _spans:
            if s <= pos < e:
                return (field in _plain.get(owner, ())
                        and not _owner_has_word(owner, field))
        return False

    _out = []
    _pos = 0
    for _m in _pat.finditer(text):
        if _m.start() < _pos:
            continue
        _start, _recv_t = _recv_span(text, _m.start())
        if _start < _pos or not _recv_t:
            # Fallback: the balanced walk overshot into already-
            # rewritten text; take the bounded receiver trailing the
            # unconsumed window (`self`, `(*this)`, `a.b[i]`, ...).
            _win = text[_pos:_m.start()]
            _fm = re.search(
                r"(\*\([^()]*\)|[A-Za-z_]\w*(?:\s*\.\s*\w+|\s*\[[^\[\]]*\])*)\s*$",
                _win)
            if not _fm:
                continue
            _start = _pos + _fm.start(1)
            _recv_t = _fm.group(1).strip()
            if not _recv_t:
                continue
        if _plain_owner_at(_m.start(), _m.group(1)):
            continue
        # Raw-address writes (`(&raw mut (*this).F).write(v);`):
        # restore-cloned construct sites keep this shape past normalize.
        _rawm = re.match(r"\)\.write\(", text[_m.end():])
        _pre = text[max(0, _start - 16):_start]
        if _rawm and re.search(r"\(\s*&raw mut\s*$", _pre):
            _astart = _start - (len(_pre) - _pre.rfind("("))
            _depth = 1
            _j = _m.end() + _rawm.end()
            _rstart = _j
            while _j < len(text) and _depth:
                if text[_j] == "(":
                    _depth += 1
                elif text[_j] == ")":
                    _depth -= 1
                _j += 1
            if _depth == 0 and text[_j:_j + 1] == ";":
                _rhs = _rewrite_reads(text[_rstart:_j - 1])
                _out.append(text[_pos:_astart])
                _out.append("%s.set_%s(%s);" % (_recv_t, _m.group(1), _rhs))
                _pos = _j + 1
                continue
            continue
        # Address-of a plain field (`&raw mut (*this).F`): not a packed
        # access; rewriting the inner read mangles the address-of.
        if re.search(r"&raw (?:mut|const)\s*$",
                     text[max(0, _start - 16):_start]):
            continue
        # Receiver ident typed to a struct carrying the field plainly
        # without the packed word (e.g. `(*whead).IsWallDestroyer` on
        # WarheadTypeClass vs DifficultyClass's packed namesake).
        _rm = re.fullmatch(r"\(\*([A-Za-z_]\w*)\)", _recv_t.strip())
        if _rm:
            _decl = re.search(
                r"\b%s\s*:\s*(?:\*const|\*mut)\s*(\w+)" % re.escape(_rm.group(1)),
                text[max(0, _m.start() - 4000):_m.start()])
            if _decl:
                _tsp = _struct_body_span(text, _decl.group(1))
                if _tsp:
                    _tfields = set(re.findall(
                        r"\n\s*(?:pub )?(\w+):", _tsp[0]))
                    if (_m.group(1) in _tfields
                            and not (_word_fields.get(_m.group(1), set())
                                     & _tfields)):
                        continue
        _rest = text[_m.end():]
        _wm = re.match(r"\s*(?P<op>\|=|&=|\+=|-=|\^=|<<=|>>=|=(?![=>]))", _rest)
        _f = _m.group(1)
        if _wm:
            _end = _scan_rhs(text, _m.end() + _wm.end())
            if _end < 0:
                continue
            _rhs = _rewrite_reads(text[_m.end() + _wm.end():_end])
            if _wm.group("op") == "=":
                _repl = "%s.set_%s(%s);" % (_recv_t, _f, _rhs)
            else:
                _repl = "%s.set_%s(%s.get_%s() %s %s);" % (
                    _recv_t, _f, _recv_t, _f, _wm.group("op")[:-1], _rhs)
            _out.append(text[_pos:_start])
            _out.append(_repl)
            _pos = _end + 1
        elif re.match(r"\s*\.", _rest) or re.match(r"\s*\(", _rest):
            continue
        else:
            _out.append(text[_pos:_start])
            _out.append("%s.get_%s()" % (_recv_t, _f))
            _pos = _m.end()
    _out.append(text[_pos:])
    text = "".join(_out)

    return text


def bitfield_guards(text, manifest, fail):
    _all_fields = []
    for _ent in manifest:
        _all_fields += [f["name"] for f in _ent["fields"]]
    for _ent in manifest:
        _all_fields += [f["name"] for f in _ent["fields"]]
        _sname = _ent["struct_name"]
        _m = re.search(r"pub struct %s \{([\s\S]*?)\n\}" % re.escape(_sname), text)
        if not _m:
            continue
        _body = _m.group(1)
        for _run in _ent.get("runs") or []:
            if len(_ent.get("runs") or []) == 1:
                _word = _ent.get("word_name") or "Bits"
            else:
                _word = "Bits_" + _run["fields"][0]["name"]
            if "%s: u32," % _word not in _body:
                fail("packed word %s missing for %s" % (_word, _sname))
        for _f in _ent["fields"]:
            if not re.search(r"pub fn (?:get|set)_%s\(&(?:mut )?self[,)]"
                             % re.escape(_f["name"]), text):
                fail("bitfield accessor for %s::%s is missing"
                     % (_sname, _f["name"]))
    _spans = _impl_spans(text)
    _plain = _plain_owner_fields(text, set())

    _wf = {}
    for _ent2 in manifest:
        _runs2 = _ent2.get("runs") or []
        for _run2 in _runs2:
            _w2 = (_ent2.get("word_name") or "Bits") if len(_runs2) == 1 \
                else "Bits_" + _run2["fields"][0]["name"]
            for _f2 in _run2["fields"]:
                _wf.setdefault(_f2["name"], set()).add(_w2)
    _cache = {}

    def _plain_at(pos, field):
        for (s, e, owner) in _spans:
            if s <= pos < e:
                if field not in _plain.get(owner, ()):
                    return False
                if owner not in _cache:
                    _sp = _struct_body_span(text, owner)
                    _cache[owner] = (
                        set(re.findall(r"\n\s*(?:pub )?(\w+):", _sp[0]))
                        if _sp else set())
                return not (_wf.get(field, set()) & _cache[owner])
        return False

    for _m in re.finditer(r"\.((?:%s))\b"
                          % "|".join(sorted(set(_all_fields))), text):
        if _plain_at(_m.start(), _m.group(1)):
            continue
        # Address-of plain field (`&raw mut (*this).F`): exempt.
        if re.search(r"&raw (?:mut|const)\s*\([^()]*\)\s*$",
                     text[max(0, _m.start() - 40):_m.start()]):
            continue
        # Receiver ident typed to a plain-field struct: exempt.
        _rm = re.search(r"\(\*([A-Za-z_]\w*)\)\s*$",
                        text[max(0, _m.start() - 60):_m.start()])
        if _rm:
            _decl = re.search(
                r"\b%s\s*:\s*(?:\*const|\*mut)\s*(\w+)"
                % re.escape(_rm.group(1)),
                text[max(0, _m.start() - 4000):_m.start()])
            if _decl:
                _tsp = _struct_body_span(text, _decl.group(1))
                if _tsp:
                    _tfields = set(re.findall(
                        r"\n\s*(?:pub )?(\w+):", _tsp[0]))
                    if (_m.group(1) in _tfields
                            and not (_wf.get(_m.group(1), set()) & _tfields)):
                        continue
        fail("an unpacked bitfield access survived the pass")

