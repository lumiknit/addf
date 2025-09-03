use crate::constants::*;
use crate::mime::MimeMapper;
use crate::output::{OutputTool, generate_output};
use crate::token::Token;
use crate::utils::{is_method, is_url, normalize_header, normalize_url};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Formatter {
    None,
    JQ,
    YQ,
}

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub query_params: HashMap<String, String>,
    pub form_data: HashMap<String, String>, // For multipart form data

    // Other
    /// If immediate is true, (e.g. '!' is given), execute immediately
    pub immediate: bool,

    /// If '!!' is given, immediate run without confirmation.
    pub yes: bool,

    /// Post-formatter
    pub format: Formatter,

    /// If verbose is true, curl -v
    pub verbose: bool,

    /// Additional curl options
    pub silent: bool,
    pub follow_redirects: bool,
    pub insecure: bool,
    pub show_headers: bool,
    pub timeout: Option<u32>,
    pub max_redirects: Option<u32>,
    pub user_agent: Option<String>,

    /// Output tool selection
    pub output_tool: OutputTool,
}

pub struct HttpParser {
    pub request: HttpRequest,
    waiting_for_header_value: Option<String>,
    mime_mapper: MimeMapper,
}

impl Default for HttpRequest {
    fn default() -> Self {
        HttpRequest {
            url: String::new(),
            method: DEFAULT_METHOD.to_string(),
            headers: HashMap::new(),
            body: None,
            query_params: HashMap::new(),
            form_data: HashMap::new(),
            immediate: false,
            yes: false,
            format: Formatter::None,
            verbose: false,
            silent: false,
            follow_redirects: false,
            insecure: false,
            show_headers: false,
            timeout: None,
            max_redirects: None,
            user_agent: None,
            output_tool: OutputTool::Curl,
        }
    }
}

impl HttpRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build_command(&self) -> String {
        generate_output(&self.output_tool, self)
    }
}

impl HttpParser {
    pub fn new() -> Self {
        HttpParser {
            request: HttpRequest::new(),
            waiting_for_header_value: None,
            mime_mapper: MimeMapper::new(),
        }
    }

    pub fn process_token(&mut self, token: &Token) -> Result<bool, String> {
        match token {
            Token::Raw(s) => self.process_raw_token(s),
            _ => self.process_json_token(token),
        }
    }

    fn process_raw_token(&mut self, s: &str) -> Result<bool, String> {
        // Handle special bang tokens
        if let Some(immediate) = self.handle_bang_token(s) {
            return Ok(immediate);
        }

        // If waiting for header value, use this token as the value
        if self.handle_header_value(s)? {
            return Ok(false);
        }

        // Check for flags
        if s.starts_with('-') {
            self.parse_flag(s);
            return Ok(false);
        }

        // Check for header (ends with :)
        if self.handle_header_name(s) {
            return Ok(false);
        }

        // Check for multipart form data (contains =@)
        if self.handle_form_data(s) {
            return Ok(false);
        }

        // Check for query parameter (contains =)
        if self.handle_query_param(s) {
            return Ok(false);
        }

        // Check for URL
        if self.handle_url(s) {
            return Ok(false);
        }

        // Check for HTTP method
        if self.handle_method(s) {
            return Ok(false);
        }

        // If none of the above, this might be a continuation of URL or ignored
        // For now, we'll ignore unknown raw tokens
        Ok(false)
    }

    fn handle_bang_token(&mut self, s: &str) -> Option<bool> {
        match s {
            TOKEN_IMMEDIATE => {
                self.request.immediate = true;
                Some(true) // Return true to indicate execution should happen
            }
            TOKEN_IMMEDIATE_YES => {
                self.request.immediate = true;
                self.request.yes = true;
                Some(true) // Return true to indicate execution should happen
            }
            _ => None,
        }
    }

    fn handle_header_value(&mut self, s: &str) -> Result<bool, String> {
        if let Some(header_name) = &self.waiting_for_header_value {
            let header_value = if header_name.to_lowercase() == "content-type"
                || header_name.to_lowercase() == "accept"
            {
                // Apply MIME mapping if it doesn't contain '/'
                self.mime_mapper.expand_mime_if_needed(s)
            } else {
                s.to_string()
            };

            self.request
                .headers
                .insert(header_name.clone(), header_value);
            self.waiting_for_header_value = None;
            return Ok(true);
        }
        Ok(false)
    }

    fn handle_header_name(&mut self, s: &str) -> bool {
        if s.ends_with(':') {
            let header_name = normalize_header(&s[..s.len() - 1]);
            self.waiting_for_header_value = Some(header_name);
            return true;
        }
        false
    }

    fn handle_form_data(&mut self, s: &str) -> bool {
        if s.contains(FORM_DATA_FILE_PREFIX) && !s.contains(' ') {
            let parts: Vec<&str> = s.splitn(2, FORM_DATA_FILE_PREFIX).collect();
            if parts.len() == 2 {
                self.request
                    .form_data
                    .insert(parts[0].to_string(), parts[1].to_string());
                // Auto-set multipart content-type if not already set
                if !self.request.headers.contains_key(HEADER_CONTENT_TYPE) {
                    self.request.headers.insert(
                        HEADER_CONTENT_TYPE.to_string(),
                        MIME_MULTIPART_FORM_DATA.to_string(),
                    );
                }
            }
            return true;
        }
        false
    }

    fn handle_query_param(&mut self, s: &str) -> bool {
        if s.contains(QUERY_PARAM_SEPARATOR) && !s.contains(' ') {
            let parts: Vec<&str> = s.splitn(2, QUERY_PARAM_SEPARATOR).collect();
            if parts.len() == 2 {
                self.request
                    .query_params
                    .insert(parts[0].to_string(), parts[1].to_string());
            }
            return true;
        }
        false
    }

    fn handle_url(&mut self, s: &str) -> bool {
        if self.request.url.is_empty() && is_url(s) {
            self.request.url = normalize_url(s);
            return true;
        }
        false
    }

    fn handle_method(&mut self, s: &str) -> bool {
        if is_method(s) && self.request.method == DEFAULT_METHOD {
            self.request.method = s.to_uppercase();
            return true;
        }
        false
    }

    fn process_json_token(&mut self, token: &Token) -> Result<bool, String> {
        // Any non-Raw token becomes JSON body
        let json_body = token.json(0);
        self.request.body = Some(json_body);

        // Set Content-Type header if not already set
        if !self.request.headers.contains_key(HEADER_CONTENT_TYPE) {
            self.request.headers.insert(
                HEADER_CONTENT_TYPE.to_string(),
                MIME_APPLICATION_JSON.to_string(),
            );
        }

        Ok(false)
    }

    fn parse_flag(&mut self, flag: &str) {
        match flag {
            "-jq" => self.request.format = Formatter::JQ,
            "-yq" => self.request.format = Formatter::YQ,
            "-v" | "--verbose" => self.request.verbose = true,
            "-s" | "--silent" => self.request.silent = true,
            "-L" | "--location" => self.request.follow_redirects = true,
            "-k" | "--insecure" => self.request.insecure = true,
            "-i" | "--include" => self.request.show_headers = true,
            "-curl" => self.request.output_tool = OutputTool::Curl,
            "-wget" => self.request.output_tool = OutputTool::Wget,
            "-httpyac" => self.request.output_tool = OutputTool::Httpyac,
            "-js" | "--javascript" => self.request.output_tool = OutputTool::JavaScript,
            "-py" | "--python" => self.request.output_tool = OutputTool::Python,
            "-go" => self.request.output_tool = OutputTool::Go,
            "-ruby" => self.request.output_tool = OutputTool::Ruby,
            "-bang" => self.request.immediate = true,
            _ => {
                // Handle flags with values
                if let Some(stripped) = flag.strip_prefix("-max-time=") {
                    if let Ok(timeout) = stripped.parse::<u32>() {
                        self.request.timeout = Some(timeout);
                    }
                } else if let Some(stripped) = flag.strip_prefix("-max-redirs=") {
                    if let Ok(max_redirects) = stripped.parse::<u32>() {
                        self.request.max_redirects = Some(max_redirects);
                    }
                } else if let Some(stripped) = flag.strip_prefix("-A=") {
                    self.request.user_agent = Some(stripped.to_string());
                } else if let Some(stripped) = flag.strip_prefix("-user-agent=") {
                    self.request.user_agent = Some(stripped.to_string());
                }
            }
        }
    }
}
