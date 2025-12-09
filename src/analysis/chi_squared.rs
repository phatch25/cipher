/// Chi-squared analysis - compare text to expected English letter frequencies
use colored::*;
use super::frequency::ENGLISH_FREQUENCIES;

/// Analyze text using chi-squared test against English
pub fn analyze(text: &str) {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    if letters.is_empty() {
        println!("{}", "No alphabetic characters to analyze.".red());
        return;
    }

    let chi_sq = calculate_chi_squared(&letters);

    println!("{}", "Chi-Squared Analysis".cyan().bold());
    println!("{}", "=".repeat(50));
    println!();
    println!("{} {:.2}", "Chi-squared value:".white().bold(), format!("{:.2}", chi_sq).yellow().bold());
    println!();

    // Interpretation
    println!("{}", "Interpretation:".cyan());
    println!("  Lower values indicate better match to English.");
    println!();

    if chi_sq < 30.0 {
        println!("  {} Excellent match to English letter frequencies", "✓".green().bold());
        println!("    Likely plaintext or simple substitution cipher");
    } else if chi_sq < 50.0 {
        println!("  {} Good match to English", "~".yellow().bold());
        println!("    May be English with some noise or short sample");
    } else if chi_sq < 100.0 {
        println!("  {} Moderate deviation from English", "?".yellow().bold());
        println!("    Could be encrypted text or non-English");
    } else {
        println!("  {} Poor match to English", "✗".red().bold());
        println!("    Likely encrypted with polyalphabetic cipher");
    }

    println!();
    println!("{} {}", "Sample size:".cyan(), letters.len());

    // Show top deviations
    println!();
    println!("{}", "Largest Deviations from Expected:".cyan());

    let total = letters.len() as f64;
    let mut counts = [0usize; 26];
    for &c in &letters {
        counts[(c as u8 - b'A') as usize] += 1;
    }

    let mut deviations: Vec<(char, f64, f64, f64)> = Vec::new();
    for (i, &count) in counts.iter().enumerate() {
        let observed = (count as f64 / total) * 100.0;
        let expected = ENGLISH_FREQUENCIES[i];
        let deviation = (observed - expected).abs();
        deviations.push(((b'A' + i as u8) as char, observed, expected, deviation));
    }

    deviations.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());

    println!("{:>6} {:>10} {:>10} {:>10}", "Letter", "Observed", "Expected", "Deviation");
    println!("{}", "-".repeat(40));

    for (letter, observed, expected, deviation) in deviations.iter().take(5) {
        let dev_str = format!("{:.2}%", deviation);
        let dev_colored = if *deviation > 3.0 {
            dev_str.red()
        } else {
            dev_str.yellow()
        };
        println!(
            "{:>6} {:>10.2}% {:>10.2}% {:>10}",
            letter, observed, expected, dev_colored
        );
    }
}

/// Calculate chi-squared statistic comparing observed frequencies to English
pub fn calculate_chi_squared(letters: &[char]) -> f64 {
    let total = letters.len() as f64;
    if total == 0.0 {
        return f64::MAX;
    }

    let mut counts = [0usize; 26];
    for &c in letters {
        let idx = (c.to_ascii_uppercase() as u8 - b'A') as usize;
        if idx < 26 {
            counts[idx] += 1;
        }
    }

    let mut chi_sq = 0.0;
    for (i, &count) in counts.iter().enumerate() {
        let observed = count as f64;
        let expected = ENGLISH_FREQUENCIES[i] / 100.0 * total;
        if expected > 0.0 {
            chi_sq += (observed - expected).powi(2) / expected;
        }
    }

    chi_sq
}

/// Calculate chi-squared for text shifted by given amount (for Caesar cracking)
pub fn chi_squared_for_shift(text: &str, shift: i8) -> f64 {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| {
            let base = b'A';
            let offset = (c.to_ascii_uppercase() as u8 - base) as i8;
            let new_offset = ((offset - shift).rem_euclid(26)) as u8;
            (base + new_offset) as char
        })
        .collect();

    calculate_chi_squared(&letters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_english_text() {
        // Pangram has each letter roughly once - not typical English distribution
        let text: Vec<char> = "THEQUICKBROWNFOXJUMPSOVERTHELAZYDOG".chars().collect();
        let chi_sq = calculate_chi_squared(&text);
        // Chi-squared should be finite and positive
        assert!(chi_sq > 0.0 && chi_sq.is_finite());
    }

    #[test]
    fn test_uniform_distribution() {
        // Each letter appears once - very different from English
        let text: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect();
        let chi_sq = calculate_chi_squared(&text);
        // Should be higher than natural English
        assert!(chi_sq > 20.0);
    }
}
