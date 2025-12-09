/// Beaufort cipher - a variant of Vigenère that is self-reciprocal
/// E(x) = (k - x) mod 26 instead of E(x) = (x + k) mod 26
/// This means encryption and decryption use the same operation

/// Encrypt plaintext using Beaufort cipher
pub fn encrypt(text: &str, key: &str) -> String {
    let key: Vec<u8> = key
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase() as u8 - b'A')
        .collect();

    if key.is_empty() {
        return text.to_string();
    }

    let mut key_index = 0;
    text.chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let k = key[key_index % key.len()] as i8;
                key_index += 1;
                beaufort_char(c, k)
            } else {
                c
            }
        })
        .collect()
}

/// Decrypt ciphertext using Beaufort cipher (same as encrypt - self-reciprocal)
pub fn decrypt(text: &str, key: &str) -> String {
    encrypt(text, key)
}

/// Apply Beaufort transformation to a single character
fn beaufort_char(c: char, key: i8) -> char {
    let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
    let x = (c as u8 - base) as i8;
    let result = (key - x).rem_euclid(26) as u8;
    (base + result) as char
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        assert_eq!(encrypt("HELLO", "KEY"), "DANZQ");
    }

    #[test]
    fn test_self_reciprocal() {
        let original = "The quick brown fox";
        let key = "SECRET";
        let encrypted = encrypt(original, key);
        let decrypted = encrypt(&encrypted, key);
        assert_eq!(decrypted, original);
    }

    #[test]
    fn test_preserves_non_alpha() {
        let result = encrypt("Hello, World!", "KEY");
        // Verify that punctuation and spaces are preserved
        assert!(result.contains(", "));
        assert!(result.contains("!"));
    }
}
