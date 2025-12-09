/// Text statistics display
use colored::*;
use std::collections::HashSet;

/// Display comprehensive text statistics
pub fn display(text: &str) {
    println!("{}", "Text Statistics".cyan().bold());
    println!("{}", "=".repeat(50));
    println!();

    // Basic counts
    let total_chars = text.len();
    let letters: Vec<char> = text.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    let uppercase: Vec<char> = text.chars().filter(|c| c.is_ascii_uppercase()).collect();
    let lowercase: Vec<char> = text.chars().filter(|c| c.is_ascii_lowercase()).collect();
    let digits: Vec<char> = text.chars().filter(|c| c.is_ascii_digit()).collect();
    let whitespace: Vec<char> = text.chars().filter(|c| c.is_whitespace()).collect();
    let punctuation: Vec<char> = text.chars().filter(|c| c.is_ascii_punctuation()).collect();

    println!("{}", "Character Counts:".cyan());
    println!("  Total characters:    {:>6}", total_chars);
    println!("  Letters:             {:>6} ({:.1}%)", letters.len(), percent(letters.len(), total_chars));
    println!("    - Uppercase:       {:>6}", uppercase.len());
    println!("    - Lowercase:       {:>6}", lowercase.len());
    println!("  Digits:              {:>6} ({:.1}%)", digits.len(), percent(digits.len(), total_chars));
    println!("  Whitespace:          {:>6} ({:.1}%)", whitespace.len(), percent(whitespace.len(), total_chars));
    println!("  Punctuation:         {:>6} ({:.1}%)", punctuation.len(), percent(punctuation.len(), total_chars));

    // Unique characters
    let unique: HashSet<char> = text.chars().collect();
    let unique_letters: HashSet<char> = letters.iter().map(|c| c.to_ascii_uppercase()).collect();

    println!();
    println!("{}", "Unique Characters:".cyan());
    println!("  Total unique:        {:>6}", unique.len());
    println!("  Unique letters:      {:>6} (of 26)", unique_letters.len());

    // Words
    let words: Vec<&str> = text.split_whitespace().collect();
    println!();
    println!("{}", "Word Statistics:".cyan());
    println!("  Word count:          {:>6}", words.len());

    if !words.is_empty() {
        let avg_word_len: f64 = words.iter().map(|w| w.len()).sum::<usize>() as f64 / words.len() as f64;
        let max_word_len = words.iter().map(|w| w.len()).max().unwrap_or(0);
        let min_word_len = words.iter().map(|w| w.len()).min().unwrap_or(0);

        println!("  Average word length: {:>6.1}", avg_word_len);
        println!("  Longest word:        {:>6} chars", max_word_len);
        println!("  Shortest word:       {:>6} chars", min_word_len);
    }

    // Entropy calculation
    println!();
    println!("{}", "Information Theory:".cyan());
    let entropy = calculate_entropy(&letters);
    println!("  Shannon entropy:     {:>6.3} bits/char", entropy);
    println!("  Max possible:        {:>6.3} bits/char (log2(26))", 26f64.log2());
    println!("  Efficiency:          {:>6.1}%", (entropy / 26f64.log2()) * 100.0);

    // Pattern detection hints
    println!();
    println!("{}", "Pattern Hints:".cyan());

    if letters.is_empty() {
        println!("  No letters to analyze.");
        return;
    }

    // Check if all uppercase or all lowercase
    if uppercase.len() == letters.len() {
        println!("  {} All uppercase (common in classical ciphers)", "→".yellow());
    } else if lowercase.len() == letters.len() {
        println!("  {} All lowercase", "→".yellow());
    }

    // Check for only letters (no spaces preserved)
    if text.chars().all(|c| c.is_ascii_alphabetic()) {
        println!("  {} Only letters (spaces removed - common in ciphers)", "→".yellow());
    }

    // Check if evenly divisible lengths (might indicate block cipher)
    if letters.len() % 5 == 0 {
        println!("  {} Length divisible by 5 (possible 5-letter groups)", "→".yellow());
    }
    if letters.len() % 2 == 0 {
        println!("  {} Even length (required for Playfair)", "→".yellow());
    }
}

fn percent(part: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        (part as f64 / total as f64) * 100.0
    }
}

/// Calculate Shannon entropy of the text
fn calculate_entropy(letters: &[char]) -> f64 {
    if letters.is_empty() {
        return 0.0;
    }

    let total = letters.len() as f64;
    let mut counts = [0usize; 26];

    for &c in letters {
        let c = c.to_ascii_uppercase();
        if c.is_ascii_uppercase() {
            counts[(c as u8 - b'A') as usize] += 1;
        }
    }

    let mut entropy = 0.0;
    for &count in &counts {
        if count > 0 {
            let p = count as f64 / total;
            entropy -= p * p.log2();
        }
    }

    entropy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entropy_uniform() {
        // All same letter - zero entropy
        let text: Vec<char> = "AAAAAAAAAA".chars().collect();
        let entropy = calculate_entropy(&text);
        assert!(entropy < 0.001);
    }

    #[test]
    fn test_entropy_varied() {
        // All different letters - maximum entropy
        let text: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect();
        let entropy = calculate_entropy(&text);
        // Should be close to log2(26) ≈ 4.7
        assert!(entropy > 4.5 && entropy < 5.0);
    }
}
