/// NATO phonetic alphabet encoding/decoding

use std::collections::HashMap;

/// Get NATO phonetic alphabet mapping
fn get_nato_map() -> HashMap<char, &'static str> {
    let mut map = HashMap::new();
    map.insert('A', "Alpha");
    map.insert('B', "Bravo");
    map.insert('C', "Charlie");
    map.insert('D', "Delta");
    map.insert('E', "Echo");
    map.insert('F', "Foxtrot");
    map.insert('G', "Golf");
    map.insert('H', "Hotel");
    map.insert('I', "India");
    map.insert('J', "Juliet");
    map.insert('K', "Kilo");
    map.insert('L', "Lima");
    map.insert('M', "Mike");
    map.insert('N', "November");
    map.insert('O', "Oscar");
    map.insert('P', "Papa");
    map.insert('Q', "Quebec");
    map.insert('R', "Romeo");
    map.insert('S', "Sierra");
    map.insert('T', "Tango");
    map.insert('U', "Uniform");
    map.insert('V', "Victor");
    map.insert('W', "Whiskey");
    map.insert('X', "X-ray");
    map.insert('Y', "Yankee");
    map.insert('Z', "Zulu");
    map.insert('0', "Zero");
    map.insert('1', "One");
    map.insert('2', "Two");
    map.insert('3', "Three");
    map.insert('4', "Four");
    map.insert('5', "Five");
    map.insert('6', "Six");
    map.insert('7', "Seven");
    map.insert('8', "Eight");
    map.insert('9', "Nine");
    map
}

/// Get reverse NATO mapping for decoding
fn get_reverse_nato_map() -> HashMap<String, char> {
    get_nato_map()
        .into_iter()
        .map(|(k, v)| (v.to_uppercase(), k))
        .collect()
}

/// Encode text using NATO phonetic alphabet
pub fn encode(text: &str) -> String {
    let map = get_nato_map();

    text.chars()
        .filter_map(|c| {
            if c.is_whitespace() {
                Some("-".to_string())
            } else {
                map.get(&c.to_ascii_uppercase()).map(|s| s.to_string())
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Decode NATO phonetic alphabet to text
pub fn decode(nato: &str) -> String {
    let map = get_reverse_nato_map();

    nato.split_whitespace()
        .map(|word| {
            if word == "-" {
                ' '
            } else {
                map.get(&word.to_uppercase()).copied().unwrap_or('?')
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode() {
        assert_eq!(encode("SOS"), "Sierra Oscar Sierra");
        assert_eq!(encode("HI"), "Hotel India");
    }

    #[test]
    fn test_decode() {
        assert_eq!(decode("Sierra Oscar Sierra"), "SOS");
        assert_eq!(decode("Hotel India"), "HI");
    }

    #[test]
    fn test_roundtrip() {
        let original = "HELLO WORLD";
        let encoded = encode(original);
        let decoded = decode(&encoded);
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_numbers() {
        assert_eq!(encode("A1"), "Alpha One");
        assert_eq!(decode("Alpha One"), "A1");
    }
}
