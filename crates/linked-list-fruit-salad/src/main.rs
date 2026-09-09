/*
A Linkedlist is a doubly-linked list, which means that each element in the list has a pointer to the
next and the previous element
*/

use rand::rngs::ThreadRng;
use rand::seq::SliceRandom;
use std::collections::LinkedList;

fn main() {
    let mut fruit: LinkedList<&str> = LinkedList::new();
    fruit.push_back("Arbutus");
    fruit.push_back("Loquat");
    fruit.push_back("Strawberry Tree Berry");

    // Converting a Linkedlist to a Vec and back to a Linkedlist is not common
    let mut rng = ThreadRng::default();
    let mut fruit: Vec<_> = fruit.into_iter().collect();
    fruit.shuffle(&mut rng);

    // Convert back to Linkedlist
    let mut fruit: LinkedList<_> = fruit.into_iter().collect();

    // Add fruits to both ends after shuffling
    fruit.push_front("Pomegranate");
    fruit.push_back("Fig");
    fruit.push_back("Cherry");

    // Print the salad
    println!("Fruit Salad:");
    for (i, item) in fruit.iter().enumerate() {
        if i != fruit.len() - 1 {
            print!("{}, ", item);
        } else {
            println!("{}", item);
        }
    }
}
