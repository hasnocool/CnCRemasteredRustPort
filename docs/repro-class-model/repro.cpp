// Exercises every class-model shape CnC uses.
// Run: cpp2rust --model=unsafe --dir=. -o /tmp/out.rs

// 1. Concrete base with data and a non-virtual method.
class Base {
public:
    int base_field;
    void Base_Method(void) { base_field = 1; }
};

class Derived : public Base {
public:
    int derived_field;
};

// 2. Root class with inline virtual bodies (one level, no base at all).
class Root {
public:
    int x;
    virtual int Center(void) const { return x; }
    virtual void AI(void) {}
};

// 3. Concrete base with an inline virtual body, overridden by a derived class.
class VirtualBase {
public:
    int base_field;
    virtual void Step(void) { base_field = 1; }
};

class VirtualDerived : public VirtualBase {
public:
    void Step(void) override { base_field = 2; }
};

// 4. The one supported shape: pure-virtual interface + pointer receiver.
class Interface {
public:
    virtual void Tick(void) = 0;
};

class Impl : public Interface {
public:
    void Tick(void) override {}
};

void call_interface(Interface* i) { i->Tick(); }
void call_root(Root* r) { r->Center(); r->AI(); }
