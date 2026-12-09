mod read_input;

use std::{collections::HashMap, io::BufRead};

use read_input::read_input_bufreader;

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

    let mut edges: [u32; 4] = [0, 0, 0, 0];
    let mut index: usize = 0;

    for (key, value) in &registry {
        if (*value).len() == 2 {
            edges[index] = *key;
            index+=1;
        }
    }

    let (mut s1, mut s2, mut s3, mut s4)  = (0, 0, 0, 0);
    let (mut corner1, mut corner2) = (edges[0], edges[1]);

    loop {
        let (n1, n2) = find_new_neighbours(registry.get(&corner1).expect("entry missing"), s1, s2);
        let new1 = find_common_neighbour(&registry, n1, n2, corner1);

        corner1 = new1;
        (s1, s2) = (n1, n2);

        let (n3, n4) = find_new_neighbours(registry.get(&corner2).expect("entry missing"), s3, s4);
        let new2 = find_common_neighbour(&registry, n3, n4, corner2);

        corner2 = new2;
        (s3, s4) = (n3, n4);

        if new1==new2 {
            println!("middle = {}", new1);
            break;
        }
    }
    

}

fn add_connection(id1: u32, id2: u32, registry: &mut HashMap<u32,Vec<u32>>) {
    let id1_vec = (*registry).entry(id1).or_insert(Vec::new());
    (*id1_vec).push(id2);

    let id2_vec = (*registry).entry(id2).or_insert(Vec::new());
    (*id2_vec).push(id1);
}

fn find_new_neighbours(vec: &Vec<u32>, s1: u32, s2: u32) -> (u32, u32) {
    let mut found_one = false;
    let (mut n1, mut n2) = (0, 0);
    for n in vec {
        if *n!=s1 && *n!=s2 {
            if !found_one {
                n1 = *n;
                found_one = true; 
            } else {
                n2 = *n;
            }
        }
    }

    (n1, n2)
}

fn find_common_neighbour(registry: &HashMap<u32,Vec<u32>>, id1: u32, id2: u32, corner: u32) -> u32 {
    let id1_vec = (*registry).get(&id1).expect("entry missing");
    let id2_vec = (*registry).get(&id2).expect("entry missing");

    for neighbour in id1_vec {
        if *neighbour==corner { continue; } 
        if id2_vec.contains(neighbour) {
            return *neighbour;
        }
    }

    return 0;
}

