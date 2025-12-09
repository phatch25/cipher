/// Key generation utilities for various ciphers
use rand::seq::SliceRandom;
use rand::Rng;

/// Generate a random Vigenère key of specified length
pub fn vigenere_key(length: usize) -> String {
    let mut rng = rand::thread_rng();
    (0..length)
        .map(|_| (b'A' + rng.gen_range(0..26)) as char)
        .collect()
}

/// Generate a random One-Time Pad key of specified length
pub fn otp_key(length: usize) -> String {
    vigenere_key(length)
}

/// Generate random Enigma machine settings
/// Returns (rotors, ring_settings, positions, plugboard)
pub fn enigma_settings() -> (String, String, String, String) {
    let mut rng = rand::thread_rng();

    // Available rotors
    let rotors = ["I", "II", "III", "IV", "V"];
    let mut selected_rotors: Vec<&str> = rotors.choose_multiple(&mut rng, 3).cloned().collect();
    selected_rotors.shuffle(&mut rng);
    let rotor_str = selected_rotors.join(",");

    // Ring settings (1-26)
    let rings: Vec<String> = (0..3)
        .map(|_| rng.gen_range(1..=26).to_string())
        .collect();
    let ring_str = rings.join(",");

    // Initial positions (A-Z)
    let positions: Vec<String> = (0..3)
        .map(|_| ((b'A' + rng.gen_range(0..26)) as char).to_string())
        .collect();
    let pos_str = positions.join(",");

    // Plugboard (6-10 random pairs)
    let mut available: Vec<char> = ('A'..='Z').collect();
    available.shuffle(&mut rng);
    let num_pairs = rng.gen_range(6..=10);
    let pairs: Vec<String> = available
        .chunks(2)
        .take(num_pairs)
        .map(|pair| format!("{}{}", pair[0], pair[1]))
        .collect();
    let plug_str = pairs.join(",");

    (rotor_str, ring_str, pos_str, plug_str)
}

/// Generate a random substitution alphabet
pub fn substitution_alphabet() -> String {
    let mut rng = rand::thread_rng();
    let mut alphabet: Vec<char> = ('A'..='Z').collect();
    alphabet.shuffle(&mut rng);
    alphabet.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vigenere_key() {
        let key = vigenere_key(10);
        assert_eq!(key.len(), 10);
        assert!(key.chars().all(|c| c.is_ascii_uppercase()));
    }

    #[test]
    fn test_substitution_alphabet() {
        let alphabet = substitution_alphabet();
        assert_eq!(alphabet.len(), 26);
        // Check all letters are present
        let mut sorted: Vec<char> = alphabet.chars().collect();
        sorted.sort();
        assert_eq!(sorted, ('A'..='Z').collect::<Vec<_>>());
    }

    #[test]
    fn test_enigma_settings() {
        let (rotors, rings, positions, plugboard) = enigma_settings();
        assert!(rotors.contains(','));
        assert!(rings.contains(','));
        assert!(positions.contains(','));
        assert!(!plugboard.is_empty());
    }
}
