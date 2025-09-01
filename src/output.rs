use crate::parse::{Formatter, HttpRequest};

#[derive(Debug, Clone)]
pub enum OutputTool {
    Curl,
    Wget,
    Httpyac,
    JavaScript,
    Python,
    Go,
    Ruby,
}

pub trait OutputGenerator {
    fn generate(&self, request: &HttpRequest) -> String;
}

pub struct CurlGenerator;
pub struct WgetGenerator;
pub struct HttpyacGenerator;
pub struct JavaScriptGenerator;
pub struct PythonGenerator;
pub struct GoGenerator;
pub struct RubyGenerator;

impl OutputGenerator for CurlGenerator {
    fn generate(&self, request: &HttpRequest) -> String {
        let mut curl_args = vec!["curl".to_string()];

        if request.verbose {
            curl_args.push("-v".to_string());
        }

        if request.silent {
            curl_args.push("-s".to_string());
        }

        if request.follow_redirects {
            curl_args.push("-L".to_string());
        }

        if request.insecure {
            curl_args.push("-k".to_string());
        }

        if request.show_headers {
            curl_args.push("-i".to_string());
        }

        if let Some(timeout) = request.timeout {
            curl_args.push(format!("--max-time {}", timeout));
        }

        if let Some(max_redirects) = request.max_redirects {
            curl_args.push(format!("--max-redirs {}", max_redirects));
        }

        if let Some(user_agent) = &request.user_agent {
            curl_args.push(format!("-A \"{}\"", escape_shell(user_agent)));
        }

        if request.method != "GET" {
            curl_args.push(format!("-X \"{}\"", escape_shell(&request.method)));
        }

        // Add headers with proper escaping
        for (key, value) in &request.headers {
            curl_args.push(format!(
                "-H \"{}: {}\"",
                escape_shell(key),
                escape_shell(value)
            ));
        }

        // Handle body data
        if let Some(body) = &request.body {
            // Use single quotes by default, double quotes only if body contains single quotes or environment variables ($)
            if body.contains('\'') || body.contains('$') {
                curl_args.push(format!("-d \"{}\"", body.replace('"', "\\\"")));
            } else {
                curl_args.push(format!("-d '{}'", body));
            }
        }

        // Handle multipart form data
        for (key, file_path) in &request.form_data {
            curl_args.push(format!(
                "-F \"{}=@{}\"",
                escape_shell(key),
                escape_shell(file_path)
            ));
        }

        // Add URL with proper escaping
        let mut final_url = request.url.clone();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
                .collect();
            final_url = format!("{}?{}", final_url, params.join("&"));
        }
        curl_args.push(format!("\"{}\"", escape_shell(&final_url)));

        // Add formatting pipe
        match request.format {
            Formatter::JQ => curl_args.push("| jq".to_string()),
            Formatter::YQ => curl_args.push("| yq".to_string()),
            Formatter::None => {}
        }

        // Build the command
        curl_args.join(" \\\n  ")
    }
}

impl OutputGenerator for WgetGenerator {
    fn generate(&self, request: &HttpRequest) -> String {
        let mut wget_args = vec!["wget".to_string()];

        if request.verbose {
            wget_args.push("-d".to_string());
        }

        if request.silent {
            wget_args.push("-q".to_string());
        }

        if let Some(timeout) = request.timeout {
            wget_args.push(format!("--timeout={}", timeout));
        }

        if let Some(user_agent) = &request.user_agent {
            wget_args.push(format!("--user-agent=\"{}\"", escape_shell(user_agent)));
        }

        // Add method
        if request.method != "GET" {
            wget_args.push(format!("--method=\"{}\"", escape_shell(&request.method)));
        }

        // Add headers
        for (key, value) in &request.headers {
            wget_args.push(format!(
                "--header=\"{}: {}\"",
                escape_shell(key),
                escape_shell(value)
            ));
        }

        // Handle multipart form data
        if !request.form_data.is_empty() {
            // wget doesn't have great multipart support, but we can try --post-file
            let form_parts: Vec<String> = request
                .form_data
                .iter()
                .map(|(key, file_path)| format!("{}=@{}", key, file_path))
                .collect();
            wget_args.push(format!("--post-data=\"{}\"", form_parts.join("&")));
        } else if let Some(body) = &request.body {
            // Handle regular body
            if request.method == "POST" {
                wget_args.push(format!("--post-data=\"{}\"", escape_shell(body)));
            } else {
                wget_args.push(format!("--body-data=\"{}\"", escape_shell(body)));
            }
        }

        // Add URL
        let mut final_url = request.url.clone();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
                .collect();
            final_url = format!("{}?{}", final_url, params.join("&"));
        }
        wget_args.push(format!("\"{}\"", escape_shell(&final_url)));

        let wget_command = wget_args.join(" \\\n  ");

        // Add formatting pipe
        match request.format {
            Formatter::JQ => format!("{} -O - | jq", wget_command),
            Formatter::YQ => format!("{} -O - | yq", wget_command),
            Formatter::None => wget_command,
        }
    }
}

impl OutputGenerator for HttpyacGenerator {
    fn generate(&self, request: &HttpRequest) -> String {
        let mut lines = Vec::new();

        // Add method and URL
        let mut final_url = request.url.clone();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect();
            final_url = format!("{}?{}", final_url, params.join("&"));
        }

        lines.push(format!("{} {}", request.method, final_url));

        // Add headers
        for (key, value) in &request.headers {
            lines.push(format!("{}: {}", key, value));
        }

        if let Some(user_agent) = &request.user_agent {
            lines.push(format!("User-Agent: {}", user_agent));
        }

        // Add body
        if !request.form_data.is_empty() {
            // Multipart form data
            lines.push(String::new()); // Empty line before body
            lines.push("@form".to_string());
            for (key, value) in &request.form_data {
                if value.starts_with('@') {
                    let file_path = &value[1..];
                    lines.push(format!("{}=<{}", key, file_path));
                } else {
                    lines.push(format!("{}={}", key, value));
                }
            }
        } else if let Some(body) = &request.body {
            lines.push(String::new()); // Empty line before body
            lines.push(body.clone());
        }

        let httpyac_content = lines.join("\n");

        // Add formatting pipe if needed
        match request.format {
            Formatter::JQ => format!(
                "# httpyac file\n{}\n\n# To execute with formatting:\n# httpyac | jq",
                httpyac_content
            ),
            Formatter::YQ => format!(
                "# httpyac file\n{}\n\n# To execute with formatting:\n# httpyac | yq",
                httpyac_content
            ),
            Formatter::None => format!("# httpyac file\n{}", httpyac_content),
        }
    }
}

impl OutputGenerator for JavaScriptGenerator {
    fn generate(&self, request: &HttpRequest) -> String {
        let mut lines = Vec::new();

        // Build URL with query params
        let mut final_url = request.url.clone();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
                .collect();
            final_url = format!("{}?{}", final_url, params.join("&"));
        }

        lines.push("// JavaScript fetch request".to_string());
        lines.push(format!("const response = await fetch('{}', {{", final_url));
        lines.push(format!("  method: '{}',", request.method));

        // Add headers
        if !request.headers.is_empty() || request.user_agent.is_some() {
            lines.push("  headers: {".to_string());

            for (key, value) in &request.headers {
                lines.push(format!(
                    "    '{}': '{}',",
                    key.replace('\'', "\\'"),
                    value.replace('\'', "\\'")
                ));
            }

            if let Some(user_agent) = &request.user_agent {
                lines.push(format!(
                    "    'User-Agent': '{}',",
                    user_agent.replace('\'', "\\'")
                ));
            }

            lines.push("  },".to_string());
        }

        // Handle multipart form data
        if !request.form_data.is_empty() {
            lines.push("  body: (() => {".to_string());
            lines.push("    const formData = new FormData();".to_string());
            for (key, file_path) in &request.form_data {
                lines.push(format!(
                    "    // Note: You'll need to read file '{}' and create a File object",
                    file_path
                ));
                lines.push(format!("    // formData.append('{}', file);", key));
            }
            lines.push("    return formData;".to_string());
            lines.push("  })(),".to_string());
        } else if let Some(body) = &request.body {
            // Handle regular body
            lines.push(format!("  body: '{}',", body.replace('\'', "\\'")));
        }

        lines.push("});".to_string());
        lines.push("".to_string());

        match request.format {
            Formatter::JQ => {
                lines.push("const data = await response.json();".to_string());
                lines.push(
                    "// Use jq equivalent processing or JSON.stringify(data, null, 2)".to_string(),
                );
                lines.push("console.log(JSON.stringify(data, null, 2));".to_string());
            }
            Formatter::YQ => {
                lines.push("const text = await response.text();".to_string());
                lines.push("// Use yaml parsing library".to_string());
                lines.push("console.log(text);".to_string());
            }
            Formatter::None => {
                lines.push("const data = await response.json();".to_string());
                lines.push("console.log(data);".to_string());
            }
        }

        lines.join("\n")
    }
}

impl OutputGenerator for PythonGenerator {
    fn generate(&self, request: &HttpRequest) -> String {
        let mut lines = Vec::new();

        lines.push("# Python requests".to_string());
        lines.push("import requests".to_string());

        match request.format {
            Formatter::JQ => lines.push("import json".to_string()),
            Formatter::YQ => lines.push("import yaml".to_string()),
            Formatter::None => {}
        }

        lines.push("".to_string());

        // Build URL with query params
        let final_url = request.url.clone();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| {
                    format!(
                        "    '{}': '{}'",
                        k.replace('\'', "\\'"),
                        v.replace('\'', "\\'")
                    )
                })
                .collect();
            lines.push("params = {".to_string());
            lines.extend(params);
            lines.push("}".to_string());
            lines.push("".to_string());
        }

        // Add headers
        if !request.headers.is_empty() || request.user_agent.is_some() {
            lines.push("headers = {".to_string());

            for (key, value) in &request.headers {
                lines.push(format!(
                    "    '{}': '{}',",
                    key.replace('\'', "\\'"),
                    value.replace('\'', "\\'")
                ));
            }

            if let Some(user_agent) = &request.user_agent {
                lines.push(format!(
                    "    'User-Agent': '{}',",
                    user_agent.replace('\'', "\\'")
                ));
            }

            lines.push("}".to_string());
            lines.push("".to_string());
        }

        // Build request call
        let mut request_args = vec![format!("'{}'", final_url)];

        if !request.headers.is_empty() || request.user_agent.is_some() {
            request_args.push("headers=headers".to_string());
        }

        if !request.query_params.is_empty() {
            request_args.push("params=params".to_string());
        }

        // Handle multipart form data
        if !request.form_data.is_empty() {
            lines.push("files = {".to_string());
            for (key, file_path) in &request.form_data {
                lines.push(format!(
                    "    '{}': open('{}', 'rb'),",
                    key.replace('\'', "\\'"),
                    file_path.replace('\'', "\\'")
                ));
            }
            lines.push("}".to_string());
            lines.push("".to_string());
            request_args.push("files=files".to_string());
        } else if let Some(body) = &request.body {
            // Handle regular body
            lines.push(format!("data = '{}'", body.replace('\'', "\\'")));
            lines.push("".to_string());
            request_args.push("data=data".to_string());
        }

        if let Some(timeout) = request.timeout {
            request_args.push(format!("timeout={}", timeout));
        }

        let method_call = match request.method.as_str() {
            "GET" => format!("requests.get({})", request_args.join(", ")),
            "POST" => format!("requests.post({})", request_args.join(", ")),
            "PUT" => format!("requests.put({})", request_args.join(", ")),
            "DELETE" => format!("requests.delete({})", request_args.join(", ")),
            "PATCH" => format!("requests.patch({})", request_args.join(", ")),
            "HEAD" => format!("requests.head({})", request_args.join(", ")),
            "OPTIONS" => format!("requests.options({})", request_args.join(", ")),
            _ => format!(
                "requests.request('{}', {})",
                request.method,
                request_args.join(", ")
            ),
        };

        lines.push(format!("response = {}", method_call));
        lines.push("".to_string());

        match request.format {
            Formatter::JQ => {
                lines.push("data = response.json()".to_string());
                lines.push("print(json.dumps(data, indent=2))".to_string());
            }
            Formatter::YQ => {
                lines.push("data = yaml.safe_load(response.text)".to_string());
                lines.push("print(yaml.dump(data, default_flow_style=False))".to_string());
            }
            Formatter::None => {
                lines.push("print(response.text)".to_string());
            }
        }

        lines.join("\n")
    }
}

impl OutputGenerator for GoGenerator {
    fn generate(&self, request: &HttpRequest) -> String {
        let mut lines = Vec::new();

        lines.push("// Go net/http request".to_string());
        lines.push("package main".to_string());
        lines.push("".to_string());
        lines.push("import (".to_string());
        lines.push("    \"fmt\"".to_string());
        lines.push("    \"io\"".to_string());
        lines.push("    \"net/http\"".to_string());
        lines.push("    \"strings\"".to_string());

        if !request.form_data.is_empty() {
            lines.push("    \"bytes\"".to_string());
            lines.push("    \"mime/multipart\"".to_string());
            lines.push("    \"os\"".to_string());
        }

        if request.timeout.is_some() {
            lines.push("    \"time\"".to_string());
        }

        match request.format {
            Formatter::JQ => {
                lines.push("    \"encoding/json\"".to_string());
            }
            Formatter::YQ => {
                lines.push("    \"gopkg.in/yaml.v2\"".to_string());
            }
            Formatter::None => {}
        }

        lines.push(")".to_string());
        lines.push("".to_string());
        lines.push("func main() {".to_string());

        // Build URL with query params
        let mut final_url = request.url.clone();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
                .collect();
            final_url = format!("{}?{}", final_url, params.join("&"));
        }

        // Create request body
        if !request.form_data.is_empty() {
            // Multipart form data
            lines.push("    var b bytes.Buffer".to_string());
            lines.push("    writer := multipart.NewWriter(&b)".to_string());
            lines.push("".to_string());

            for (key, value) in &request.form_data {
                if value.starts_with('@') {
                    let file_path = &value[1..];
                    lines.push(format!("    // Add file field '{}'", key));
                    lines.push(format!(
                        "    fileWriter, err := writer.CreateFormFile(\"{}\", \"{}\")",
                        key, file_path
                    ));
                    lines.push("    if err != nil {".to_string());
                    lines.push("        panic(err)".to_string());
                    lines.push("    }".to_string());
                    lines.push(format!("    file, err := os.Open(\"{}\")", file_path));
                    lines.push("    if err != nil {".to_string());
                    lines.push("        panic(err)".to_string());
                    lines.push("    }".to_string());
                    lines.push("    defer file.Close()".to_string());
                    lines.push("    _, err = io.Copy(fileWriter, file)".to_string());
                    lines.push("    if err != nil {".to_string());
                    lines.push("        panic(err)".to_string());
                    lines.push("    }".to_string());
                } else {
                    lines.push(format!("    writer.WriteField(\"{}\", \"{}\")", key, value));
                }
            }

            lines.push("    writer.Close()".to_string());
            lines.push("".to_string());
            lines.push(format!(
                "    req, err := http.NewRequest(\"{}\", \"{}\", &b)",
                request.method, final_url
            ));
            lines.push("    if err != nil {".to_string());
            lines.push("        panic(err)".to_string());
            lines.push("    }".to_string());
            lines.push(
                "    req.Header.Set(\"Content-Type\", writer.FormDataContentType())".to_string(),
            );
        } else if let Some(body) = &request.body {
            lines.push(format!("    body := strings.NewReader(`{}`)", body));
            lines.push(format!(
                "    req, err := http.NewRequest(\"{}\", \"{}\", body)",
                request.method, final_url
            ));
        } else {
            lines.push(format!(
                "    req, err := http.NewRequest(\"{}\", \"{}\", nil)",
                request.method, final_url
            ));
        }

        lines.push("    if err != nil {".to_string());
        lines.push("        panic(err)".to_string());
        lines.push("    }".to_string());
        lines.push("".to_string());

        // Add headers
        for (key, value) in &request.headers {
            lines.push(format!("    req.Header.Set(\"{}\", \"{}\")", key, value));
        }

        if let Some(user_agent) = &request.user_agent {
            lines.push(format!(
                "    req.Header.Set(\"User-Agent\", \"{}\")",
                user_agent
            ));
        }

        if !request.headers.is_empty() || request.user_agent.is_some() {
            lines.push("".to_string());
        }

        // Create client and make request
        lines.push("    client := &http.Client{}".to_string());

        if let Some(timeout) = request.timeout {
            lines.push(format!(
                "    client.Timeout = time.Duration({}) * time.Second",
                timeout
            ));
        }

        lines.push("    resp, err := client.Do(req)".to_string());
        lines.push("    if err != nil {".to_string());
        lines.push("        panic(err)".to_string());
        lines.push("    }".to_string());
        lines.push("    defer resp.Body.Close()".to_string());
        lines.push("".to_string());

        lines.push("    body, err := io.ReadAll(resp.Body)".to_string());
        lines.push("    if err != nil {".to_string());
        lines.push("        panic(err)".to_string());
        lines.push("    }".to_string());
        lines.push("".to_string());

        match request.format {
            Formatter::JQ => {
                lines.push("    var jsonData interface{}".to_string());
                lines.push("    err = json.Unmarshal(body, &jsonData)".to_string());
                lines.push("    if err != nil {".to_string());
                lines.push("        panic(err)".to_string());
                lines.push("    }".to_string());
                lines.push(
                    "    prettyJSON, _ := json.MarshalIndent(jsonData, \"\", \"  \")".to_string(),
                );
                lines.push("    fmt.Println(string(prettyJSON))".to_string());
            }
            Formatter::YQ => {
                lines.push("    var yamlData interface{}".to_string());
                lines.push("    err = yaml.Unmarshal(body, &yamlData)".to_string());
                lines.push("    if err != nil {".to_string());
                lines.push("        panic(err)".to_string());
                lines.push("    }".to_string());
                lines.push("    yamlOutput, _ := yaml.Marshal(yamlData)".to_string());
                lines.push("    fmt.Println(string(yamlOutput))".to_string());
            }
            Formatter::None => {
                lines.push("    fmt.Println(string(body))".to_string());
            }
        }

        lines.push("}".to_string());

        lines.join("\n")
    }
}

impl OutputGenerator for RubyGenerator {
    fn generate(&self, request: &HttpRequest) -> String {
        let mut lines = Vec::new();

        lines.push("# Ruby HTTP request".to_string());
        lines.push("require 'net/http'".to_string());
        lines.push("require 'uri'".to_string());
        lines.push("require 'json'".to_string());

        if !request.form_data.is_empty() {
            lines.push("require 'net/http/post/multipart'".to_string());
        }

        match request.format {
            Formatter::YQ => lines.push("require 'yaml'".to_string()),
            _ => {}
        }

        lines.push("".to_string());

        // Build URL with query params
        let mut final_url = request.url.clone();
        if !request.query_params.is_empty() {
            let params: Vec<String> = request
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
                .collect();
            final_url = format!("{}?{}", final_url, params.join("&"));
        }

        lines.push(format!("uri = URI('{}')", final_url));
        lines.push("".to_string());

        lines.push("http = Net::HTTP.new(uri.host, uri.port)".to_string());
        lines.push("http.use_ssl = true if uri.scheme == 'https'".to_string());

        if let Some(timeout) = request.timeout {
            lines.push(format!("http.read_timeout = {}", timeout));
        }

        lines.push("".to_string());

        // Create request
        let request_class = match request.method.as_str() {
            "GET" => "Net::HTTP::Get",
            "POST" => "Net::HTTP::Post",
            "PUT" => "Net::HTTP::Put",
            "DELETE" => "Net::HTTP::Delete",
            "PATCH" => "Net::HTTP::Patch",
            "HEAD" => "Net::HTTP::Head",
            "OPTIONS" => "Net::HTTP::Options",
            _ => "Net::HTTPGenericRequest",
        };

        lines.push(format!("request = {}.new(uri)", request_class));
        lines.push("".to_string());

        // Add headers
        for (key, value) in &request.headers {
            lines.push(format!(
                "request['{}'] = '{}'",
                key,
                value.replace('\'', "\\'")
            ));
        }

        if let Some(user_agent) = &request.user_agent {
            lines.push(format!(
                "request['User-Agent'] = '{}'",
                user_agent.replace('\'', "\\'")
            ));
        }

        if !request.headers.is_empty() || request.user_agent.is_some() {
            lines.push("".to_string());
        }

        // Add body
        if !request.form_data.is_empty() {
            // Multipart form data
            lines.push("form_data = {}".to_string());
            for (key, value) in &request.form_data {
                if value.starts_with('@') {
                    let file_path = &value[1..];
                    lines.push(format!("form_data['{}'] = UploadIO.new(File.open('{}'), 'application/octet-stream')", key, file_path));
                } else {
                    lines.push(format!(
                        "form_data['{}'] = '{}'",
                        key,
                        value.replace('\'', "\\'")
                    ));
                }
            }
            lines.push("request = Net::HTTP::Post::Multipart.new(uri, form_data)".to_string());
            lines.push("".to_string());
        } else if let Some(body) = &request.body {
            lines.push(format!("request.body = '{}'", body.replace('\'', "\\'")));
            lines.push("".to_string());
        }

        lines.push("response = http.request(request)".to_string());
        lines.push("".to_string());

        match request.format {
            Formatter::JQ => {
                lines.push("data = JSON.parse(response.body)".to_string());
                lines.push("puts JSON.pretty_generate(data)".to_string());
            }
            Formatter::YQ => {
                lines.push("data = YAML.safe_load(response.body)".to_string());
                lines.push("puts YAML.dump(data)".to_string());
            }
            Formatter::None => {
                lines.push("puts response.body".to_string());
            }
        }

        lines.join("\n")
    }
}

pub fn generate_output(tool: &OutputTool, request: &HttpRequest) -> String {
    match tool {
        OutputTool::Curl => CurlGenerator.generate(request),
        OutputTool::Wget => WgetGenerator.generate(request),
        OutputTool::Httpyac => HttpyacGenerator.generate(request),
        OutputTool::JavaScript => JavaScriptGenerator.generate(request),
        OutputTool::Python => PythonGenerator.generate(request),
        OutputTool::Go => GoGenerator.generate(request),
        OutputTool::Ruby => RubyGenerator.generate(request),
    }
}

fn escape_shell(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn url_encode(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            ' ' => "%20".to_string(),
            '!' => "%21".to_string(),
            '"' => "%22".to_string(),
            '#' => "%23".to_string(),
            '$' => "%24".to_string(),
            '%' => "%25".to_string(),
            '&' => "%26".to_string(),
            '\'' => "%27".to_string(),
            '(' => "%28".to_string(),
            ')' => "%29".to_string(),
            '*' => "%2A".to_string(),
            '+' => "%2B".to_string(),
            ',' => "%2C".to_string(),
            '/' => "%2F".to_string(),
            ':' => "%3A".to_string(),
            ';' => "%3B".to_string(),
            '<' => "%3C".to_string(),
            '=' => "%3D".to_string(),
            '>' => "%3E".to_string(),
            '?' => "%3F".to_string(),
            '@' => "%40".to_string(),
            '[' => "%5B".to_string(),
            '\\' => "%5C".to_string(),
            ']' => "%5D".to_string(),
            '^' => "%5E".to_string(),
            '`' => "%60".to_string(),
            '{' => "%7B".to_string(),
            '|' => "%7C".to_string(),
            '}' => "%7D".to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}
