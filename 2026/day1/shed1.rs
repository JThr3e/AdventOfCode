

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut which_gizmos = HashMap::new();

    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line = line_result?;
        let gizmo = which_gizmos.entry(line).or_insert(0);
        *gizmo += 1;
        println!("{}", line);
    }
    
    

    Ok(())
}
