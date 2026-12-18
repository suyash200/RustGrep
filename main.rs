use clap::Parser;
use std::{ fs};

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {

   pattern: String,
    

    file: String,

    /// Name of the person to greet
    #[arg(short, long, default_value_t =true)]
    ignore_case: bool,

    
}

fn search(pattern: &str, file: &str, flag: &str) {

    print!("{flag}");

let content: String = match fs::read_to_string(file) {
    Ok(content) => content,
    Err(error) => {
        eprintln!("Problem reading file: {error}");
        return;
    }
};

    
  let ans:Vec<&str> = content.lines().filter(|line| line.contains(pattern)).collect();

  println!("{:?}",ans)

    
}

fn main() {
    let args: Args = Args::parse();

    search(&args.pattern, &args.file,&args.i);
    
}