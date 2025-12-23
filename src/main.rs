use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1) {
        Some(name) => println!("{}, Hello, World", name),
        None => println!("Hello, World"),
    }    
}
