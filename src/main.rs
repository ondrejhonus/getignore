use clap::Parser;
use colored::Colorize;
use reqwest::Client;
use std::fs::{File, OpenOptions};
use std::io::Write;

#[derive(Parser)]
#[command(arg_required_else_help = true)]
struct Args {
    enviroment: Option<String>,
    #[arg(short, long)]
    clear: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.clear {
        File::create(".gitignore")?;
        println!("{}", "Cleared .gitignore.".yellow());

        if args.enviroment.is_none() {
            return Ok(());
        }
    }

    if let Some(env) = args.enviroment {
        let client = Client::new();
        let request_url = format!("https://www.toptal.com/developers/gitignore/api/{}", env,);

        println!("Fetching .gitignore for {}.", env.green(),);

        let response = client.get(&request_url).send().await?;
        let fetch_contents = response.text().await?;

        let mut gitignore_file = OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .open(".gitignore")?;

        writeln!(gitignore_file, "{}", fetch_contents)?;
    }

    return Ok(());
}
