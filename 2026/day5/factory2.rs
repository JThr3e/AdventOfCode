

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashSet;
use std::collections::HashMap;

//"[bksp] [9] [2] [*5] [oct] [1->9] [0->3] [*9] [/2]"
//

fn bksp(s: &String) -> String{
    if s.len() == 1 {
        return String::from("0");
    }
    let slice = &s[0..s.len()-1]; 
    return slice.to_string();
}

fn A(a: i32, s: &String) -> String{
    if s == "0"{
        return a.to_string();
    }
    let astr = a.to_string();
    let result = format!("{s}{astr}");
    return result;
}

fn mulA(a: i32, s: &String) -> String {
    let num: i32 = s.parse().unwrap();
    let result = num*a;
    return result.to_string();
}

fn divA(a: i32, s: &String) -> String {
    let num: i32 = s.parse().unwrap();
    let result = num/a;
    return result.to_string();
}

fn oct(s: &String) -> String {
    let num: i32 = s.parse().unwrap();
    let octal_str = format!("{:o}", num);
    return octal_str;
}

fn replace(a: i32, b: i32, s:&String) -> String{
    let astr = a.to_string();
    let bstr = b.to_string();
    let updated = s.replace(&astr, &bstr); 
    return updated;
}


fn gen_nums_rec(s : &String, op : fn(&String) -> String, ops:&Vec<fn(&String) -> String>, op_map: &mut HashMap<(String , usize), String>) -> io::Result<()>{
    let next_s = op(&s);
    if next_s.len() > 4{
        return Ok(());
    }
    op_map.insert(((*s.clone()).to_string(), (op as usize)), next_s.clone());
    for next_op in ops {
        if !op_map.contains_key(&(next_s.clone(), (*next_op) as usize)){
            gen_nums_rec(&next_s, *next_op, ops, op_map);
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {

    //"[bksp] [9] [2] [*5] [oct] [1->9] [0->3] [*9] [/2]"
    let bksp  : fn(&String) -> String = |s| bksp(s);
    let A9    : fn(&String) -> String = |s| A(9, s);
    let A2    : fn(&String) -> String = |s| A(2, s);
    let mul5  : fn(&String) -> String = |s| mulA(5, s);
    let oct   : fn(&String) -> String = |s| oct(s);
    let rep19 : fn(&String) -> String = |s| replace(1,9,s);
    let rep03 : fn(&String) -> String = |s| replace(0,3,s);
    let mul9  : fn(&String) -> String = |s| mulA(9,s);
    let div2  : fn(&String) -> String = |s| divA(2,s);
    let nothing : fn(&String) -> String = |s: &String| s.clone();

    let ops: Vec<fn(&_) -> String>  = vec![
        bksp, A9, A2, mul5, oct, rep19, rep03, mul9, div2, nothing
    ];

    let zero = String::from("0");
    let mut op_map = HashMap::new(); // map of (num, op) => num
    let mut nums = HashSet::new();

    gen_nums_rec(&zero, nothing, &ops, &mut op_map);
    let mut total = 0;
    for ((k,o),v) in op_map {
        let num: i32 = v.parse().unwrap();
        nums.insert(num);
    }

    for n in &nums {
        total += n;
    }

    println!("{total}");
    Ok(())
}
