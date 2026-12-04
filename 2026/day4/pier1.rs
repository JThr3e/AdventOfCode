

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashMap;
use std::convert::TryInto;

fn calc_min_instr(barcode : &String) -> i32 {

    let size = barcode.len();
    let bar_char: Vec<char> = barcode.chars().collect();
    let mut min_instr = 0;
    for subsize in 1..size+1 {
        let mut letters = HashMap::new();
        let mut subsize_ok = true;
        min_instr = subsize;
        for i in 0..size {
            let letter_idx = i % subsize;
            let entry = letters.entry(letter_idx).or_insert(bar_char[i]);
            if (*entry != '?' && bar_char[i] != '?') && bar_char[i] != *entry{
                subsize_ok = false;
            }
            if *entry == '?' && bar_char[i] != '?'{
                *entry = bar_char[i];
            }
        }
        if subsize_ok {
            break;
        }
    }
    return min_instr.try_into().unwrap();
}

fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut total = 0;

    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line : String = line_result?;
        let instr = calc_min_instr(&line);
        total += instr;
        println!("{} - {} ", line, instr);
    }
    println!("{total}");

    Ok(())
}
