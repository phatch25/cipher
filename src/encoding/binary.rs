/// Binary (ASCII) encoding/decoding

/// Encode text to binary (8-bit ASCII)
pub fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| format!("{:08b}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Decode binary to text
pub fn decode(binary: &str) -> Result<String, String> {
    let binary = binary.replace(" ", "");

    if binary.len() % 8 != 0 {
        return Err("Binary string length must be a multiple of 8".to_string());
    }

    let bytes: Result<Vec<u8>, _> = binary
        .as_bytes()
        .chunks(8)
        .map(|chunk| {
            let s = std::str::from_utf8(chunk).map_err(|e| e.to_string())?;
            u8::from_str_radix(s, 2).map_err(|e| e.to_string())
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
        assert_eq!(encode("A"), "01000001");
        assert_eq!(encode("Hi"), "01001000 01101001");
    }

    #[test]
    fn test_decode() {
        assert_eq!(decode("01000001").unwrap(), "A");
        assert_eq!(decode("01001000 01101001").unwrap(), "Hi");
    }

    #[test]
    fn test_roundtrip() {
        let original = "Hello, World!";
        let encoded = encode(original);
        let decoded = decode(&encoded).unwrap();
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_invalid_length() {
        assert!(decode("0100").is_err());
    }
}
