mod builder;
mod cli;
mod constants;
mod mime;
mod output;
mod parse;
mod token;
mod tui;
mod utils;

use cli::parse_args;
use constants::*;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub fn push_input_to_builder(
    g: &mut builder::Builder,
    input: &str,
) -> Result<Option<bool>, String> {
    if input.is_empty() {
        return Ok(None);
    }

    let immediate = g.push(input)?;
    Ok(Some(immediate))
}

fn confirm_execution(command: &str) -> Result<bool, String> {
    eprintln!("{}", ABOUT_TO_EXECUTE);
    eprintln!("{}", command);
    eprint!("{}", CONFIRM_PROMPT);
    io::stderr().flush().map_err(|e| e.to_string())?;

    let mut response = String::new();
    io::stdin()
        .read_line(&mut response)
        .map_err(|e| e.to_string())?;

    let response = response.trim().to_lowercase();
    Ok(response == CONFIRM_YES_SHORT || response == CONFIRM_YES_LONG)
}

fn execute_command(command: &str) -> Result<(), String> {
    eprintln!("{} {}", EXECUTING, command);

    let child = if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", command])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
    } else {
        Command::new("sh")
            .args(["-c", command])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
    };

    match child {
        Ok(mut child) => {
            let status = child
                .wait()
                .map_err(|e| format!("Failed to wait for command: {}", e))?;

            if !status.success() {
                return Err(format!(
                    "Command failed with exit code: {:?}",
                    status.code()
                ));
            }

            Ok(())
        }
        Err(e) => Err(format!("Failed to execute command: {}", e)),
    }
}

fn mainloop(
    args: Vec<String>,
    mut g: builder::Builder,
    running: Arc<AtomicBool>,
) -> Result<(), String> {
    let has_args = !args.is_empty();

    // Push args first
    for arg in args {
        g.push(&arg)?;
    }

    // If we have no args, force interactive mode, or no URL specified after processing args, enter interactive mode
    if !has_args || g.force_interactive || g.parser.request.url.is_empty() {
        // Use TUI mode
        return tui::run_tui(g, running);
    }

    // Check if we should exit due to signal
    if !running.load(Ordering::SeqCst) {
        return Ok(());
    }

    // Build
    let result = g.build()?;

    if g.parser.request.immediate {
        if !g.parser.request.yes {
            if !confirm_execution(&result)? {
                eprintln!("{}", EXECUTION_CANCELLED);
                return Ok(());
            }
        }

        execute_command(&result)?;
        return Ok(());
    } else {
        println!("{}", result);
        io::stdout().flush().map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn main() {
    // Setup signal handling
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        eprintln!("{}", SIGNAL_EXIT_MESSAGE);
        r.store(false, Ordering::SeqCst);
        std::process::exit(0);
    })
    .expect("Error setting Ctrl+C handler");

    let cli_result = parse_args();
    let g = builder::Builder::from_cli(&cli_result);

    if let Err(e) = mainloop(cli_result.args, g, running) {
        eprintln!("Error in main loop: {}", e);
        std::process::exit(1);
    }
}
