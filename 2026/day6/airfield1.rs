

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
    
    let mut init_node = -1;
    for (id, node) in &id_to_node{
        let s = node.all.len();
        if s == 2 {
            init_node = *id;
        }
        //println!("{id} has {s} neighbors");
    }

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

    println!("middle: {}", grid[grid_size/2][grid_size/2]);

    Ok(())
}
