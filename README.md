# space_passphrase

Random passphrase generator using English and French [BIP39](https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki) wordlists.
Each word is picked from a randomly chosen dictionary, producing a unique passphrase on every run.
Defaults to 8 words, the recommended length for a strong passphrase.

## Usage

```sh
# Default: 8 words, 50 passphrases
$ space_passphrase
- promener grace trick analyse fasciner veteran sembler laisser  [pgtafvsl]
- bougie cheval rocket arbitre flame hollow inspect citoyen  [bcrafhic]
...
- normatif alley mistake curatif donjon marble oxygen fémur  [namcdmof]

--- Choisissez l'une des 50 passphrases ci-dessus. Ne révélez pas votre choix. ---

# Custom word count
$ space_passphrase 5
- normatif alley mistake curatif photo  [namcp]
...
- humble carbon fleuve toast bridge  [hcftb]
```

### Acronym

Each line ends with an acronym in brackets — the first letter of each word in the passphrase. This serves as a lightweight mnemonic aid to help you remember your chosen passphrase.

### Why 50 passphrases?

The program generates 50 passphrases instead of one as a countermeasure against compromised terminals.
If an attacker gains access to your terminal history or captures a screenshot of the output, they see 50 equally valid candidates but cannot determine which one you actually chose.
This provides **plausible deniability** at generation time.

Note: this does **not** protect against keyloggers or clipboard sniffers, which would capture the passphrase when you type or paste it later.

## Dependencies

| Crate | Version | Role |
|-------|---------|------|
| [gen_passphrase](https://crates.io/crates/gen_passphrase) | 0.2.0 | Provides [BIP39](https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki) wordlists (English and French, 2048 words each) and word selection via `choose_random_word`. |
| [rand](https://crates.io/crates/rand) | 0.10.0 | Random dictionary selection for each word. Uses ChaCha12 (CSPRNG), seeded from OS entropy. The standard reference crate for randomness in Rust. |

No dependency makes any network call, file access, or system operation.
Everything runs in memory, offline.

## Security audit

Audit performed on the full dependency chain (March 2026).

### Attack surface

| Surface | Status | Detail |
|---------|--------|--------|
| Network | None | No network calls in the application or its dependencies. |
| Filesystem | None | No file read/write operations. |
| User input | Minimal | A single CLI argument (word count), parsed with `.parse::<usize>().ok()` — an invalid value is silently ignored and the default (8) is used. No injection possible. |
| Unsafe code | Confined | Zero `unsafe` in `space_passphrase` and `gen_passphrase`. The only `unsafe` blocks are in `nanorand` (system FFI calls to retrieve OS entropy: `getrandom(2)` on Linux) and in `rand` (thread-local access and CPU intrinsics). All are documented and justified. |

### Cryptographic quality

| Component | Algorithm | CSPRNG | Entropy source |
|-----------|-----------|--------|----------------|
| `rand` (dictionary and word selection) | ChaCha12 via `rand::rng()` | Yes | `getrandom(2)` syscall (Linux kernel entropy), automatic reseed every 64 KB |
| `gen_passphrase` (wordlists only) | N/A | N/A | Only used for its static [BIP39](https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki) wordlists, not for randomness |

- **Word selection**: for each word, `rand` picks a dictionary at random, then `gen_passphrase::choose_random_word` selects a word from it using `nanorand::ChaCha20` (CSPRNG with rejection sampling, no modulo bias).
- **Entropy per word**: each word is drawn from an effective pool of 4096 entries (2048 EN + 2048 FR), yielding ~12 bits of entropy per word. 8 words (default) = ~96 bits.
- **[BIP39](https://github.com/bitcoin/bips/blob/master/bip-0039.mediawiki) wordlists**: both dictionaries contain exactly 2048 words each, compliant with the BIP39 standard (source: official `bitcoin/bips` repository, commit `870c762`). They are immutable static arrays, not modifiable at runtime.

### Best practices

- **Do not redirect output to a log file**: the passphrase is printed to stdout. Avoid `space_passphrase > passphrase.txt` unless the file is properly protected (permissions, encryption).
- **Accented characters (French words)**: the French BIP39 wordlist contains accented characters (é, è, ê, ç, etc.). Some systems may cause issues with these: different Unicode normalizations (NFC vs NFD) can silently reject a password, some input fields strip or mangle non-ASCII characters, and non-French keyboards make them hard to type. If you plan to use your passphrase across diverse systems, consider skipping passphrases that contain accented words, or manually replacing accented characters with their ASCII equivalents.

### Conclusion

`space_passphrase` has a near-zero attack surface: no network, no files, a single trivial user input. The CSPRNG used (ChaCha12) is a reference algorithm, seeded from the Linux kernel entropy. The wordlists are standard and immutable. The application is safe for passphrase generation.
