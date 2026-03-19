use gen_passphrase::dictionary::{BIP39_ENGLISH, BIP39_FRENCH};
use gen_passphrase::choose_random_word;
use rand::prelude::IndexedRandom;
use rand::RngExt;
use std::io::{self, BufRead, Write};

const PASSPHRASE_COUNT: usize = 50;
const SPECIAL_CHARS: &[char] = &['!', '@', '#', '$', '%', '^', '&', '*', '-', '_', '+', '='];

fn ask(prompt: &str) -> bool {
    eprint!("{} [y/N] ", prompt);
    io::stderr().flush().unwrap();
    let mut input = String::new();
    io::stdin().lock().read_line(&mut input).unwrap();
    matches!(input.trim().to_lowercase().as_str(), "y" | "yes")
}

fn main() {
    let word_count: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(8);

    let add_numbers = ask("Add numbers?");
    let add_special = ask("Add special characters?");

    let dictionaries = [BIP39_ENGLISH, BIP39_FRENCH];
    let mut rng = rand::rng();

    for _ in 0..PASSPHRASE_COUNT {
        let words: Vec<&str> = (0..word_count)
            .map(|_| {
                let dict = dictionaries.choose(&mut rng).unwrap();
                choose_random_word(dict).unwrap()
            })
            .collect();

        let acronym: String = words.iter()
            .map(|w| w.chars().next().unwrap())
            .collect();

        let mut extras: Vec<String> = Vec::new();
        if add_numbers {
            extras.push(format!("{}", rng.random_range(0..100u32)));
        }
        if add_special {
            extras.push(SPECIAL_CHARS.choose(&mut rng).unwrap().to_string());
        }

        // Insert extras at random positions among the words
        let mut parts: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        for extra in extras {
            let pos = rng.random_range(0..=parts.len());
            parts.insert(pos, extra);
        }

        println!("- {}  [{}]", parts.join(" "), acronym);
    }

    eprintln!("\n--- Pick one of the {} passphrases above. Do not reveal your choice. ---", PASSPHRASE_COUNT);
}
