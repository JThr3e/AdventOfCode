

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let line : String = reader.lines().next().unwrap().unwrap();
    let mut cur = 0;
    //println!("{}", line);
    for ch in line.chars() {
        //println!("{ch}");
        let id = match ch {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => -1
        };
        //println!("{id}");
        let mut jump = 0;
        if cur%6 >= id {
            println!("wrap");
            jump = 6-(cur%6)+id;
        } else {
            println!("nowrap");
            jump = id-(cur%6);
        }
        println!("{jump}");
        cur += jump;
    }
    println!("{cur}");


    Ok(())
}
