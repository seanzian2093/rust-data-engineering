use petgraph::Direction;
use petgraph::graph::{NodeIndex, UnGraph};
use std::fmt;

#[derive(Debug)]
struct Fighter {
    name: String,
}

impl Fighter {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

impl fmt::Display for Fighter {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

fn add_edge(graph: &mut UnGraph<&Fighter, f32>, nodes: &[NodeIndex], a: usize, b: usize) {
    graph.add_edge(nodes[a], nodes[b], 1.0);
}
fn main() {
    let mut graph = UnGraph::new_undirected();

    let fighters = [
        Fighter::new("Dustin Poirier"),
        Fighter::new("Khabib Nurmagomedov"),
        Fighter::new("Jose Aldo"),
        Fighter::new("Conor McGregor"),
        Fighter::new("Nate Diaz"),
    ];

    let fighter_nodes: Vec<NodeIndex> = fighters.iter().map(|f| graph.add_node(f)).collect();

    // Dustin vs. Khabib
    add_edge(&mut graph, &fighter_nodes, 0, 1);
    // Khabib vs. Conor
    add_edge(&mut graph, &fighter_nodes, 1, 3);
    // Conor vs. Dustin
    add_edge(&mut graph, &fighter_nodes, 3, 0);
    // Conor vs. Jose
    add_edge(&mut graph, &fighter_nodes, 3, 2);
    // Conor vs. Nate
    add_edge(&mut graph, &fighter_nodes, 3, 4);
    // Dustin vs. Nate
    add_edge(&mut graph, &fighter_nodes, 0, 4);
    // Jose vs. Nate
    add_edge(&mut graph, &fighter_nodes, 2, 4);

    for (i, &node) in fighter_nodes.iter().enumerate() {
        let name = &fighters[i].name;
        let degree = graph.edges_directed(node, Direction::Outgoing).count() as f32;
        let closeness = 1.0 / degree;
        println!("The closeness centrality of {} is {:2}", name, closeness);

        // Explain
        match name.as_str() {
            "Conor McGregor" => println!(
                "{} has lowest centrality because he has fought with all other fighters in the game",
                name
            ),

            "Dustin Poirier" | "Nate Diaz" => println!(
                "{} has a centrality of {:2}, implying they had less fights compared to Conor McGregor",
                name, closeness
            ),

            "Khabib Nurmagomedov" | "Jose Aldo" => println!(
                "{} has highest centrality of {:2} as they had fought with the least number of other fighters",
                name, closeness
            ),

            _ => {}
        }
        println!("--------------------");
    }
}
