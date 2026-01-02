
use std::fs;
use std::io::{self};
use std::collections::HashSet;

fn all_eq(strs : &Vec<&str>) -> bool {
    let eq = &strs[0];
    let mut result : bool = true;
    for s in &strs[1..]{
        result &= eq == s
    }
    return result;
}

fn main() -> io::Result<()> {
    let buffer = fs::read_to_string("input.txt")?;
    let id_ranges: Vec<&str> = buffer.split(',').collect();

    let mut invalid : i64 = 0;
    let mut invalid_ids: HashSet<String> = HashSet::new();

    for range in id_ranges {
        let start_end: Vec<&str> = range.split('-').collect();
        let start : i64 = start_end[0].trim().parse().expect("invalid!");
        let end : i64 = start_end[1].trim().parse().expect("invalid!");
        for i in start..end { 
            let pid = i.to_string();
            for split_size in 1..(pid.len()/2)+1{
                let mut split_strs : Vec<&str> = vec![];
                if pid.len()%split_size != 0 {continue;}
                for k in 0..(pid.len()/split_size){
                    split_strs.push(&pid[k*split_size..(k+1)*split_size])
                }
                if all_eq(&split_strs){
                    if !invalid_ids.contains(&pid) {
                        invalid_ids.insert(pid.clone());
                        invalid += i;
                        println!("{:?}", split_strs);
                        println!("{} => {}", pid, invalid);
                    }
                }
                
            }
        }
    }

    Ok(())
}
