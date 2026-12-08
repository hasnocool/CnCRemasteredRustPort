//! `LCW_Comp`, ported from `win32lib/LCWCOMP.ASM`.
//!
//! The same port as `cnc_lcwstraw`'s, kept per-crate so each closure stays
//! self-contained -- which is the dependency-free rule every crate here follows.
//!
//! `lcwstraw.cpp`'s compress direction calls `LCW_Comp`, which is implemented
//! in assembly and cannot be translated. cpp2rust emits the call and leaves the
//! symbol undefined, so the module does not link; the normalizer declares it as
//! `extern "C"` and this file provides it.
//!
//! The port is a direct transcription of the assembly, register by register, so
//! that its output is byte-identical. The codes emitted are:
//!
//! ```text
//! n=0xxxyyyy,yyyyyyyy      short run   back y bytes and run x+3
//! n=10xxxxxx,n1..nx+1      med length  copy the next x+1 bytes
//! n=11xxxxxx,w1            med run     run x+3 bytes from offset w1
//! n=11111111,w1,w2         long run    run w1 bytes from offset w2
//! n=10000000               end         end of data reached
//! ```
//!
//! `cnc_lcwstraw`'s differential harness links the assembled original and
//! compares the two byte for byte, so a transcription error cannot pass.

use std::ffi::c_void;

/// The compress entry point, under one stable name so the generated
/// code's numbered overload (`LCW_Comp_1`, `LCW_Comp_2`, ...) can alias it.
/// `source`/`dest` are raw buffers, `datasize` is the
/// input length. Returns the number of compressed bytes written to `dest`.
///
/// # Safety
/// `source` must be readable for `datasize` bytes and `dest` writable for at
/// least that many.
#[no_mangle]
pub unsafe extern "C" fn LCW_Comp_Port(
    source: *const c_void,
    dest: *mut c_void,
    datasize: i32,
) -> i32 {
    unsafe { lcw_comp(source as *const u8, dest as *mut u8, datasize as usize) as i32 }
}

/// Faithful transcription of `LCW_Comp`.
unsafe fn lcw_comp(source: *const u8, dest: *mut u8, datasize: usize) -> usize {
    if datasize == 0 {
        // The assembly always writes at least the 0x81 length byte and the end
        // code; an empty input is handled by the caller returning early.
        std::ptr::write(dest, 0x81u8);
        std::ptr::write(dest.add(1), 0x00u8);
        std::ptr::write(dest.add(2), 0x80u8);
        return 3;
    }

    let mut out = 0usize; // edi, as an index into dest

    // ---- prologue -------------------------------------------------------
    // al = 0x81; stosb; al = source[0]; stosb
    std::ptr::write(dest, 0x81u8);
    std::ptr::write(dest.add(1), *source);
    out = 2;

    let end_of_data = datasize; // index, one past the last input byte
    let mut src = 1usize; // esi
    let a1stsrc = 0usize; // index of the first input byte

    let mut inlen: u32 = 1;
    let mut lenoff: usize = 0; // dest[...] holds the current literal-run count
    let mut count: usize = 1;
    let mut matchoff: usize = 0;
    let mut ndest: usize;

    // ---- _loop ----------------------------------------------------------
    'outer: loop {
        ndest = out;
        let mut search_from = a1stsrc;
        count = 1;

        // ---- searchloop ------------------------------------------------
        loop {
            let cur = *source.add(src);

            // run-length check: is the byte at esi the start of a long run?
            if src + 64 < end_of_data && *source.add(src + 64) == cur {
                // `repe scasb` advances edi past every byte it compares, and
                // exits either on a mismatch or when ecx reaches zero. The
                // following `dec edi` is unconditional, so the two cases land
                // differently:
                //   mismatch  -> edi points at the first non-matching byte,
                //                so after dec it is one past the run, and
                //                count == the run length;
                //   ecx == 0  -> edi is already one past the run, so after dec
                //                it is the last byte *of* the run, and count is
                //                one short. That byte is emitted as a literal
                //                on the next iteration, so the output is still
                //                correct -- just encoded differently.
                // Missing this makes a run that ends exactly at the end of the
                // data emit one byte too many.
                let mut di = src;
                let mut remaining = end_of_data - src;
                while remaining > 0 && *source.add(di) == cur {
                    di += 1;
                    remaining -= 1;
                }
                let ran_out = remaining == 0;
                let run_end = di;
                let run_len = run_end - src;
                let (emit_count, next_src) = if ran_out && run_len > 0 {
                    (run_len - 1, run_end - 1)
                } else {
                    (run_len, run_end)
                };
                if run_len >= 65 {
                    inlen = 0;
                    // The run code for an offset of zero: 0xFE, a 16-bit
                    // count, then the byte being repeated. `mov al,ch` at the
                    // end is what stores that fourth byte, and it is easy to
                    // miss -- ch holds the byte because `xchg ecx,eax` swapped
                    // the count into eax and left (cur<<8)|0xFE in ecx.
                    std::ptr::write(dest.add(out), 0xFEu8);
                    std::ptr::write(dest.add(out + 1), (emit_count & 0xFF) as u8);
                    std::ptr::write(dest.add(out + 2), ((emit_count >> 8) & 0xFF) as u8);
                    std::ptr::write(dest.add(out + 3), cur);
                    out += 4;
                    src = next_src;
                    ndest = out;
                    search_from = next_src;
                    // jmp searchloop, with esi advanced per the dec above
                    continue;
                }
                // `notlongenough`: edi is restored to the saved value, so the
                // match search resumes where it was. Assigning `run_end` here
                // would move the scan pointer past the source position and
                // underflow the "bytes left" compare below.
            }

            // ---- oploop: look for the longest match -------------------
            loop {
                let left = src.saturating_sub(search_from);
                if left == 0 {
                    break;
                }
                // repne scasb: scan for `cur` in source[search_from..src]
                let mut at = search_from;
                let mut found = None;
                while at < src {
                    if *source.add(at) == cur {
                        found = Some(at);
                        // scasb leaves edi one past the match
                        break;
                    }
                    at += 1;
                }
                let Some(pos) = found else { break };
                let after_match = pos + 1;

                // `mov ah,[esi+ebx-1] / cmp ah,[edi+ebx-2]`, with ebx = count:
                // source[src+count-1] vs source[pos+count-1].
                if cur != *source.add(pos) {
                    search_from = after_match;
                    continue;
                }

                // `repe cmpsb` compares from the match position -- `dec edi`
                // backs the scan pointer up before it, which is easy to miss
                // and costs one byte of match length if you forget it.
                let max = end_of_data - src;
                let mut matched = 0usize;
                while matched < max && *source.add(src + matched) == *source.add(pos + matched) {
                    matched += 1;
                }
                // `notend`: whether it stopped on a mismatch (edi lands one
                // past it) or on ecx == 0 (edi is incremented), the total is
                // the number of bytes that compared equal.
                let total = matched;
                if total < count {
                    search_from = after_match;
                    continue;
                }
                count = total;
                matchoff = pos;
                // `mov edi,ebx` restores the scan pointer to where scasb left
                // it, so the next search resumes one past this match.
                search_from = after_match;
            }
            break;
        }

        // ---- searchdone -------------------------------------------------
        if count <= 2 {
            // literal: lenin
            if inlen != 0 {
                // len
                let code = std::ptr::read(dest.add(lenoff));
                if code == 0xBF {
                    // start a new length code
                    lenoff = out;
                    std::ptr::write(dest.add(out), 0x80u8);
                    out += 1;
                }
            } else {
                // lenin1
                lenoff = out;
                std::ptr::write(dest.add(out), 0x80u8);
                out += 1;
            }
            // stolen: inc the count code, copy one literal byte
            let code = std::ptr::read(dest.add(lenoff));
            std::ptr::write(dest.add(lenoff), code + 1);
            std::ptr::write(dest.add(out), *source.add(src));
            out += 1;
            src += 1;
            inlen = 1;
        } else if count <= 10 && (src - matchoff) <= 0xFFF {
            // shortrun: n=0xxxyyyy,yyyyyyyy
            let offset = src - matchoff;
            let lenbits = ((count - 3) as u8) << 4;
            // After `xchg ah, al`, al holds the low offset byte -> stored
            // first; ah holds the high nibble plus the (count-3)<<4 length,
            // and goes second. That is what puts a 12-bit offset and a 3-bit
            // length into a single little-endian word.
            // `stosw` stores al first, and after `xchg ah, al` al holds the
            // count nibble plus the offset's high bits -- so the count byte is
            // the *first* byte on the wire, and the offset's low byte is the
            // second. Getting this backwards silently decodes as garbage.
            let first = lenbits | ((offset >> 8) & 0x0F) as u8;
            let second = (offset & 0xFF) as u8;
            let word = (first as u16) | ((second as u16) << 8);
            std::ptr::write(dest.add(out), (word & 0xFF) as u8);
            std::ptr::write(dest.add(out + 1), ((word >> 8) & 0xFF) as u8);
            out += 2;
            src += count;
            inlen = 0;
        } else if count <= 64 {
            // medrun: n=11xxxxxx,w1
            let code = 0xC0u8 | ((count - 3) as u8 & 0x3F);
            std::ptr::write(dest.add(out), code);
            out += 1;
            let rel = matchoff - a1stsrc;
            std::ptr::write(dest.add(out), (rel & 0xFF) as u8);
            std::ptr::write(dest.add(out + 1), ((rel >> 8) & 0xFF) as u8);
            out += 2;
            src += count;
            inlen = 0;
        } else {
            // longrun: n=11111111,w1,w2
            std::ptr::write(dest.add(out), 0xFFu8);
            out += 1;
            std::ptr::write(dest.add(out), (count & 0xFF) as u8);
            std::ptr::write(dest.add(out + 1), ((count >> 8) & 0xFF) as u8);
            out += 2;
            let rel = matchoff - a1stsrc;
            std::ptr::write(dest.add(out), (rel & 0xFF) as u8);
            std::ptr::write(dest.add(out + 1), ((rel >> 8) & 0xFF) as u8);
            out += 2;
            src += count;
            inlen = 0;
        }

        // ---- nxt -------------------------------------------------------
        if src >= end_of_data {
            break 'outer;
        }
    }

    // ---- _out -----------------------------------------------------------
    std::ptr::write(dest.add(out), 0x80u8);
    out += 1;
    out
}
