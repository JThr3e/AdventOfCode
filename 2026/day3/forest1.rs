

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::collections::HashMap;


fn main() -> io::Result<()> {
    let file_path = Path::new("input.txt");
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut forest: Vec<Vec<char>> = Vec::new();

    for line_result in reader.lines() {
        // Handle the Result for each line, using '?' to propagate errors
        let line = line_result?;
        forest.push(line.chars().collect());
    }

    fn check_square(posx : usize, posy:usize, size:usize, forest:& Vec<Vec<char>>) -> bool {
        return forest[posx][posy] == '#' && forest[posx+size][posy] == '#' &&
            forest[posx][posy+size] == '#' && forest[posx+size][posy+size] == '#';
    }
    
    fn check_squares_rec(posx : usize, posy:usize, size:usize, forest:& Vec<Vec<char>>, squares : &mut HashMap<(usize,usize,usize),bool>, squares_cnt:&mut usize) -> io::Result<()> {
        if posx+size >= forest.len() || posy+size >= forest.len(){
            return Ok(());
        }
        if squares.contains_key(&(posx, posy, size)){
            return Ok(());
        }
        let sq : bool = check_square(posx, posy, size, forest);
        squares.insert((posx, posy, size),sq);
        if sq {
            *squares_cnt+=1;
        }
        check_squares_rec(posx+1, posy, size, forest, squares, squares_cnt);
        check_squares_rec(posx, posy+1, size, forest, squares, squares_cnt);
        check_squares_rec(posx, posy, size+1, forest, squares, squares_cnt);
        Ok(())
    }

    let mut squares = HashMap::new();
    let mut squares_cnt = 0;
    check_squares_rec(0,0,1,&forest, &mut squares, &mut squares_cnt);
    println!("{squares_cnt}");
    Ok(())
}
