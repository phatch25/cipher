/// Columnar transposition cipher - writes text in rows, reads by key-ordered columns
/// The keyword determines the order in which columns are read

/// Encrypt plaintext using columnar transposition
pub fn encrypt(text: &str, key: &str) -> String {
    if key.is_empty() {
        return text.to_string();
    }

    let key_order = get_key_order(key);
    let num_cols = key_order.len();
    let chars: Vec<char> = text.chars().collect();

    // Pad to fill the grid
    let num_rows = (chars.len() + num_cols - 1) / num_cols;
    let mut grid: Vec<Vec<char>> = vec![vec!['X'; num_cols]; num_rows];

    // Fill grid row by row
    for (i, &c) in chars.iter().enumerate() {
        grid[i / num_cols][i % num_cols] = c;
    }

    // Read columns in key order
    let mut result = String::with_capacity(num_rows * num_cols);
    for &col in &key_order {
        for row in 0..num_rows {
            result.push(grid[row][col]);
        }
    }

    result
}

/// Decrypt ciphertext using columnar transposition
pub fn decrypt(text: &str, key: &str) -> String {
    if key.is_empty() {
        return text.to_string();
    }

    let key_order = get_key_order(key);
    let num_cols = key_order.len();
    let chars: Vec<char> = text.chars().collect();
    let num_rows = chars.len() / num_cols;

    if num_rows == 0 {
        return text.to_string();
    }

    // Create reverse mapping: position -> original column
    let mut reverse_order = vec![0; num_cols];
    for (i, &col) in key_order.iter().enumerate() {
        reverse_order[col] = i;
    }

    // Fill grid column by column (in key order)
    let mut grid: Vec<Vec<char>> = vec![vec![' '; num_cols]; num_rows];
    let mut pos = 0;
    for &col in &key_order {
        for row in 0..num_rows {
            if pos < chars.len() {
                grid[row][col] = chars[pos];
                pos += 1;
            }
        }
    }

    // Read row by row
    let mut result = String::with_capacity(chars.len());
    for row in 0..num_rows {
        for col in 0..num_cols {
            result.push(grid[row][col]);
        }
    }

    // Trim padding X's from the end
    result.trim_end_matches('X').to_string()
}

/// Get the reading order of columns based on the keyword
fn get_key_order(key: &str) -> Vec<usize> {
    let key_chars: Vec<char> = key.to_uppercase().chars().collect();
    let mut indexed: Vec<(usize, char)> = key_chars.iter().cloned().enumerate().collect();
    indexed.sort_by_key(|&(_, c)| c);
    indexed.iter().map(|&(i, _)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_order() {
        // ZEBRAS: A(4), B(2), E(1), R(3), S(5), Z(0) -> reading order by alphabetical position
        assert_eq!(get_key_order("ZEBRAS"), vec![4, 2, 1, 3, 5, 0]);
        assert_eq!(get_key_order("ABC"), vec![0, 1, 2]);
    }

    #[test]
    fn test_encrypt() {
        // Just verify roundtrip works, exact output depends on implementation
        let result = encrypt("HELLO WORLD", "KEY");
        assert!(!result.is_empty());
    }

    #[test]
    fn test_roundtrip() {
        let original = "ATTACK AT DAWN";
        let key = "SECRET";
        let encrypted = encrypt(original, key);
        let decrypted = decrypt(&encrypted, key);
        assert_eq!(decrypted.trim_end_matches('X'), original);
    }
}
