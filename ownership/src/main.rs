// fn main() {
//     let mut s = String::from("hello ");
//     s.push_str("world!");
//     println!("String: {}", s);
// }

// fn main() {
//     let mut x = 5;
//     let y = x; // Copy value not pass the refrence that is stack memory

//     x = 10;

//     println!("x: {}, y: {}", x, y);
// }

// fn main() {
//     let s1 = String::from("I am X");

//     // let s2 = s1;
//     // When we do like this for heap memory the ownership is moved to s2 instead of copying pointer to s2 so now s1 is invalid
//     //In rust only one variable can own a piece of data at a time. It is important for memory safety and garbage collection.
//     //Also rust do not automatically deep copy the data to avoid performance issues. We can use clone method to explicitly deep copy the data.
//     let s2 = s1.clone(); // Now both s1 and s2 are valid and own separate copies of the data.

//     println!("s1 is: {}, s2 is: {}", s1, s2);
// }

fn main() {
    let x = 5;
    let y = add(x); // Here x is copied to the function as it is stack memory
    println!("x: {x}, y: {y}");

    let s = String::from("Hello Ownership");
    // takes_ownership(s); // Here ownership of s is moved to the function as it is heap memory
    // println!("s: {s}"); // This will give error as s is no longer valid here

    takes_refrence(&s); // Here we are passing the reference of s to the function
    println!("s: {s}"); // This is valid as we are not moving ownership
}

fn takes_ownership(s: String) {
    println!("String inside ownership is {s}");
}

fn takes_refrence(s: &String) {
    println!("String inside ownership is {s}");
}

fn add(x: i32) -> i32 {
    x + 10
}
