use clap::Parser;
use lithium_filelist::args::CliArgs;

fn main() {
    let args = CliArgs::parse();
    let dir = match args.dir {
        Some(d) => d,
        None => ".".to_string(),
    };
    let files = lithium_filelist::list_files(&dir);
    for file in files.unwrap() {
        println!("{}", file);
    }
}
