use crate::{parse, token::Tokenizer};

use super::cli;

pub struct Builder {
    pub force_interactive: bool,

    pub tokenizer: Tokenizer,
    pub parser: parse::HttpParser,
}

impl Builder {
    pub fn from_cli(cli: &cli::CliResult) -> Self {
        let mut builder = Builder {
            force_interactive: cli.interactive,
            tokenizer: Tokenizer::new(),
            parser: parse::HttpParser::new(),
        };

        // Set CLI flags on the parser's request
        builder.parser.request.immediate = cli.immediate;
        builder.parser.request.yes = cli.yes;

        builder
    }

    /// Pushes input to the tokenizer and processes any completed tokens through the parser.
    /// Returns true if immediate execution is requested (! flag found).
    pub fn push(&mut self, input: &str) -> Result<bool, String> {
        self.tokenizer.push(input)?;

        // Process any complete tokens
        let tokens = self.tokenizer.flush();
        for token in tokens {
            if self.parser.process_token(&token)? {
                return Ok(true); // Immediate execution requested
            }
        }

        Ok(false)
    }

    /// Checks if we should continue in the interactive loop
    /// Returns false to continue the loop, true would exit (but we handle exit in main loop now)
    pub fn is_finish(&self) -> bool {
        // Never finish automatically - let main loop handle exit conditions
        false
    }

    /// Builds the final curl command
    pub fn build(&mut self) -> Result<String, String> {
        // Flush any remaining tokens
        let tokens = self.tokenizer.flush();
        for token in tokens {
            self.parser.process_token(&token)?;
        }

        let request = &self.parser.request;
        if request.url.is_empty() {
            return Err("No URL specified".to_string());
        }

        Ok(request.build_command())
    }
}
