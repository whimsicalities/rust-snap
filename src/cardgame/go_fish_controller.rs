use rand::{RngExt, rngs::ThreadRng};

use crate::cardgame::{Deck, Hand};

pub struct GoFishController {
    player_hands: Vec<Hand>,
    deck: Deck,
    can_be_played: bool,
}

impl GoFishController {
    pub fn new() -> Self {
        let deck = Deck::default();
        let player_hands = Vec::new();
        let can_be_played = true;
        GoFishController { player_hands, deck, can_be_played }
    }

    fn make_players(&mut self, number_of_players: usize) {
        for i in 0..number_of_players {
            let mut hand = Hand::new(format!("{}", i));
            hand.push(self.deck.draw(7));
            self.player_hands.push(hand);
        }
    }

    pub fn do_player_turn(&mut self, player_number: usize, number_of_players: usize, rng:  &mut ThreadRng) {
        loop {
            let player_hand = &self.player_hands[player_number];
            if player_hand.is_empty() {
            println!("Player {player_number} has no cards.");
                break;
            }
            let card_to_ask_for = player_hand.select_random_from_incomplete_set(rng).unwrap();
            let card_number = card_to_ask_for.number();
            let player_to_ask = rng.random_range(0..number_of_players);
            println!("Player {player_number} asks player {player_to_ask} for {card_number}");
            let target_hand = &mut self.player_hands[player_to_ask];
            let matching_cards = target_hand.take_matches(card_number);
            let number_of_matches = matching_cards.len();
            if number_of_matches > 0 {
                println!("Passed {number_of_matches} cards.");
                self.player_hands[player_number].push(matching_cards);
                continue;
            } else {
                println!("Go fish. >:]");
                break;
            }
        }
        self.player_hands[player_number].push(self.deck.draw(1));
    }

    pub fn play(&mut self, rng: &mut ThreadRng) -> bool {
        if !self.can_be_played {
            return false;
        }
        self.can_be_played = false;

        let number_of_players = 3;

        self.make_players(number_of_players);

        let mut player_turn = 0;
        loop {
            self.do_player_turn(player_turn, number_of_players, rng);
            player_turn += 1;
            if player_turn == 3 {
                player_turn = 0;
            }
            let mut complete = true;
            for i in 0..number_of_players {
                let hand = &self.player_hands[i];
                if !hand.is_empty() {
                    complete = false;
                }
            };
            if complete {
                break
            }
            println!("(Deck has {} cards remaining)", self.deck.len());
        }
        
        for hand in &self.player_hands {
            println!("{}", hand);
        }

        return true;
    }
}
