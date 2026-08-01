use std::fmt;

use crate::cardgame::Suit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    number: u8,
    suit: Suit,
}

impl Card {
    // nice method that explains what it does in the name :)
    pub fn is_snap(&self, other: &Self) -> bool {
        self.number == other.number
    }

    pub fn new(number: u8, suit: Suit) -> Self {
        Card { number, suit }
    }

    pub fn number(&self) -> u8 {
        self.number
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} of {}", self.number, self.suit)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_snap() {
        let a = Card {
            number: 1,
            suit: Suit::Hearts,
        };

        assert!(a.is_snap(&Card {
            number: 1,
            suit: Suit::Spades,
        }));

        assert!(!a.is_snap(&Card {
            number: 2,
            suit: Suit::Spades,
        }));
    }
}
