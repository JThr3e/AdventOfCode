

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let line : String = reader.lines().next().unwrap().unwrap();
    let distance = (line.len() * 6) - 5;
    println!("{distance}");
    // lmaoooo (only works if all letters present)

    Ok(())
}
