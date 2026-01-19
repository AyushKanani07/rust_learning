use rand::Rng;
use std::cmp::Ordering;
use std::io;

//cargo doc --open => To generate and open documentation of library installed in the project

fn main() {
    println!("Guess the number...!");
    let secret_number: i32 = rand::rng().random_range(1..=100);

    loop {
        println!("\nPlease input your guess: ");

        let mut guess: String = String::new();
        
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read user input");

        //this will crash if user enter a non number
        // let guess: i32 = guess.trim().parse().expect("Failed to parse"); //Shawoding in rust you redeclare thevariable with same name

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        // println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
