mod config;
mod host;
mod service;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "iismgr",
    version,
    about = "IIS-inspired Rust Windows web hosting service"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the web host in console mode
    Serve {
        #[arg(short, long, default_value = "./config/iismgr.json")]
        config: PathBuf,
    },
    /// Validate a JSON configuration file
    ConfigCheck {
        #[arg(short, long, default_value = "./config/iismgr.json")]
        config: PathBuf,
    },
    /// Install IISMGR as a Windows service
    Install,
    /// Remove the IISMGR Windows service
    Uninstall,
    /// Start the IISMGR Windows service
    Start,
    /// Stop the IISMGR Windows service
    Stop,
    /// Internal Windows service entry point
    #[cfg_attr(windows, doc = "Run from the Windows Service Control Manager")]
    Service,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    match cli.command {
        Command::Serve { config } => {
            let runtime = tokio::runtime::Runtime::new()?;
            runtime.block_on(host::run(config))
        }
        Command::ConfigCheck { config } => {
            config::Config::load(&config)?;
            println!("Configuration is valid: {}", config.display());
            Ok(())
        }
        #[cfg(windows)]
        Command::Install => {
            service::install()?;
            println!("IISMGR service installed");
            Ok(())
        }
        #[cfg(windows)]
        Command::Uninstall => {
            service::uninstall()?;
            println!("IISMGR service uninstalled");
            Ok(())
        }
        #[cfg(windows)]
        Command::Start => {
            service::control("start")?;
            println!("IISMGR service started");
            Ok(())
        }
        #[cfg(windows)]
        Command::Stop => {
            service::control("stop")?;
            println!("IISMGR service stopped");
            Ok(())
        }
        #[cfg(windows)]
        Command::Service => service::run_service(),
        #[cfg(not(windows))]
        Command::Install
        | Command::Uninstall
        | Command::Start
        | Command::Stop
        | Command::Service => {
            anyhow::bail!("Windows service commands require Windows")
        }
    }
}
