

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;


fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut cur_pos : i32 = 50;
    let mut pswd : i32 = 0;

    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line = line_result?;
        let dir = &line[0..1];
        let mov : &i32 = &line[1..].parse().expect("need number!");
        for i in 0..*mov {
            if dir == "R" {cur_pos+=1;} else if dir == "L" {cur_pos -=1;}
            cur_pos = cur_pos % 100;
            if cur_pos < 0 { cur_pos += 100 }
            if cur_pos == 0 {pswd+=1;}
        }
        println!("{}, {}, {}, {}", dir, mov, cur_pos, pswd);
    }

    Ok(())
}
