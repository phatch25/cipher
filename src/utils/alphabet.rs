/// Alphabet utilities for cipher operations

/// The standard English alphabet
pub const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// Convert a character to its position in the alphabet (0-25)
pub fn char_to_pos(c: char) -> Option<u8> {
    let c = c.to_ascii_uppercase();
    if c.is_ascii_uppercase() {
        Some(c as u8 - b'A')
    } else {
        None
    }
}

/// Convert a position (0-25) to a character
pub fn pos_to_char(pos: u8) -> char {
    (b'A' + (pos % 26)) as char
}

/// Check if a number is coprime to 26 (valid for Affine cipher 'a' value)
pub fn is_coprime_26(n: u8) -> bool {
    gcd(n as u32, 26) == 1
}

/// Calculate greatest common divisor
pub fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Calculate modular multiplicative inverse using extended Euclidean algorithm
pub fn mod_inverse(a: i32, m: i32) -> Option<i32> {
    let (mut old_r, mut r) = (a, m);
    let (mut old_s, mut s) = (1i32, 0i32);

    while r != 0 {
        let quotient = old_r / r;
        (old_r, r) = (r, old_r - quotient * r);
        (old_s, s) = (s, old_s - quotient * s);
    }

    if old_r != 1 {
        None
    } else {
        Some(old_s.rem_euclid(m))
    }
}

/// Remove all non-alphabetic characters and convert to uppercase
pub fn clean_text(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Group text into blocks of n characters
pub fn group_text(text: &str, n: usize) -> String {
    text.chars()
        .collect::<Vec<_>>()
        .chunks(n)
        .map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_char_to_pos() {
        assert_eq!(char_to_pos('A'), Some(0));
        assert_eq!(char_to_pos('Z'), Some(25));
        assert_eq!(char_to_pos('a'), Some(0));
        assert_eq!(char_to_pos('1'), None);
    }

    #[test]
    fn test_pos_to_char() {
        assert_eq!(pos_to_char(0), 'A');
        assert_eq!(pos_to_char(25), 'Z');
        assert_eq!(pos_to_char(26), 'A'); // Wraps
    }

    #[test]
    fn test_is_coprime_26() {
        assert!(is_coprime_26(1));
        assert!(is_coprime_26(3));
        assert!(is_coprime_26(5));
        assert!(is_coprime_26(7));
        assert!(!is_coprime_26(2));
        assert!(!is_coprime_26(13));
    }

    #[test]
    fn test_mod_inverse() {
        assert_eq!(mod_inverse(3, 26), Some(9)); // 3 * 9 = 27 ≡ 1 (mod 26)
        assert_eq!(mod_inverse(5, 26), Some(21)); // 5 * 21 = 105 ≡ 1 (mod 26)
        assert_eq!(mod_inverse(2, 26), None); // 2 not coprime to 26
    }

    #[test]
    fn test_clean_text() {
        assert_eq!(clean_text("Hello, World!"), "HELLOWORLD");
        assert_eq!(clean_text("Test 123"), "TEST");
    }

    #[test]
    fn test_group_text() {
        assert_eq!(group_text("HELLOWORLD", 5), "HELLO WORLD");
        assert_eq!(group_text("ABCDEFGH", 3), "ABC DEF GH");
    }
}
