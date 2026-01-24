fn main() {
    // let s1 = "Hello, world!";
    // find_first_word(s1);

    let mut s = String::from("hello world");
    let res = find_first_word(&s);

    // s.clear(); // Now we cannot clear the string as it slice reference is still in use below console log

    println!("First word ends at index: {}", res.len());

    s.clear(); //Here no error as no slice reference is in use after this line
}

//In fn if we pass &String, it works but only heap data if user pass normal string literal it will error
//So better to use &str which works for both &String and string literals
fn find_first_word(input: &str) -> &str {
    let s = input.as_bytes();
    // println!("{:?}", s);

    for (i, &item) in s.iter().enumerate() {
        if item == b' ' {
            return &input[0..i];
        }
    }
    &input[..]
}
