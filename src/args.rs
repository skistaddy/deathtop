use crate::*;

#[derive(Parser, Debug)]
#[command(version, disable_help_subcommand = true)]
pub struct Args {
    /// Specifies a config file to boot with
    #[arg(short, long)]
    pub config: Option<PathBuf>,

    /// Shows debug messages
    #[arg(short, long)]
    pub debug: bool,

    /// Starting command
    #[arg(last = true, value_name = "CMD")]
    pub exec: Vec<String>,
}
