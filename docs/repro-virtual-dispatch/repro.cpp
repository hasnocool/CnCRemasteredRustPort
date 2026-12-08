// Concrete virtual class: call on a reference.
class A {
public:
    virtual ~A(void) {}
    virtual void Foo(void) {}
    void Plain(void) {}
};
void call_foo(A& a) { a.Foo(); }
void call_plain(A& a) { a.Plain(); }

// Concrete virtual class: call on a member object and on this.
struct B {
    A Nodes;
    ~B() { Nodes.Foo(); }
};
struct D : A {
    void g(void) { this->Foo(); }
};

// Abstract base: reference vs pointer receiver.
class I {
public:
    virtual ~I(void) {}
    virtual void Foo(void) = 0;
};
class C : public I {
public:
    void Foo(void) override {}
};
void f_ref(I& i) { i.Foo(); }
void f_ptr(I* i) { i->Foo(); }
