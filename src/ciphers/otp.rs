/// One-Time Pad - theoretically unbreakable when used correctly
/// Key must be:
/// 1. At least as long as the message
/// 2. Truly random
/// 3. Used only once
/// 4. Kept completely secret

/// Encrypt plaintext using One-Time Pad
pub fn encrypt(text: &str, key: &str) -> Result<String, String> {
    let text_chars: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();
    let key_chars: Vec<char> = key
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();

    if key_chars.len() < text_chars.len() {
        return Err(format!(
            "Key must be at least {} characters (got {})",
            text_chars.len(),
            key_chars.len()
        ));
    }

    let mut key_index = 0;
    Ok(text
        .chars()
        .map(|c| {
            if c.is_ascii_alphabetic() {
                let result = xor_char(c, key_chars[key_index]);
                key_index += 1;
                result
            } else {
                c
            }
        })
        .collect())
}

/// Decrypt ciphertext using One-Time Pad (same operation as encrypt)
pub fn decrypt(text: &str, key: &str) -> Result<String, String> {
    encrypt(text, key)
}

/// XOR two characters (mod 26 addition)
fn xor_char(c: char, k: char) -> char {
    let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
    let c_val = c.to_ascii_uppercase() as u8 - b'A';
    let k_val = k.to_ascii_uppercase() as u8 - b'A';
    let result = (c_val + k_val) % 26;
    (base + result) as char
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        // HELLO + XMCKL = EQNVZ
        assert_eq!(encrypt("HELLO", "XMCKL").unwrap(), "EQNVZ");
    }

    #[test]
    fn test_key_too_short() {
        assert!(encrypt("HELLO", "KEY").is_err());
    }

    #[test]
    fn test_preserves_case_and_non_alpha() {
        let result = encrypt("Hello, World!", "xmcklqwertyui").unwrap();
        // Verify punctuation and spaces preserved, and output has correct length
        assert!(result.contains(", "));
        assert!(result.contains("!"));
        assert_eq!(result.len(), "Hello, World!".len());
    }
}
