/// Constants used throughout the application

// Default values
pub const DEFAULT_METHOD: &str = "GET";
pub const DEFAULT_PROTOCOL: &str = "http://";

// HTTP Methods
pub const SUPPORTED_METHODS: &[&str] =
    &["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];

// Common header names
pub const HEADER_CONTENT_TYPE: &str = "Content-Type";
pub const HEADER_AUTHORIZATION: &str = "Authorization";
pub const HEADER_ACCEPT: &str = "Accept";
pub const HEADER_USER_AGENT: &str = "User-Agent";
pub const HEADER_HOST: &str = "Host";
pub const HEADER_ORIGIN: &str = "Origin";
pub const HEADER_REFERER: &str = "Referer";
pub const HEADER_COOKIE: &str = "Cookie";
pub const HEADER_ACCEPT_LANGUAGE: &str = "Accept-Language";
pub const HEADER_ACCEPT_ENCODING: &str = "Accept-Encoding";
pub const HEADER_CACHE_CONTROL: &str = "Cache-Control";
pub const HEADER_IF_MODIFIED_SINCE: &str = "If-Modified-Since";
pub const HEADER_IF_NONE_MATCH: &str = "If-None-Match";
pub const HEADER_RANGE: &str = "Range";

// MIME types
pub const MIME_APPLICATION_JSON: &str = "application/json";
pub const MIME_MULTIPART_FORM_DATA: &str = "multipart/form-data";

// Special tokens
pub const TOKEN_IMMEDIATE: &str = "!";
pub const TOKEN_IMMEDIATE_YES: &str = "!!";

// File extensions
pub const FORM_DATA_FILE_PREFIX: &str = "=@";
pub const QUERY_PARAM_SEPARATOR: &str = "=";

// Prompts and messages
pub const CONFIRM_PROMPT: &str = "Continue? [y/N]: ";
pub const CONFIRM_YES_SHORT: &str = "y";
pub const CONFIRM_YES_LONG: &str = "yes";

// Error messages
pub const ERROR_NO_URL: &str = "No URL specified";
pub const ERROR_UNEXPECTED_BRACKET: &str = "Unexpected closing bracket";
pub const ERROR_MISMATCHED_BRACKETS: &str = "Mismatched brackets";
pub const ERROR_MISSING_COLON: &str = "Missing ':' in key-value pair";

// CLI help text
pub const APP_NAME: &str = "ADDF - HTTP request CLI tool";
pub const SIGNAL_EXIT_MESSAGE: &str = "\nReceived Ctrl+C, exiting...";
pub const EXECUTION_CANCELLED: &str = "Execution cancelled.";
pub const ABOUT_TO_EXECUTE: &str = "About to execute:";
pub const EXECUTING: &str = "Executing:";
