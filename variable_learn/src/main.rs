fn main() {
    //In rust every variable is by default immutable yo cannot change its value
    // let age: i32 = 24;
    // age = 25; //This line will throw an error because age is immutable

    let mut mut_age: i32 = 24; //By using mut keyword we can make the variable mutable
    mut_age = 25; //Now this line is valid because age is mutable

    println!("I am {} years old.", mut_age);

    let sum: i32 = add(5, 10);
    println!("The sum of 5 and 10 is {}.", sum);
}

fn add(a: i32, b: i32) -> i32 {
    // a + b //No semicolon means this is an expression that returns a value
    return a + b; //Using return keyword to return value
}