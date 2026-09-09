/*
BinaryHeap is a priority queue implemented as a max-heap, meaning the greatest element is always
popped first. It is backed by a contiguous vector layout to guarantee optimal performance
*/
use rand::rngs::ThreadRng;
use rand::seq::IndexedRandom;
use std::cmp::{Ord, Ordering};
use std::collections::BinaryHeap;

#[derive(Eq, PartialEq)]
enum Fruit {
    Fig,
    Other(String),
}

// We define Figs as the highest priority by implmenting Ord
impl Ord for Fruit {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Fruit::Fig, Fruit::Fig) => Ordering::Equal,
            (Fruit::Fig, Fruit::Other(_)) => Ordering::Greater,
            (Fruit::Other(_), Fruit::Fig) => Ordering::Less,
            (Fruit::Other(_), Fruit::Other(_)) => Ordering::Equal,
        }
    }
}

// PartialOrd is required for Ord
impl PartialOrd for Fruit {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn generate_fruit_salad() -> BinaryHeap<Fruit> {
    let mut rng = ThreadRng::default();
    let fruits = vec![
        "Apple", "Orange", "Pear", "Peach", "Banana", "Fig", "Fig", "Fig", "Fig",
    ];

    let mut fruit_salad = BinaryHeap::new();
    let mut figs_count = 0;
    while figs_count < 2 {
        let fruit = fruits.choose(&mut rng).unwrap();
        if *fruit == "Fig" {
            figs_count += 1;
            fruit_salad.push(Fruit::Fig);
        } else {
            fruit_salad.push(Fruit::Other(fruit.to_string()));
        }
    }

    fruit_salad
}

fn main() {
    let fruit_salad = generate_fruit_salad();
    println!("Random Fruit Salad with Two Servings of Figs:");
    for fruit in fruit_salad.into_sorted_vec() {
        match fruit {
            Fruit::Fig => println!("Fig"),
            Fruit::Other(fruit_name) => println!("Other: {}", fruit_name),
        }
    }
}
