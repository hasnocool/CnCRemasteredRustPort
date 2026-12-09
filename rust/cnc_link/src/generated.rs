#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]

pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl LinkClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        // `LinkClass(NoInitClass const &) {};` -- `LINK.H:37`. Nothing is
        // initialized; the shipped ctor exists only so a loaded object's
        // vtable pointer can be installed. The translation had attributed the
        // default constructor's null-pointer initializers to this signature.
    }
pub unsafe fn Zap(&mut self) {
        self.Next = std::ptr::null_mut();
        self.Prev = std::ptr::null_mut();
    }
pub unsafe fn Get_Next(&self) -> *mut LinkClass {
        return (self.Next);
    }
pub unsafe fn Get_Prev(&self) -> *mut LinkClass {
        return (self.Prev);
    }
pub unsafe fn Head_Of_List(&mut self) -> *mut LinkClass {
        let mut link: *mut LinkClass = (self as *mut LinkClass);
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
            if ((link) == (self as *mut LinkClass)) {
                break;
            }
        }
        return &mut (*link);
    }
pub unsafe fn Tail_Of_List(&mut self) -> *mut LinkClass {
        let mut link: *mut LinkClass = (self as *mut LinkClass);
        'loop_: while !((*link).Next).is_null() {
            link = (*link).Next;
            if ((link) == (self as *mut LinkClass)) {
                break;
            }
        }
        return &mut (*link);
    }
pub unsafe fn Add(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (*list).Next;
        (*list).Next = (self as *mut LinkClass);
        self.Prev = (list);
        self.Next = ptr;
        if !(ptr).is_null() {
            (*ptr).Prev = (self as *mut LinkClass);
        }
        return &mut (*(unsafe { self.Head_Of_List() }));
    }
pub unsafe fn Add_Head(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Head_Of_List() });
        (*ptr).Prev = (self as *mut LinkClass);
        self.Next = ptr;
        self.Prev = std::ptr::null_mut();
        return &mut (*(self as *mut LinkClass));
    }
pub unsafe fn Add_Tail(&mut self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { (*list).Tail_Of_List() });
        (*ptr).Next = (self as *mut LinkClass);
        self.Prev = ptr;
        self.Next = std::ptr::null_mut();
        return &mut (*(unsafe { self.Head_Of_List() }));
    }
pub unsafe fn Remove(&mut self) -> *mut LinkClass {
        let head: *mut LinkClass = (unsafe { self.Head_Of_List() });
        let tail: *mut LinkClass = (unsafe { self.Tail_Of_List() });
        if !(self.Prev).is_null() {
            (*self.Prev).Next = self.Next;
        }
        if !(self.Next).is_null() {
            (*self.Next).Prev = self.Prev;
        }
        self.Prev = std::ptr::null_mut();
        self.Next = std::ptr::null_mut();
        if ((head) == (self as *mut LinkClass)) {
            if ((tail) == (self as *mut LinkClass)) {
                return std::ptr::null_mut();
            }
            return (unsafe { (*tail).Head_Of_List() });
        }
        return (head);
    }
}

impl LinkClass {
    // `LinkClass(void) : Next(0), Prev(0) {}` from `LINK.H:38`; the translator
    // emitted it as `DefaultConstructibleUnsafe::default_constructor`.
    pub unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }

    // `LinkClass::LinkClass(LinkClass const & link) : Next(0), Prev(0)` then
    // `Add((LinkClass &)link)`, from `LINK.CPP:55-66`. The normaliser dropped
    // this as `CopyConstructibleUnsafe::copy_constructor`.
    pub unsafe fn copy_constructor(this: *mut Self, link: *const LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Add((link).cast_mut()) });
    }

    // `LinkClass::~LinkClass(void) { Remove(); }` from `LINK.CPP:85-88`. The
    // destructor removes the object from any list it is part of; that side
    // effect is the shipped behaviour and the harness drives it.
    pub unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Remove() });
    }

    // `LinkClass & LinkClass::operator = (LinkClass const & link)` from
    // `LINK.CPP:119-129`: self-assignment is a no-op, otherwise remove from the
    // current list and add after the source.
    pub unsafe fn copy_assign(
        this: *mut Self,
        link: *const LinkClass,
    ) -> *mut LinkClass {
        if ((link) == ((this).cast_const())) {
            return &mut (*this);
        }
        (unsafe { (*this).Remove() });
        (unsafe { (*this).Add((link).cast_mut()) });
        return &mut (*this);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
