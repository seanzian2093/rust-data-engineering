use clap::Parser;
/*
Package name cli_salad is defined in crates/cli-salad/Cargo.toml and Hyphen(-) is replaced with
underscore(_)
*/
use cli_salad::create_fruit_salad;

#[derive(Parser)]
#[clap(
    version = "1.0",
    author = "Sean Zhang <seanzhang1111@outlook.com>",
    about = "Number of fruits to include in the salad"
)]
struct Opts {
    #[clap(short, long)]
    number: usize,
}

// In package folder, run `cargo run -- --help` or `cargo run -- -n 5`
fn main() {
    let opts: Opts = Opts::parse();

    let num_fruits = opts.number;

    println!(
        "Created Fruit Salad with {} fruits: {:?}",
        num_fruits,
        create_fruit_salad(opts.number)
    );
}
