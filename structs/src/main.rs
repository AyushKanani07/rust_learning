// struct User {
//     active: bool,
//     username: String,
//     email: String,
//     sign_in_count: u64,
// }

// fn main() {
//     let mut user_1: User = User {
//         email: String::from("ayush@vruttitech.com"),
//         username: String::from("ayush"),
//         active: true,
//         sign_in_count: 0,
//     };

//     user_1.email = String::from("ayush_new@vruttitech.com");

//     let user_2: User = User {
//         email: String::from("abcd@gmail.com"),
//         username: String::from("abcd"),
//         active: false,
//         sign_in_count: 1,
//     };

//     println!("User 1: {}, {}, {}, {}", user_1.username, user_1.email, user_1.active, user_1.sign_in_count);
// }

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
fn main() {
    //Approach 1: Normal way
    // let w: u32 = 30;
    // let h: u32 = 50;
    // let area = calculate_area(w, h);
    // println!("The area of the rectangle is {} square pixels.", area);

    //Approach 2: Using Tuple
    // let rect: (u32, u32) = (30, 50);
    // let area = calculate_area(rect);
    // println!("The area of the rectangle is {} square pixels.", area);

    //Approach 3: Using Struct
    let rect: Rectangle = Rectangle {
        width: 30,
        height: 50,
    };
    let area = calculate_area(&rect);
    // println!("The area of the rectangle {:#?} is {} square pixels.", rect, area);
    dbg!(&rect);
    println!("The area of the rectangle is {} square pixels.", area);
}
// Approach 1: Normal way
// fn calculate_area(width: u32, height: u32) -> u32 {
//     width * height
// }

// Approach 2: Using Tuple
// fn calculate_area(deimension: (u32, u32)) -> u32 {
//     let (width, height) = deimension;
//     width * height
// }

// Approach 3: Using Struct
fn calculate_area(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}
