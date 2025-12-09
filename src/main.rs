use clap::{Parser, Subcommand};
use colored::*;

mod ciphers;
mod analysis;
mod breaking;
mod encoding;
mod utils;

use ciphers::*;
use analysis::*;
use breaking::*;
use encoding::*;

#[derive(Parser)]
#[command(name = "cipher")]
#[command(author = "Claude <claude@anthropic.com>")]
#[command(version = "0.1.0")]
#[command(about = "A classical cryptography toolkit - encrypt, decrypt, analyze, and break codes")]
#[command(long_about = r#"
   ██████╗██╗██████╗ ██╗  ██╗███████╗██████╗
  ██╔════╝██║██╔══██╗██║  ██║██╔════╝██╔══██╗
  ██║     ██║██████╔╝███████║█████╗  ██████╔╝
  ██║     ██║██╔═══╝ ██╔══██║██╔══╝  ██╔══██╗
  ╚██████╗██║██║     ██║  ██║███████╗██║  ██║
   ╚═════╝╚═╝╚═╝     ╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝

A classical cryptography toolkit for exploring ciphers, codebreaking, and secret messages.

From ancient substitution ciphers to WWII's Enigma machine - encrypt, decrypt, analyze, and crack codes.
"#)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Encrypt plaintext using a cipher
    Encrypt {
        #[command(subcommand)]
        cipher: EncryptCipher,
    },
    /// Decrypt ciphertext using a cipher
    Decrypt {
        #[command(subcommand)]
        cipher: DecryptCipher,
    },
    /// Encode text using various encoding schemes
    Encode {
        #[command(subcommand)]
        encoding: EncodeType,
    },
    /// Decode text from various encoding schemes
    Decode {
        #[command(subcommand)]
        encoding: DecodeType,
    },
    /// Analyze ciphertext to help break it
    Analyze {
        #[command(subcommand)]
        analysis: AnalysisType,
    },
    /// Automatically crack/break ciphers
    Crack {
        #[command(subcommand)]
        cipher: CrackCipher,
    },
    /// Generate random keys for ciphers
    Keygen {
        #[command(subcommand)]
        cipher: KeygenCipher,
    },
    /// Display text statistics
    Stats {
        /// The text to analyze
        text: String,
    },
}

#[derive(Subcommand)]
enum EncryptCipher {
    /// Caesar cipher - shift each letter by N positions
    Caesar {
        /// The plaintext to encrypt
        text: String,
        /// Shift amount (1-25)
        #[arg(short, long, default_value = "3")]
        shift: u8,
    },
    /// ROT13 - Caesar cipher with shift of 13 (self-inverse)
    Rot13 {
        /// The text to encrypt/decrypt
        text: String,
    },
    /// Atbash cipher - reverse alphabet substitution
    Atbash {
        /// The text to encrypt
        text: String,
    },
    /// Affine cipher - mathematical substitution (ax + b mod 26)
    Affine {
        /// The plaintext to encrypt
        text: String,
        /// Multiplicative key (must be coprime to 26: 1,3,5,7,9,11,15,17,19,21,23,25)
        #[arg(short = 'a', long)]
        a: u8,
        /// Additive key (0-25)
        #[arg(short = 'b', long)]
        b: u8,
    },
    /// Vigenère cipher - polyalphabetic substitution with keyword
    Vigenere {
        /// The plaintext to encrypt
        text: String,
        /// The keyword
        #[arg(short, long)]
        key: String,
    },
    /// Beaufort cipher - reciprocal variant of Vigenère
    Beaufort {
        /// The plaintext to encrypt
        text: String,
        /// The keyword
        #[arg(short, long)]
        key: String,
    },
    /// Playfair cipher - digraph substitution using a 5x5 grid
    Playfair {
        /// The plaintext to encrypt
        text: String,
        /// The keyword for generating the grid
        #[arg(short, long)]
        key: String,
    },
    /// Rail Fence cipher - zigzag transposition
    RailFence {
        /// The plaintext to encrypt
        text: String,
        /// Number of rails (2 or more)
        #[arg(short, long, default_value = "3")]
        rails: usize,
    },
    /// Columnar transposition cipher
    Columnar {
        /// The plaintext to encrypt
        text: String,
        /// The keyword (determines column order)
        #[arg(short, long)]
        key: String,
    },
    /// Enigma machine - WWII German cipher machine
    Enigma {
        /// The plaintext to encrypt
        text: String,
        /// Rotors to use (e.g., "I,II,III")
        #[arg(short, long, default_value = "I,II,III")]
        rotors: String,
        /// Reflector type (B or C)
        #[arg(short = 'f', long, default_value = "B")]
        reflector: String,
        /// Ring settings (e.g., "1,1,1")
        #[arg(long, default_value = "1,1,1")]
        rings: String,
        /// Initial rotor positions (e.g., "A,A,A")
        #[arg(short, long, default_value = "A,A,A")]
        positions: String,
        /// Plugboard pairs (e.g., "AB,CD,EF")
        #[arg(long, default_value = "")]
        plugboard: String,
    },
    /// One-Time Pad - theoretically unbreakable
    Otp {
        /// The plaintext to encrypt
        text: String,
        /// The key (must be at least as long as the text)
        #[arg(short, long)]
        key: String,
    },
}

#[derive(Subcommand)]
enum DecryptCipher {
    /// Caesar cipher decryption
    Caesar {
        /// The ciphertext to decrypt
        text: String,
        /// Shift amount used for encryption
        #[arg(short, long, default_value = "3")]
        shift: u8,
    },
    /// ROT13 decryption (same as encryption)
    Rot13 {
        /// The text to decrypt
        text: String,
    },
    /// Atbash cipher decryption (same as encryption)
    Atbash {
        /// The text to decrypt
        text: String,
    },
    /// Affine cipher decryption
    Affine {
        /// The ciphertext to decrypt
        text: String,
        /// Multiplicative key used for encryption
        #[arg(short = 'a', long)]
        a: u8,
        /// Additive key used for encryption
        #[arg(short = 'b', long)]
        b: u8,
    },
    /// Vigenère cipher decryption
    Vigenere {
        /// The ciphertext to decrypt
        text: String,
        /// The keyword
        #[arg(short, long)]
        key: String,
    },
    /// Beaufort cipher decryption (same as encryption)
    Beaufort {
        /// The ciphertext to decrypt
        text: String,
        /// The keyword
        #[arg(short, long)]
        key: String,
    },
    /// Playfair cipher decryption
    Playfair {
        /// The ciphertext to decrypt
        text: String,
        /// The keyword
        #[arg(short, long)]
        key: String,
    },
    /// Rail Fence cipher decryption
    RailFence {
        /// The ciphertext to decrypt
        text: String,
        /// Number of rails
        #[arg(short, long, default_value = "3")]
        rails: usize,
    },
    /// Columnar transposition decryption
    Columnar {
        /// The ciphertext to decrypt
        text: String,
        /// The keyword
        #[arg(short, long)]
        key: String,
    },
    /// Enigma machine decryption
    Enigma {
        /// The ciphertext to decrypt
        text: String,
        /// Rotors used
        #[arg(short, long, default_value = "I,II,III")]
        rotors: String,
        /// Reflector type
        #[arg(short = 'f', long, default_value = "B")]
        reflector: String,
        /// Ring settings
        #[arg(long, default_value = "1,1,1")]
        rings: String,
        /// Initial rotor positions
        #[arg(short, long, default_value = "A,A,A")]
        positions: String,
        /// Plugboard pairs
        #[arg(long, default_value = "")]
        plugboard: String,
    },
    /// One-Time Pad decryption
    Otp {
        /// The ciphertext to decrypt
        text: String,
        /// The key
        #[arg(short, long)]
        key: String,
    },
}

#[derive(Subcommand)]
enum EncodeType {
    /// Base64 encoding
    Base64 {
        /// The text to encode
        text: String,
    },
    /// Morse code encoding
    Morse {
        /// The text to encode
        text: String,
    },
    /// Binary (ASCII) encoding
    Binary {
        /// The text to encode
        text: String,
    },
    /// Hexadecimal encoding
    Hex {
        /// The text to encode
        text: String,
    },
    /// NATO phonetic alphabet
    Nato {
        /// The text to encode
        text: String,
    },
}

#[derive(Subcommand)]
enum DecodeType {
    /// Base64 decoding
    Base64 {
        /// The encoded text
        text: String,
    },
    /// Morse code decoding
    Morse {
        /// The morse code (dots, dashes, spaces)
        text: String,
    },
    /// Binary to ASCII decoding
    Binary {
        /// The binary string
        text: String,
    },
    /// Hexadecimal decoding
    Hex {
        /// The hex string
        text: String,
    },
    /// NATO phonetic alphabet decoding
    Nato {
        /// The NATO phonetic text
        text: String,
    },
}

#[derive(Subcommand)]
enum AnalysisType {
    /// Frequency analysis - count letter frequencies
    Frequency {
        /// The text to analyze
        text: String,
        /// Show bigram frequencies too
        #[arg(long)]
        bigrams: bool,
        /// Show trigram frequencies too
        #[arg(long)]
        trigrams: bool,
    },
    /// Index of Coincidence - detect polyalphabetic ciphers
    Ioc {
        /// The ciphertext to analyze
        text: String,
    },
    /// Kasiski examination - find Vigenère key length
    Kasiski {
        /// The ciphertext to analyze
        text: String,
    },
    /// Chi-squared test against English
    ChiSquared {
        /// The text to analyze
        text: String,
    },
}

#[derive(Subcommand)]
enum CrackCipher {
    /// Brute-force Caesar cipher (try all 26 shifts)
    Caesar {
        /// The ciphertext to crack
        text: String,
        /// Show all results, not just the best guess
        #[arg(short, long)]
        all: bool,
    },
    /// Crack Vigenère cipher using frequency analysis
    Vigenere {
        /// The ciphertext to crack
        text: String,
        /// Maximum key length to try
        #[arg(short, long, default_value = "20")]
        max_key_len: usize,
    },
    /// Crack Affine cipher by trying all valid keys
    Affine {
        /// The ciphertext to crack
        text: String,
    },
}

#[derive(Subcommand)]
enum KeygenCipher {
    /// Generate a random key for Vigenère cipher
    Vigenere {
        /// Length of the key
        #[arg(short, long, default_value = "8")]
        length: usize,
    },
    /// Generate a random key for One-Time Pad
    Otp {
        /// Length of the key
        #[arg(short, long)]
        length: usize,
    },
    /// Generate random Enigma settings
    Enigma,
    /// Generate a random substitution alphabet
    Substitution,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Encrypt { cipher } => handle_encrypt(cipher),
        Commands::Decrypt { cipher } => handle_decrypt(cipher),
        Commands::Encode { encoding } => handle_encode(encoding),
        Commands::Decode { encoding } => handle_decode(encoding),
        Commands::Analyze { analysis } => handle_analyze(analysis),
        Commands::Crack { cipher } => handle_crack(cipher),
        Commands::Keygen { cipher } => handle_keygen(cipher),
        Commands::Stats { text } => handle_stats(&text),
    }
}

fn handle_encrypt(cipher: EncryptCipher) {
    match cipher {
        EncryptCipher::Caesar { text, shift } => {
            let result = caesar::encrypt(&text, shift);
            print_result("Caesar", &text, &result, &format!("shift={}", shift));
        }
        EncryptCipher::Rot13 { text } => {
            let result = caesar::encrypt(&text, 13);
            print_result("ROT13", &text, &result, "");
        }
        EncryptCipher::Atbash { text } => {
            let result = atbash::encrypt(&text);
            print_result("Atbash", &text, &result, "");
        }
        EncryptCipher::Affine { text, a, b } => {
            match affine::encrypt(&text, a, b) {
                Ok(result) => print_result("Affine", &text, &result, &format!("a={}, b={}", a, b)),
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
        EncryptCipher::Vigenere { text, key } => {
            let result = vigenere::encrypt(&text, &key);
            print_result("Vigenère", &text, &result, &format!("key=\"{}\"", key));
        }
        EncryptCipher::Beaufort { text, key } => {
            let result = beaufort::encrypt(&text, &key);
            print_result("Beaufort", &text, &result, &format!("key=\"{}\"", key));
        }
        EncryptCipher::Playfair { text, key } => {
            let result = playfair::encrypt(&text, &key);
            print_result("Playfair", &text, &result, &format!("key=\"{}\"", key));
        }
        EncryptCipher::RailFence { text, rails } => {
            let result = rail_fence::encrypt(&text, rails);
            print_result("Rail Fence", &text, &result, &format!("rails={}", rails));
        }
        EncryptCipher::Columnar { text, key } => {
            let result = columnar::encrypt(&text, &key);
            print_result("Columnar", &text, &result, &format!("key=\"{}\"", key));
        }
        EncryptCipher::Enigma { text, rotors, reflector, rings, positions, plugboard } => {
            match enigma::encrypt(&text, &rotors, &reflector, &rings, &positions, &plugboard) {
                Ok(result) => {
                    let params = format!("rotors={}, reflector={}", rotors, reflector);
                    print_result("Enigma", &text, &result, &params);
                }
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
        EncryptCipher::Otp { text, key } => {
            match otp::encrypt(&text, &key) {
                Ok(result) => print_result("One-Time Pad", &text, &result, ""),
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
    }
}

fn handle_decrypt(cipher: DecryptCipher) {
    match cipher {
        DecryptCipher::Caesar { text, shift } => {
            let result = caesar::decrypt(&text, shift);
            print_result("Caesar (decrypt)", &text, &result, &format!("shift={}", shift));
        }
        DecryptCipher::Rot13 { text } => {
            let result = caesar::decrypt(&text, 13);
            print_result("ROT13", &text, &result, "");
        }
        DecryptCipher::Atbash { text } => {
            let result = atbash::decrypt(&text);
            print_result("Atbash", &text, &result, "");
        }
        DecryptCipher::Affine { text, a, b } => {
            match affine::decrypt(&text, a, b) {
                Ok(result) => print_result("Affine (decrypt)", &text, &result, &format!("a={}, b={}", a, b)),
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
        DecryptCipher::Vigenere { text, key } => {
            let result = vigenere::decrypt(&text, &key);
            print_result("Vigenère (decrypt)", &text, &result, &format!("key=\"{}\"", key));
        }
        DecryptCipher::Beaufort { text, key } => {
            let result = beaufort::decrypt(&text, &key);
            print_result("Beaufort", &text, &result, &format!("key=\"{}\"", key));
        }
        DecryptCipher::Playfair { text, key } => {
            let result = playfair::decrypt(&text, &key);
            print_result("Playfair (decrypt)", &text, &result, &format!("key=\"{}\"", key));
        }
        DecryptCipher::RailFence { text, rails } => {
            let result = rail_fence::decrypt(&text, rails);
            print_result("Rail Fence (decrypt)", &text, &result, &format!("rails={}", rails));
        }
        DecryptCipher::Columnar { text, key } => {
            let result = columnar::decrypt(&text, &key);
            print_result("Columnar (decrypt)", &text, &result, &format!("key=\"{}\"", key));
        }
        DecryptCipher::Enigma { text, rotors, reflector, rings, positions, plugboard } => {
            match enigma::decrypt(&text, &rotors, &reflector, &rings, &positions, &plugboard) {
                Ok(result) => {
                    let params = format!("rotors={}, reflector={}", rotors, reflector);
                    print_result("Enigma (decrypt)", &text, &result, &params);
                }
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
        DecryptCipher::Otp { text, key } => {
            match otp::decrypt(&text, &key) {
                Ok(result) => print_result("One-Time Pad (decrypt)", &text, &result, ""),
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
    }
}

fn handle_encode(encoding: EncodeType) {
    match encoding {
        EncodeType::Base64 { text } => {
            let result = base64::encode(&text);
            print_encoding_result("Base64", &text, &result);
        }
        EncodeType::Morse { text } => {
            let result = morse::encode(&text);
            print_encoding_result("Morse", &text, &result);
        }
        EncodeType::Binary { text } => {
            let result = binary::encode(&text);
            print_encoding_result("Binary", &text, &result);
        }
        EncodeType::Hex { text } => {
            let result = hex::encode(&text);
            print_encoding_result("Hex", &text, &result);
        }
        EncodeType::Nato { text } => {
            let result = nato::encode(&text);
            print_encoding_result("NATO", &text, &result);
        }
    }
}

fn handle_decode(encoding: DecodeType) {
    match encoding {
        DecodeType::Base64 { text } => {
            match base64::decode(&text) {
                Ok(result) => print_encoding_result("Base64 (decode)", &text, &result),
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
        DecodeType::Morse { text } => {
            let result = morse::decode(&text);
            print_encoding_result("Morse (decode)", &text, &result);
        }
        DecodeType::Binary { text } => {
            match binary::decode(&text) {
                Ok(result) => print_encoding_result("Binary (decode)", &text, &result),
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
        DecodeType::Hex { text } => {
            match hex::decode(&text) {
                Ok(result) => print_encoding_result("Hex (decode)", &text, &result),
                Err(e) => eprintln!("{}: {}", "Error".red().bold(), e),
            }
        }
        DecodeType::Nato { text } => {
            let result = nato::decode(&text);
            print_encoding_result("NATO (decode)", &text, &result);
        }
    }
}

fn handle_analyze(analysis: AnalysisType) {
    match analysis {
        AnalysisType::Frequency { text, bigrams, trigrams } => {
            frequency::analyze(&text, bigrams, trigrams);
        }
        AnalysisType::Ioc { text } => {
            ioc::analyze(&text);
        }
        AnalysisType::Kasiski { text } => {
            kasiski::analyze(&text);
        }
        AnalysisType::ChiSquared { text } => {
            chi_squared::analyze(&text);
        }
    }
}

fn handle_crack(cipher: CrackCipher) {
    match cipher {
        CrackCipher::Caesar { text, all } => {
            caesar_crack::crack(&text, all);
        }
        CrackCipher::Vigenere { text, max_key_len } => {
            vigenere_crack::crack(&text, max_key_len);
        }
        CrackCipher::Affine { text } => {
            affine_crack::crack(&text);
        }
    }
}

fn handle_keygen(cipher: KeygenCipher) {
    match cipher {
        KeygenCipher::Vigenere { length } => {
            let key = keygen::vigenere_key(length);
            println!("{}: {}", "Generated Vigenère key".green().bold(), key.yellow());
        }
        KeygenCipher::Otp { length } => {
            let key = keygen::otp_key(length);
            println!("{}: {}", "Generated OTP key".green().bold(), key.yellow());
        }
        KeygenCipher::Enigma => {
            let settings = keygen::enigma_settings();
            println!("{}", "Generated Enigma settings:".green().bold());
            println!("  Rotors: {}", settings.0.yellow());
            println!("  Ring settings: {}", settings.1.yellow());
            println!("  Positions: {}", settings.2.yellow());
            println!("  Plugboard: {}", settings.3.yellow());
        }
        KeygenCipher::Substitution => {
            let alphabet = keygen::substitution_alphabet();
            println!("{}: {}", "Generated substitution alphabet".green().bold(), alphabet.yellow());
        }
    }
}

fn handle_stats(text: &str) {
    utils::stats::display(text);
}

fn print_result(cipher: &str, input: &str, output: &str, params: &str) {
    println!("{} {}", "Cipher:".cyan().bold(), cipher.white());
    if !params.is_empty() {
        println!("{} {}", "Params:".cyan().bold(), params.white());
    }
    println!("{} {}", "Input:".cyan().bold(), input.white());
    println!("{} {}", "Output:".green().bold(), output.yellow().bold());
}

fn print_encoding_result(encoding: &str, input: &str, output: &str) {
    println!("{} {}", "Encoding:".cyan().bold(), encoding.white());
    println!("{} {}", "Input:".cyan().bold(), input.white());
    println!("{} {}", "Output:".green().bold(), output.yellow().bold());
}
