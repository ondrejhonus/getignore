use clap::Parser;

#[derive(Parser)]
struct Args {
    enviroment: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    println!("env: {:?}", args.enviroment);
    return Ok(());
}
