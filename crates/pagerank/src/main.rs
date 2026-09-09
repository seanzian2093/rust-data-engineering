// Importing the fill function from the textwrap crate to wrap text at 78 characters per line.
use textwrap::fill;

// The PageRank struct holds the damping factor and the number of iterations to run the algorithm.
struct PageRank {
    damping: f64,
    iterations: usize,
}

impl PageRank {
    fn new(damping: f64, iterations: usize) -> Self {
        Self {
            damping,
            iterations,
        }
    }

    // The rank function calculates and returns the PageRank for each node in the graph
    // i.e., PageRank algorithm
    fn rank(&self, graph: &[Vec<usize>]) -> Vec<f64> {
        // The number of nodes in the graph
        let n = graph.len();

        // Initial PageRank value for each node
        let mut ranks = vec![1.0 / (n as f64); n];

        // Iterates the specified number of times
        for _ in 0..self.iterations {
            // A new PageRank to hold the updated PageRank values
            let mut new_ranks = vec![0.0; n];

            // Iterates over each node and its edges in the graph
            for (node, edges) in graph.iter().enumerate() {
                // The amount of PageRank value this node contributes to its linked nodes
                let contribution = ranks[node] / (edges.len() as f64);

                // Distribute the PageRank value to the linked nodes
                for &edge in edges {
                    new_ranks[edge] += contribution;
                }
            }

            // Update the PageRank values using the damping factor
            for rank in &mut new_ranks {
                *rank = *rank * self.damping + (1.0 - self.damping) / (n as f64);
            }

            // Replace the old PageRank values with the new ones
            ranks = new_ranks;
        }

        // Return the final PageRank
        ranks
    }
}

fn main() {
    // The graph represents links between sports websites. Each index represents a website,
    // and the values in the vectors are the indexes of the websites they link to.
    let graph = vec![
        vec![1, 2], // ESPN index is 0, links to NFL, NBA
        vec![0],    // NFL index is 1, links to ESPN
        vec![0, 3], // NBA index is 2, links to ESPN, UFC
        vec![0],    // UFC index is 3, links to ESPN
        vec![0, 1], // MLB index is 4, links to ESPN, NFL
    ];

    // The names corresponding to the indexes of the websites.
    let names = ["ESPN", "NFL", "NBA", "UFC", "MLB"];

    // Initializes the PageRank struct - damping is pre-defined here
    let pagerank = PageRank::new(0.85, 100);

    // Calculates the PageRank values.
    let ranks = pagerank.rank(&graph);

    // Prints the PageRank values.
    for (i, rank) in ranks.iter().enumerate() {
        println!("The PageRank of {} is {}", names[i], rank);
    }

    // Explanation of how PageRank works.
    let explanation = "PageRank is a link analysis algorithm used by Google that uses the \
    hyperlink structure of the web to determine a quality ranking for each web page. It works by \
    counting the number and quality of links to a page to determine a rough estimate of how \
    important the website is.";

    // Prints the explanation wrapped at 78 characters per line.
    println!("{}", fill(explanation, 78));
}
