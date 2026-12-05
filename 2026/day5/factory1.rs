

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashSet;

//"[bksp] [9] [2] [*5] [oct] [1->9] [0->3] [*9] [/2]"
//

fn bksp(s: String) -> String{
    if s.len() == 1 {
        return String::from("0");
    }
    let slice = &s[0..s.len()-1]; 
    return slice.to_string();
}

fn A(a: i32, s: String) -> String{
    if s == "0"{
        return a.to_string();
    }
    let astr = a.to_string();
    let result = format!("{s}{astr}");
    return result;
}

fn mulA(a: i32, s: String) -> String {
    let num: i32 = s.parse().unwrap();
    let result = num*a;
    return result.to_string();
}

fn divA(a: i32, s: String) -> String {
    let num: i32 = s.parse().unwrap();
    let result = num/a;
    return result.to_string();
}

fn oct(s: String) -> String {
    let num: i32 = s.parse().unwrap();
    let octal_str = format!("{:o}", num);
    return octal_str;
}

fn replace(a: i32, b: i32, s:String) -> String{
    let astr = a.to_string();
    let bstr = b.to_string();
    let updated = s.replace(&astr, &bstr); 
    return updated;
}



fn main() -> io::Result<()> {

    //"[bksp] [9] [2] [*5] [oct] [1->9] [0->3] [*9] [/2]"
    let bksp = |s| bksp(s);
    let A9 = |s| A(9, s);
    let A2 = |s| A(2, s);
    let mul5 = |s| mulA(5, s);
    let oct = |s| oct(s);
    let rep19 = |s| replace(1,9,s);
    let rep03 = |s| replace(0,3,s);
    let mul9 = |s| mulA(9,s);
    let div2 = |s| divA(2,s);
    let nothing = |s| s;

    let ops: Vec<fn(String) -> String> = vec![
        bksp, A9, A2, mul5, oct, rep19, rep03, mul9, div2, nothing
    ];

    let mut nums = HashSet::new();
    let zero = String::from("0"); 
    // brute force lazy lazy
    for i in 0..ops.len(){
        for j in 0..ops.len(){
            for k in 0..ops.len(){
                let result = ops[i](ops[j](ops[k](zero.clone())));
                nums.insert(result);
                //println!("{result}");
            }
        }
    }
    let mut total = 0;
    for num in nums {
        let numi: i32 = num.parse().unwrap();
        println!("{num}");
        total += numi;
    }
    println!("{total}");
    Ok(())
}
