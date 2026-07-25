use std::process;

use rust_snap::{make_deck, shuffle_deck, Card};

fn make_shuffled_deck() -> Vec<Card> {
    let deck = make_deck();
    shuffle_deck(deck)
}

fn main() {
    let mut deck = make_shuffled_deck();
    loop {
        let card_left = deck.pop().unwrap();
        let card_right = deck.pop().unwrap();
        println!("Pulled {card_left} and {card_right}");
        if card_left.number == card_right.number {
            println!("Snap!");
            break;
        }
        if deck.len() <= 1 {
            println!("No snap :(");
            break;
        }
    }
    process::exit(0);
}
