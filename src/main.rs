mod app;
mod args;
mod config;
mod drm;
mod gfx;
mod imports;
mod input;
mod tty;

use crate::imports::*;

fn main() -> ExitCode {
    let args = Args::parse();
    let config = Config::default();

    match crate::app::run(config) {
        Ok(_) => ExitCode::from(0),
        Err(_) => ExitCode::from(1),
    }
}
