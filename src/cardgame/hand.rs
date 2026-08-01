use std::fmt;

use rand::{rngs::ThreadRng, seq::IndexedRandom};

use crate::cardgame::Card;

pub struct Hand {
    cards_by_number_incomplete: Vec<Vec<Card>>,
    complete_sets: u8,
    name: String
}

const NUMBER_OF_CARDS: u8 = 13; // all numbers that can appear on cards

impl Hand {
    pub fn new(name: String) -> Self {
        let cards_by_number_incomplete = vec![Vec::new(); NUMBER_OF_CARDS.into()];
        let complete_sets = 0;

        Self { cards_by_number_incomplete, complete_sets, name }
    }

    pub fn push(&mut self, cards: Vec<Card>) {
        for card in cards { // This takes ownership of cards
            let card_number: usize = card.number().into();
            let hand_segment = &mut self.cards_by_number_incomplete[card_number];
            hand_segment.push(card); // Copies card
        }

        // Check if we completed any sets
        for card_set in &mut self.cards_by_number_incomplete {
            if card_set.len() == 4 {
                // empty the set
                card_set.drain(..);
                self.complete_sets += 1;
            }
        }
    }

    pub fn select_random_from_incomplete_set(&self, rng: &mut ThreadRng) -> Option<&Card> {
        if self.is_empty() {
            return None;
        }
        loop {
            let card_number_segment_selection = match self.cards_by_number_incomplete.choose(rng) {
                Some(selection) => selection,
                None => panic!("Hand main array was unexpectedly empty"),
            };
            let card = card_number_segment_selection.choose(rng);
            if card.is_some() {
                return card;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        let mut empty = true;
        for cards_for_number in &self.cards_by_number_incomplete {
            empty = empty && cards_for_number.is_empty()
        }
        empty
    }

    /// Find and return any matches for the number, removing them from the hand
    pub fn take_matches(&mut self, number: u8) -> Vec<Card> {
        let usize_number: usize = number.into();
        let card_stack = &mut self.cards_by_number_incomplete[usize_number];
        // Remove all the cards from it
        let cards = card_stack.drain(..).collect();
        cards
    }

    pub fn complete_sets(&self) -> u8 {
        self.complete_sets
    }
}

impl fmt::Display for Hand {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut output: String = format!("\n----\nPlayer {}\nComplete sets: {}\nIncomplete sets: ", self.name, self.complete_sets());
        for card_set in &self.cards_by_number_incomplete {
            for card in card_set {
                output = format!("{}\n{}", output, card);
            }
        }
        write!(f, "{}\n----\n", output)
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;
    use crate::cardgame::{Suit};

    #[test]
    fn is_empty_before_adding_cards() {
        let mut hand = Hand::new(String::from("test"));
        assert_eq!(hand.is_empty(), true);
        let cards = vec![
            Card::new(1, Suit::Hearts),
        ];
        hand.push(cards);
    }

    #[test]
    fn hand_is_not_empty_after_adding_cards() {
        let mut hand = Hand::new(String::from("test"));
        let cards = vec![
            Card::new(1, Suit::Hearts),
        ];
        hand.push(cards);
        assert_eq!(hand.is_empty(), false);
    }

    #[test]
    fn select_random_returns_none_when_empty() {
        let hand = Hand::new(String::from("test"));
        let mut rng = rand::rng();
        let drawn = hand.select_random_from_incomplete_set(&mut rng);
        assert_eq!(drawn, None);
    }

    #[test]
    fn select_random_returns_card_from_hand_when_not_empty() {
        let mut hand = Hand::new(String::from("test"));
        let cards = vec![
            Card::new(1, Suit::Hearts),
        ];
        hand.push(cards);
        let mut rng = rand::rng();
        let drawn = hand.select_random_from_incomplete_set(&mut rng);
        assert_eq!(drawn.is_some(), true);
        assert_eq!(drawn.unwrap().number(), 1);
        assert_eq!(hand.is_empty(), false);
    }

    #[test]
    fn takes_matches() {
        let mut hand = Hand::new(String::from("test"));
        let cards = vec![
            Card::new(1, Suit::Hearts),
            Card::new(1, Suit::Diamonds),
            Card::new(2, Suit::Hearts),
        ];
        hand.push(cards);
        let matches = hand.take_matches(1);
        assert_eq!(matches.len(), 2);
        assert_eq!(hand.is_empty(), false);
    }

    #[test]
    fn takes_all_of_hand() {
        let mut hand = Hand::new(String::from("test"));
        let cards = vec![
            Card::new(1, Suit::Hearts),
            Card::new(1, Suit::Diamonds),
        ];
        hand.push(cards);
        let matches = hand.take_matches(1);
        assert_eq!(matches.len(), 2);
        assert_eq!(hand.is_empty(), true);
    }

    #[test]
    fn transfers_to_complete_set() {
        let mut hand = Hand::new(String::from("test"));
        let full_card_set = vec![
            Card::new(1, Suit::Hearts),
            Card::new(1, Suit::Spades),
            Card::new(1, Suit::Clubs),
            Card::new(1, Suit::Diamonds),
        ];
        hand.push(full_card_set);
        assert_eq!(hand.complete_sets(), 1);
    }
}