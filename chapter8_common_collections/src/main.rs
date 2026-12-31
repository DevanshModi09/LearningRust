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
}
