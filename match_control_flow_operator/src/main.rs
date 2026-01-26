#[derive(Debug)]
enum State {
    Alabama,
    Alaska,
}

enum Coin {
    penny,
    nickel,
    dime,
    quarter(State),
}

fn main() {
    // let coin = Coin::quarter(State::Alaska);
    // println!("The value of the coin is {} cents.", value_in_cents(coin));

    let dice_roll = 3;
    match dice_roll {
        3 => print!("Add fancy hat to your character."),
        7 => print!("Remove your fancy hat."),
        // other => print!("You rolled a {}. Nothing happens.", other), // You can do other for all other values.
        _ => (), // If you don't need to use the value, you can use `_` to ignore it.
    }
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::penny => {
            println!("Lucky penny!");
            1
        }
        Coin::nickel => 5,
        Coin::dime => 10,
        Coin::quarter(State::Alaska) => {
            println!("State quarter from Alaska!");
            25
        }
        Coin::quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        }
    }
}
