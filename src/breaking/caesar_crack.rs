/// Caesar cipher cracker - brute force all 26 possible shifts
use colored::*;
use crate::analysis::chi_squared::chi_squared_for_shift;
use crate::ciphers::caesar;

/// Crack Caesar cipher by trying all shifts
pub fn crack(ciphertext: &str, show_all: bool) {
    println!("{}", "Caesar Cipher Cracker".cyan().bold());
    println!("{}", "=".repeat(60));
    println!();

    let letters: String = ciphertext
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();

    if letters.is_empty() {
        println!("{}", "No alphabetic characters to analyze.".red());
        return;
    }

    // Calculate chi-squared for each shift
    let mut results: Vec<(u8, f64, String)> = Vec::new();

    for shift in 0..26 {
        let chi_sq = chi_squared_for_shift(&letters, shift as i8);
        let decrypted = caesar::decrypt(ciphertext, shift);
        results.push((shift, chi_sq, decrypted));
    }

    // Sort by chi-squared (lower is better match to English)
    results.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

    if show_all {
        println!("{:>6} {:>12} {}", "Shift", "Chi-squared", "Decrypted Text");
        println!("{}", "-".repeat(60));

        for (shift, chi_sq, decrypted) in &results {
            let preview: String = decrypted.chars().take(40).collect();
            let chi_str = format!("{:.2}", chi_sq);

            if *shift == results[0].0 {
                println!(
                    "{:>6} {:>12} {} {}",
                    shift.to_string().green().bold(),
                    chi_str.green(),
                    preview.green(),
                    "← BEST".green().bold()
                );
            } else {
                println!("{:>6} {:>12} {}", shift, chi_str, preview);
            }
        }
    } else {
        // Show only top 3 guesses
        println!("{}", "Top 3 Most Likely Decryptions:".cyan());
        println!();

        for (i, (shift, chi_sq, decrypted)) in results.iter().take(3).enumerate() {
            let rank = match i {
                0 => "1st".green().bold(),
                1 => "2nd".yellow(),
                _ => "3rd".white(),
            };

            println!(
                "{} {} (shift={}, χ²={:.2})",
                rank,
                "guess".white(),
                shift,
                chi_sq
            );
            println!("    {}", decrypted.chars().take(60).collect::<String>().cyan());
            println!();
        }
    }

    let (best_shift, _, _) = &results[0];
    println!();
    println!(
        "{} cipher decrypt caesar \"{}\" --shift {}",
        "To decrypt:".yellow(),
        ciphertext.chars().take(20).collect::<String>() + "...",
        best_shift
    );
}

/// Get the most likely shift for Caesar cipher
pub fn find_best_shift(ciphertext: &str) -> u8 {
    let letters: String = ciphertext
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect();

    let mut best_shift = 0;
    let mut best_chi_sq = f64::MAX;

    for shift in 0..26 {
        let chi_sq = chi_squared_for_shift(&letters, shift as i8);
        if chi_sq < best_chi_sq {
            best_chi_sq = chi_sq;
            best_shift = shift;
        }
    }

    best_shift
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ciphers::caesar;

    #[test]
    fn test_crack_known_shift() {
        let plaintext = "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG";
        let encrypted = caesar::encrypt(plaintext, 7);
        let found_shift = find_best_shift(&encrypted);
        assert_eq!(found_shift, 7);
    }
}
