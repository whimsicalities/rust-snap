mod cardgame;
use std::env;

use cardgame::{Deck, Card};
use rand::{RngExt, seq::SliceRandom};

use crate::cardgame::Hand;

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
    let mut deck = Deck::default();
    deck.shuffle(&mut rng);

    let number_of_players = 3;

    // Draw the players' hands from the deck
    let mut player_hands: Vec<Hand> = Vec::with_capacity(number_of_players);
    for i in 0..number_of_players {
        let mut hand = Hand::new(format!("{}", i));
        hand.push(deck.draw(7));
        player_hands.push(hand);
        println!("{}", player_hands[i]);
    };
    
    let mut player_turn = 0;
    loop {
        loop {
            let player_hand = &player_hands[player_turn];
            if player_hand.is_empty() {
               println!("Player {player_turn} has no cards.");
                break;
            }
            let card_to_ask_for = player_hand.select_random_from_incomplete_set(&mut rng).unwrap();
            let card_number = card_to_ask_for.number();
            let player_to_ask = rng.random_range(0..number_of_players);
            println!("Player {player_turn} asks player {player_to_ask} for {card_number}");
            let target_hand = &mut player_hands[player_to_ask];
            let matching_cards = target_hand.take_matches(card_number);
            let number_of_matches = matching_cards.len();
            if number_of_matches > 0 {
                println!("Passed {number_of_matches} cards.");
                player_hands[player_turn].push(matching_cards);
                continue;
            } else {
                println!("Go fish. >:]");
                break;
            }
        }
        player_hands[player_turn].push(deck.draw(1));
        player_turn += 1;
        if player_turn == 3 {
            player_turn = 0;
        }
        let mut complete = true;
        for i in 0..number_of_players {
            let hand = &player_hands[i];
            if !hand.is_empty() {
                complete = false;
            }
        };
        if complete {
            break
        }
        println!("(Deck has {} cards remaining)", deck.len());
    }
    
    for hand in player_hands {
        println!("{}", hand);
    }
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
