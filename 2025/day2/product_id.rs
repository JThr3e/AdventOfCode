
use std::fs;
use std::io::{self};

fn main() -> io::Result<()> {
    let buffer = fs::read_to_string("input.txt")?;
    let id_ranges: Vec<&str> = buffer.split(',').collect();

    let mut invalid : i64 = 0;

    for range in id_ranges {
        let start_end: Vec<&str> = range.split('-').collect();
        let start : i64 = start_end[0].trim().parse().expect("invalid!");
        let end : i64 = start_end[1].trim().parse().expect("invalid!");
        for i in start..end { 
            let pid = i.to_string();
            let h1 = &pid[0..pid.len()/2];
            let h2 = &pid[pid.len()/2..];
            if h1==h2 {invalid += i;
            println!("{} => {}, {}, {}", pid, h1, h2, invalid);
            }
        }

    }

    Ok(())
}
