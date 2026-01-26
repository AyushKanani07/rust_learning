// #[derive(Debug)]
// enum IpAddrKind {
//     V4,
//     V6,
// }
// struct IpAddress {
//     kind: IpAddrKind,
//     address: String,
// }

// impl IpAddress {
//     fn new(address: &str) -> Self {
//         Self {
//             kind: IpAddrKind::V4,
//             address: address.to_string(),
//         }
//     }
// }

// fn main() {
//     let google_address = IpAddress::new("1.2.3.4");
//     println!(
//         "Routing for IP address: {} of kind: {:?}",
//         google_address.address, google_address.kind
//     );
//     // route(google_address);
// }

// // fn route(ip: IpAddress) {
// //     println!(
// //         "Routing for IP address: {} of kind: {:?}",
// //         ip.address, ip.kind
// //     );
// // }

// Second approach using enum with associated data
// enum IpAddr {
//     V4(String),
//     V6(String),
// }
// fn main() {
//     let home = IpAddr::V4(String::from("127.0.0.1"));
//     route(home);
// }
// fn route(ip: IpAddr) {
//     print!("Routing for IP address: {:?}", ip);
// }

//Another example of enum with different associated data types
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main() {
    let op = Option::Some(5);
    let m = Message::Write(String::from("Hello"));
}
