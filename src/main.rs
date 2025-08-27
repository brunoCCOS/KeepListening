use KeepListening::play_music;
use clap::Parser;
// use clap::Parser as _macro;

#[derive(Parser)]
pub struct CliArgs {
    #[arg(short,long)]
    pub dir: String,
    #[arg(short,long, default_value_t = true)]
    pub shuffle: bool,
}

fn main() {
    let args = CliArgs::parse(); // fixed
    play_music(&args.dir, args.shuffle);
}

