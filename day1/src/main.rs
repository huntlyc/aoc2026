use std::collections::HashMap;
use std::fs::{read_to_string};

fn main() {
    let counts = get_entries();
    part1(counts.clone());
    part2(counts);
}

fn get_entries() -> HashMap<i32,i32>{
    let mut counts:HashMap<i32,i32> = HashMap::new();

    let res = read_to_string("./input.txt");
    if let Ok(lines) = res {
       let l:Vec<&str> =  lines.split("\n").collect();
       for i_str in l {

           if i_str.is_empty(){
               continue;
           }

           let i:i32 = i_str.parse().unwrap();

           if !counts.contains_key(&i) {
               counts.insert(i, 1);
           }else {
                if let Some(x) = counts.get_mut(&i) {
                    *x +=1;
                }
           }
       }
    }
    return counts;
}

fn part1(counts:HashMap<i32,i32>){
    let mut entries: Vec<_>= counts.iter().collect();
    entries.sort_by(|a,b| b.1.cmp(a.1));

    let mut sum:i32 = 1;
    for (k,_) in entries.iter().take(3){
        if **k <= 0 {
            continue;
        }
        sum *= **k;
    }

    println!("Part 1 {}",sum);
}

fn part2(counts:HashMap<i32,i32>){
    let mut entries: Vec<_>= counts.iter().collect();
    entries.sort_by(|a,b| a.1.cmp(b.1));

    let mut sum:i32 = 1;
    for (k,_) in entries.iter().take(3){
        if **k <= 0 {
            continue;
        }
        sum *= **k;
    }

    println!("Part 2 {}",sum);
}
