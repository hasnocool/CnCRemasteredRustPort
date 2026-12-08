use cnc_blowpipe::{BlowPipe, CryptControl, SinkPipe};

/// The key and payload used throughout, matching the C++ reference run.
const KEY: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

fn payload() -> Vec<u8> {
    (0..16u32).map(|i| (i * 7 + 3) as u8).collect()
}

/// Without a key the engine is null and the data passes through unchanged.
/// Reference: the C++ implementation emits the payload verbatim.
#[test]
fn without_a_key_data_passes_through_unchanged() {
    let mut pipe = BlowPipe::new(CryptControl::Encrypt);
    let mut sink = SinkPipe::new();
    pipe.attach_sink(&mut sink);
    assert_eq!(pipe.put(&payload()), 16);
    assert_eq!(pipe.flush(), 0);
    assert_eq!(sink.collected(), payload());
}

/// With a key, whole 8-byte blocks are transformed as they pass and emitted
/// immediately; a trailing partial block is held and `Flush` emits it verbatim.
/// Reference values from the original C++ implementation.
#[test]
fn a_keyed_pipe_transforms_whole_blocks_and_stages_the_tail() {
    let mut pipe = BlowPipe::new(CryptControl::Encrypt);
    pipe.key(&KEY);
    let mut sink = SinkPipe::new();
    pipe.attach_sink(&mut sink);
    // 16 bytes are two whole blocks, so nothing is staged.
    assert_eq!(pipe.put(&payload()), 16);
    assert_eq!(pipe.flush(), 0);
    assert_eq!(
        sink.collected(),
        [
            0xd5, 0x08, 0x11, 0xe3, 0x38, 0x2f, 0xd0, 0x93, 0x0b, 0xf7, 0x8b, 0x9a, 0x81, 0xae,
            0xcd, 0xc0
        ]
    );
}

/// Ten bytes: one whole block transformed and emitted, two bytes staged, and
/// `Flush` emits the staged bytes *un*transformed -- the original's behaviour.
#[test]
fn a_partial_tail_is_emitted_verbatim_on_flush() {
    let mut pipe = BlowPipe::new(CryptControl::Encrypt);
    pipe.key(&KEY);
    let mut sink = SinkPipe::new();
    pipe.attach_sink(&mut sink);
    let data: Vec<u8> = (0..10u32).map(|i| (i * 7 + 3) as u8).collect();
    assert_eq!(pipe.put(&data), 8, "one whole block is emitted");
    assert_eq!(pipe.flush(), 2, "the staged tail");
    assert_eq!(
        sink.collected(),
        [0xd5, 0x08, 0x11, 0xe3, 0x38, 0x2f, 0xd0, 0x93, 0x3b, 0x42]
    );
}

/// Fewer than a block: nothing is emitted, `Flush` passes it through.
#[test]
fn a_short_write_is_flushed_verbatim() {
    let mut pipe = BlowPipe::new(CryptControl::Encrypt);
    pipe.key(&KEY);
    let mut sink = SinkPipe::new();
    pipe.attach_sink(&mut sink);
    let data: Vec<u8> = (0..5u32).map(|i| (i * 7 + 3) as u8).collect();
    assert_eq!(pipe.put(&data), 0, "no whole block yet");
    assert_eq!(pipe.flush(), 5, "the staged bytes are passed through");
    assert_eq!(sink.collected(), data);
}

/// Decrypt inverts encrypt: the ciphertext decrypts back to the payload.
/// Reference values from the original C++ implementation.
#[test]
fn decrypt_inverts_encrypt() {
    let cipher: [u8; 16] = [
        0xd5, 0x08, 0x11, 0xe3, 0x38, 0x2f, 0xd0, 0x93, 0x0b, 0xf7, 0x8b, 0x9a, 0x81, 0xae, 0xcd,
        0xc0,
    ];
    let mut dec = BlowPipe::new(CryptControl::Decrypt);
    dec.key(&KEY);
    let mut sink = SinkPipe::new();
    dec.attach_sink(&mut sink);
    assert_eq!(dec.put(&cipher), 16);
    assert_eq!(dec.flush(), 0);
    assert_eq!(sink.collected(), payload());
}

/// Two linked keyed pipes compose: the head crypts what the tail emits. The
/// chain is what makes the whole pipe family work, so this is the case that
/// matters -- a static base call leaves the head passing raw bytes.
#[test]
fn a_chain_of_two_keyed_pipes_composes() {
    let mut head = BlowPipe::new(CryptControl::Encrypt);
    head.key(&KEY);
    let mut tail = BlowPipe::new(CryptControl::Encrypt);
    tail.key(&KEY);
    let mut sink = SinkPipe::new();
    tail.attach_sink(&mut sink);
    head.attach(&mut tail);

    assert_eq!(head.put(&payload()), 16);
    assert_eq!(head.flush(), 0);
    assert_eq!(
        sink.collected(),
        [
            0x55, 0x9d, 0xff, 0xe7, 0xf3, 0x17, 0xb4, 0xfa, 0x9e, 0xc7, 0x14, 0x04, 0xd6, 0xad,
            0x29, 0x61
        ]
    );
}

/// Detaching leaves the segment writing to nothing, which `Pipe::Put` reports
/// as the full length (the base's `ChainTo == null` behaviour).
#[test]
fn detaching_still_accepts_everything() {
    let mut pipe = BlowPipe::new(CryptControl::Encrypt);
    pipe.key(&KEY);
    let mut tail = BlowPipe::new(CryptControl::Encrypt);
    pipe.put_to(&mut tail);
    pipe.put_off();
    assert_eq!(pipe.put(&payload()), 16);
}

/// Encrypt and decrypt are distinct directions, even with the same key.
#[test]
fn encrypt_and_decrypt_are_distinct_directions() {
    let mut enc = BlowPipe::new(CryptControl::Encrypt);
    enc.key(&KEY);
    let mut enc_sink = SinkPipe::new();
    enc.attach_sink(&mut enc_sink);
    enc.put(&payload());

    let mut dec = BlowPipe::new(CryptControl::Decrypt);
    dec.key(&KEY);
    let mut dec_sink = SinkPipe::new();
    dec.attach_sink(&mut dec_sink);
    dec.put(&payload());

    assert_ne!(enc_sink.collected(), dec_sink.collected());
}
