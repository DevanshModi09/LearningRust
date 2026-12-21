struct User {
    active:bool,
    username:String,
    email: String,
    sign_in_count: u64,
}
fn main() {

    let user1 = build_user(String::from("devanshmodi250@gmail.com")  , String::from("Devansh Modi"));
    let name = user1.username;
    let email = user1.email;
    println!("{} and my email if you wanna gimme a 100k USD Job {} ",name , email);   
}

fn build_user(email:String, username:String)->User{
    User {
        email,
        username,
        active:true,
        sign_in_count:1,
    }
}

