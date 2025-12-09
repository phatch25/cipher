/// Base64 encoding - encodes binary data as ASCII text

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encode text as Base64
pub fn encode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut result = String::with_capacity((bytes.len() + 2) / 3 * 4);

    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).map(|&b| b as u32).unwrap_or(0);
        let b2 = chunk.get(2).map(|&b| b as u32).unwrap_or(0);

        let combined = (b0 << 16) | (b1 << 8) | b2;

        result.push(ALPHABET[((combined >> 18) & 0x3F) as usize] as char);
        result.push(ALPHABET[((combined >> 12) & 0x3F) as usize] as char);

        if chunk.len() > 1 {
            result.push(ALPHABET[((combined >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }

        if chunk.len() > 2 {
            result.push(ALPHABET[(combined & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }

    result
}

/// Decode Base64 to text
pub fn decode(text: &str) -> Result<String, String> {
    let text = text.trim_end_matches('=');
    let mut result = Vec::with_capacity(text.len() * 3 / 4);

    let decode_char = |c: char| -> Result<u32, String> {
        match c {
            'A'..='Z' => Ok(c as u32 - 'A' as u32),
            'a'..='z' => Ok(c as u32 - 'a' as u32 + 26),
            '0'..='9' => Ok(c as u32 - '0' as u32 + 52),
            '+' => Ok(62),
            '/' => Ok(63),
            _ => Err(format!("Invalid Base64 character: {}", c)),
        }
    };

    let chars: Vec<char> = text.chars().collect();
    for chunk in chars.chunks(4) {
        let mut combined = 0u32;
        let valid_chars = chunk.len();

        for (i, &c) in chunk.iter().enumerate() {
            combined |= decode_char(c)? << (18 - i * 6);
        }

        result.push((combined >> 16) as u8);
        if valid_chars > 2 {
            result.push((combined >> 8) as u8);
        }
        if valid_chars > 3 {
            result.push(combined as u8);
        }
    }

    String::from_utf8(result).map_err(|e| format!("Invalid UTF-8: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode() {
        assert_eq!(encode("Hello"), "SGVsbG8=");
        assert_eq!(encode("Hello World"), "SGVsbG8gV29ybGQ=");
        assert_eq!(encode("a"), "YQ==");
        assert_eq!(encode("ab"), "YWI=");
        assert_eq!(encode("abc"), "YWJj");
    }

    #[test]
    fn test_decode() {
        assert_eq!(decode("SGVsbG8=").unwrap(), "Hello");
        assert_eq!(decode("SGVsbG8gV29ybGQ=").unwrap(), "Hello World");
    }

    #[test]
    fn test_roundtrip() {
        let original = "The quick brown fox jumps over the lazy dog!";
        let encoded = encode(original);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, original);
    }
}
