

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
        //println!("{}", line);
    }

    let mut gizmo_vec: Vec<_> = which_gizmos.clone().into_iter().collect();
    gizmo_vec.sort_by(|giz,mo| giz.1.cmp(&mo.1));
    let max = gizmo_vec[0].0.parse::<i32>().unwrap()*gizmo_vec[1].0.parse::<i32>().unwrap()*gizmo_vec[2].0.parse::<i32>().unwrap();

    for (gizmo, num) in &which_gizmos {
        println!("{}: {}", gizmo, num);
    }

    println!("max: {}", max);
    
    

    Ok(())
}
