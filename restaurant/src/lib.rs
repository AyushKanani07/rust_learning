mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}

        fn seat_at_table() {}
    }

    mod serving {
        fn take_order() {}

        fn serve_order() {
            //Absolute path
            // create::front_of_house::hosting::seat_at_table();

            //Relative path
            // super::hosting::seat_at_table();
        }

        fn take_payment() {}
    }
}

mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }
}

fn eat_at_restaurant() {
    front_of_house::hosting::add_to_waitlist();

    let mut breakFast = back_of_house::Breakfast::summer("Rye");
    breakFast.toast = String::from("Wheat");
    print!("I'd like {} toast please", breakFast.toast);
}
