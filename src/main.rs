mod builder;
mod cli;
mod output;
mod parse;
mod token;

use cli::parse_args;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn push_input_to_builder(g: &mut builder::Builder, input: &str) -> Result<Option<bool>, String> {
    if input.is_empty() {
        return Ok(None);
    }

    let immediate = g.push(input)?;
    Ok(Some(immediate))
}

fn confirm_execution(command: &str) -> Result<bool, String> {
    eprintln!("About to execute:");
    eprintln!("{}", command);
    eprint!("Continue? [y/N]: ");
    io::stderr().flush().unwrap();

    let mut response = String::new();
    io::stdin()
        .read_line(&mut response)
        .map_err(|e| e.to_string())?;

    let response = response.trim().to_lowercase();
    Ok(response == "y" || response == "yes")
}

fn execute_command(command: &str) -> Result<(), String> {
    eprintln!("Executing: {}", command);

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
        eprintln!("To finish, enter twice.");
        while !g.is_finish() && running.load(Ordering::SeqCst) {
            // Show prompt with bracket/quote state
            let opened = g.tokenizer.opened();
            if opened.is_empty() {
                eprint!("addf> ");
            } else {
                eprint!("...{}> ", opened);
            }
            io::stderr().flush().unwrap();

            let mut input = String::new();
            match io::stdin().read_line(&mut input) {
                Ok(0) => break, // EOF
                Ok(_) => {
                    if !running.load(Ordering::SeqCst) {
                        break; // Signal received
                    }
                    let trimmed = input.trim();

                    // Handle empty input - exit if we have some content to build
                    if trimmed.is_empty() {
                        if !g.parser.request.url.is_empty() {
                            break; // Exit if we have a URL to build
                        }
                        continue; // Otherwise continue waiting for input
                    }

                    // Handle special commands
                    if trimmed == "exit" || trimmed == "quit" {
                        break;
                    }

                    // Check for line continuation
                    if trimmed.ends_with('\\') {
                        let mut continued_input = trimmed[..trimmed.len() - 1].to_string();
                        continued_input.push(' ');

                        loop {
                            eprint!("... ");
                            io::stderr().flush().unwrap();

                            let mut line = String::new();
                            match io::stdin().read_line(&mut line) {
                                Ok(0) => break,
                                Ok(_) => {
                                    let line_trimmed = line.trim();
                                    if line_trimmed.ends_with('\\') {
                                        continued_input
                                            .push_str(&line_trimmed[..line_trimmed.len() - 1]);
                                        continued_input.push(' ');
                                    } else {
                                        continued_input.push_str(line_trimmed);
                                        break;
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Error reading input: {}", e);
                                    return Err(e.to_string());
                                }
                            }
                        }

                        if let Some(immediate) = push_input_to_builder(&mut g, &continued_input)? {
                            if immediate {
                                break; // Exit loop to handle immediate execution
                            }
                        }
                    } else {
                        if let Some(immediate) = push_input_to_builder(&mut g, &input)? {
                            if immediate {
                                break; // Exit loop to handle immediate execution
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error reading input: {}", e);
                    return Err(e.to_string());
                }
            }
        }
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
                eprintln!("Execution cancelled.");
                return Ok(());
            }
        }

        execute_command(&result)?;
        return Ok(());
    } else {
        println!("{}", result);
        io::stdout().flush().unwrap();
    }

    Ok(())
}

fn main() {
    // Setup signal handling
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        eprintln!("\nReceived Ctrl+C, exiting...");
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
