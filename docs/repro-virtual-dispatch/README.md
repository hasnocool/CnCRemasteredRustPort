# cpp2rust: virtual dispatch drops the receiver

Tested against cpp2rust `d803636` (2026-12-03), clang 23.1.5, native x86_64.

## Summary

cpp2rust only emits a correct virtual call when the receiver is a **pointer to an
abstract (pure-virtual) class**, which maps to `PtrDyn<dyn T>`. In every other
case the receiver expression is dropped and the output is `{ . Method ( ) }`,
which does not parse.

This matters for C&C because its hierarchy is built on `AbstractClass`: a
*concrete* class with virtual methods that have default bodies, not a pure
interface.

## Reproductions

### 1. Concrete virtual class (fails)

```cpp
class A {
public:
    virtual ~A(void) {}
    virtual void Foo(void) {}
    void Plain(void) {}
};
void call_foo(A& a)   { a.Foo(); }
void call_plain(A& a) { a.Plain(); }
```

Output:

```rust
pub fn call_foo_0(a: Ptr<A>)   { ( { . Foo ( ) } ) ; }        // receiver lost
pub fn call_plain_1(a: Ptr<A>) { ( { A :: Plain ( (a).clone() , ) } ) ; }
```

A virtual destructor does not change the result.

### 2. Pure-virtual base, reference receiver (fails)

```cpp
class I { public: virtual ~I(void) {} virtual void Foo(void) = 0; };
class A : public I { public: void Foo(void) override {} };
void f_ref(I& i) { i.Foo(); }
void f_ptr(I* i) { i->Foo(); }
```

Output:

```rust
pub fn f_ref_0(i: Ptr<I>)        { ( { . Foo ( ) } ) ; }                  // broken
pub fn f_ptr_1(i: PtrDyn<dyn I>) { ( { (*i.upgrade().deref_mut()).Foo() } ) ; }  // correct
```

### 3. Same failure through members and `this`

```cpp
struct B { A Nodes; ~B() { Nodes.Clear(); } };   // { . Clear ( ) }
struct D : A { void g() { this->Foo(); } };      // { . Foo ( ) }
```

`(&Nodes)->Clear()` and a pointer member also fail, because `A` is concrete.

## Minimal repro files

- `repro.cpp` — cases 1–3
- `compile_commands.json` — native clang, no Windows headers needed

```bash
cd docs/repro-virtual-dispatch
cpp2rust --dir=. -o repro.rs
grep -n '{ \. ' repro.rs
```

## Workarounds

| Approach | Works? |
|---|---|
| Move the call into a non-virtual method | Yes, but does not dispatch |
| Call through `PtrDyn<dyn T>` (abstract base + pointer) | Yes |
| Free function taking `T&` | No — the bug moves into the wrapper body |
| `static_cast` / qualified calls | No |
| `(&obj)->Method()` | No |

## Suggested upstream fix

`Converter::TranslateMemberCall` (or equivalent) appears to build the callee
member expression from the *method* declaration's parent rather than from the
call's implicit object argument when the method is virtual and the receiver is
not a `PtrDyn`. The non-virtual path already emits
`A::Plain((a).clone(), ...)`, so the object expression is available; the virtual
path drops it.
