fn main() {
    // let v: Vec<i32> = Vec::new();
    // let v = vec![1,2,3];

    // let mut v = Vec::new();

    // v.push(5);
    // v.push(6);
    // v.push(7);
    // v.push(8);

    // let mut v = vec![1, 2, 3, 4,5];

    // let first = &v[0];


    // v.push(6);

    // println!("The first element is : {first}");
    let v = vec![100,32,57];
    for i in &v{
        println!("{i}");
    }

    let mut v= vec![100,32,57];

    for i in &mut v{
        *i +=50;
    }
}

