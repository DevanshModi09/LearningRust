struct User {
    active:bool,
    username:String,
    email:String,
    sign_in_count: u64,
}
fn main() {
    let mut user1 = User {
        email : String::from("devanshmodi250@gmail.com"),
        active: true,
        username: String::from("Devansh Modi"),
        sign_in_count:1,
    };
    let name = user1.username;
    println!("{}",name);   
}

fn build_user(email:String, username:String)->User{
    User {
        email,
        username,
        active:true,
        sign_in_count:1,
    }

}

