
// struct User {
//     active:bool,
//     username:String,
//     email: String,
//     sign_in_count: u64,
// }

#[derive(Debug)]
struct Rectangle {
    width : u32,
    height: u32,
}

impl Rectangle {
   fn area(&self)->u32{
        self.width * self.height
   } 
}
impl Rectangle {
    fn square(dimension:u32)->Rectangle{
        Rectangle { width: dimension, height: dimension }
    }
}

fn main() {
    let rectangle1 = build_rectangle(320, 100);

    let rectangle2 = Rectangle::square(8);
    let area1 = rectangle1.area();
    let area2 : u32 = rectangle2.area();
    println!(" My rectangle : {:#?} and its area is : {}",rectangle1, area1);
    println!("My square is : {:#?} and its area is : {}",rectangle2,area2)
//     let user1 = build_user(String::from("devanshmodi250@gmail.com")  , String::from("Devansh Modi"));
//     let name = user1.username;
//     let email = user1.email;
//     println!("{} and my email if you wanna gimme a 100k USD Job {} ",name , email);   
 }

fn build_rectangle(width:u32, height: u32) -> Rectangle {
    Rectangle { width, height }
}

// fn build_user(email:String, username:String)->User{
//     User {
//         email,
//         username,
//         active:true,
//         sign_in_count:1,
//     }
// }

