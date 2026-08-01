use std::fmt;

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
pub const SUITS: [Suit; 4] = [Suit::Hearts, Suit::Spades, Suit::Clubs, Suit::Diamonds];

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