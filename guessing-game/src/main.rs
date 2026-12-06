use std::io;
use rand::prelude::*;
fn guess_game(guess: i32){
    let secret_number: i32 = rand::rng().random_range(1..=100);
    if secret_number == guess {
        println!("You have guessed {guess}\n");
    }
    else if guess > secret_number {
        println!("Number was bigger than guessed number");
    }
    else if guess < secret_number {
        println!("Number was lesser than the guessed number");
    }
    else {
        println!("Wrong Guess!");
    }
    println!("The Guess Was: {secret_number}")
}

fn main() {
    println!("Enter your Guess: \n");
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to Read Line");
    let parsed_output = guess.trim().parse::<i32>().expect("not a number");
    guess_game(parsed_output);
}



