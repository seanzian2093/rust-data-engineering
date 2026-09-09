// utilities for working with polars dataframes
//
use polars::prelude::*;

//read in a csv file
pub fn read_csv(path: &str) -> DataFrame {
    CsvReader::new(std::fs::File::open(path).unwrap())
        .finish()
        .unwrap()
}

//print "n" rows of a dataframe
pub fn print_df(df: &DataFrame, n: usize) {
    println!("{:?}", df.head(Some(n)));
}

//print the schema of a dataframe
pub fn print_schema(df: &DataFrame) {
    println!("{:?}", df.schema());
}

//print the shape of a dataframe
pub fn print_shape(df: &DataFrame) {
    println!("{:?}", df.shape());
}
