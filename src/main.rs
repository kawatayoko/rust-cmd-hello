use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 0 {
        println!("{}, Hello, world!", args[1]);
    } else {
        println!("Hello, world!")
    }
}
