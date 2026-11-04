use sha2::{Digest, Sha256};

pub fn digest(bytes: &[u8]) -> String {
    let mut hash = Sha256::new();
    update(&mut hash, bytes);
    format!("{:x}", hash.finalize())
}

pub(super) fn update(hash: &mut Sha256, bytes: &[u8]) {
    // In wide-character headers, adjacent 0x0D and 0x0A can be part of a code unit.
    if !bytes.contains(&b'\r') || bytes.contains(&0) || bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        hash.update(bytes);
        return;
    }

    for line in bytes.split_inclusive(|byte| *byte == b'\n') {
        if let Some(text) = line.strip_suffix(b"\r\n") {
            hash.update(text);
            hash.update(b"\n");
        } else {
            hash.update(line);
        }
    }
}
