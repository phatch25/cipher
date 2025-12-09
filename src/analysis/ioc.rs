/// Index of Coincidence - statistical measure for detecting cipher types
use colored::*;

/// English IoC is approximately 0.0667
pub const ENGLISH_IOC: f64 = 0.0667;
/// Random text IoC is approximately 0.0385
pub const RANDOM_IOC: f64 = 0.0385;

/// Calculate and display Index of Coincidence
pub fn analyze(text: &str) {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    if letters.len() < 2 {
        println!("{}", "Not enough text to calculate IoC".red());
        return;
    }

    let ioc = calculate_ioc(&letters);

    println!("{}", "Index of Coincidence Analysis".cyan().bold());
    println!("{}", "=".repeat(50));
    println!();
    println!("{} {:.6}", "Calculated IoC:".white().bold(), format!("{:.6}", ioc).yellow().bold());
    println!();
    println!("{}", "Reference Values:".cyan());
    println!("  English text:    ~{:.4}", ENGLISH_IOC);
    println!("  Random/polyalph: ~{:.4}", RANDOM_IOC);
    println!();

    // Interpretation
    println!("{}", "Interpretation:".cyan());
    if ioc > 0.060 {
        println!("  {} The text likely uses a {}", "→".green(), "monoalphabetic cipher".green().bold());
        println!("    (e.g., Caesar, Atbash, simple substitution)");
    } else if ioc > 0.045 {
        println!("  {} The text may use a {} with a short key", "→".yellow(), "polyalphabetic cipher".yellow().bold());
        println!("    (e.g., Vigenère with key length 2-5)");
    } else {
        println!("  {} The text likely uses a {}", "→".red(), "polyalphabetic cipher".red().bold());
        println!("    (e.g., Vigenère with longer key, or more complex cipher)");
    }

    println!();
    println!("{} {}", "Sample size:".cyan(), letters.len());
}

/// Calculate Index of Coincidence
pub fn calculate_ioc(letters: &[char]) -> f64 {
    let n = letters.len() as f64;
    if n < 2.0 {
        return 0.0;
    }

    let mut counts = [0f64; 26];
    for &c in letters {
        counts[(c as u8 - b'A') as usize] += 1.0;
    }

    let sum: f64 = counts.iter().map(|&f| f * (f - 1.0)).sum();
    sum / (n * (n - 1.0))
}

/// Calculate IoC for a subset of text (every nth letter starting at offset)
pub fn calculate_ioc_subset(text: &str, period: usize, offset: usize) -> f64 {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    let subset: Vec<char> = letters
        .iter()
        .skip(offset)
        .step_by(period)
        .copied()
        .collect();

    calculate_ioc(&subset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_english_text_ioc() {
        // Pangram has more uniform distribution, so IoC is lower
        let text = "THEQUICKBROWNFOXJUMPSOVERTHELAZYDOG";
        let letters: Vec<char> = text.chars().collect();
        let ioc = calculate_ioc(&letters);
        // IoC should be positive and less than 1
        assert!(ioc > 0.0 && ioc < 1.0);
    }

    #[test]
    fn test_repeated_letter_ioc() {
        // All same letter should have IoC of 1.0
        let letters: Vec<char> = "AAAAAAAAAA".chars().collect();
        let ioc = calculate_ioc(&letters);
        assert!((ioc - 1.0).abs() < 0.001);
    }
}
