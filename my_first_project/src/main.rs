use crate::garden::vegetables::Asparagus;
mod garden;

fn main() {
    let a = Asparagus::TYPEA;
    println!("Asparagus type: {:?}", a);
}
