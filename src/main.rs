use {
    pass_gen::{
        func,
        arrays,
    },

    std::env,
    rand::Rng,
};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("
Lazzydisa's password generator written on Rust

Usage:
    pass_gen <pass length>

Example:
    pass_gen 8  
        ");
    } else {
        let pass_length: i32 = args[1].trim().parse().expect("Input error!");
        let mut pass = String::new();

        for _ in 1..=pass_length {
            let random = rand::rng().random_range(1..=3);

            let sym = match random {
                1 => func::rand_symbol(&arrays::A),
                2 => func::rand_symbol(&arrays::B),
                3 => func::rand_symbol(&arrays::C),
                _ => panic!("Can't generate password!"),
            };

            pass = format!("{pass}{sym}");
        }

        println!("{}", pass);
    }
}

