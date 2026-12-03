#[path = "../src/sha256.rs"]
mod sha256;

use sha256::{digest, to_hex, Sha256};

fn hash_hex(data: &[u8]) -> String {
    to_hex(&digest(data))
}

#[test]
fn empty_message_vector() {
    assert_eq!(
        hash_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn abc_vector() {
    assert_eq!(
        hash_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn two_block_vector() {
    let input = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    assert_eq!(
        hash_hex(input),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn chunked_updates_match_one_shot() {
    let data = vec![0x61u8; 4096];
    let mut hasher = Sha256::new();
    for part in data.chunks(37) {
        hasher.update(part);
    }
    assert_eq!(hasher.finalize(), digest(&data));
}

#[test]
fn hex_is_lowercase() {
    assert_eq!(to_hex(&[0xab, 0xcd]), "abcd");
}
