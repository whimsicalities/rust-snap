use core::panic;
use std::{collections::HashMap, fmt};

use rand::{rngs::ThreadRng, seq::{IndexedRandom, IteratorRandom}};

use crate::cardgame::Card;

/// A go fish hand
pub struct Hand {
    /// Cards that are in the hand but not yet a complete set.
    /// Entries only exist if they contain at least one card.
    cards_by_number_incomplete: HashMap<u8, Vec<Card>>,
    complete_sets: u8,
    name: String
}

impl Hand {
    pub fn new(name: String) -> Self {
        let cards_by_number_incomplete = HashMap::new();
        let complete_sets = 0;

        Self { cards_by_number_incomplete, complete_sets, name }
    }

    pub fn push(&mut self, cards: Vec<Card>) {
        for card in cards { // This takes ownership of cards
            let card_number = card.number();
            let card_set = self.cards_by_number_incomplete.entry(card_number).or_insert(Vec::new());

            if card_set.len() == 3 { // Pushing this card would complete the set
                self.cards_by_number_incomplete.remove(&card_number);
                self.complete_sets += 1;
            } else {
                card_set.push(card); // Copies card
            }
        };
    }

    pub fn select_random_from_incomplete_set(&self, rng: &mut ThreadRng) -> Option<&Card> {
        if self.is_empty() {
            return None;
        }
        let incomplete_sets_iter = self.cards_by_number_incomplete.iter();
        let card_number_segment_selection = match incomplete_sets_iter.choose(rng) {
            Some(selection) => selection.1,
            None => panic!("Hand main array was unexpectedly empty"),
        };
        card_number_segment_selection.choose(rng)
    }

    /// Whether the hand is empty for the purposes of taking cards.
    /// Complete sets cannot be taken and thus don't count.
    pub fn is_empty(&self) -> bool {
        self.cards_by_number_incomplete.keys().len() == 0
    }

    /// Find and return any matches for the number, removing them from the hand
    pub fn take_matches(&mut self, number: u8) -> Vec<Card> {
        self.cards_by_number_incomplete.remove(&number).unwrap_or_default()
    }

    pub fn complete_sets(&self) -> u8 {
        self.complete_sets
    }
}

impl fmt::Display for Hand {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut output: String = format!("\n----\nPlayer {}\nComplete sets: {}\nIncomplete sets: ", self.name, self.complete_sets());
        let card_sets_iterator = self.cards_by_number_incomplete.iter();
        for (_, card_set) in card_sets_iterator {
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