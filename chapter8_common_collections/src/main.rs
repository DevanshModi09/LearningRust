fn main() {
    // let mut s = String::new();
    let data = "initial contents";
    println!("{}", data);

    let s = data.to_string();
    println!("{}", s);

    //Another way to do this is
    let s = "initial contents".to_string();
    println!("{}", s);
    //Another method and what we have already used is this :
    let s = String::from("Kabhi jo badal barse is a very good song");
    println!("{}", s);
    //strings are utf-8 encoded , so we can include any properly encoded data in them
    let hello = String::from("السلام عليكم");
    println!("{}", hello);
    let hello = String::from("Dobrý den");
    println!("{}", hello);
    let hello = String::from("Hello");
    println!("{}", hello);
    let hello = String::from("שלום");
    println!("{}", hello);
    let hello = String::from("नमस्ते");
    println!("{}", hello);
    let hello = String::from("こんにちは");
    println!("{}", hello);
    let hello = String::from("안녕하세요");
    println!("{}", hello);
    let hello = String::from("你好");
    println!("{}", hello);
    let hello = String::from("Olá");
    println!("{}", hello);
    let hello = String::from("Здравствуйте");
    println!("{}", hello);
    let hello = String::from("Hola");
    println!("{}", hello);

    //Updating a string
    //Appending
    let mut s = String::from("foo");
    s.push_str("bar");

    let mut s1 = String::from("foo");
    let s2 = "bar";
    s1.push_str(s2);
    //Here its not taking the ownership we're passing it as a string slice;
    println!("s2 is {s2}");

    //Concatenating with + or format!
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2; //s1 has been moved here and can no longer be used;
    //Here it takes the ownership of s1 and takes a ref of s2
    //So we can't use s1 after this but we can still use s2 after this
    //Now this has something with the implementation of + thingy ;
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = s1 + "-" + &s2 + "-" + &s3;
    // but the implementation  of + showed in documenatation only tells us that how it works with 2
    // arguments

    //Indexing into strings
    let s1 = String::from("hi");
    // let h = s1[0]; this will give us an error
    //A String is a wrapper over a Vec<u8>. Let’s look at some of our properly encoded UTF-8 example strings from Listing 8-14. First, this one:

    //     let hello = String::from("Hola");
    // In this case, len will be 4, which means the vector storing the string "Hola" is 4 bytes long. Each of these letters takes 1 byte when encoded in UTF-8. The following line, however, may surprise you (note that this string begins with the capital Cyrillic letter Ze, not the number 3):
    //
    //     let hello = String::from("Здравствуйте");
    // If you were asked how long the string is, you might say 12. In fact, Rust’s answer is 24: That’s the number of bytes it takes to encode “Здравствуйте” in UTF-8, because each Unicode scalar value in that string takes 2 bytes of storage. Therefore, an index into the string’s bytes will not always correlate to a valid Unicode scalar value. To demonstrate, consider this invalid Rust code:
    for c in "Зд".chars() {
        println!("{c}");
    }
}
