use clap::Parser;

#[derive(Debug, Parser)]
pub struct CliArgs {
    /// Directory to list files from
    #[arg()]
    pub dir: Option<String>,
}
