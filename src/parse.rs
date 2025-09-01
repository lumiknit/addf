use crate::output::{OutputTool, generate_output};
use crate::token::Token;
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
}

impl HttpRequest {
    pub fn new() -> Self {
        HttpRequest {
            url: String::new(),
            method: "GET".to_string(),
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

    pub fn build_command(&self) -> String {
        generate_output(&self.output_tool, self)
    }
}

impl HttpParser {
    pub fn new() -> Self {
        HttpParser {
            request: HttpRequest::new(),
            waiting_for_header_value: None,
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
        if s == "!" {
            self.request.immediate = true;
            return Ok(true); // Return true to indicate execution should happen
        }
        if s == "!!" {
            self.request.immediate = true;
            self.request.yes = true;
            return Ok(true); // Return true to indicate execution should happen
        }

        // If waiting for header value, use this token as the value
        if let Some(header_name) = &self.waiting_for_header_value {
            self.request
                .headers
                .insert(header_name.clone(), s.to_string());
            self.waiting_for_header_value = None;
            return Ok(false);
        }

        // Check for flags
        if s.starts_with('-') {
            self.parse_flag(s);
            return Ok(false);
        }

        // Check for header (ends with :)
        if s.ends_with(':') {
            let header_name = normalize_header(&s[..s.len() - 1]);
            self.waiting_for_header_value = Some(header_name);
            return Ok(false);
        }

        // Check for multipart form data (contains =@)
        if s.contains("=@") && !s.contains(' ') {
            let parts: Vec<&str> = s.splitn(2, "=@").collect();
            if parts.len() == 2 {
                self.request
                    .form_data
                    .insert(parts[0].to_string(), parts[1].to_string());
                // Auto-set multipart content-type if not already set
                if !self.request.headers.contains_key("Content-Type") {
                    self.request.headers.insert(
                        "Content-Type".to_string(),
                        "multipart/form-data".to_string(),
                    );
                }
            }
            return Ok(false);
        }

        // Check for query parameter (contains =)
        if s.contains('=') && !s.contains(' ') {
            let parts: Vec<&str> = s.splitn(2, '=').collect();
            if parts.len() == 2 {
                self.request
                    .query_params
                    .insert(parts[0].to_string(), parts[1].to_string());
            }
            return Ok(false);
        }

        // Check for URL
        if self.request.url.is_empty() && is_url(s) {
            self.request.url = normalize_url(s);
            return Ok(false);
        }

        // Check for HTTP method
        if is_method(s) && self.request.method == "GET" {
            self.request.method = s.to_uppercase();
            return Ok(false);
        }

        // If none of the above, this might be a continuation of URL or ignored
        // For now, we'll ignore unknown raw tokens
        Ok(false)
    }

    fn process_json_token(&mut self, token: &Token) -> Result<bool, String> {
        // Any non-Raw token becomes JSON body
        let json_body = token.json(0);
        self.request.body = Some(json_body);

        // Set Content-Type header if not already set
        if !self.request.headers.contains_key("Content-Type") {
            self.request
                .headers
                .insert("Content-Type".to_string(), "application/json".to_string());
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

fn is_url(token: &str) -> bool {
    token.contains("://") || token.contains('.') || token.contains('/')
}

fn normalize_url(url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("$") {
        url.to_string()
    } else {
        format!("http://{}", url)
    }
}

fn is_method(token: &str) -> bool {
    matches!(
        token.to_uppercase().as_str(),
        "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS"
    )
}

fn to_header_case(s: &str) -> String {
    s.split('-')
        .map(|word| {
            let mut chars: Vec<char> = word.chars().collect();
            if !chars.is_empty() {
                chars[0] = chars[0].to_ascii_uppercase();
                for i in 1..chars.len() {
                    chars[i] = chars[i].to_ascii_lowercase();
                }
            }
            chars.into_iter().collect::<String>()
        })
        .collect::<Vec<String>>()
        .join("-")
}

fn normalize_header(header: &str) -> String {
    let lower = header.to_lowercase();

    // Handle X- headers - use proper case
    if lower.starts_with("x-") {
        return to_header_case(header);
    }

    let normalized = match lower.as_str() {
        s if s.contains("auth") => "Authorization".to_string(),
        s if s.contains("content") && s.contains("type") => "Content-Type".to_string(),
        s if s.contains("accept") && !s.contains("encoding") && !s.contains("language") => {
            "Accept".to_string()
        }
        s if s.contains("user") && s.contains("agent") => "User-Agent".to_string(),
        s if s.contains("host") => "Host".to_string(),
        s if s.contains("referer") => "Referer".to_string(),
        s if s.contains("origin") => "Origin".to_string(),
        s if s.contains("cookie") => "Cookie".to_string(),
        s if s.contains("ua") => "User-Agent".to_string(),
        s if s.contains("lang") || s.contains("al") => "Accept-Language".to_string(),
        s if s.contains("ae") || (s.contains("accept") && s.contains("encoding")) => {
            "Accept-Encoding".to_string()
        }
        s if s.contains("cache") && s.contains("control") => "Cache-Control".to_string(),
        s if s.contains("if") && s.contains("modified") => "If-Modified-Since".to_string(),
        s if s.contains("if") && s.contains("match") => "If-None-Match".to_string(),
        s if s.contains("range") => "Range".to_string(),
        _ => to_header_case(header),
    };

    normalized
}
