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
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct TrackerObject {
    pub Kind: i32,
    pub Index: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TrackerCollection {
    pub Kind: i32,
    pub CountValue: i32,
    pub Objects: [TrackerObject; 8],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TrackerMapClass {
    pub Kind: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TrackerVortexClass {
    pub Kind: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct TriggerClass {
    pub Class: *mut TriggerTypeClass,
    pub ID: i32,
    pub Alive: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriggerTypeClass {
    pub Kind: i32,
    pub ID: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct TriggerCollection {
    pub Kind: i32,
    pub CountValue: i32,
    pub Objects: [TriggerClass; 4],
    pub Active: [*mut TriggerClass; 4],
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
                    &raw mut (*crate::houses()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::houses()),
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
                    &raw mut (*crate::teams()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::teams()),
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
                    &raw mut (*crate::team_types()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::team_types()),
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
                    &raw mut (*crate::units()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::units()),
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
                    &raw mut (*crate::vessels()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::vessels()),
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
                    &raw mut (*crate::aircraft()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::aircraft()),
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
                    &raw mut (*crate::buildings()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::buildings()),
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
                    &raw mut (*crate::bullets()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::bullets()),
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
                    &raw mut (*crate::infantry()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::infantry()),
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
                    &raw mut (*crate::anims()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TrackerObject::Detach(
                        &raw mut (*(unsafe {
                            TrackerCollection::Ptr(
                                &raw mut (*crate::anims()),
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
                &raw mut (*crate::map()),
                target,
                all,
            )
        });
        (unsafe {
            TrackerMapClass::Detach(
                &raw mut (*crate::logic()),
                target,
                all,
            )
        });
        (unsafe {
            TrackerVortexClass::Detach(
                &raw mut (*crate::chronal_vortex()),
                target,
            )
        });
        if !((unsafe { As_TriggerType_18(target) }).is_null()) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TriggerCollection::Count(
                            &raw mut (*crate::triggers()),
                        )
                    }))
                {
                    'for_body: {
                        let mut tp: *mut TriggerClass = (unsafe {
                            TriggerCollection::Ptr(
                                &raw mut (*crate::triggers()),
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
                                let mut __p = tp;
                                if !__p.is_null() {

                                    crate::destroy_trigger(__p);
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
                    &raw mut (*crate::triggers()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TriggerClass::Detach(
                        &raw mut (*(unsafe {
                            TriggerCollection::Ptr(
                                &raw mut (*crate::triggers()),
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
                    &raw mut (*crate::trigger_types()),
                )
            }))
        {
            'for_body: {
                (unsafe {
                    TriggerTypeClass::Detach(
                        &raw mut (*(unsafe {
                            TriggerTypeCollection::Ptr(
                                &raw mut (*crate::trigger_types()),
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
pub unsafe fn __cpp2rust_init_globals() {}

// The two closure functions the module calls but does not define. The model in
// `lib.rs` owns `Target_Legal`'s predicate and `As_TriggerType`'s RTTI test.
pub unsafe fn Target_Legal_17(target: i32) -> bool {
    crate::target_legal(target)
}

pub unsafe fn As_TriggerType_18(target: i32) -> *mut TriggerTypeClass {
    crate::as_trigger_type(target)
}

