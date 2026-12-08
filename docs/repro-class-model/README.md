# cpp2rust cannot translate CnC's class model

Tested against cpp2rust `d803636` (2026-12-03), clang 23.1.5, native x86_64.
Repro: `repro.cpp` / `compile_commands.json` in this directory.

```bash
cpp2rust --model=unsafe --dir=. -o /tmp/out.rs
```

The upstream documentation states the limitation directly
(`docs/src/codegen/types/classes.md`):

> An abstract class becomes a trait with one method per pure virtual function,
> and a class deriving from it implements the trait with its overrides.
> …
> Only the first base class is considered, and only virtual methods go through
> the trait; **bases with data members or non-virtual methods, and multiple
> inheritance, are outside the supported subset.**

CnC is built almost entirely out of the unsupported shape.

## Results

| Source | Emitted | Verdict |
|---|---|---|
| `class Base { int base_field; void Base_Method(); }` | `struct Base { base_field: i32 }` | ok |
| `class Derived : public Base { int derived_field; }` | `struct Derived { derived_field: i32 }` | **`base_field` and `Base_Method` dropped** |
| `class Root { int x; virtual int Center() const {…} virtual void AI(){} }` | `struct Root { x: i32 }` | **both virtual methods dropped** |
| `class VirtualDerived : public VirtualBase { void Step() override {…} }` | `struct VirtualDerived { }` + `impl VirtualBase for VirtualDerived` | **invalid Rust** — `VirtualBase` is a struct, not a trait |
| `class Impl : public Interface` (Interface pure-virtual) | `struct Impl {}` + `impl Interface for Impl` | works |

Exact output highlights:

```rust
pub struct Derived { pub derived_field : i32 , }        // no base_field
pub struct Root { pub x : i32 , }                       // no Center, no AI
pub struct VirtualDerived { }                           // no base_field
impl VirtualBase for VirtualDerived { ... }             // VirtualBase is a struct
pub struct Impl { }
impl Interface for Impl { ... }                         // only this shape is valid
```

Virtual calls on a concrete root class are emitted, but the methods do not
exist:

```rust
pub unsafe fn call_root_1(r: *mut Root) {
    (unsafe { (*(r).cast_const()).Center() })   // E0599: no method `Center`
}
```

## Why it matters

- Tiberian Dawn has **94** `class X : public Y` declarations, nearly every one
  from a concrete base with data (`FootClass : TechnoClass`,
  `TechnoClass : ObjectClass`, `ObjectClass : AbstractClass`, …).
- `AbstractClass` is the root and defines `virtual void AI(){}`,
  `virtual COORDINATE Center_Coord() const {…}`,
  `virtual MoveType Can_Enter_Cell(…) const {…}` **inline**. All of them are
  dropped.
- In a real 283 KB translation of `abstract.cpp`, `AI`, `Center_Coord`,
  `Can_Enter_Cell` and `Anim_AI` are absent, while `impl AbstractClass for
  TeamClass` is emitted even though `AbstractClass` is a struct.
- 133 `virtual … ) { … }` bodies in Tiberian Dawn headers alone take this path.

## Upstream status

[PR #348 "Translate inheritance from concrete structs"](https://github.com/Cpp2Rust/cpp2rust/pull/348)
implements exactly this (base embedded as `base_A: A`, synthesized fields,
upcasts, slicing, inherited constructors). It is 47 files with tests for chains,
diamonds, multiple bases, and destructors — and was **closed without merging**.
Its own description still lists *"virtual methods that have an implementation in
the base class"* as unsupported.

So even reviving #348 would not be sufficient for CnC without a second change.

## Conclusion

cpp2rust is not a drop-in translator for this codebase. Making it one means
implementing a C++ object model in the translator: concrete-base embedding
(#348), virtual methods with base implementations, and data inheritance through
multi-level chains. That is compiler engineering, not a migration task.
