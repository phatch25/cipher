/// Caesar cipher - shifts each letter by a fixed amount
/// Named after Julius Caesar who used it for military correspondence

/// Encrypt plaintext using Caesar cipher
pub fn encrypt(text: &str, shift: u8) -> String {
    let shift = shift % 26;
    text.chars()
        .map(|c| shift_char(c, shift as i8))
        .collect()
}

/// Decrypt ciphertext using Caesar cipher
pub fn decrypt(text: &str, shift: u8) -> String {
    let shift = shift % 26;
    text.chars()
        .map(|c| shift_char(c, -(shift as i8)))
        .collect()
}

/// Shift a single character by the given amount
fn shift_char(c: char, shift: i8) -> char {
    if c.is_ascii_alphabetic() {
        let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
        let offset = (c as u8 - base) as i8;
        let new_offset = ((offset + shift).rem_euclid(26)) as u8;
        (base + new_offset) as char
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        assert_eq!(encrypt("HELLO", 3), "KHOOR");
        assert_eq!(encrypt("hello", 3), "khoor");
        assert_eq!(encrypt("Hello World", 3), "Khoor Zruog");
        assert_eq!(encrypt("XYZ", 3), "ABC");
    }

    #[test]
    fn test_decrypt() {
        assert_eq!(decrypt("KHOOR", 3), "HELLO");
        assert_eq!(decrypt("khoor", 3), "hello");
        assert_eq!(decrypt("ABC", 3), "XYZ");
    }

    #[test]
    fn test_rot13() {
        assert_eq!(encrypt("HELLO", 13), "URYYB");
        assert_eq!(decrypt("URYYB", 13), "HELLO");
        // ROT13 is self-inverse
        assert_eq!(encrypt(&encrypt("HELLO", 13), 13), "HELLO");
    }

    #[test]
    fn test_preserves_non_alpha() {
        assert_eq!(encrypt("Hello, World! 123", 3), "Khoor, Zruog! 123");
    }
}
