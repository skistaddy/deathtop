use dt::*;

fn main() -> ExitCode {
    let args = Args::parse();
    let config = Config {
        exec: args.exec,
        ..Config::default()
    };

    match dt::app::run(config) {
        Ok(_) => ExitCode::from(0),
        Err(e) => {
            dt::log!("{e}");
            ExitCode::from(1)
        }
    }
}
