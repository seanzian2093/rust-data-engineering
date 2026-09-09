/*
BTreeSet is similar to HashSet except that BTreeSet is ordered but HashSet is not
*/
use rand::rngs::ThreadRng;
use rand::seq::SliceRandom;
use std::collections::BTreeSet;

fn main() {
    let fruits = [
        "apple",
        "banana",
        "cherry",
        "date",
        "elderberry",
        "fig",
        "grape",
        "honeydew",
    ];

    let mut rng = ThreadRng::default();

    let amounts = [1, 3, 5, 7, 9];

    for amount in amounts.iter() {
        let mut fruit_set = BTreeSet::new();
        // let mut shuffled_fruits = fruits.clone();
        let mut shuffled_fruits = fruits;
        shuffled_fruits.shuffle(&mut rng);

        for fruit in shuffled_fruits {
            fruit_set.insert(fruit);
            if fruit_set.len() >= *amount {
                break;
            }
        }

        println!("{}: {:?}", amount, fruit_set);
    }
}
