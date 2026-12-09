#[repr(C)]

pub struct LinkClass {
    Next: *mut LinkClass,
    Prev: *mut LinkClass,
}
impl LinkClass {
pub unsafe fn copy_constructor(this: *mut Self, mut link: *mut LinkClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (unsafe { (*this).Zap() });
        (unsafe { (*this).Add(link) });
    }
pub unsafe fn Zap(&mut self) {
        self.Next = std::ptr::null_mut();
        self.Prev = std::ptr::null_mut();
    }
pub unsafe fn copy_assign(this: *mut Self, mut link: *mut LinkClass) -> *mut LinkClass {
        (unsafe { (*this).Remove() });
        (unsafe { (*this).Add(link) });
        return &mut (*link);
    }
pub unsafe fn Get_Next(&self) -> *mut LinkClass {
        return (self.Next);
    }
pub unsafe fn Get_Prev(&self) -> *mut LinkClass {
        return (self.Prev);
    }
pub unsafe fn Head_Of_List_const(&self) -> *const LinkClass {
        let mut link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Prev).is_null() {
            link = ((*link).Prev).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
    }
pub unsafe fn Tail_Of_List_const(&self) -> *const LinkClass {
        let mut link: *const LinkClass = (self as *const LinkClass);
        'loop_: while !((*link).Next).is_null() {
            link = ((*link).Next).cast_const();
            if ((link) == (self as *const LinkClass)) {
                break;
            }
        }
        return &(*link);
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
    // `virtual LinkClass & Head_Of_List(void)` (`LINK.H:54-58`): the inline
    // overload, delegating to the const scan (`LINK.CPP:227-244`) through the
    // same const cast the shipped spelling uses. cpp2rust numbered this
    // overload `_9` and emitted only the calls; the body is the header's.
    pub unsafe fn Head_Of_List(&mut self) -> *mut LinkClass {
        let cself: *const LinkClass = (self as *const LinkClass);
        let found: *const LinkClass = (unsafe { (*cself).Head_Of_List_const() });
        return found as *mut LinkClass;
    }

    // `virtual LinkClass & Tail_Of_List(void)` (`LINK.H:60-64`), the same
    // shape over the const scan (`LINK.CPP:253-270`).
    pub unsafe fn Tail_Of_List(&mut self) -> *mut LinkClass {
        let cself: *const LinkClass = (self as *const LinkClass);
        let found: *const LinkClass = (unsafe { (*cself).Tail_Of_List_const() });
        return found as *mut LinkClass;
    }

    // `LinkClass::LinkClass(void) { LinkClass::Zap(); }` from
    // `LINK.CPP:67-70`; the translator emitted it as
    // `DefaultConstructibleUnsafe::default_constructor`, which the normaliser
    // dropped.
    pub unsafe fn default_constructor(this: *mut Self) {
        (unsafe { (*this).Zap() });
    }

    // `LinkClass::~LinkClass(void) { Remove(); }` from `LINK.CPP:110-113`.
    // The destructor removes the object from any list it is part of; that
    // side effect is the shipped behaviour and the harness drives it.
    pub unsafe fn destroy(this: *mut Self) {
        (unsafe { (*this).Remove() });
    }
}

pub unsafe fn __cpp2rust_init_globals() {}
