mod cardgame;
use std::env;

use cardgame::{Deck, Card};
use rand::{seq::SliceRandom};

use crate::cardgame::{GoFishController};

fn snap() {
    let mut rng = rand::rng();
    let mut deck = Deck::default();
    deck.shuffle(&mut rng);

    // I want to write this so bad but it is not yet stable :sob:
    // for [left, right] in deck.iter().array_chunks() {

    // we can do this slightly funny thing instead though, btw clippy actually told me about this
    // after I wrote .chunks_exact(2)! so run cargo clippy it teaches you things!
    for [left, right] in deck.as_chunks().0 {
        println!("Pulled {left} and {right}");
        if Card::is_snap(&left, &right) {
            println!("Snap!");
            return;
        }
    }

    println!("No snap :(");
}

fn go_fish() {
    let mut rng = rand::rng();

    let mut go_fish_controller = GoFishController::new();
    go_fish_controller.play(&mut rng);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 && args[1] == "go-fish" {
        go_fish();
    }
    else {
        snap();
    }
}
