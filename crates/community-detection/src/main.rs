/*
This example demonstrates how to use directed graph to detect community,i.e., strongly connected
entities or components.
*/
use community_detection::TWITTER_USERNAMES;
use petgraph::algo::kosaraju_scc;
use petgraph::prelude::*;
use std::collections::HashMap;

fn main() {
    // Create a new directed graph
    let mut graph = DiGraph::<&str, &str>::new();

    // Create a HashMap to store node indices by user name
    let mut nodes = HashMap::new();

    // Iteration over the data to populate the graph
    for window in TWITTER_USERNAMES.windows(2) {
        // Data in TWITTER_USERNAMES is organized as[user1, user1's mention, user2, user2's mention,...]
        let user = window[0];
        let mention = window[1];

        // Add node to graph and HashMap
        // if not exist, create a new node, otherwise return a ref to the node
        let user_node = *nodes.entry(user).or_insert_with(|| graph.add_node(user));
        let mention_node = *nodes
            .entry(mention)
            .or_insert_with(|| graph.add_node(mention));

        // Add an edge to the graph between the user and mention
        graph.add_edge(user_node, mention_node, "retweets");
    }

    // Use Kosaraju's algorithm to detect strongly connected components
    let scc = kosaraju_scc(&graph);
    for component in scc {
        println!("{} nodes in community discovered", component.len());
        let usernames: Vec<&str> = component.iter().map(|&node| graph[node]).collect();
        println!("{:?}", usernames);
    }
}
