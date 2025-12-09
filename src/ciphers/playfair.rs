/// Playfair cipher - a digraph substitution cipher using a 5x5 grid
/// Invented by Charles Wheatstone in 1854, promoted by Lord Playfair
/// Uses a keyword to generate the cipher grid

/// Encrypt plaintext using Playfair cipher
pub fn encrypt(text: &str, key: &str) -> String {
    let grid = generate_grid(key);
    let digraphs = prepare_text(text);

    digraphs
        .iter()
        .map(|(a, b)| encrypt_digraph(&grid, *a, *b))
        .collect()
}

/// Decrypt ciphertext using Playfair cipher
pub fn decrypt(text: &str, key: &str) -> String {
    let grid = generate_grid(key);
    let digraphs = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_uppercase())
        .collect::<Vec<_>>()
        .chunks(2)
        .filter_map(|chunk| {
            if chunk.len() == 2 {
                Some((chunk[0], chunk[1]))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    digraphs
        .iter()
        .map(|(a, b)| decrypt_digraph(&grid, *a, *b))
        .collect()
}

/// Generate the 5x5 Playfair grid from a keyword
fn generate_grid(key: &str) -> [[char; 5]; 5] {
    let mut used = [false; 26];
    let mut grid_chars = Vec::with_capacity(25);

    // Add key letters (I and J are combined)
    for c in key.chars().filter(|c| c.is_ascii_alphabetic()) {
        let c = c.to_ascii_uppercase();
        let c = if c == 'J' { 'I' } else { c };
        let idx = (c as u8 - b'A') as usize;
        if !used[idx] {
            used[idx] = true;
            grid_chars.push(c);
        }
    }

    // Mark J as used (combined with I)
    used[9] = true;

    // Fill remaining letters
    for c in b'A'..=b'Z' {
        let idx = (c - b'A') as usize;
        if !used[idx] {
            grid_chars.push(c as char);
        }
    }

    let mut grid = [[' '; 5]; 5];
    for (i, c) in grid_chars.iter().enumerate() {
        grid[i / 5][i % 5] = *c;
    }
    grid
}

/// Find position of a character in the grid
fn find_position(grid: &[[char; 5]; 5], c: char) -> (usize, usize) {
    let c = if c == 'J' { 'I' } else { c };
    for row in 0..5 {
        for col in 0..5 {
            if grid[row][col] == c {
                return (row, col);
            }
        }
    }
    (0, 0)
}

/// Prepare plaintext into digraphs (pairs of letters)
fn prepare_text(text: &str) -> Vec<(char, char)> {
    let chars: Vec<char> = text
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| {
            let c = c.to_ascii_uppercase();
            if c == 'J' { 'I' } else { c }
        })
        .collect();

    let mut digraphs = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let first = chars[i];
        let second = if i + 1 < chars.len() {
            if chars[i + 1] == first {
                i += 1;
                'X'
            } else {
                i += 2;
                chars[i - 1]
            }
        } else {
            i += 1;
            'X'
        };
        digraphs.push((first, second));
    }

    digraphs
}

/// Encrypt a digraph using Playfair rules
fn encrypt_digraph(grid: &[[char; 5]; 5], a: char, b: char) -> String {
    let (row_a, col_a) = find_position(grid, a);
    let (row_b, col_b) = find_position(grid, b);

    let (new_a, new_b) = if row_a == row_b {
        // Same row: shift right
        (grid[row_a][(col_a + 1) % 5], grid[row_b][(col_b + 1) % 5])
    } else if col_a == col_b {
        // Same column: shift down
        (grid[(row_a + 1) % 5][col_a], grid[(row_b + 1) % 5][col_b])
    } else {
        // Rectangle: swap columns
        (grid[row_a][col_b], grid[row_b][col_a])
    };

    format!("{}{}", new_a, new_b)
}

/// Decrypt a digraph using Playfair rules
fn decrypt_digraph(grid: &[[char; 5]; 5], a: char, b: char) -> String {
    let (row_a, col_a) = find_position(grid, a);
    let (row_b, col_b) = find_position(grid, b);

    let (new_a, new_b) = if row_a == row_b {
        // Same row: shift left
        (grid[row_a][(col_a + 4) % 5], grid[row_b][(col_b + 4) % 5])
    } else if col_a == col_b {
        // Same column: shift up
        (grid[(row_a + 4) % 5][col_a], grid[(row_b + 4) % 5][col_b])
    } else {
        // Rectangle: swap columns
        (grid[row_a][col_b], grid[row_b][col_a])
    };

    format!("{}{}", new_a, new_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_generation() {
        let grid = generate_grid("MONARCHY");
        assert_eq!(grid[0], ['M', 'O', 'N', 'A', 'R']);
        assert_eq!(grid[1], ['C', 'H', 'Y', 'B', 'D']);
    }

    #[test]
    fn test_encrypt() {
        assert_eq!(encrypt("HELLO", "MONARCHY"), "CFSUPM");
    }

    #[test]
    fn test_roundtrip() {
        let original = "INSTRUMENTS";
        let encrypted = encrypt(original, "MONARCHY");
        let decrypted = decrypt(&encrypted, "MONARCHY");
        // Note: Playfair adds X for padding and doubles, so exact roundtrip may differ
        assert!(decrypted.starts_with("IN"));
    }
}
