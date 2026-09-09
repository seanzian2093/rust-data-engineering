use rand::rngs::ThreadRng;
// In rand version 0.10.x, the choose method for slices and arrays is provided by the IndexedRandom
// trait, which has replaced SliceRandom for this specific functionality.
// use rand::seq::SliceRandom;
use rand::seq::IndexedRandom;

use std::collections::HashSet;
fn generate_fruit() -> &'static str {
    let fruits = [
        "Apple",
        "Banana",
        "Cherry",
        "Date",
        "Elderberry",
        "Fig",
        "Grape",
        "Honeydew",
    ];

    let mut rng = ThreadRng::default();
    fruits.choose(&mut rng).unwrap()
}
fn main() {
    let mut fruit_set = HashSet::new();

    println!("Generating 100 random fruits...");
    for _ in 0..100 {
        fruit_set.insert(generate_fruit());
    }
    println!("Number of unique fruits generated: {}", fruit_set.len());
}
