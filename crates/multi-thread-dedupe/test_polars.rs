use polars::prelude::*;

fn main() -> PolarsResult<()> {
    let s = Series::new("a".into(), &[1u64, 2, 3]);
    let col = Column::Series(s.into());
    let sum_series = col.sum()?;
    let sum_val: u64 = sum_series.u64()?.get(0).unwrap_or(0);
    println!("Sum: {}", sum_val);

    let b = Series::new("b".into(), &[true, false, true]);
    let b_col = Column::Series(b.into());
    let b_arr = b_col.bool()?;
    let count = b_arr.sum().unwrap_or(0);
    println!("Count: {}", count);
    
    Ok(())
}
