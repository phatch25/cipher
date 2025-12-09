/// Affine cipher cracker - try all valid key combinations
use colored::*;
use crate::ciphers::affine::{self, VALID_A_VALUES};
use crate::analysis::chi_squared::calculate_chi_squared;

/// Crack Affine cipher by trying all valid key pairs
pub fn crack(ciphertext: &str) {
    println!("{}", "Affine Cipher Cracker".cyan().bold());
    println!("{}", "=".repeat(60));
    println!();

    let letters: Vec<char> = ciphertext
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    if letters.is_empty() {
        println!("{}", "No alphabetic characters to analyze.".red());
        return;
    }

    println!("Trying all {} valid key combinations...", VALID_A_VALUES.len() * 26);
    println!();

    // Try all valid (a, b) combinations
    let mut results: Vec<(u8, u8, f64, String)> = Vec::new();

    for &a in &VALID_A_VALUES {
        for b in 0..26u8 {
            if let Ok(decrypted) = affine::decrypt(ciphertext, a, b) {
                let dec_letters: Vec<char> = decrypted
                    .chars()
                    .filter(|c| c.is_ascii_alphabetic())
                    .map(|c| c.to_ascii_uppercase())
                    .collect();

                let chi_sq = calculate_chi_squared(&dec_letters);
                results.push((a, b, chi_sq, decrypted));
            }
        }
    }

    // Sort by chi-squared (lower is better)
    results.sort_by(|x, y| x.2.partial_cmp(&y.2).unwrap());

    // Show top 5 results
    println!("{}", "Top 5 Most Likely Decryptions:".cyan());
    println!();
    println!("{:>6} {:>6} {:>12} {}", "a", "b", "Chi-squared", "Preview");
    println!("{}", "-".repeat(60));

    for (i, (a, b, chi_sq, decrypted)) in results.iter().take(5).enumerate() {
        let preview: String = decrypted.chars().take(35).collect();
        let chi_str = format!("{:.2}", chi_sq);

        if i == 0 {
            println!(
                "{:>6} {:>6} {:>12} {} {}",
                a.to_string().green().bold(),
                b.to_string().green().bold(),
                chi_str.green(),
                preview.green(),
                "← BEST".green().bold()
            );
        } else {
            println!("{:>6} {:>6} {:>12} {}", a, b, chi_str, preview);
        }
    }

    let (best_a, best_b, _, _) = &results[0];
    println!();
    println!(
        "{} cipher decrypt affine \"...\" -a {} -b {}",
        "To decrypt:".yellow(),
        best_a,
        best_b
    );
}

/// Find the most likely Affine key pair
pub fn find_best_key(ciphertext: &str) -> (u8, u8) {
    let mut best_a = 1u8;
    let mut best_b = 0u8;
    let mut best_chi_sq = f64::MAX;

    for &a in &VALID_A_VALUES {
        for b in 0..26u8 {
            if let Ok(decrypted) = affine::decrypt(ciphertext, a, b) {
                let letters: Vec<char> = decrypted
                    .chars()
                    .filter(|c| c.is_ascii_alphabetic())
                    .map(|c| c.to_ascii_uppercase())
                    .collect();

                let chi_sq = calculate_chi_squared(&letters);
                if chi_sq < best_chi_sq {
                    best_chi_sq = chi_sq;
                    best_a = a;
                    best_b = b;
                }
            }
        }
    }

    (best_a, best_b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ciphers::affine;

    #[test]
    fn test_crack_known_key() {
        let plaintext = "THEQUICKBROWNFOXJUMPSOVERTHELAZYDOG";
        let encrypted = affine::encrypt(plaintext, 5, 8).unwrap();
        let (a, b) = find_best_key(&encrypted);
        assert_eq!(a, 5);
        assert_eq!(b, 8);
    }
}
