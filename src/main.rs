#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-lutris", about = "SigmaOS Lutris game manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List }
fn main() {
    let _cli = Cli::parse();
    println!("SigmaOS Lutris: no games configured.");
}
