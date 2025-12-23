# Cipher

A classical cryptography toolkit for exploring ciphers, codebreaking, and secret messages.

```
   ██████╗██╗██████╗ ██╗  ██╗███████╗██████╗
  ██╔════╝██║██╔══██╗██║  ██║██╔════╝██╔══██╗
  ██║     ██║██████╔╝███████║█████╗  ██████╔╝
  ██║     ██║██╔═══╝ ██╔══██║██╔══╝  ██╔══██╗
  ╚██████╗██║██║     ██║  ██║███████╗██║  ██║
   ╚═════╝╚═╝╚═╝     ╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝
```

## Overview

Cipher is a command-line toolkit that implements classical cryptographic algorithms, from ancient substitution ciphers to WWII's Enigma machine. It provides encryption, decryption, cryptanalysis tools, and automatic cipher cracking capabilities. Perfect for learning cryptography, solving puzzles, or exploring the history of secret communication.

## Features

### Encryption/Decryption
- **Caesar Cipher** - Shift-based substitution
- **ROT13** - Self-inverse Caesar with shift of 13
- **Atbash** - Reverse alphabet substitution
- **Affine Cipher** - Mathematical substitution (ax + b mod 26)
- **Vigenere Cipher** - Polyalphabetic substitution with keyword
- **Beaufort Cipher** - Reciprocal Vigenere variant
- **Playfair Cipher** - Digraph substitution using 5x5 grid
- **Rail Fence** - Zigzag transposition cipher
- **Columnar Transposition** - Column-based reordering
- **Enigma Machine** - Full WWII German cipher machine simulation
- **One-Time Pad** - Theoretically unbreakable encryption

### Encoding/Decoding
- Base64
- Morse Code
- Binary (ASCII)
- Hexadecimal
- NATO Phonetic Alphabet

### Cryptanalysis
- **Frequency Analysis** - Letter, bigram, and trigram frequencies
- **Index of Coincidence** - Detect polyalphabetic ciphers
- **Kasiski Examination** - Find Vigenere key length
- **Chi-Squared Test** - Compare against English frequency distribution

### Automatic Cracking
- **Caesar Brute Force** - Try all 26 shifts
- **Vigenere Cracker** - Frequency-based key recovery
- **Affine Cracker** - Test all valid key combinations

### Key Generation
- Random Vigenere keys
- One-Time Pad keys
- Enigma machine settings
- Substitution alphabets

## Installation

```bash
cd cipher
cargo build --release
```

The binary will be available at `./target/release/cipher`.

## Usage

### Encryption

```bash
# Caesar cipher with shift of 3
cipher encrypt caesar "HELLO WORLD" --shift 3
# Output: KHOOR ZRUOG

# ROT13 (self-inverse)
cipher encrypt rot13 "HELLO"
# Output: URYYB

# Vigenere with keyword
cipher encrypt vigenere "ATTACK AT DAWN" --key "LEMON"
# Output: LXFOPV EF RNHR

# Enigma machine
cipher encrypt enigma "HELLO" --rotors "I,II,III" --reflector B --positions "A,A,Z"

# One-Time Pad
cipher encrypt otp "SECRET MESSAGE" --key "RANDOMKEYTEXT"
```

### Decryption

```bash
# Caesar decryption
cipher decrypt caesar "KHOOR ZRUOG" --shift 3
# Output: HELLO WORLD

# Vigenere decryption
cipher decrypt vigenere "LXFOPV EF RNHR" --key "LEMON"
# Output: ATTACK AT DAWN
```

### Encoding

```bash
# Morse code
cipher encode morse "SOS"
# Output: ... --- ...

# Base64
cipher encode base64 "Hello, World!"

# NATO phonetic
cipher encode nato "ABC"
# Output: Alpha Bravo Charlie
```

### Decoding

```bash
cipher decode morse "... --- ..."
# Output: SOS

cipher decode base64 "SGVsbG8sIFdvcmxkIQ=="
# Output: Hello, World!
```

### Analysis

```bash
# Frequency analysis
cipher analyze frequency "THE QUICK BROWN FOX" --bigrams --trigrams

# Index of Coincidence
cipher analyze ioc "ENCRYPTED TEXT HERE"

# Kasiski examination for Vigenere
cipher analyze kasiski "CIPHERTEXT"

# Chi-squared test
cipher analyze chi-squared "SOME TEXT"
```

### Cracking

```bash
# Brute-force Caesar cipher
cipher crack caesar "KHOOR ZRUOG" --all

# Crack Vigenere with unknown key
cipher crack vigenere "ENCRYPTED MESSAGE" --max-key-len 10

# Crack Affine cipher
cipher crack affine "CIPHERTEXT"
```

### Key Generation

```bash
# Generate Vigenere key
cipher keygen vigenere --length 12

# Generate One-Time Pad key
cipher keygen otp --length 50

# Generate random Enigma settings
cipher keygen enigma

# Generate substitution alphabet
cipher keygen substitution
```

### Text Statistics

```bash
cipher stats "Analyze this text for basic statistics"
```

## Supported Ciphers

| Cipher | Type | Security | Historical Period |
|--------|------|----------|-------------------|
| Caesar | Substitution | Very Weak | Ancient Rome |
| Atbash | Substitution | Very Weak | Ancient Hebrew |
| Affine | Substitution | Weak | Classical |
| Vigenere | Polyalphabetic | Moderate | 16th Century |
| Playfair | Digraph | Moderate | 19th Century |
| Enigma | Electromechanical | Strong* | WWII |
| One-Time Pad | Stream | Perfect** | 20th Century |

\* Strong for its time, broken by Allies
\** Theoretically unbreakable with true random key

## Enigma Machine

The Enigma simulation includes:
- 5 rotor types (I, II, III, IV, V)
- 2 reflectors (B, C)
- Configurable ring settings
- Initial rotor positions
- Plugboard connections

```bash
cipher encrypt enigma "HELLO" \
  --rotors "I,II,III" \
  --reflector B \
  --rings "1,1,1" \
  --positions "A,A,A" \
  --plugboard "AB,CD,EF"
```

## Dependencies

- `clap` - Command-line argument parsing
- `colored` - Terminal output coloring
- `rand` - Random number generation

## License

MIT
