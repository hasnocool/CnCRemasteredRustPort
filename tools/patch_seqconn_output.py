#!/usr/bin/env python3
"""Semantic fixes the SequencedConnClass translation needs. Usage: IN.rs OUT.rs

Following `tools/patch_noseqcon_td_output.py`:

1. **The base class is dropped from the derived struct.** cpp2rust emits
   `SequencedConnClass` with only `Queue` and its four counters, while the
   bodies read `(*this).MaxPacketLen`, `PacketBuf`, `MagicNum`,
   `RetryDelta`, `MaxRetries` and `Timeout`. The base fields are flattened
   in before `Queue` (base-first, as shipped) and the derived constructor
   gains the base-constructor call.
2. **The destructors are dropped** (inline header bodies). Synthesised
   `CommQueueClass::destructor` and `SequencedConnClass::destructor` free
   the entry buffers, the queue arrays, `Queue` itself and `PacketBuf`.
3. **The harness clock/send are rerouted**: `ConnectionClass::Time()` ->
   `crate::seqconn_time()`, `SeqconnStubTime_0()` -> `crate::seqconn_time()`,
   and the two `ConnectionClass::Send(this, ...)` calls ->
   `crate::seqconn_send(...)`.
4. `Service_Send_Queue` / `Service_Receive_Queue` are made `pub`, and the
   `CommQueueClass` fields are made `pub` for the wrapper.

Every replacement is asserted.
"""
import re
import sys
from pathlib import Path

BASE_FIELDS = (
    "    pub MaxPacketLen: i32,\n"
    "    pub PacketBuf: *mut c_char,\n"
    "    pub MagicNum: u16,\n"
    "    pub RetryDelta: u32,\n"
    "    pub MaxRetries: u32,\n"
    "    pub Timeout: u32,\n"
)

QUEUE_DTOR = """\
impl CommQueueClass {
    /// `~CommQueueClass` (`COMQUEUE.CPP:121-139`): free every entry buffer,
    /// then the entry arrays.
    pub unsafe fn destructor(this: *mut Self) {
        let max_send = (*this).MaxSend;
        let max_receive = (*this).MaxReceive;
        let packet_size = (*this).MaxPacketSize as usize;
        for i in 0..max_send {
            let __p = (*(*this).SendQueue.offset(i as isize)).Buffer;
            if !__p.is_null() && packet_size != 0 {
                std::alloc::dealloc(
                    __p as *mut u8,
                    std::alloc::Layout::from_size_align_unchecked(packet_size, 1),
                );
            }
        }
        for i in 0..max_receive {
            let __p = (*(*this).ReceiveQueue.offset(i as isize)).Buffer;
            if !__p.is_null() && packet_size != 0 {
                std::alloc::dealloc(
                    __p as *mut u8,
                    std::alloc::Layout::from_size_align_unchecked(packet_size, 1),
                );
            }
        }
        if !(*this).SendQueue.is_null() && max_send > 0 {
            std::alloc::dealloc(
                (*this).SendQueue as *mut u8,
                std::alloc::Layout::array::<SendQueueType>(max_send as usize).unwrap(),
            );
        }
        if !(*this).ReceiveQueue.is_null() && max_receive > 0 {
            std::alloc::dealloc(
                (*this).ReceiveQueue as *mut u8,
                std::alloc::Layout::array::<ReceiveQueueType>(max_receive as usize).unwrap(),
            );
        }
        (*this).SendQueue = std::ptr::null_mut();
        (*this).ReceiveQueue = std::ptr::null_mut();
    }
}"""

DERIVED_DTOR = """\
impl SequencedConnClass {
    /// `~SequencedConnClass` (`SEQCONN.CPP:105-108`): `delete Queue`, then
    /// the base destructor's `delete [] PacketBuf`.
    pub unsafe fn destructor(this: *mut Self) {
        if !(*this).Queue.is_null() {
            CommQueueClass::destructor((*this).Queue);
            ::std::mem::drop(Box::from_raw((*this).Queue));
            (*this).Queue = std::ptr::null_mut();
        }
        if !(*this).PacketBuf.is_null() && (*this).MaxPacketLen > 0 {
            std::alloc::dealloc(
                (*this).PacketBuf as *mut u8,
                std::alloc::Layout::from_size_align_unchecked(
                    (*this).MaxPacketLen as usize, 1),
            );
            (*this).PacketBuf = std::ptr::null_mut();
        }
    }
}"""


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. Flatten the base fields into the derived struct.
    anchor = "    pub Queue: *mut CommQueueClass,\n"
    if text.count(anchor) != 1:
        raise SystemExit("patch_seqconn: derived Queue field not found once")
    text = text.replace(anchor, BASE_FIELDS + anchor, 1)
    for name in ("NumRecNoAck", "NumRecAck", "NumSendNoAck", "NumSendAck"):
        pat = re.compile(r"\n    (" + name + r": )")
        text, n = pat.subn(r"\n    pub \1", text, count=1)
        if n != 1:
            raise SystemExit(f"patch_seqconn: counter {name} not made pub")

    # Base-constructor call at the head of the derived constructor body.
    ctor_marker = "        (&raw mut (*this).Queue).write(std::ptr::null_mut());\n"
    if text.count(ctor_marker) != 1:
        raise SystemExit("patch_seqconn: derived ctor shape changed")
    text = text.replace(
        ctor_marker,
        "        ConnectionClass::construct(this.cast::<ConnectionClass>(), "
        "maxlen, magicnum, retry_delta, max_retries, timeout);\n" + ctor_marker,
        1)

    # 2. Synthesised destructors before the derived struct.
    struct_anchor = "#[repr(C)]\n#[derive(Clone)]\npub struct SequencedConnClass {"
    if text.count(struct_anchor) != 1:
        raise SystemExit("patch_seqconn: derived struct header changed")
    text = text.replace(
        struct_anchor,
        QUEUE_DTOR + "\n\n" + DERIVED_DTOR + "\n\n" + struct_anchor, 1)

    # 3. Clock and send routing.
    n = text.count("ConnectionClass::Time()")
    if n != 2:
        raise SystemExit(f"patch_seqconn: Time() calls found {n}, want 2")
    text = text.replace("ConnectionClass::Time()", "crate::seqconn_time()")
    if text.count("SeqconnStubTime_0()") != 1:
        raise SystemExit("patch_seqconn: SeqconnStubTime_0() not found once")
    text = text.replace("SeqconnStubTime_0()", "crate::seqconn_time()")
    text, n = re.subn(r"ConnectionClass::Send\(\s*this,\s*",
                      "crate::seqconn_send(", text)
    if n != 2:
        raise SystemExit(f"patch_seqconn: Send calls found {n}, want 2")

    # 4. Visibility for the wrapper.
    for fname in ("Service_Send_Queue", "Service_Receive_Queue"):
        old = f"\nunsafe fn {fname}("
        if text.count(old) != 1:
            raise SystemExit(f"patch_seqconn: {fname} not found once")
        text = text.replace(old, f"\npub unsafe fn {fname}(", 1)
    qpat = re.compile(r"(pub struct CommQueueClass \{)(.*?)(\n\})", re.S)
    m = qpat.search(text)
    if not m:
        raise SystemExit("patch_seqconn: CommQueueClass struct not found")
    body = re.sub(r"(?m)^(\s*)(MaxSend|MaxReceive|MaxPacketSize|DelaySum|NumDelay|MeanDelay|MaxDelay|SendQueue|SendCount|SendNext|SendEmpty|SendTotal|ReceiveQueue|ReceiveCount|ReceiveNext|ReceiveEmpty|ReceiveTotal|DebugOffset|DebugSize|DebugNames|DebugMaxNames):",
                  r"\1pub \2:", m.group(2))
    text = text[: m.start()] + m.group(1) + body + m.group(3) + text[m.end():]

    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
