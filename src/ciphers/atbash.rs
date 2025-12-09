/// Atbash cipher - a simple substitution cipher from Hebrew
/// Each letter is replaced by its mirror in the alphabet
/// A↔Z, B↔Y, C↔X, etc.

/// Encrypt plaintext using Atbash cipher
pub fn encrypt(text: &str) -> String {
    text.chars().map(mirror_char).collect()
}

/// Decrypt ciphertext using Atbash cipher (same as encrypt - it's self-inverse)
pub fn decrypt(text: &str) -> String {
    encrypt(text)
}

/// Mirror a character across the alphabet
fn mirror_char(c: char) -> char {
    if c.is_ascii_alphabetic() {
        let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
        let offset = c as u8 - base;
        let mirrored = 25 - offset;
        (base + mirrored) as char
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        assert_eq!(encrypt("HELLO"), "SVOOL");
        assert_eq!(encrypt("hello"), "svool");
        assert_eq!(encrypt("ABCXYZ"), "ZYXCBA");
    }

    #[test]
    fn test_self_inverse() {
        let original = "The quick brown fox";
        assert_eq!(decrypt(&encrypt(original)), original);
    }

    #[test]
    fn test_preserves_non_alpha() {
        assert_eq!(encrypt("Hello, World! 123"), "Svool, Dliow! 123");
    }
}
