# Repro: LZW is blocked by the same inheritance limit

`LZW.CPP` was the obvious next codec after LCW: no `function.h`, no `virtual` in
the module itself, no bitfields, and after the `win32shim` work its header
closure parses. It translates. It does not *work*, and the reason is the exact
limit the feasibility note describes.

## The shape

```cpp
class BufferPipe : public Pipe { ... };   // xpipe.h
class BufferStraw : public Straw { ... }; // xstraw.h
```

`Straw` has data:

```cpp
class Straw {
	public:
		virtual int Get(void * buffer, int slen);   // defined in straw.cpp
	protected:
		Straw * ChainTo;
		Straw * ChainFrom;
};
```

## What cpp2rust emits

`BufferStraw` is translated with **no `Straw` member at all**:

```rust
pub struct BufferStraw {
    BufferPtr: Buffer,
    Index: i32,
}
```

The base's two chain pointers are gone, and `Straw::Get` stays on `Straw`, so
`instraw.Get(buffer, slen)` inside `LZWEngine::Compress` has no method to call:

```
error[E0599]: no method named `Get` found for struct `BufferStraw`
```

That is precisely the documented failure mode — "bases with data members ... base
fields/methods are silently dropped" — reproduced on a module that looks
self-contained at first glance. It is also why the errors are *not* a compile
error from cpp2rust: the translation succeeds and only the downstream Rust
compiler notices the missing members.

`lzw_raw.rs` is the raw cpp2rust output for `lzw.cpp` (plus `straw.cpp`,
`pipe.cpp`, `buff.cpp` as a single multi-TU invocation), and
`lzw_normalized.rs` is the same after `tools/normalize_cpp2rust.py`.

## What this changes

- `Pipe` and `Straw` are **not** the data-free bases they appeared to be; an
  early scan of the headers missed their protected fields.
- Every `class X : public Straw/Pipe` in the tree is therefore in the unsupported
  category, which includes the whole `Straw`/`Pipe`/`BufferStraw`/`BufferPipe`
  layer and the file classes.
- Translating these needs a **flatten-the-base pre-pass** (hoist `ChainTo`/
  `ChainFrom` into the derived class, forward the base methods), not a compiler
  flag. That is a real source transformation with real risk, so it belongs in
  front of a differential test per class, not in a batch.