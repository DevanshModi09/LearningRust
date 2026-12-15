fn main() {
    // stack_fn(); // Call the function that uses stack memory
    // heap_fn(); // Call the function that uses heap memory
    update_string(); // Call the function that changes size of variable at runtime
}

// fn stack_fn() {
//     let a = 50;
//     let b = 30;
//     println!("Stack function : The sum of {} and {} is {}", a, b, a + b);
// }

// fn heap_fn() {
//     // Create a string, which is allocated on the heap
//     let s1 = String::from("Hello");
//     let s2 = String::from("World");
//     let combined = format!("{} {}", s1, s2);
//     println!("Heap function: Combined string is '{}'", combined);
// }

fn update_string() {
    // Start with a base string on the heap
    let mut s = String::from("Initial string");
    println!("----------Before update: {}----------", s);

    println!(
        "Capacity : {} , Length :{} Pointer {:p}",
        s.capacity(),
        s.len(),
        s.as_ptr()
    );

    // Append some text to the string
    s.push_str(" and some additional text");
    println!("----------After update: {}----------", s);
    println!(
        "Capacity : {} , Length :{} Pointer {:p}",
        s.capacity(),
        s.len(),
        s.as_ptr()
    );
}
