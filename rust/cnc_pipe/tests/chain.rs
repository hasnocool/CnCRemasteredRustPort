use cnc_pipe::Pipe;

#[test]
fn a_fresh_link_is_unlinked() {
    let mut link = Pipe::new();
    // Nothing linked downstream, so Put accepts everything and returns the
    // count -- which is what the original's end-of-chain behaviour is.
    let mut buffer = [0u8; 8];
    assert_eq!(link.put(&mut buffer), 8);
}

#[test]
fn put_to_links_two_ends() {
    let mut head = Pipe::new();
    let mut tail = Pipe::new();
    head.put_to(&mut tail);
    // Forwarding to a link that itself has nothing downstream accepts the bytes.
    let data = [1u8, 2, 3, 4];
    assert_eq!(head.put(&data), 4);
}

#[test]
fn linking_the_same_target_twice_is_a_no_op() {
    let mut head = Pipe::new();
    let mut tail = Pipe::new();
    head.put_to(&mut tail);
    head.put_to(&mut tail);
    let data = [9u8; 4];
    assert_eq!(head.put(&data), 4);
}

#[test]
fn flushing_an_empty_chain_is_harmless() {
    let mut link = Pipe::new();
    assert_eq!(link.flush(), 0);
}
