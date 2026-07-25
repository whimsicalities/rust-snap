mod deck;
use deck::{Card, Deck};
use rand::seq::SliceRandom;

fn main() {
    let mut rng = rand::rng();
    let mut deck = Deck::default();
    deck.shuffle(&mut rng);

    // I want to write this so bad but it is not yet stable :sob:
    // for [left, right] in deck.iter().array_chunks() {

    // we can do this slightly funny thing instead though, btw clippy actually told me about this
    // after I wrote .chunks_exact(2)! so run cargo clippy it teaches you things!
    let mut snapped = false;
    for [left, right] in deck.as_chunks().0 {
        println!("Pulled {left} and {right}");
        if Card::is_snap(&left, &right) {
            println!("Snap!");
            snapped = true;
            break;
        }
    }

    if !snapped {
        println!("No snap :(");
    }
}
