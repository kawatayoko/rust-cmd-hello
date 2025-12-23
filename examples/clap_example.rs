use clap::Parser;

#[derive(Parser)]
struct Args {
    name: Option<String>,
}

fn main() {
    let args = Args::parse();

    match args.name {
        Some(name) => println!("{}, Hello, World", name),
        None => println!("Hello, World"),
    }  
}