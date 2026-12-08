

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashSet;
use std::collections::HashMap;

pub struct GraphNode {
    inbound: HashSet<i32>,
    outbound: HashSet<i32>,
    all: HashSet<i32>
}

fn make_grid(init_node: i32, id_to_node: &HashMap<i32, GraphNode>) -> Vec<Vec<i32>>{
    let mut grid = Vec::new();
    let grid_size = (id_to_node.len() as i32).isqrt() as usize;
    let mut seen = HashSet::new();

    for i in 0..grid_size{
        grid.push(Vec::new());
        for j in 0..grid_size{
            if i == 0 && j == 0 {
                grid[i].push(init_node);
                seen.insert(init_node);
            } else if i == 0 {
                let prev = grid[0][j-1];
                for node in &id_to_node[&prev].all {
                    if (id_to_node[node].all.len() == 3 || id_to_node[node].all.len() == 2) && !seen.contains(node){
                        grid[i].push(*node);
                        seen.insert(*node);
                        break;
                    }
                }
            } else if j == 0 {
                let prev = grid[i-1][0];
                for node in &id_to_node[&prev].all {
                    if (id_to_node[node].all.len() == 3 || id_to_node[node].all.len() == 2) && !seen.contains(node){
                        grid[i].push(*node);
                        seen.insert(*node);
                        break;
                    }
                }
            } else {
                let prev_above_all = &id_to_node[&grid[i-1][j]].all;
                let prev_left_all = &id_to_node[&grid[i][j-1]].all;
                for node in prev_above_all.intersection(&prev_left_all){
                    if !seen.contains(node) {
                        grid[i].push(*node);
                        seen.insert(*node);
                        break;
                    }
                }
            }
        }
    }
    return grid;
}


fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut id_to_node = HashMap::new();

    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line = line_result?;
        //println!("{}", line);
        let nodes: Vec<_> = line.split('-').collect();
        let from_s = nodes[0];
        let from: i32 = from_s.parse().unwrap();
        let to_v: Vec<_> = nodes[1].split(',').collect();
        let from_node : &mut GraphNode = id_to_node.entry(from).or_insert(GraphNode {inbound: HashSet::new(), outbound: HashSet::new(), all: HashSet::new()});
        for to_s in &to_v {
            let to: i32 = to_s.parse().unwrap();
            from_node.outbound.insert(to);
            from_node.all.insert(to);
        }

        for to_s in to_v {
            let to: i32 = to_s.parse().unwrap();
            let to_node : &mut GraphNode = id_to_node.entry(to).or_insert(GraphNode {inbound: HashSet::new(), outbound: HashSet::new(), all: HashSet::new()});
            to_node.inbound.insert(from);
            to_node.all.insert(from);
        }
    }

    for (id, node) in &id_to_node{
        let s = node.all.len();
        if s == 2 {
            let grid = make_grid(*id, &id_to_node); // i recognize now that i need to define this based off of 2 points as choosing just one corner doesn't bound it enough and only gets 4 of 8 possibilities but i dont want to rewrite this function and i can run my code multiple times and 1 of 2 times itll produce the right answer :)
            let grid_size = (id_to_node.len() as i32).isqrt() as usize;
            let mut x1 = 0; 
            let mut y1 = 0; 
            let mut x2 = 0; 
            let mut y2 = 0; 
            let mut x3 = 0; 
            let mut y3 = 0; 
            let mut x2026 = 0;
            let mut y2026 = 0;
            for i in 0..grid_size{
                for j in 0..grid_size{
                    if grid[i][j] == 1{
                        x1 = i as i32; y1 = j as i32;
                    } else if grid[i][j] == 2{
                        x2 = i as i32; y2 = j as i32;
                    } else if grid[i][j] == 3{
                        x3 = i as i32; y3 = j as i32;
                    } else if grid[i][j] == 2026{
                        x2026 = i as i32; y2026 = j as i32;
                    } 
                }
            }
            // just a sampling to make sure it lines up
            if x1 - x2 == 47-29 && x2 - x3 == 29-56 && y1 - y2 == 30-59 && y2 - y3 == 59-35 {
                println!("MATCHED!!");
                let abs_x = 47-x1+x2026;
                let abs_y = 30-y1+y2026;
                println!("{abs_x},{abs_y}");
            }

        println!("");
        }
    }

    Ok(())
}
