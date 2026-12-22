use rand::{Rng, RngExt};
fn main() {
    let user = Some("Devansh Modi");
    user_exists(user);
    user_exists(None);


    //Rolling dice 
    roll_dice(); 
}
//matching the option type 
fn user_exists(user: Option<&str>) -> bool {
    match user {
        None => {
            println!("Here we are handling the none case");
            false
        }
        Some(user)=>{
            println!("Yes the user does exist and he is {user}");
            true
        }
    }
     
}
// Dice examples 
fn roll_dice() {
    let mut rng = rand::rng();
    let roll = rng.random_range(1..=6);
    board_event(roll);
}
fn board_event(roll:u8){
    match roll {
        1=> println!("Bob goes to jail"),
        2=> println!("Bob won the lottery!"),
        other => println!("Bob moves forward by {other} spaces") 
    }
}
