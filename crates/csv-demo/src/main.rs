use std::{error::Error, io, process};

fn example() -> Result<(), Box<dyn Error>> {
    // Accept user input i.e., CSV file path, from `stdin`
    // Build the CSV reader and iterate over each record.
    let mut rdr = csv::Reader::from_reader(io::stdin());
    for result in rdr.records() {
        // The iterator yields Result<StringRecord, Error>, so we check the error here
        let record = result?;
        println!("{:?}", record);
    }
    Ok(())
}

fn main() {
    // cargo run < data/text.txt
    if let Err(err) = example() {
        println!("error running example: {}", err);
        process::exit(1);
    }
}
