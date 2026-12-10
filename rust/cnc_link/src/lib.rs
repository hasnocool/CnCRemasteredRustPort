//! The doubly linked list -- `REDALERT/LINK.CPP`, translated.
//!
//! Every ordered subsystem in the game is built on `LinkClass`: the gadget
//! list, carryovers, the radio, the object model. It is a doubly linked list
//! with the list itself implicit in the nodes -- there is no separate head
//! object, so `Head_Of_List` and `Tail_Of_List` walk the `Prev`/`Next` chain
//! from whichever node the caller happens to hold.
//!
//! The shipped source includes `function.h`, the umbrella, and measured, the
//! umbrella contributes exactly two names to the live code: `NoInitClass` (the
//! tag in `LinkClass(NoInitClass const &)`) and `NULL` (assigned in
//! `Add_Head`/`Add_Tail`). Both are transcribed in `linkstub.h`; nothing else
//! from the object model is reached.
//!
//! **What the translation had to reconstruct.** `normalize_cpp2rust.py` drops
//! cpp2rust's runtime trait impls, and four of them carry this unit's own
//! shipped bodies: the default constructor (`: Next(0), Prev(0)`), the copy
//! constructor (`Add(link)`), the destructor (`Remove()`) and the assignment
//! operator (self-assignment check, then remove-then-add). `tools/patch_link_output.py`
//! re-emits them as plain methods, so the crate carries all thirteen shipped
//! member functions.
//!
//! Two behaviours are easy to get wrong and are pinned by the tests and the
//! differential harness:
//!
//! * `Add` inserts **after** the named node, not at the end.
//! * `Remove` returns the *new head of the list* (NULL when the removed node
//!   was the only one), not a success flag.
//!
//! The destructor is the shipped one: `~LinkClass` removes the object from any
//! list it is part of. `Link`'s `Drop` does the same, so the harness can drive
//! deletion as the C++ side does.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    include!("generated.rs");
}

pub use generated::{LinkClass, NoInitClass};

/// The shipped list node. The two pointers are private, exactly as `LINK.H`
/// spells them; every operation goes through a shipped method.
pub struct Link {
    raw: LinkClass,
}

impl Link {
    /// `LinkClass(void) : Next(0), Prev(0) {}` (`LINK.H:38`). A fresh node is
    /// not in any list.
    pub fn new() -> Self {
        let mut raw: LinkClass = unsafe { std::mem::zeroed() };
        unsafe { LinkClass::default_constructor(&mut raw) };
        Self { raw }
    }

    /// `LinkClass(LinkClass const & link)` (`LINK.CPP:55-66`): a fresh node
    /// inserted into the same list, right after `link`.
    ///
    /// Returned boxed: the copy constructor writes `this` into the
    /// neighbours' pointers, so the node's address must be final before the
    /// call. The same contract as the shipped C++ -- a linked node may not be
    /// moved.
    pub fn copy_of(link: &mut Link) -> Box<Self> {
        let mut boxed = Box::new(Self {
            raw: unsafe { std::mem::zeroed() },
        });
        unsafe { LinkClass::copy_constructor(boxed.as_mut_ptr(), link.as_mut_ptr().cast_const()) };
        boxed
    }

    pub fn as_ptr(&self) -> *const LinkClass {
        &self.raw
    }

    pub fn as_mut_ptr(&mut self) -> *mut LinkClass {
        &mut self.raw
    }

    /// `LinkClass::Zap`: force both link pointers to NULL.
    pub fn zap(&mut self) {
        unsafe { self.raw.Zap() };
    }

    /// `Get_Next`: the next node in the list, or NULL.
    pub fn get_next(&self) -> *mut LinkClass {
        unsafe { self.raw.Get_Next() }
    }

    /// `Get_Prev`: the previous node in the list, or NULL.
    pub fn get_prev(&self) -> *mut LinkClass {
        unsafe { self.raw.Get_Prev() }
    }

    /// `Head_Of_List`: walk `Prev` to the head and return it.
    pub fn head_of_list(&mut self) -> *mut LinkClass {
        unsafe { self.raw.Head_Of_List() }
    }

    /// `Tail_Of_List`: walk `Next` to the tail and return it.
    pub fn tail_of_list(&mut self) -> *mut LinkClass {
        unsafe { self.raw.Tail_Of_List() }
    }

    /// `Add`: insert this node **after** `list`, and return the list head.
    pub fn add(&mut self, list: &mut Link) -> *mut LinkClass {
        unsafe { self.raw.Add(&mut list.raw) }
    }

    /// `Add_Head`: make this node the head of `list`'s chain.
    pub fn add_head(&mut self, list: &mut Link) -> *mut LinkClass {
        unsafe { self.raw.Add_Head(&mut list.raw) }
    }

    /// `Add_Tail`: append this node to the end of `list`'s chain and return
    /// the head.
    pub fn add_tail(&mut self, list: &mut Link) -> *mut LinkClass {
        unsafe { self.raw.Add_Tail(&mut list.raw) }
    }

    /// `Remove`: unlink this node and return the new head of the list (NULL
    /// when it was the only node).
    pub fn remove(&mut self) -> *mut LinkClass {
        unsafe { self.raw.Remove() }
    }

    /// `operator=`: self-assignment is a no-op; otherwise remove from the
    /// current list and insert after `link`.
    pub fn assign(&mut self, link: &mut Link) -> *mut LinkClass {
        unsafe { LinkClass::copy_assign(&mut self.raw, link.as_mut_ptr().cast_const()) }
    }
}

impl Default for Link {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Link {
    /// `~LinkClass(void) { Remove(); }` (`LINK.CPP:85-88`): deletion unlinks
    /// the node, and that side effect is the shipped behaviour.
    fn drop(&mut self) {
        unsafe { LinkClass::destroy(&mut self.raw) };
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
//
// The boundary is spelled on the raw `LinkClass`, not on the `Link` wrapper:
// the list nodes carry pointers to each other, so a node's address is its
// identity, and the harness maps each side's addresses onto indices.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_link_create() -> *mut LinkClass {
    let mut raw: LinkClass = unsafe { std::mem::zeroed() };
    unsafe { LinkClass::default_constructor(&mut raw) };
    Box::into_raw(Box::new(raw))
}

/// # Safety
/// `link` must come from `cnc_link_create` or `cnc_link_copy` and not be used
/// after this call. The shipped destructor removes it from any list first.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_destroy(link: *mut LinkClass) {
    if !link.is_null() {
        LinkClass::destroy(link);
        drop(Box::from_raw(link));
    }
}

/// # Safety
/// `link` must be a live pointer from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_copy(link: *const LinkClass) -> *mut LinkClass {
    if link.is_null() {
        return std::ptr::null_mut();
    }
    // The copy constructor writes `this` into the neighbours, so the node
    // must already be at its final address: allocate first, initialize in
    // place. This is the same reason `Link::copy_of` returns a `Box`.
    let mut boxed: Box<LinkClass> = Box::new(std::mem::zeroed());
    LinkClass::copy_constructor(&mut *boxed, link);
    Box::into_raw(boxed)
}

/// # Safety
/// Both pointers must be live pointers from this crate; `list` is the node the
/// new node is inserted after.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_add(
    link: *mut LinkClass,
    list: *mut LinkClass,
) -> *mut LinkClass {
    if link.is_null() || list.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Add(list)
}

/// # Safety
/// Both pointers must be live pointers from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_add_head(
    link: *mut LinkClass,
    list: *mut LinkClass,
) -> *mut LinkClass {
    if link.is_null() || list.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Add_Head(list)
}

/// # Safety
/// Both pointers must be live pointers from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_add_tail(
    link: *mut LinkClass,
    list: *mut LinkClass,
) -> *mut LinkClass {
    if link.is_null() || list.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Add_Tail(list)
}

/// # Safety
/// `link` must be a live pointer from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_remove(link: *mut LinkClass) -> *mut LinkClass {
    if link.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Remove()
}

/// # Safety
/// `link` must be a live pointer from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_head(link: *mut LinkClass) -> *mut LinkClass {
    if link.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Head_Of_List()
}

/// # Safety
/// `link` must be a live pointer from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_tail(link: *mut LinkClass) -> *mut LinkClass {
    if link.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Tail_Of_List()
}

/// # Safety
/// `link` must be a live pointer from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_next(link: *mut LinkClass) -> *mut LinkClass {
    if link.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Get_Next()
}

/// # Safety
/// `link` must be a live pointer from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_prev(link: *mut LinkClass) -> *mut LinkClass {
    if link.is_null() {
        return std::ptr::null_mut();
    }
    (*link).Get_Prev()
}

/// # Safety
/// `link` must be a live pointer from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_zap(link: *mut LinkClass) {
    if !link.is_null() {
        (*link).Zap();
    }
}

/// # Safety
/// `dst` and `src` must be live pointers from this crate.
#[no_mangle]
pub unsafe extern "C" fn cnc_link_assign(
    dst: *mut LinkClass,
    src: *const LinkClass,
) -> *mut LinkClass {
    if dst.is_null() || src.is_null() {
        return std::ptr::null_mut();
    }
    LinkClass::copy_assign(dst, src)
}
