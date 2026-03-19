use gen_passphrase::dictionary::{BIP39_ENGLISH, BIP39_FRENCH};
use gen_passphrase::choose_random_word;
use rand::prelude::IndexedRandom;

const PASSPHRASE_COUNT: usize = 50;

fn main() {
    let word_count: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(8);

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

        println!("- {}  [{}]", words.join(" "), acronym);
    }

    eprintln!("\n--- Pick one of the {} passphrases above. Do not reveal your choice. ---", PASSPHRASE_COUNT);
}
