

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    // who needs what
    //let mut needs_list = HashMap::new(); 
    let mut defs = HashMap::new(); 
    let mut def_exprs = Vec::new(); 



    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line = line_result?;
        if line.contains("is at"){
            let ls: Vec<_> = line.split("is at").collect();
            let def = ls[0].trim();
            let val: Vec<_> = ls[1].trim().split(",").collect();
            defs.insert(def.to_string(), (val[0].parse::<i32>().unwrap(), val[1].parse::<i32>().unwrap()));
        } else if line.contains("is between"){
            let ls: Vec<_> = line.split("is between").collect();
            let def = ls[0].trim();
            let val = ls[1].trim();
            def_exprs.push((def.to_string(), val.to_string()));
            let needs: Vec<_> = val.split("and").collect();
            def_exprs.push((needs[0].trim().to_string(), format!("{} double {}", needs[1].trim(), def)));
            def_exprs.push((needs[1].trim().to_string(), format!("{} double {}", needs[0].trim(), def)));
        } else if line.contains("from"){
            let ls: Vec<_> = line.split("is").collect();
            let def = ls[0].trim();
            let val = ls[1].trim();
            def_exprs.push((def.to_string(), val.to_string()));
            let exprs: Vec<_> = val.split("from").collect();
            let pnt: Vec<_> = exprs[0].trim().split(",").collect();
            def_exprs.push((exprs[1].trim().to_string(), format!("{},{} from {} backwards", pnt[0].parse::<i32>().unwrap()*-1, pnt[1].parse::<i32>().unwrap()*-1, def)));
        }
    }

    for (def,(x,y)) in &defs {
        println!("{def} = {x},{y}");
    }

    for (def,expr) in &def_exprs {
        println!("{def} = {expr}");
    }

    let mut evald = 0;
    let mut found = false;
    let find = "X";
    let mut tries = 0;
    while evald < def_exprs.len() && tries < 30 {
        tries += 1;
        for (def,expr) in &def_exprs {
            if defs.contains_key(def) {
                //println!("{def} already evald");
                // already evald
                continue;
            } else {
                if expr.contains("and"){
                    let needs: Vec<_> = expr.split("and").collect();
                    if defs.contains_key(needs[0].trim()) && defs.contains_key(needs[1].trim()){
                        println!("{evald} AND evald {def}");
                        let x1 = defs[needs[0].trim()].0;
                        let y1 = defs[needs[0].trim()].1;
                        let x2 = defs[needs[1].trim()].0;
                        let y2 = defs[needs[1].trim()].1;
                        defs.insert(def.to_string() , (((x1+x2)/2), ((y1+y2)/2)));
                        evald+=1;
                        if def == find {
                            found = true;
                        }
                    }
                } else if expr.contains("from"){
                    let exprs: Vec<_> = expr.split("from").collect();
                    if defs.contains_key(exprs[1].trim()){
                        let val: Vec<_> = exprs[0].trim().split(",").collect();
                        println!("{evald} FROM evald {def}");
                        let x1 = defs[exprs[1].trim()].0;
                        let y1 = defs[exprs[1].trim()].1;
                        let x2 = val[0].parse::<i32>().unwrap();
                        let y2 = val[1].parse::<i32>().unwrap();
                        defs.insert(def.to_string() , (x1+x2, y1+y2));
                        evald+=1;
                        if def == find {
                            found = true;
                        }
                    }
                } else if expr.contains("double"){
                    let needs: Vec<_> = expr.split("double").collect();
                    if defs.contains_key(needs[0].trim()) && defs.contains_key(needs[1].trim()){
                        defs.insert(def.to_string() ,(0, 0));
                        evald+=1;
                        let x1 = defs[needs[0].trim()].0;
                        let y1 = defs[needs[0].trim()].1;
                        let x2 = defs[needs[1].trim()].0;
                        let y2 = defs[needs[1].trim()].1;
                        let x = ((x1-x2)*2) + x1;
                        let y = ((y1-y2)*2) + y1;
                        defs.insert(def.to_string() , (x,y));
                        if def == find {
                            found = true;
                        }
                    }

                }
            }
        }
    }
    //println!("found at: {},{}", defs["SHOVEL"].0, defs["SHOVEL"].1);
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    println!("UNEVAL'D");
    for (def,expr) in &def_exprs{
        if !defs.contains_key(def){
            println!("{def} = {expr}");
        }
    }

    Ok(())
}
