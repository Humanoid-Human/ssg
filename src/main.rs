use std::{env::current_dir, path::PathBuf, process::{ExitCode, exit}};

mod config;
mod process;
mod server;

fn main() -> Result<(), ExitCode> {
    let mut args = std::env::args();
    args.next();
    match args.next().expect("Error: no command given").as_ref() {
        "init" => config::gen_default_files()?,
        "build" => {
            let base = find_base_dir();
            process::run(&config::Config::new(base.join("ssg.conf")))?;
        }
        "server" => {
            let base = find_base_dir();
            let config = config::Config::new(base.join("ssg.conf"));
            process::run(&config)?;
            println!(
                "Running http server at http://127.0.0.1:{}",
                config.server_port
            );
            server::run_server(&config.server_port, config.abs_site());
        }
        unknown => {
            eprintln!("Unrecognized command {unknown}");
            return Err(ExitCode::from(1));
        }
    }

    Ok(())
}

fn find_base_dir() -> PathBuf {
    let mut curdir = current_dir().expect("Error: current directory is invalid");
    loop {
        if curdir.join("ssg.conf").exists() { return curdir; }

        match curdir.parent() {
            Some(parent) => curdir = parent.to_path_buf(),
            None => {
                eprintln!(
                    "Error: could not find `ssg.conf` in `{:?}` or any parent directory",
                    curdir
                );
                exit(2); 
            }
        }
    }
}
