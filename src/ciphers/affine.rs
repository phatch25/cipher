/// Affine cipher - a mathematical substitution cipher
/// E(x) = (ax + b) mod 26
/// D(x) = a^(-1)(x - b) mod 26
/// where a must be coprime to 26

/// Valid values for 'a' (coprime to 26)
pub const VALID_A_VALUES: [u8; 12] = [1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25];

/// Encrypt plaintext using Affine cipher
pub fn encrypt(text: &str, a: u8, b: u8) -> Result<String, String> {
    if !VALID_A_VALUES.contains(&a) {
        return Err(format!(
            "'a' must be coprime to 26. Valid values: {:?}",
            VALID_A_VALUES
        ));
    }

    Ok(text
        .chars()
        .map(|c| encrypt_char(c, a, b))
        .collect())
}

/// Decrypt ciphertext using Affine cipher
pub fn decrypt(text: &str, a: u8, b: u8) -> Result<String, String> {
    if !VALID_A_VALUES.contains(&a) {
        return Err(format!(
            "'a' must be coprime to 26. Valid values: {:?}",
            VALID_A_VALUES
        ));
    }

    let a_inv = mod_inverse(a as i32, 26)
        .ok_or_else(|| "Could not compute modular inverse")?;

    Ok(text
        .chars()
        .map(|c| decrypt_char(c, a_inv as u8, b))
        .collect())
}

/// Encrypt a single character
fn encrypt_char(c: char, a: u8, b: u8) -> char {
    if c.is_ascii_alphabetic() {
        let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
        let x = (c as u8 - base) as u32;
        let encrypted = ((a as u32 * x + b as u32) % 26) as u8;
        (base + encrypted) as char
    } else {
        c
    }
}

/// Decrypt a single character
fn decrypt_char(c: char, a_inv: u8, b: u8) -> char {
    if c.is_ascii_alphabetic() {
        let base = if c.is_ascii_uppercase() { b'A' } else { b'a' };
        let y = (c as u8 - base) as i32;
        let b = b as i32;
        let a_inv = a_inv as i32;
        let decrypted = ((a_inv * (y - b)).rem_euclid(26)) as u8;
        (base + decrypted) as char
    } else {
        c
    }
}

/// Compute the modular multiplicative inverse using extended Euclidean algorithm
fn mod_inverse(a: i32, m: i32) -> Option<i32> {
    let (mut old_r, mut r) = (a, m);
    let (mut old_s, mut s) = (1i32, 0i32);

    while r != 0 {
        let quotient = old_r / r;
        (old_r, r) = (r, old_r - quotient * r);
        (old_s, s) = (s, old_s - quotient * s);
    }

    if old_r != 1 {
        None // a is not coprime to m
    } else {
        Some(old_s.rem_euclid(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        // Using a=5, b=8
        assert_eq!(encrypt("HELLO", 5, 8).unwrap(), "RCLLA");
    }

    #[test]
    fn test_decrypt() {
        assert_eq!(decrypt("RCLLA", 5, 8).unwrap(), "HELLO");
    }

    #[test]
    fn test_roundtrip() {
        let original = "The quick brown fox";
        let encrypted = encrypt(original, 7, 3).unwrap();
        let decrypted = decrypt(&encrypted, 7, 3).unwrap();
        assert_eq!(decrypted, original);
    }

    #[test]
    fn test_invalid_a() {
        assert!(encrypt("HELLO", 2, 0).is_err());
        assert!(encrypt("HELLO", 13, 0).is_err());
    }
}
