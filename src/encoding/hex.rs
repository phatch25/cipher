/// Hexadecimal encoding/decoding

/// Encode text to hexadecimal
pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| format!("{:02x}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Decode hexadecimal to text
pub fn decode(hex: &str) -> Result<String, String> {
    let hex = hex.replace(" ", "");

    if hex.len() % 2 != 0 {
        return Err("Hex string length must be even".to_string());
    }

    let bytes: Result<Vec<u8>, _> = (0..hex.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|e| format!("Invalid hex: {}", e))
        })
        .collect();

    let bytes = bytes?;
    String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode() {
        assert_eq!(encode("Hello"), "48 65 6c 6c 6f");
        assert_eq!(encode("A"), "41");
    }

    #[test]
    fn test_decode() {
        assert_eq!(decode("48656c6c6f").unwrap(), "Hello");
        assert_eq!(decode("48 65 6c 6c 6f").unwrap(), "Hello");
    }

    #[test]
    fn test_roundtrip() {
        let original = "Hello, World!";
        let encoded = encode(original);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_invalid_hex() {
        assert!(decode("GG").is_err());
        assert!(decode("123").is_err());
    }
}
