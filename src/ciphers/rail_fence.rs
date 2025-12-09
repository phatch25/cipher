/// Rail Fence cipher - a transposition cipher that writes text in a zigzag pattern
/// across multiple "rails" and reads off row by row

/// Encrypt plaintext using Rail Fence cipher
pub fn encrypt(text: &str, rails: usize) -> String {
    if rails <= 1 || text.is_empty() {
        return text.to_string();
    }

    let chars: Vec<char> = text.chars().collect();
    let mut fence: Vec<Vec<char>> = vec![Vec::new(); rails];

    let mut rail = 0;
    let mut direction = 1i32; // 1 = down, -1 = up

    for c in chars {
        fence[rail].push(c);

        // Change direction at top or bottom
        if rail == 0 {
            direction = 1;
        } else if rail == rails - 1 {
            direction = -1;
        }

        rail = (rail as i32 + direction) as usize;
    }

    fence.into_iter().flatten().collect()
}

/// Decrypt ciphertext using Rail Fence cipher
pub fn decrypt(text: &str, rails: usize) -> String {
    if rails <= 1 || text.is_empty() {
        return text.to_string();
    }

    let len = text.len();
    let chars: Vec<char> = text.chars().collect();

    // Calculate length of each rail
    let mut rail_lengths = vec![0usize; rails];
    let mut rail = 0;
    let mut direction = 1i32;

    for _ in 0..len {
        rail_lengths[rail] += 1;
        if rail == 0 {
            direction = 1;
        } else if rail == rails - 1 {
            direction = -1;
        }
        rail = (rail as i32 + direction) as usize;
    }

    // Split ciphertext into rails
    let mut fence: Vec<Vec<char>> = Vec::with_capacity(rails);
    let mut pos = 0;
    for &length in &rail_lengths {
        fence.push(chars[pos..pos + length].to_vec());
        pos += length;
    }

    // Read off in zigzag pattern
    let mut result = String::with_capacity(len);
    let mut rail_positions = vec![0usize; rails];
    let mut rail = 0;
    let mut direction = 1i32;

    for _ in 0..len {
        result.push(fence[rail][rail_positions[rail]]);
        rail_positions[rail] += 1;

        if rail == 0 {
            direction = 1;
        } else if rail == rails - 1 {
            direction = -1;
        }
        rail = (rail as i32 + direction) as usize;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt() {
        assert_eq!(encrypt("WEAREDISCOVEREDFLEEATONCE", 3), "WECRLTEERDSOEEFEAABOREBTNDI");
        assert_eq!(encrypt("HELLO", 2), "HLOEL");
    }

    #[test]
    fn test_decrypt() {
        assert_eq!(decrypt("WECRLTEERDSOEEFEAABOREBTNDI", 3), "WEAREDISCOVEREDFLEEATONCE");
        assert_eq!(decrypt("HLOEL", 2), "HELLO");
    }

    #[test]
    fn test_roundtrip() {
        let original = "The quick brown fox jumps over";
        let encrypted = encrypt(original, 4);
        let decrypted = decrypt(&encrypted, 4);
        assert_eq!(decrypted, original);
    }

    #[test]
    fn test_single_rail() {
        assert_eq!(encrypt("HELLO", 1), "HELLO");
        assert_eq!(decrypt("HELLO", 1), "HELLO");
    }
}
