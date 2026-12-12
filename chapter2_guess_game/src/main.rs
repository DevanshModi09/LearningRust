use rand::prelude::*;
use std::cmp::Ordering;
use std::io;
fn main() {
    println!("Welcome To The Guessing Game , Please enter a number :");
    //Generating the secret number
    let secret_number = rand::rng().random_range(1..=100);

    let mut guess = String::new();
    //Taking the guess from the user

    loop {
        guess.clear();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        //Converting the guess to a number
        let guess : u32 = match guess.trim().parse() {
            Ok(num)=>num,
            Err(_)=>continue,
        }; 

        //Comparing the guess ;
        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("Congratulations , You Won");
                break;
            }
            Ordering::Greater => {
                println!("Your guess is too large , Try guessing again : ");
            }
            Ordering::Less => {
                println!("Your guess is too low , Try guessing again : ");
            }
        }
    }
}
