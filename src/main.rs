mod app;
mod args;
mod config;
mod drm;
mod imports;
mod input;
mod render;
mod term;

use crate::imports::*;

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let config = Config::default();

    crate::app::run(config)
}
