/// Enigma machine simulation - the famous WWII cipher machine
/// Features: 3 rotors, reflector, and plugboard (Steckerbrett)

use std::collections::HashMap;

/// Rotor wiring definitions (historical Enigma I rotors)
const ROTOR_I: &str = "EKMFLGDQVZNTOWYHXUSPAIBRCJ";
const ROTOR_II: &str = "AJDKSIRUXBLHWTMCQGZNPYFVOE";
const ROTOR_III: &str = "BDFHJLCPRTXVZNYEIWGAKMUSQO";
const ROTOR_IV: &str = "ESOVPZJAYQUIRHXLNFTGKDCMWB";
const ROTOR_V: &str = "VZBRGITYUPSDNHLXAWMJQOFECK";

/// Rotor notch positions (turnover points)
const NOTCH_I: char = 'Q'; // Notch at Q, turns next rotor when stepping from Q to R
const NOTCH_II: char = 'E';
const NOTCH_III: char = 'V';
const NOTCH_IV: char = 'J';
const NOTCH_V: char = 'Z';

/// Reflector wirings
const REFLECTOR_B: &str = "YRUHQSLDPXNGOKMIEBFZCWVJAT";
const REFLECTOR_C: &str = "FVPJIAOYEDRZXWGCTKUQSBNMHL";

struct Rotor {
    wiring: Vec<u8>,
    inverse: Vec<u8>,
    notch: u8,
    position: u8,
    ring: u8,
}

impl Rotor {
    fn new(wiring_str: &str, notch: char, position: char, ring: u8) -> Self {
        let wiring: Vec<u8> = wiring_str.bytes().map(|b| b - b'A').collect();
        let mut inverse = vec![0u8; 26];
        for (i, &w) in wiring.iter().enumerate() {
            inverse[w as usize] = i as u8;
        }

        Rotor {
            wiring,
            inverse,
            notch: notch as u8 - b'A',
            position: position as u8 - b'A',
            ring: ring.saturating_sub(1), // Ring setting is 1-indexed
        }
    }

    fn forward(&self, input: u8) -> u8 {
        let shifted = (input + self.position + 26 - self.ring) % 26;
        let output = self.wiring[shifted as usize];
        (output + 26 - self.position + self.ring) % 26
    }

    fn backward(&self, input: u8) -> u8 {
        let shifted = (input + self.position + 26 - self.ring) % 26;
        let output = self.inverse[shifted as usize];
        (output + 26 - self.position + self.ring) % 26
    }

    fn step(&mut self) -> bool {
        let at_notch = self.position == self.notch;
        self.position = (self.position + 1) % 26;
        at_notch
    }

    fn at_notch(&self) -> bool {
        self.position == self.notch
    }
}

struct Reflector {
    wiring: Vec<u8>,
}

impl Reflector {
    fn new(wiring_str: &str) -> Self {
        Reflector {
            wiring: wiring_str.bytes().map(|b| b - b'A').collect(),
        }
    }

    fn reflect(&self, input: u8) -> u8 {
        self.wiring[input as usize]
    }
}

struct Plugboard {
    mapping: Vec<u8>,
}

impl Plugboard {
    fn new(pairs: &str) -> Result<Self, String> {
        let mut mapping: Vec<u8> = (0..26).collect();

        if pairs.is_empty() {
            return Ok(Plugboard { mapping });
        }

        for pair in pairs.split(',') {
            let pair = pair.trim().to_uppercase();
            if pair.len() != 2 {
                return Err(format!("Invalid plugboard pair: {}", pair));
            }
            let chars: Vec<char> = pair.chars().collect();
            let a = chars[0] as u8 - b'A';
            let b = chars[1] as u8 - b'A';

            if mapping[a as usize] != a || mapping[b as usize] != b {
                return Err(format!("Letter already used in plugboard: {}", pair));
            }

            mapping[a as usize] = b;
            mapping[b as usize] = a;
        }

        Ok(Plugboard { mapping })
    }

    fn swap(&self, input: u8) -> u8 {
        self.mapping[input as usize]
    }
}

pub struct EnigmaMachine {
    rotors: Vec<Rotor>,
    reflector: Reflector,
    plugboard: Plugboard,
}

impl EnigmaMachine {
    pub fn new(
        rotor_names: &str,
        reflector_name: &str,
        ring_settings: &str,
        positions: &str,
        plugboard_pairs: &str,
    ) -> Result<Self, String> {
        let rotor_names: Vec<&str> = rotor_names.split(',').map(|s| s.trim()).collect();
        let ring_settings: Vec<u8> = ring_settings
            .split(',')
            .map(|s| s.trim().parse().unwrap_or(1))
            .collect();
        let positions: Vec<char> = positions
            .split(',')
            .map(|s| s.trim().chars().next().unwrap_or('A'))
            .collect();

        if rotor_names.len() != 3 {
            return Err("Exactly 3 rotors required".to_string());
        }

        let mut rotors = Vec::new();
        for (i, name) in rotor_names.iter().enumerate() {
            let (wiring, notch) = get_rotor_wiring(name)?;
            let ring = ring_settings.get(i).copied().unwrap_or(1);
            let pos = positions.get(i).copied().unwrap_or('A');
            rotors.push(Rotor::new(wiring, notch, pos, ring));
        }

        let reflector = match reflector_name.to_uppercase().as_str() {
            "B" => Reflector::new(REFLECTOR_B),
            "C" => Reflector::new(REFLECTOR_C),
            _ => return Err(format!("Unknown reflector: {}. Use B or C.", reflector_name)),
        };

        let plugboard = Plugboard::new(plugboard_pairs)?;

        Ok(EnigmaMachine {
            rotors,
            reflector,
            plugboard,
        })
    }

    fn step_rotors(&mut self) {
        // Middle rotor double-stepping anomaly
        let middle_at_notch = self.rotors[1].at_notch();

        // Right rotor always steps
        self.rotors[2].step();

        // Middle rotor steps if right rotor was at notch, or if middle is at notch (double step)
        if self.rotors[2].at_notch() || middle_at_notch {
            if self.rotors[1].step() || middle_at_notch {
                // Left rotor steps if middle was at notch
                self.rotors[0].step();
            }
        }
    }

    fn encrypt_char(&mut self, c: char) -> char {
        if !c.is_ascii_alphabetic() {
            return c;
        }

        // Step rotors before encryption
        self.step_rotors();

        let mut signal = c.to_ascii_uppercase() as u8 - b'A';

        // Plugboard
        signal = self.plugboard.swap(signal);

        // Forward through rotors (right to left)
        for rotor in self.rotors.iter().rev() {
            signal = rotor.forward(signal);
        }

        // Reflector
        signal = self.reflector.reflect(signal);

        // Backward through rotors (left to right)
        for rotor in &self.rotors {
            signal = rotor.backward(signal);
        }

        // Plugboard again
        signal = self.plugboard.swap(signal);

        (b'A' + signal) as char
    }

    pub fn process(&mut self, text: &str) -> String {
        text.chars()
            .filter(|c| c.is_ascii_alphabetic())
            .map(|c| self.encrypt_char(c))
            .collect()
    }
}

fn get_rotor_wiring(name: &str) -> Result<(&'static str, char), String> {
    match name.to_uppercase().as_str() {
        "I" => Ok((ROTOR_I, NOTCH_I)),
        "II" => Ok((ROTOR_II, NOTCH_II)),
        "III" => Ok((ROTOR_III, NOTCH_III)),
        "IV" => Ok((ROTOR_IV, NOTCH_IV)),
        "V" => Ok((ROTOR_V, NOTCH_V)),
        _ => Err(format!("Unknown rotor: {}. Use I, II, III, IV, or V.", name)),
    }
}

/// Encrypt plaintext using Enigma machine
pub fn encrypt(
    text: &str,
    rotors: &str,
    reflector: &str,
    rings: &str,
    positions: &str,
    plugboard: &str,
) -> Result<String, String> {
    let mut machine = EnigmaMachine::new(rotors, reflector, rings, positions, plugboard)?;
    Ok(machine.process(text))
}

/// Decrypt ciphertext using Enigma machine (same as encrypt - it's reciprocal)
pub fn decrypt(
    text: &str,
    rotors: &str,
    reflector: &str,
    rings: &str,
    positions: &str,
    plugboard: &str,
) -> Result<String, String> {
    encrypt(text, rotors, reflector, rings, positions, plugboard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_encryption() {
        let result = encrypt("HELLO", "I,II,III", "B", "1,1,1", "A,A,A", "").unwrap();
        assert!(!result.is_empty());
        assert_ne!(result, "HELLO");
    }

    #[test]
    fn test_reciprocal() {
        let plaintext = "THEQUICKBROWNFOX";
        let encrypted = encrypt(plaintext, "I,II,III", "B", "1,1,1", "A,A,A", "").unwrap();
        let decrypted = decrypt(&encrypted, "I,II,III", "B", "1,1,1", "A,A,A", "").unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_with_plugboard() {
        let plaintext = "HELLO";
        let encrypted = encrypt(plaintext, "I,II,III", "B", "1,1,1", "A,A,A", "AB,CD,EF").unwrap();
        let decrypted = decrypt(&encrypted, "I,II,III", "B", "1,1,1", "A,A,A", "AB,CD,EF").unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_different_rotors() {
        let plaintext = "TEST";
        let enc1 = encrypt(plaintext, "I,II,III", "B", "1,1,1", "A,A,A", "").unwrap();
        let enc2 = encrypt(plaintext, "IV,V,I", "B", "1,1,1", "A,A,A", "").unwrap();
        assert_ne!(enc1, enc2);
    }

    #[test]
    fn test_ring_settings() {
        let plaintext = "TEST";
        let enc1 = encrypt(plaintext, "I,II,III", "B", "1,1,1", "A,A,A", "").unwrap();
        let enc2 = encrypt(plaintext, "I,II,III", "B", "5,10,15", "A,A,A", "").unwrap();
        assert_ne!(enc1, enc2);
    }

    #[test]
    fn test_invalid_rotor() {
        assert!(encrypt("TEST", "X,II,III", "B", "1,1,1", "A,A,A", "").is_err());
    }

    #[test]
    fn test_invalid_reflector() {
        assert!(encrypt("TEST", "I,II,III", "X", "1,1,1", "A,A,A", "").is_err());
    }
}
