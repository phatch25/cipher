/// Vigenère cipher - polyalphabetic substitution using a keyword
/// Each letter of the key determines the shift for the corresponding plaintext letter
/// Invented by Blaise de Vigenère in the 16th century

/// Encrypt plaintext using Vigenère cipher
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
                let shift = key[key_index % key.len()];
                key_index += 1;
                shift_char(c, shift as i8)
            } else {
                c
            }
        })
        .collect()
}

/// Decrypt ciphertext using Vigenère cipher
pub fn decrypt(text: &str, key: &str) -> String {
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
                let shift = key[key_index % key.len()];
                key_index += 1;
                shift_char(c, -(shift as i8))
            } else {
                c
            }
        })
        .collect()
}

/// Shift a single character
fn shift_char(c: char, shift: i8) -> char {
    let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
    let offset = (c as u8 - base) as i8;
    let new_offset = ((offset + shift).rem_euclid(26)) as u8;
    (base + new_offset) as char
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        assert_eq!(encrypt("ATTACKATDAWN", "LEMON"), "LXFOPVEFRNHR");
        assert_eq!(encrypt("attackatdawn", "LEMON"), "lxfopvefrnhr");
    }

    #[test]
    fn test_decrypt() {
        assert_eq!(decrypt("LXFOPVEFRNHR", "LEMON"), "ATTACKATDAWN");
    }

    #[test]
    fn test_roundtrip() {
        let original = "The quick brown fox jumps over the lazy dog";
        let key = "SECRET";
        let encrypted = encrypt(original, key);
        let decrypted = decrypt(&encrypted, key);
        assert_eq!(decrypted, original);
    }

    #[test]
    fn test_preserves_non_alpha() {
        assert_eq!(encrypt("Hello, World!", "KEY"), "Rijvs, Uyvjn!");
    }
}
