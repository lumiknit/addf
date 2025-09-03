#[derive(Debug)]
pub struct CliResult {
    pub args: Vec<String>,
    pub interactive: bool,
    pub yes: bool,
    pub immediate: bool,
}

impl Default for CliResult {
    fn default() -> Self {
        CliResult {
            args: Vec::new(),
            interactive: false,
            yes: false,
            immediate: false,
        }
    }
}

fn print_help() {
    eprintln!("ADDF - HTTP request CLI tool");
    eprintln!("Usage:");
    eprintln!("  addf [options] [keywords...]");
    eprintln!("  addf (interactive mode)");
    eprintln!("");
    eprintln!("Options:");
    eprintln!("  -i, --interactive    Force interactive mode");
    eprintln!("  -x, --immediate      Execute generated commands immediately");
    eprintln!("  -y, --yes             Automatically answer 'yes' to prompt");
    eprintln!("  -h, --help          Show this help message");
    eprintln!("");
    eprintln!("Examples:");
    eprintln!("  addf example.com GET");
    eprintln!("  addf api.github.com/user POST auth: token123 {{\"name\": \"test\"}}");
    eprintln!("  addf -i example.com GET  # Start interactive mode with initial tokens");
}

pub fn parse_args() -> CliResult {
    let mut cli_result = CliResult::default();

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            "-i" | "--interactive" => {
                cli_result.interactive = true;
            }
            "-y" | "--yes" => {
                cli_result.yes = true;
            }
            "-x" | "--immediate" => {
                cli_result.immediate = true;
            }
            _ => cli_result.args.push(arg),
        }
    }

    cli_result
}
