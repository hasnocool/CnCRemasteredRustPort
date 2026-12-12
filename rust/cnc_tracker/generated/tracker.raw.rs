extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type TrackerRTTIType = u32;
pub const TrackerRTTIType_TRACKER_RTTI_NONE: TrackerRTTIType = 0;
pub const TrackerRTTIType_TRACKER_RTTI_TRIGGER: TrackerRTTIType = 26;
pub const TrackerRTTIType_TRACKER_RTTI_TRIGGERTYPE: TrackerRTTIType = 27;
pub unsafe fn Build_Target_0(mut kind: i32, mut value: i32) -> i32 {
    let mut target: i32 = 0;
    target |= (((value as u32) & ((((1_u32) << (24)) as u32).wrapping_sub(1_u32))) as i32);
    target |= (((kind as u8) as i32) << (24));
    return (target);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct TrackerRecord {
    pub Calls: i32,
    pub Kind: [i32; 64],
    pub Index: [i32; 64],
    pub Target: [i32; 64],
    pub All: [i32; 64],
    pub Deletes: i32,
    pub DeleteID: [i32; 8],
}
impl Default for TrackerRecord {
    fn default() -> Self {
        unsafe {
            TrackerRecord {
                Calls: 0_i32,
                Kind: [0_i32; 64],
                Index: [0_i32; 64],
                Target: [0_i32; 64],
                All: [0_i32; 64],
                Deletes: 0_i32,
                DeleteID: [0_i32; 8],
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TrackerObject {
    pub Kind: i32,
    pub Index: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TrackerCollection {
    pub Kind: i32,
    pub CountValue: i32,
    pub Objects: [TrackerObject; 8],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TrackerMapClass {
    pub Kind: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TrackerVortexClass {
    pub Kind: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TriggerClass {
    pub Class: *mut TriggerTypeClass,
    pub ID: i32,
    pub Alive: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TriggerTypeClass {
    pub Kind: i32,
    pub ID: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(move_assign, copy_assign)]
pub struct TriggerCollection {
    pub Kind: i32,
    pub CountValue: i32,
    #[destroy]
    pub Objects: [TriggerClass; 4],
    pub Active: [*mut TriggerClass; 4],
}
impl DefaultConstructibleUnsafe for TriggerCollection {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Kind).write(0_i32);
        (&raw mut (*this).CountValue).write(0_i32);
        (&raw mut (*this).Objects).write(std::array::from_fn::<_, 4, _>(|_| {
            let mut __v: TriggerClass = <TriggerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).Active).write([std::ptr::null_mut(); 4]);
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct TriggerTypeCollection {
    pub Kind: i32,
    pub CountValue: i32,
    pub Objects: [TriggerTypeClass; 4],
}
pub unsafe fn Detach_This_From_All_16(mut target: i32, mut all: bool) {
    let mut index: i32 = 0_i32;
    if (unsafe { Target_Legal_17(target) }) {
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_1)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_1)),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_2)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_2)),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_3)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TeamTypes_3,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_4)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_4)),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_5)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Vessels_5,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_6)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Aircraft_6,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_7)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_7,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_8)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Bullets_8,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_9)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_9,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TrackerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_10)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_10)),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        (unsafe {
            TrackerMapClass::Detach(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_11)),
                target,
                all,
            )
        });
        (unsafe {
            TrackerMapClass::Detach(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_12)),
                target,
                all,
            )
        });
        (unsafe {
            TrackerVortexClass::Detach(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_13)),
                target,
            )
        });
        if !((unsafe { As_TriggerType_18(target) }).is_null()) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TriggerCollection::Count(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_14)),
                        )
                    }))
                {
                    'for_body: {
                        let mut tp: *mut TriggerClass = (unsafe {
                            TriggerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Triggers_14,
                                )),
                                index,
                            )
                        });
                        if ((unsafe {
                            TriggerTypeClass::As_Target(&raw const (*((*tp).Class).cast_const()))
                        }) == (target))
                        {
                            (unsafe {
                                Detach_This_From_All_16(
                                    (unsafe {
                                        TriggerClass::As_Target(&raw const (*(tp).cast_const()))
                                    }),
                                    true,
                                )
                            });
                            {
                                let __p = tp;
                                if !__p.is_null() {
                                    DestructibleUnsafe::destroy(__p);
                                    ::std::mem::drop(Box::from_raw(__p))
                                }
                            };
                            index.postfix_dec();
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TriggerCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_14)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TriggerClass::Detach(
                        &raw mut (*(unsafe {
                            TriggerCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Triggers_14,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
        index = 0;
        'loop_: while ((index)
            < (unsafe {
                TriggerTypeCollection::Count(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_15)),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TriggerTypeClass::Detach(
                        &raw mut (*(unsafe {
                            TriggerTypeCollection::Ptr(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut TriggerTypes_15,
                                )),
                                index,
                            )
                        })),
                        target,
                        all,
                    )
                });
            }
            index.postfix_inc();
        }
    }
}
impl DefaultConstructibleUnsafe for TriggerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TriggerClass::default_constructor is never defined")
    }
}
impl DestructibleUnsafe for TriggerClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("TriggerClass::destroy is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
