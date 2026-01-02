use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let num_bats = 12;

    let mut ans = 0;
    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line = line_result?;
        let mut MAX_JOLTs : String = "".to_string(); 
        let mut max_d = -1;
        let mut arg_max_d = 0;
        for i in 0..num_bats {
            for j in arg_max_d..line.len()-(num_bats-(i+1)){
                let d = &line[j..j+1].parse().expect("invalid!");
                if *d > max_d { max_d = *d; arg_max_d = j+1;}
            }
            MAX_JOLTs = MAX_JOLTs.to_owned() + &max_d.to_string();
            max_d = -1;
        }
        println!("{}", MAX_JOLTs);
        let MAX_JOLT : i64 = MAX_JOLTs.parse().expect("invalid!");
        ans += MAX_JOLT;
    }
    println!("{}", ans);
    Ok(())
}
