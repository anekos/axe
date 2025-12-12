
use anyhow::Result;
use std::process::exit;
use std::thread;

use enclose::enclose;
#[cfg(feature = "notification")]
use libnotify;
use signal_hook::iterator::Signals;
use signal_hook::consts::{SIGTERM, SIGQUIT, SIGINT};

mod app;
mod args;
mod display;
mod errors;
mod process;
mod types;

use process::Process;

const USAGE: &str = include_str!("usage.txt");

fn main() -> Result<()> {
    #[cfg(feature = "notification")]
    let _ = libnotify::init("axe");

    let app_options = match args::parse() {
        Ok(options) => options,
        Err(err) => {
            eprintln!("{}\n", err);
            eprint!("{}", USAGE);
            exit(1);
        }
    };

    let mut signals = Signals::new([SIGTERM, SIGQUIT, SIGINT])?;
    let process = Process::new(app_options.signal);

    thread::spawn(enclose!((process) move || {
        if let Err(e) = app::start(app_options, process.clone()) {
            eprintln!("Error: {}", e);
        }
    }));

    if signals.forever().next().is_some() {
        process.terminate()?;
    }

    Ok(())
}
