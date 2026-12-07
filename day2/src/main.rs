use std::collections::HashMap;
use std::fs::{read_to_string};


fn main() {
    let waypoints_res = get_waypoints();
    if let Ok(waypoints) = waypoints_res{
        part1(waypoints.clone());
        part2(waypoints);
    }
}

fn get_waypoints() -> std::io::Result<Vec<char>> {
    let res = read_to_string("./input.txt")?;
    Ok(res.chars().filter(|c| *c != '\n').collect())
}

fn part1(waypoints:Vec<char>) {
    let mut distance = 0;
    let col_buf:Vec<char> = vec!['r','o','y','g','b','v'];
    let mut idx = 0;

    for point in waypoints {
        if point == '\n' {
            continue;
        }
            idx += 1;
            if idx >= col_buf.len() {
                idx = 0; // wrap back
            }
            distance += 1;
        while col_buf[idx] != point {
            idx += 1;
            if idx >= col_buf.len() {
                idx = 0; // wrap back
            }
            distance += 1;
        }
    }

    println!("Part 1 {}",distance);
}







fn weights_from_waypoint(waypoint: char) -> HashMap<char, u8>{
    match waypoint {
        'r' => HashMap::from([ ('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5) ]),
        'o' => HashMap::from([ ('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4) ]),
        'y' => HashMap::from([ ('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3) ]),
        'g' => HashMap::from([ ('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2) ]),
        'b' => HashMap::from([ ('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1) ]),
        'v' => HashMap::from([ ('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6) ]),
        _ => panic!("UNEXPECTED")
    }
}


fn calc_distance_of_points(waypoints:Vec<char>) -> i32{
    let mut distance = 0;

    let mut weights:HashMap<char, u8> = weights_from_waypoint('r');
    for waypoint in  waypoints {
        if waypoint == '\n' {
            continue;
        }

        if let Some(&w) = weights.get(&waypoint) {
            distance += i32::from(w);
            weights = weights_from_waypoint(waypoint);

            println!("w:{}, d:{}, s:{}", waypoint,w,distance);
        }
    }
    distance
}

fn part2(waypoints:Vec<char>) {


    println!("{:?}", waypoints);

    let mut sorted_points = waypoints.clone();
    sorted_points.sort_by_key(|v|
        match v {
            'r' => 1,
            'o' => 6,
            'y' => 5,
            'g' => 4,
            'b' => 3,
            'v' => 2,
            _ => panic!("UNEXPECTED")
    });



    println!("{:?}", sorted_points);
        println!("Pt2 {}", calc_distance_of_points(sorted_points));

    // we need to order based on distant to get max
    // we always are starting on r, going round to r = 6, so grouping all rs to the front
    //
    // eg rybryb
    // weights from 'r':  r = 6, v = 5, b = 4, g = 3, y = 2, o = 1
    // rrybyb (r's to front)
    // -- next we have optoins of y or b with b being the biggest distance
    // rrbbyy
    // rrbbyy



}

