use binprot::{BinProtRead, BinProtWrite, BufferWithLen, Error};

/// A 9-byte length without the items it promises.
fn claimed_length(len: u64) -> Vec<u8> {
    let mut bytes = vec![0xfc];
    bytes.extend_from_slice(&len.to_le_bytes());
    bytes
}

fn assert_unexpected_eof<T: BinProtRead + std::fmt::Debug>() {
    // `u64::MAX` goes first: an unbounded reservation panics on it, while the
    // smaller lengths would abort the test process.
    for len in [u64::MAX, 1 << 60, 1 << 44, 1 << 20] {
        match T::binprot_read(&mut claimed_length(len).as_slice()) {
            Err(Error::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => {}
            other => panic!("length {}: {:?}", len, other),
        }
    }
}

fn assert_roundtrip<T: BinProtRead + BinProtWrite + PartialEq + std::fmt::Debug>(value: T) {
    let mut bytes = Vec::new();
    value.binprot_write(&mut bytes).unwrap();
    let mut rest = bytes.as_slice();
    assert_eq!(T::binprot_read(&mut rest).unwrap(), value);
    assert!(rest.is_empty());
}

#[test]
fn huge_lengths_are_errors() {
    assert_unexpected_eof::<Vec<u8>>();
    assert_unexpected_eof::<Vec<Vec<u64>>>();
    assert_unexpected_eof::<Vec<f32>>();
    assert_unexpected_eof::<BufferWithLen>();
}

#[test]
fn collections_larger_than_the_initial_reservation_roundtrip() {
    let len = 2 * 1024 * 1024 + 3;
    assert_roundtrip(vec![7u8; len]);
    assert_roundtrip(vec![1.5f32; len]);
    assert_roundtrip(BufferWithLen(vec![7u8; len]));
    assert_roundtrip(vec![vec![1u64, 2, 3], vec![], vec![4]]);
}
