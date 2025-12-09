/// Morse code encoding/decoding

use std::collections::HashMap;

/// Morse code mappings
fn get_morse_map() -> HashMap<char, &'static str> {
    let mut map = HashMap::new();
    // Letters
    map.insert('A', ".-");
    map.insert('B', "-...");
    map.insert('C', "-.-.");
    map.insert('D', "-..");
    map.insert('E', ".");
    map.insert('F', "..-.");
    map.insert('G', "--.");
    map.insert('H', "....");
    map.insert('I', "..");
    map.insert('J', ".---");
    map.insert('K', "-.-");
    map.insert('L', ".-..");
    map.insert('M', "--");
    map.insert('N', "-.");
    map.insert('O', "---");
    map.insert('P', ".--.");
    map.insert('Q', "--.-");
    map.insert('R', ".-.");
    map.insert('S', "...");
    map.insert('T', "-");
    map.insert('U', "..-");
    map.insert('V', "...-");
    map.insert('W', ".--");
    map.insert('X', "-..-");
    map.insert('Y', "-.--");
    map.insert('Z', "--..");
    // Numbers
    map.insert('0', "-----");
    map.insert('1', ".----");
    map.insert('2', "..---");
    map.insert('3', "...--");
    map.insert('4', "....-");
    map.insert('5', ".....");
    map.insert('6', "-....");
    map.insert('7', "--...");
    map.insert('8', "---..");
    map.insert('9', "----.");
    // Punctuation
    map.insert('.', ".-.-.-");
    map.insert(',', "--..--");
    map.insert('?', "..--..");
    map.insert('\'', ".----.");
    map.insert('!', "-.-.--");
    map.insert('/', "-..-.");
    map.insert('(', "-.--.");
    map.insert(')', "-.--.-");
    map.insert('&', ".-...");
    map.insert(':', "---...");
    map.insert(';', "-.-.-.");
    map.insert('=', "-...-");
    map.insert('+', ".-.-.");
    map.insert('-', "-....-");
    map.insert('_', "..--.-");
    map.insert('"', ".-..-.");
    map.insert('$', "...-..-");
    map.insert('@', ".--.-.");
    map
}

/// Reverse morse map for decoding
fn get_reverse_morse_map() -> HashMap<&'static str, char> {
    get_morse_map().into_iter().map(|(k, v)| (v, k)).collect()
}

/// Encode text to Morse code
pub fn encode(text: &str) -> String {
    let map = get_morse_map();
    let mut result = Vec::new();

    for word in text.split_whitespace() {
        let morse_word: Vec<&str> = word
            .chars()
            .filter_map(|c| map.get(&c.to_ascii_uppercase()).copied())
            .collect();
        if !morse_word.is_empty() {
            result.push(morse_word.join(" "));
        }
    }

    result.join(" / ")
}

/// Decode Morse code to text
pub fn decode(morse: &str) -> String {
    let map = get_reverse_morse_map();

    morse
        .split(" / ")
        .map(|word| {
            word.split_whitespace()
                .filter_map(|code| map.get(code).copied())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode() {
        assert_eq!(encode("SOS"), "... --- ...");
        assert_eq!(encode("HELLO"), ".... . .-.. .-.. ---");
        assert_eq!(encode("HELLO WORLD"), ".... . .-.. .-.. --- / .-- --- .-. .-.. -..");
    }

    #[test]
    fn test_decode() {
        assert_eq!(decode("... --- ..."), "SOS");
        assert_eq!(decode(".... . .-.. .-.. ---"), "HELLO");
        assert_eq!(decode(".... . .-.. .-.. --- / .-- --- .-. .-.. -.."), "HELLO WORLD");
    }

    #[test]
    fn test_roundtrip() {
        let original = "THE QUICK BROWN FOX";
        let encoded = encode(original);
        let decoded = decode(&encoded);
        assert_eq!(decoded, original);
    }

    #[test]
    fn test_numbers() {
        assert_eq!(encode("123"), ".---- ..--- ...--");
    }
}
