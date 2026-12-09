mod read_input;

use std::{collections::HashMap, io::BufRead};

use read_input::read_input_bufreader;
const GRID_SIZE: usize = 41;

fn main() {

    let input_file = read_input_bufreader("day6.txt");
    let mut registry: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in input_file.lines() {
        let input_string= match line {
            Ok(con) => con,
            Err(why) => panic!("reading line failed: {}", why), 
        };

        let input_vec: Vec<u32> = input_string.split(|c| c==',' || c=='-')
                                                .map(|s| s.parse::<u32>().unwrap())
                                                .collect();
    
        let id1 = input_vec[0];
        for id2 in &input_vec[1..] {
            add_connection(id1, *id2, &mut registry);
        }
    }

    let mut corners: [u32; 4] = [0, 0, 0, 0];
    let mut index: usize = 0;

    for (key, value) in &registry {
        if (*value).len() == 2 {
            corners[index] = *key;
            index+=1;
        }
    }
    println!("corners: {:?}", corners);

    let mut grid = [[0; GRID_SIZE]; GRID_SIZE];

    // let's just get the outer layer done manually to make the problem uniform
    let start = corners[0];
    grid[0][0] = start;
    grid[0][1] = registry.get(&start).expect("Node missing 1")[0];

    let (mut curr, mut prev) = (grid[0][1], grid[0][0]);
    for j in 2..GRID_SIZE {
        grid[0][j] = find_edge_neighbour(&registry, curr, prev);
        (prev, curr) = (curr, grid[0][j]);
    }
    for i in 1..GRID_SIZE {
        grid[i][GRID_SIZE-1] = find_edge_neighbour(&registry, curr, prev);
        (prev, curr) = (curr, grid[i][GRID_SIZE-1]);
    }
    for j in (0..GRID_SIZE-1).rev() {
        grid[GRID_SIZE-1][j] = find_edge_neighbour(&registry, curr, prev);
        (prev, curr) = (curr, grid[GRID_SIZE-1][j]);
    }
    for i in (1..GRID_SIZE-1).rev() {
        grid[i][0] = find_edge_neighbour(&registry, curr, prev);
        (prev, curr) = (curr, grid[i][0]);
    }

    // now every remaining point has 4 neighbours
    for level in 1..GRID_SIZE {
        for i in 1..level {
            grid[i][level] = find_common_neighbour(&registry, grid[i][level-1], grid[i-1][level], grid[i-1][level-1]);
            grid[level][i] = find_common_neighbour(&registry, grid[level][i-1], grid[level-1][i], grid[level-1][i-1]);

            match grid[i][level] {
                1 | 2 | 3 | 2026 => println!("{} is at {}, {}", grid[i][level], i, level),
                _ => {}
            }
            match grid[level][i] {
                1 | 2 | 3 | 2026 => println!("{} is at {}, {}", grid[level][i], level, i),
                _ => {}
            }
        }
        grid[level][level] = find_common_neighbour(&registry, grid[level][level-1], grid[level-1][level], grid[level-1][level-1]);
    }

}

fn add_connection(id1: u32, id2: u32, registry: &mut HashMap<u32,Vec<u32>>) {
    let id1_vec = (*registry).entry(id1).or_insert(Vec::new());
    (*id1_vec).push(id2);

    let id2_vec = (*registry).entry(id2).or_insert(Vec::new());
    (*id2_vec).push(id1);
}


fn find_common_neighbour(registry: &HashMap<u32,Vec<u32>>, id1: u32, id2: u32, corner: u32) -> u32 {
    let id1_vec = (*registry).get(&id1).expect("entry missing 2");
    let id2_vec = (*registry).get(&id2).expect("entry missing 3");

    for neighbour in id1_vec {
        if *neighbour==corner { continue; } 
        if id2_vec.contains(neighbour) {
            return *neighbour;
        }
    }

    return 0;
}

fn find_edge_neighbour (registry: &HashMap<u32,Vec<u32>>, id: u32, prev: u32) -> u32 {
    let id_vec = (*registry).get(&id).expect("entry missing 4");
    for elem in id_vec {
        if registry.get(elem).expect("node missing 5").len() == 4 {continue;}
        if *elem != prev {
            return *elem
        }
    }

    return 0;
}

