use std::collections::HashMap;

fn main() {
    let mut occurances: HashMap<i32, i32> = HashMap::new();

    occurances.insert(1, 22342);
    for (key, value) in &mut occurances {
        println!("{}: {}", key, value);
    }
    println!("{}", occurances.len());
}
