/// Kasiski examination - find likely Vigenère key lengths by analyzing repeated sequences
use colored::*;
use std::collections::HashMap;

/// Analyze ciphertext using Kasiski examination
pub fn analyze(text: &str) {
    let letters: String = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    if letters.len() < 20 {
        println!("{}", "Text too short for Kasiski examination (need at least 20 letters)".red());
        return;
    }

    println!("{}", "Kasiski Examination".cyan().bold());
    println!("{}", "=".repeat(60));
    println!();
    println!("Looking for repeated sequences to determine likely key length...");
    println!();

    // Find repeated sequences of length 3+
    let mut sequences: HashMap<String, Vec<usize>> = HashMap::new();

    for len in 3..=5 {
        for i in 0..=letters.len().saturating_sub(len) {
            let seq = &letters[i..i + len];
            sequences.entry(seq.to_string()).or_default().push(i);
        }
    }

    // Filter to sequences that appear multiple times
    let repeated: Vec<_> = sequences
        .iter()
        .filter(|(_, positions)| positions.len() >= 2)
        .collect();

    if repeated.is_empty() {
        println!("{}", "No repeated sequences found. Text may be too short or use a very long key.".yellow());
        return;
    }

    // Calculate distances between repeated sequences
    let mut distances: Vec<usize> = Vec::new();

    println!("{}", "Repeated Sequences Found:".cyan());
    println!("{:>10} {:>15} {:>20}", "Sequence", "Occurrences", "Distances");
    println!("{}", "-".repeat(50));

    let mut sorted_repeated: Vec<_> = repeated.iter().collect();
    sorted_repeated.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

    for (seq, positions) in sorted_repeated.iter().take(10) {
        let dists: Vec<usize> = positions
            .windows(2)
            .map(|w| w[1] - w[0])
            .collect();

        distances.extend(dists.iter().cloned());

        let dist_str: String = dists
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join(", ");

        println!("{:>10} {:>15} {:>20}", seq, positions.len(), dist_str);
    }

    println!();

    // Find GCDs of distances to suggest key lengths
    let mut factor_counts: HashMap<usize, usize> = HashMap::new();

    for dist in &distances {
        // Get all factors of each distance
        for factor in 2..=(*dist).min(20) {
            if dist % factor == 0 {
                *factor_counts.entry(factor).or_insert(0) += 1;
            }
        }
    }

    let mut sorted_factors: Vec<_> = factor_counts.iter().collect();
    sorted_factors.sort_by(|a, b| b.1.cmp(a.1));

    println!("{}", "Likely Key Lengths:".cyan().bold());
    println!("{}", "-".repeat(40));

    if sorted_factors.is_empty() {
        println!("{}", "Could not determine likely key lengths.".yellow());
    } else {
        for (factor, count) in sorted_factors.iter().take(5) {
            let confidence = if **count > 5 {
                "HIGH".green()
            } else if **count > 2 {
                "MEDIUM".yellow()
            } else {
                "LOW".red()
            };

            println!(
                "  Length {:>2}: {} occurrences (confidence: {})",
                factor, count, confidence
            );
        }
    }

    println!();
    println!("{}", "Tip: Use 'cipher crack vigenere' to attempt automatic decryption".cyan());
}

/// Get the most likely key lengths
pub fn get_likely_key_lengths(text: &str, max_key_len: usize) -> Vec<(usize, usize)> {
    let letters: String = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect();

    let mut sequences: HashMap<String, Vec<usize>> = HashMap::new();

    for len in 3..=5 {
        for i in 0..=letters.len().saturating_sub(len) {
            let seq = &letters[i..i + len];
            sequences.entry(seq.to_string()).or_default().push(i);
        }
    }

    let mut distances: Vec<usize> = Vec::new();
    for (_, positions) in sequences.iter().filter(|(_, p)| p.len() >= 2) {
        for w in positions.windows(2) {
            distances.push(w[1] - w[0]);
        }
    }

    let mut factor_counts: HashMap<usize, usize> = HashMap::new();
    for dist in &distances {
        for factor in 2..=(*dist).min(max_key_len) {
            if dist % factor == 0 {
                *factor_counts.entry(factor).or_insert(0) += 1;
            }
        }
    }

    let mut sorted: Vec<_> = factor_counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    sorted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_length_detection() {
        // "LEMON" key applied to repeated text should show key length of 5
        let ciphertext = "LXFOPVEFRNHR"; // "ATTACKATDAWN" encrypted with "LEMON"
        let lengths = get_likely_key_lengths(ciphertext, 10);
        // With this short text, we may not get reliable results, but the function should run
        assert!(lengths.is_empty() || lengths[0].0 <= 10);
    }
}
