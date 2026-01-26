use std::vec;

fn main() {
    // let mut vec: Vec<i32> = Vec::new();
    // vec.push(1);
    // vec.push(2);
    // vec.push(3);
    // print!("{:?}", vec);

    // let vec2 = vec![4, 5, 6]; //We can also initialize a vector with values using the vec! macro
    // print!("{:?}", vec2);

    // let vec3 = vec![1, 2, 3, 4, 5, 6];
    // let forth_ele = vec3[3]; //Accessing elements using indexing. This can panic if the index is out of bounds.
    // print!("Forth element: {}\n", forth_ele);

    // let forth_val = match vec3.get(30) {
    //     Some(value) => value,
    //     None => {
    //         print!("Index out of bounds\n");
    //         &0
    //     } // or handle the None case appropriately
    // };
    // print!("Forth element using get(): {}\n", forth_val);

    let mut v4 = vec![10, 20, 30, 40, 50];
    for i in &mut v4 {
        print!("Value: {}\n", i);
        // *i *= 2; //Short form ofbelow
        *i = *i * 2; //Dereferencing to modify the value because i is point memory location not the value itself so first we need to dereference it using *
    }
    print!("Modified vector: {:?}\n", v4);
}
