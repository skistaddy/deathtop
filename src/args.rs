use crate::imports::*;

#[derive(Parser, Debug)]
#[command(version, disable_help_subcommand = true)]
pub struct Args {
    /// Specifies a config file to boot with
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Shows debug messages
    #[arg(short, long)]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Option<Command>,

    /// Starting command
    #[arg(last = true, value_name = "CMD")]
    pub exec: Vec<String>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Clients,
}
