//! Ambilight-Rust
//!
//! High-performance macOS Ambilight controller written in Rust.
//! Captures screen edges and sends color data to Arduino-controlled LED strips.

use anyhow::Context;
use clap::Parser;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

use ambilight_rust::{api, config, controller, serial, state};

use config::Config;
use controller::Controller;
use serial::list_ports;
use state::new_shared_state;

/// Command-line arguments
#[derive(Parser)]
#[command(name = "ambilight-rust")]
#[command(version)]
#[command(about = "High-performance macOS Ambilight controller", long_about = None)]
struct Cli {
    /// Path to configuration file
    #[arg(short, long, default_value = "config.toml")]
    config: PathBuf,

    /// Override serial port (bypasses auto-discovery)
    #[arg(short, long)]
    port: Option<String>,

    /// List available serial ports and exit
    #[arg(long)]
    list_ports: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .init();

    let cli = Cli::parse();

    if cli.list_ports {
        return list_ports_and_exit();
    }

    // Get absolute config path for later save operations
    let config_path = cli
        .config
        .canonicalize()
        .unwrap_or_else(|_| cli.config.clone());

    let mut config = Config::load(&config_path)
        .with_context(|| format!("Failed to load configuration from {:?}", config_path))?;
    if let Some(port) = cli.port {
        tracing::info!("Overriding serial port from CLI: {}", port);
        config.serial.explicit_port = Some(port);
    }

    tracing::info!(
        "Configuration loaded: {} total LEDs (top: {}, right: {}, bottom: {}, left: {})",
        config.leds.total(),
        config.leds.top,
        config.leds.right,
        config.leds.bottom,
        config.leds.left
    );

    tracing::info!(
        "Capture settings: scale_factor={}",
        config.capture.scale_factor
    );

    tracing::info!(
        "Controller: target_fps={:.1}, max_idle_time={:.1}s, zero_threshold={}",
        config.controller.fps_cap,
        config.controller.max_idle_time_secs,
        config.controller.zero_frame_threshold
    );

    // Create shared state for API and controller communication
    let shared_state = new_shared_state(config_path, config.clone());

    // Start API server if enabled
    if config.api.enabled {
        let api_state = shared_state.clone();
        let api_host = config.api.host.clone();
        let api_port = config.api.port;
        tokio::spawn(async move {
            if let Err(e) = api::start_server(&api_host, api_port, api_state).await {
                tracing::error!("API server error: {}", e);
            }
        });
    }

    let mut controller = Controller::new(config, shared_state)
        .await
        .context("Failed to initialize controller")?;
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::mpsc::channel::<()>(1);

    tokio::spawn(async move {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to listen for Ctrl+C");
        tracing::info!("Received Ctrl+C, shutting down...");
        let _ = shutdown_tx.send(()).await;
    });

    tracing::info!("Ambilight controller started");

    tokio::select! {
        result = controller.run() => {
            match result {
                Ok(_) => {
                    tracing::info!("Controller exited normally");
                }
                Err(e) => {
                    tracing::error!("Controller error: {}", e);
                    return Err(e);
                }
            }
        }
        _ = shutdown_rx.recv() => {
            tracing::info!("Shutdown signal received");
        }
    }

    tracing::info!("Ambilight controller stopped");
    Ok(())
}

/// List available serial ports and exit
fn list_ports_and_exit() -> anyhow::Result<()> {
    println!("Available serial ports:");

    match list_ports() {
        Ok(ports) => {
            if ports.is_empty() {
                println!("  (no serial ports found)");
            } else {
                for port in ports {
                    println!("  {}", port);
                }
            }
            Ok(())
        }
        Err(e) => {
            eprintln!("Error listing ports: {}", e);
            std::process::exit(1);
        }
    }
}
