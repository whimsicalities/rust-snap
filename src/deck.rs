use std::{
    fmt,
    ops::{Deref, DerefMut},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deck {
    cards: Vec<Card>,
}

impl IntoIterator for Deck {
    type Item = Card;

    type IntoIter = <Vec<Card> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.cards.into_iter()
    }
}

impl Deck {
    pub fn new() -> Self {
        // you know how many cards you are going to allocate so you can tell the Vec that up front :)
        let mut cards = Vec::with_capacity(52);
        for suit in SUITS {
            for number in 0..13 {
                cards.push(Card { number, suit });
            }
        }

        Self { cards }
    }

    #[allow(unused)]
    fn new_fancy() -> Self {
        // I would actually not write it like this but its useful to read some code like this
        // occasionally as some people really like to write in this style...
        let cards = SUITS
            // Iterate over SUITS by value so each item we get is of type Suit not &Suit
            // This is possible because the type is Copu
            .into_iter()
            // Flat map, this basically means we are going to create a new iterator
            // in this function, but we just want to iterate over it in the outer one
            // so its basically a nested loop but you get the inner loops values at
            // the top level if that makes sense?
            .flat_map(|suit| {
                // So we can iterate from 0 to 12 exactly, I personally prefer this style but its
                // totally just opinion
                //
                // The closure has to be marked as move because we want to move the value of suit
                // each time, this causes a copy to happen instead of a borrow, a borrow would be
                // invalid as it would outlive the scope of the current function and be forbidden.
                //
                // This is another reason why value semantics are nice :)
                (0..=12).map(move |number| Card { suit, number })
            })
            // This collects all of our cards into a Vec for us :)
            .collect();
        Self { cards }
    }
}

// Its nice to implement this when we have a constructor with no arguments
impl Default for Deck {
    fn default() -> Self {
        Self::new()
    }
}

// So we want a Deck to basically behave as a Vec<Card> but we want to be able to give it a nice
// constructor / hide its internals, Deref lets us do that! this also lets us do .shuffle on a deck
// directly :) we just need to tell it how this type should be viewed
//
// This is similar to Rust's as_ref trait which is for when a thing *can be viewed as* another type
// Deref is specifically for when your type *bascially is another one* i.e. we have one member that
// is a Vec<Card> we are a Vec<Card> really...
impl Deref for Deck {
    type Target = [Card];

    fn deref(&self) -> &Self::Target {
        // this is a common pattern you will see called a reborrow
        &self.cards[..]

        // self.cards.as_slice() is also valid here
    }
}

impl DerefMut for Deck {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cards[..]
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Suit {
    // enum members are PascalCase in Rust
    Hearts,
    Spades,
    Clubs,
    Diamonds,
}

// Constants are SHOUTING_SNAKE_CASE
// btw there are commond crates for iterating over enums as well, such as `strum`
const SUITS: [Suit; 4] = [Suit::Hearts, Suit::Spades, Suit::Clubs, Suit::Diamonds];

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Suit::Hearts => write!(f, "Hearts"),
            Suit::Spades => write!(f, "Spades"),
            Suit::Clubs => write!(f, "Clubs"),
            Suit::Diamonds => write!(f, "Diamonds"),
        }
    }
}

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
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} of {}", self.number, self.suit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_full_size_deck() {
        let deck = Deck::new();
        assert_eq!(deck.len(), 52);
    }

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
