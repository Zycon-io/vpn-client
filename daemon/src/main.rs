//! `zycon-vpnd`: servizio privilegiato di Zycon VPN. Custodisce le chiavi private
//! WireGuard e alza i tunnel per conto dell'app.

mod app;
mod caller;
mod cli;
mod conf;
mod dispatch;
mod identity;
mod keystore;
mod platform;
mod server;
mod tunnel;
#[cfg(windows)]
mod winsec;
#[cfg(windows)]
mod winservice;

use std::process::ExitCode;

use cli::Command;

/// Su console stderr; come servizio Windows (senza console) un file nella cartella di stato.
fn init_logging(command: &Command) {
    let env = env_logger::Env::default().default_filter_or("info");
    let mut builder = env_logger::Builder::from_env(env);
    builder.format_timestamp_secs();
    if *command == Command::Service {
        let dir = platform::default_state_dir();
        let file = std::fs::create_dir_all(&dir).and_then(|()| {
            std::fs::OpenOptions::new().create(true).append(true).open(dir.join("zycon-vpnd.log"))
        });
        if let Ok(file) = file {
            builder.target(env_logger::Target::Pipe(Box::new(file)));
        }
    }
    builder.init();
}

fn runtime_run(opts: cli::Options) -> ExitCode {
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(r) => r,
        Err(e) => {
            log::error!("runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(app::run(opts, app::os_shutdown())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log::error!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn windows_command(command: Command) -> ExitCode {
    let result = match command {
        Command::Service => winservice::dispatch(),
        Command::Install => winservice::install(),
        _ => winservice::uninstall(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            log::error!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let command = match cli::parse(std::env::args().skip(1)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}\n\n{}", cli::USAGE);
            return ExitCode::from(2);
        }
    };
    init_logging(&command);
    #[cfg(windows)]
    if let Err(e) = platform::enter_exe_dir() {
        log::error!("cartella dell'eseguibile: {e}");
        return ExitCode::FAILURE;
    }
    match command {
        Command::Help => {
            println!("{}", cli::USAGE);
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("zycon-vpnd {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Command::Run(opts) => runtime_run(opts),
        #[cfg(windows)]
        other => windows_command(other),
        #[cfg(not(windows))]
        _ => {
            eprintln!("install/uninstall/service esistono solo su Windows");
            ExitCode::from(2)
        }
    }
}
