

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line = line_result?;
        println!("{}", line);
    }

    Ok(())
}
