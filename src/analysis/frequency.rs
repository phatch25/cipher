/// Frequency analysis - count letter, bigram, and trigram frequencies
use colored::*;
use std::collections::HashMap;

/// English letter frequencies (percentage)
pub const ENGLISH_FREQUENCIES: [f64; 26] = [
    8.167,  // A
    1.492,  // B
    2.782,  // C
    4.253,  // D
    12.702, // E
    2.228,  // F
    2.015,  // G
    6.094,  // H
    6.966,  // I
    0.153,  // J
    0.772,  // K
    4.025,  // L
    2.406,  // M
    6.749,  // N
    7.507,  // O
    1.929,  // P
    0.095,  // Q
    5.987,  // R
    6.327,  // S
    9.056,  // T
    2.758,  // U
    0.978,  // V
    2.360,  // W
    0.150,  // X
    1.974,  // Y
    0.074,  // Z
];

/// Analyze text and display frequency data
pub fn analyze(text: &str, show_bigrams: bool, show_trigrams: bool) {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    if letters.is_empty() {
        println!("{}", "No alphabetic characters to analyze.".red());
        return;
    }

    // Letter frequency
    let mut letter_counts: HashMap<char, usize> = HashMap::new();
    for &c in &letters {
        *letter_counts.entry(c).or_insert(0) += 1;
    }

    let total = letters.len() as f64;

    println!("{}", "Letter Frequency Analysis".cyan().bold());
    println!("{}", "=".repeat(60));
    println!(
        "{:>6} {:>8} {:>10} {:>10} {}",
        "Letter".white().bold(),
        "Count".white().bold(),
        "Observed".white().bold(),
        "Expected".white().bold(),
        "Bar".white().bold()
    );
    println!("{}", "-".repeat(60));

    let mut sorted: Vec<_> = letter_counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    for (letter, count) in sorted {
        let observed = (*count as f64 / total) * 100.0;
        let expected = ENGLISH_FREQUENCIES[(*letter as u8 - b'A') as usize];
        let bar_len = (observed * 2.0) as usize;
        let bar = "█".repeat(bar_len);

        let obs_str = format!("{:.2}%", observed);
        let exp_str = format!("{:.2}%", expected);

        let color = if (observed - expected).abs() < 2.0 {
            "green"
        } else if (observed - expected).abs() < 5.0 {
            "yellow"
        } else {
            "red"
        };

        match color {
            "green" => println!("{:>6} {:>8} {:>10} {:>10} {}", letter, count, obs_str.green(), exp_str, bar.green()),
            "yellow" => println!("{:>6} {:>8} {:>10} {:>10} {}", letter, count, obs_str.yellow(), exp_str, bar.yellow()),
            _ => println!("{:>6} {:>8} {:>10} {:>10} {}", letter, count, obs_str.red(), exp_str, bar.red()),
        }
    }

    println!();
    println!("{} {}", "Total letters:".cyan(), letters.len());

    // Bigram frequency
    if show_bigrams {
        println!();
        println!("{}", "Bigram Frequency (top 15)".cyan().bold());
        println!("{}", "=".repeat(40));

        let mut bigram_counts: HashMap<String, usize> = HashMap::new();
        for window in letters.windows(2) {
            let bigram: String = window.iter().collect();
            *bigram_counts.entry(bigram).or_insert(0) += 1;
        }

        let mut sorted_bigrams: Vec<_> = bigram_counts.iter().collect();
        sorted_bigrams.sort_by(|a, b| b.1.cmp(a.1));

        for (bigram, count) in sorted_bigrams.iter().take(15) {
            let freq = (**count as f64 / (letters.len() - 1) as f64) * 100.0;
            println!("{:>6} {:>8} {:>8.2}%", bigram, count, freq);
        }
    }

    // Trigram frequency
    if show_trigrams {
        println!();
        println!("{}", "Trigram Frequency (top 15)".cyan().bold());
        println!("{}", "=".repeat(40));

        let mut trigram_counts: HashMap<String, usize> = HashMap::new();
        for window in letters.windows(3) {
            let trigram: String = window.iter().collect();
            *trigram_counts.entry(trigram).or_insert(0) += 1;
        }

        let mut sorted_trigrams: Vec<_> = trigram_counts.iter().collect();
        sorted_trigrams.sort_by(|a, b| b.1.cmp(a.1));

        for (trigram, count) in sorted_trigrams.iter().take(15) {
            let freq = (**count as f64 / (letters.len() - 2) as f64) * 100.0;
            println!("{:>6} {:>8} {:>8.2}%", trigram, count, freq);
        }
    }
}

/// Get letter frequencies as a vector
pub fn get_frequencies(text: &str) -> Vec<f64> {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    let total = letters.len() as f64;
    if total == 0.0 {
        return vec![0.0; 26];
    }

    let mut counts = [0usize; 26];
    for c in letters {
        counts[(c as u8 - b'A') as usize] += 1;
    }

    counts.iter().map(|&c| c as f64 / total * 100.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_frequencies() {
        let freq = get_frequencies("AAABBC");
        assert!((freq[0] - 50.0).abs() < 0.01); // A = 3/6 = 50%
        assert!((freq[1] - 33.33).abs() < 0.01); // B = 2/6 = 33.33%
        assert!((freq[2] - 16.67).abs() < 0.01); // C = 1/6 = 16.67%
    }
}
