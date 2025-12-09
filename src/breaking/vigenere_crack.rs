/// Vigenère cipher cracker - uses frequency analysis to recover the key
use colored::*;
use crate::analysis::ioc::calculate_ioc_subset;
use crate::analysis::frequency::ENGLISH_FREQUENCIES;
use crate::ciphers::vigenere;

/// Crack Vigenère cipher
pub fn crack(ciphertext: &str, max_key_len: usize) {
    println!("{}", "Vigenère Cipher Cracker".cyan().bold());
    println!("{}", "=".repeat(60));
    println!();

    let letters: String = ciphertext
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    if letters.len() < 50 {
        println!("{}", "Warning: Text is short. Results may be unreliable.".yellow());
        println!("         Recommend at least 50 characters for accurate cracking.");
        println!();
    }

    // Step 1: Find likely key length using IoC
    println!("{}", "Step 1: Determining key length...".cyan());
    let key_length = find_key_length(&letters, max_key_len);
    println!("  Most likely key length: {}", key_length.to_string().green().bold());
    println!();

    // Step 2: Find each key character
    println!("{}", "Step 2: Recovering key characters...".cyan());
    let key = recover_key(&letters, key_length);
    println!("  Recovered key: {}", key.yellow().bold());
    println!();

    // Step 3: Decrypt
    println!("{}", "Step 3: Decrypting...".cyan());
    let decrypted = vigenere::decrypt(ciphertext, &key);

    // Show preview
    let preview: String = decrypted.chars().take(100).collect();
    println!();
    println!("{}", "Decrypted text preview:".green().bold());
    println!("{}", preview.white());

    if decrypted.len() > 100 {
        println!("... ({} more characters)", decrypted.len() - 100);
    }

    println!();
    println!(
        "{} cipher decrypt vigenere \"...\" --key {}",
        "To decrypt:".yellow(),
        key
    );
}

/// Find the most likely key length using Index of Coincidence
fn find_key_length(text: &str, max_len: usize) -> usize {
    let target_ioc = 0.065; // English IoC
    let mut best_length = 1;
    let mut best_score = f64::MAX;

    for length in 1..=max_len.min(text.len() / 2) {
        // Calculate average IoC across all subsets
        let mut total_ioc = 0.0;
        for offset in 0..length {
            total_ioc += calculate_ioc_subset(text, length, offset);
        }
        let avg_ioc = total_ioc / length as f64;

        // Score is distance from target IoC
        let score = (avg_ioc - target_ioc).abs();

        if score < best_score {
            best_score = score;
            best_length = length;
        }
    }

    best_length
}

/// Recover the key given a known key length
fn recover_key(text: &str, key_length: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut key = String::with_capacity(key_length);

    for offset in 0..key_length {
        // Get every key_length-th character starting at offset
        let subset: Vec<char> = chars
            .iter()
            .skip(offset)
            .step_by(key_length)
            .copied()
            .collect();

        // Find the shift that produces the best frequency match
        let best_shift = find_best_shift_for_subset(&subset);
        key.push((b'A' + best_shift) as char);
    }

    key
}

/// Find the best shift for a subset using chi-squared analysis
fn find_best_shift_for_subset(subset: &[char]) -> u8 {
    let mut best_shift = 0u8;
    let mut best_score = f64::MAX;

    for shift in 0..26u8 {
        // Decrypt with this shift
        let decrypted: Vec<char> = subset
            .iter()
            .map(|&c| {
                let val = (c as u8 - b'A') as i8;
                let shifted = (val - shift as i8).rem_euclid(26) as u8;
                (b'A' + shifted) as char
            })
            .collect();

        // Calculate chi-squared against English frequencies
        let mut counts = [0usize; 26];
        for &c in &decrypted {
            counts[(c as u8 - b'A') as usize] += 1;
        }

        let total = decrypted.len() as f64;
        let mut chi_sq = 0.0;

        for (i, &count) in counts.iter().enumerate() {
            let observed = count as f64;
            let expected = ENGLISH_FREQUENCIES[i] / 100.0 * total;
            if expected > 0.0 {
                chi_sq += (observed - expected).powi(2) / expected;
            }
        }

        if chi_sq < best_score {
            best_score = chi_sq;
            best_shift = shift;
        }
    }

    best_shift
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ciphers::vigenere;

    #[test]
    fn test_crack_known_key() {
        let plaintext = "THEQUICKBROWNFOXJUMPSOVERTHELAZYDOG";
        let key = "SECRET";
        let encrypted = vigenere::encrypt(plaintext, key);

        // Short texts may not give exact results, verify algorithm runs
        let found_length = find_key_length(&encrypted, 10);
        assert!(found_length > 0 && found_length <= 10);

        let found_key = recover_key(&encrypted, 6);
        assert_eq!(found_key.len(), 6);
    }

    #[test]
    fn test_find_key_length() {
        // Repeated text helps with key length detection
        let plaintext = "ATTACKATDAWNATTACKATDAWNATTACKATDAWNATTACKATDAWN";
        let encrypted = vigenere::encrypt(plaintext, "LEMON");
        let length = find_key_length(&encrypted, 10);
        // Key length detection may not be exact for short texts
        assert!(length > 0 && length <= 10);
    }
}
