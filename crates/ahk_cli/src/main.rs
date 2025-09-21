//! AHK-RS Command Line Interface
//!
//! A cross-platform AutoHotkey implementation in Rust

use ahk_rt::{Engine, Runtime};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing::{info, error, Level};
use tracing_subscriber;

#[derive(Parser)]
#[command(name = "ahk-rs")]
#[command(about = "A cross-platform AutoHotkey implementation in Rust")]
#[command(version)]
struct Cli {
    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,

    #[command(subcommand)]
    command: Option<Commands>,

    /// Script file to execute (if no subcommand is provided)
    script: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run an AutoHotkey script
    Run {
        /// Script file to execute
        script: PathBuf,

        /// Run with full platform support (hotkeys, etc.)
        #[arg(short, long)]
        platform: bool,

        /// Enable automatic daemon mode for hotkeys (default: true)
        #[arg(long, default_value = "true")]
        daemon: bool,

        /// Disable daemon mode even if hotkeys are detected
        #[arg(long)]
        no_daemon: bool,
    },

    /// Execute a script string directly
    Exec {
        /// Script code to execute
        code: String,

        /// Run with full platform support (hotkeys, etc.)
        #[arg(short, long)]
        platform: bool,
    },

    /// Run a script in daemon mode (always stays resident)
    Daemon {
        /// Script file to execute
        script: PathBuf,
    },

    /// Test hotkey callbacks without daemon mode
    Test {
        /// Script file to test
        script: PathBuf,
    },

    /// Parse and validate a script without executing
    Check {
        /// Script file to check
        script: PathBuf,
    },

    /// Show information about the current platform
    Info,

    /// Interactive REPL mode
    Repl,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging
    let log_level = if cli.debug {
        Level::DEBUG
    } else if cli.verbose {
        Level::INFO
    } else {
        Level::WARN
    };

    tracing_subscriber::fmt()
        .with_max_level(log_level)
        .with_target(false)
        .init();

    info!("AHK-RS starting up");

    match cli.command {
        Some(Commands::Run { script, platform, daemon, no_daemon }) => {
            run_script(script, platform, daemon && !no_daemon)
        }
        Some(Commands::Exec { code, platform }) => {
            exec_code(&code, platform)
        }
        Some(Commands::Daemon { script }) => {
            run_daemon(script)
        }
        Some(Commands::Test { script }) => {
            test_hotkey_callbacks(script)
        }
        Some(Commands::Check { script }) => {
            check_script(script)
        }
        Some(Commands::Info) => {
            show_info()
        }
        Some(Commands::Repl) => {
            run_repl()
        }
        None => {
            if let Some(script) = cli.script {
                // Default behavior: run the script with daemon detection
                run_script(script, false, true)
            } else {
                // No script provided, show help
                eprintln!("No script file provided. Use --help for usage information.");
                std::process::exit(1);
            }
        }
    }
}

fn run_script(script_path: PathBuf, with_platform: bool, enable_daemon: bool) -> Result<()> {
    info!("Running script: {}", script_path.display());

    if with_platform {
        let mut runtime = Runtime::new_with_platform()
            .context("Failed to create runtime with platform support")?;

        if enable_daemon {
            // 使用自动常驻检测
            runtime.execute_with_daemon(&script_path)
                .with_context(|| format!("Failed to execute script with daemon: {}", script_path.display()))?;
        } else {
            // 传统模式，不检测常驻
            runtime.execute_file(&script_path)
                .with_context(|| format!("Failed to execute script: {}", script_path.display()))?;
        }
    } else {
        let mut engine = Engine::new();

        engine.execute_file(&script_path)
            .with_context(|| format!("Failed to execute script: {}", script_path.display()))?;
    }

    info!("Script execution completed");
    Ok(())
}

fn run_daemon(script_path: PathBuf) -> Result<()> {
    info!("Running script in daemon mode: {}", script_path.display());

    let mut runtime = Runtime::new_with_platform()
        .context("Failed to create runtime for daemon mode")?;

    // 强制进入常驻模式
    runtime.execute_file(&script_path)
        .with_context(|| format!("Failed to execute script: {}", script_path.display()))?;

    // 无论是否有热键都进入常驻模式
    if runtime.has_hotkeys() {
        info!("Starting daemon mode with {} hotkeys", runtime.hotkey_count());
    } else {
        info!("Starting daemon mode without hotkeys (forced mode)");
    }

    runtime.start_daemon_mode()
        .context("Failed to start daemon mode")?;

    Ok(())
}

fn test_hotkey_callbacks(script_path: PathBuf) -> Result<()> {
    info!("Testing hotkey callbacks: {}", script_path.display());

    let mut runtime = Runtime::new_with_platform()
        .context("Failed to create runtime for hotkey testing")?;

    // 执行脚本并测试热键回调
    runtime.execute_with_hotkey_test(&script_path)
        .with_context(|| format!("Failed to test hotkey callbacks: {}", script_path.display()))?;

    info!("Hotkey callback testing completed");
    Ok(())
}

fn exec_code(code: &str, with_platform: bool) -> Result<()> {
    info!("Executing code: {}", code);

    if with_platform {
        let mut runtime = Runtime::new_with_platform()
            .context("Failed to create runtime with platform support")?;

        runtime.execute_script(code)
            .context("Failed to execute script code")?;
    } else {
        let mut engine = Engine::new();

        engine.execute_script(code)
            .context("Failed to execute script code")?;
    }

    info!("Code execution completed");
    Ok(())
}

fn check_script(script_path: PathBuf) -> Result<()> {
    info!("Checking script: {}", script_path.display());

    let mut engine = Engine::new();

    engine.load_file(&script_path)
        .with_context(|| format!("Failed to parse script: {}", script_path.display()))?;

    println!("✓ Script syntax is valid");
    Ok(())
}

fn show_info() -> Result<()> {
    println!("AHK-RS - Cross-platform AutoHotkey in Rust");
    println!();
    println!("Platform Information:");
    println!("  OS: {}", std::env::consts::OS);
    println!("  Architecture: {}", std::env::consts::ARCH);
    println!("  Family: {}", std::env::consts::FAMILY);
    println!();

    // Try to create platform components to see what's available
    println!("Platform Support:");

    match ahk_rt::PlatformManager::new() {
        Ok(mut pm) => {
            print!("  Hotkeys: ");
            match pm.init_hotkeys() {
                Ok(_) => println!("✓ Available"),
                Err(_) => println!("✗ Not available"),
            }

            print!("  Keyboard: ");
            match pm.init_keyboard() {
                Ok(_) => println!("✓ Available"),
                Err(_) => println!("✗ Not available"),
            }

            print!("  Window Management: ");
            match pm.init_window_manager() {
                Ok(_) => println!("✓ Available"),
                Err(_) => println!("✗ Not available"),
            }

            print!("  Mouse: ");
            match pm.init_mouse() {
                Ok(_) => println!("✓ Available"),
                Err(_) => println!("✗ Not available"),
            }
        }
        Err(e) => {
            println!("  Platform manager creation failed: {}", e);
        }
    }

    Ok(())
}

fn run_repl() -> Result<()> {
    println!("AHK-RS Interactive REPL");
    println!("Type 'exit' to quit, 'help' for help");
    println!();

    let mut engine = Engine::new();

    loop {
        print!("ahk> ");
        std::io::Write::flush(&mut std::io::stdout())?;

        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        match input {
            "exit" | "quit" => {
                println!("Goodbye!");
                break;
            }
            "help" => {
                println!("Available commands:");
                println!("  exit, quit - Exit the REPL");
                println!("  help - Show this help");
                println!("  vars - Show all variables");
                println!("  clear - Clear all variables");
                println!("  Any other input will be executed as AHK code");
            }
            "vars" => {
                let vars = engine.get_variables();
                if vars.is_empty() {
                    println!("No variables defined");
                } else {
                    println!("Variables:");
                    for (name, value) in vars {
                        println!("  {} = {}", name, value);
                    }
                }
            }
            "clear" => {
                engine = Engine::new();
                println!("Variables cleared");
            }
            _ => {
                match engine.execute_script(input) {
                    Ok(_) => {
                        // Show any variables that were set
                        let vars = engine.get_variables();
                        for (name, value) in vars {
                            if !name.starts_with("__") { // Skip internal variables
                                println!("{} = {}", name, value);
                            }
                        }
                    }
                    Err(e) => {
                        error!("Error: {}", e);
                    }
                }
            }
        }
    }

    Ok(())
}
