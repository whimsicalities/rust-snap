use std::fmt;

use rand::seq::SliceRandom;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Suit {
    HEARTS,
    SPADES,
    CLUBS,
    DIAMONDS,
}

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Suit::HEARTS => write!(f, "Hearts"),
            Suit::SPADES => write!(f, "Spades"),
            Suit::CLUBS => write!(f, "Clubs"),
            Suit::DIAMONDS => write!(f, "Diamonds")
        }
    }
}

#[derive(PartialEq, Eq)]
pub struct Card {
    pub number: u8,
    suit: Suit,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} of {}", self.number, self.suit)
    }
}

pub fn make_deck() -> Vec<Card> {
    let mut deck = Vec::new();
    let suits = [
        Suit::HEARTS, Suit::SPADES, Suit::CLUBS, Suit::DIAMONDS
        ];
    for number in 0..13 {
        for suit_borrowed in &suits {
            let suit = suit_borrowed.clone();
            deck.push(Card{number, suit});
        }
    }
    deck
}

pub fn shuffle_deck(mut deck: Vec<Card>) -> Vec<Card> {
    let mut rng = rand::rng();
    deck.shuffle(&mut rng);
    deck
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_full_size_deck() {
        let deck = make_deck();
        assert_eq!(deck.len(), 52);
    }
}