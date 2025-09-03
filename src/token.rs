/// token module provides tokenizing
use std::collections::HashMap;

#[derive(Debug)]
pub enum Token {
    Raw(String),

    // JSON-like types
    Null,
    True,
    False,
    Num(f64),
    Str(String),
    Arr(Box<Vec<Token>>),
    Obj(Box<HashMap<String, Token>>),
}

impl Token {
    pub fn json(&self, indent: usize) -> String {
        match self {
            Token::Raw(s) => self.escape_string(s),
            Token::Null => "null".to_string(),
            Token::True => "true".to_string(),
            Token::False => "false".to_string(),
            Token::Num(n) => self.format_number(*n),
            Token::Str(s) => self.escape_string(s),
            Token::Arr(arr) => self.format_array(arr, indent),
            Token::Obj(obj) => self.format_object(obj, indent),
        }
    }

    fn format_number(&self, n: f64) -> String {
        if n.fract() == 0.0 && n.is_finite() {
            format!("{}", n as i64)
        } else {
            format!("{}", n)
        }
    }

    fn escape_string(&self, s: &str) -> String {
        // Always use double quotes for JSON strings
        let mut result = String::from('"');
        for ch in s.chars() {
            match ch {
                '"' => result.push_str("\\\""),
                '\\' => result.push_str("\\\\"),
                '\n' => result.push_str("\\n"),
                '\r' => result.push_str("\\r"),
                '\t' => result.push_str("\\t"),
                c if c.is_control() => {
                    result.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => result.push(c),
            }
        }
        result.push('"');
        result
    }

    fn format_array(&self, arr: &[Token], indent: usize) -> String {
        if arr.len() <= 1 {
            // Compact format for empty or single-element arrays
            let inner = if arr.is_empty() {
                String::new()
            } else {
                arr[0].json(indent + 1)
            };
            format!("[{}]", inner)
        } else {
            // Multi-line format
            let tab_indent = "\t".repeat(indent);
            let next_tab_indent = "\t".repeat(indent + 1);
            let mut result = String::from("[\n");

            for (i, item) in arr.iter().enumerate() {
                result.push_str(&next_tab_indent);
                result.push_str(&item.json(indent + 1));
                if i < arr.len() - 1 {
                    result.push(',');
                }
                result.push('\n');
            }

            result.push_str(&tab_indent);
            result.push(']');
            result
        }
    }

    fn format_object(&self, obj: &HashMap<String, Token>, indent: usize) -> String {
        if obj.len() <= 1 {
            // Compact format for empty or single-entry objects
            if obj.is_empty() {
                "{}".to_string()
            } else {
                let (key, value) = obj.iter().next().unwrap();
                format!(
                    "{{\"{}\": {}}}",
                    self.escape_key(key),
                    value.json(indent + 1)
                )
            }
        } else {
            // Multi-line format
            let tab_indent = "\t".repeat(indent);
            let next_tab_indent = "\t".repeat(indent + 1);
            let mut result = String::from("{\n");

            let mut entries: Vec<_> = obj.iter().collect();
            entries.sort_by_key(|(k, _)| *k); // Sort keys for consistent output

            for (i, (key, value)) in entries.iter().enumerate() {
                result.push_str(&next_tab_indent);
                result.push_str(&format!(
                    "\"{}\": {}",
                    self.escape_key(key),
                    value.json(indent + 1)
                ));
                if i < entries.len() - 1 {
                    result.push(',');
                }
                result.push('\n');
            }

            result.push_str(&tab_indent);
            result.push('}');
            result
        }
    }

    fn escape_key(&self, s: &str) -> String {
        // Keys in JSON objects should always use double quotes for compatibility
        let mut result = String::new();
        for ch in s.chars() {
            match ch {
                '"' => result.push_str("\\\""),
                '\\' => result.push_str("\\\\"),
                '\n' => result.push_str("\\n"),
                '\r' => result.push_str("\\r"),
                '\t' => result.push_str("\\t"),
                c if c.is_control() => {
                    result.push_str(&format!("\\u{:04x}", c as u32));
                }
                c => result.push(c),
            }
        }
        result
    }
}

pub struct Tokenizer {
    pub tokens: Vec<Token>,
    buffer: String,
    bracket_stack: Vec<char>,
    in_string: Option<char>,
    escape_next: bool,
    in_comment: bool,
}

impl Default for Tokenizer {
    fn default() -> Self {
        Tokenizer {
            tokens: Vec::new(),
            buffer: String::new(),
            bracket_stack: Vec::new(),
            in_string: None,
            escape_next: false,
            in_comment: false,
        }
    }
}

impl Tokenizer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, s: &str) -> Result<(), String> {
        for ch in s.chars() {
            self.process_char(ch)?;
        }
        Ok(())
    }

    fn process_char(&mut self, ch: char) -> Result<(), String> {
        if self.escape_next {
            self.buffer.push(self.unescape_char(ch));
            self.escape_next = false;
            return Ok(());
        }

        // Handle strings first (before comment and newline processing)
        if let Some(quote_char) = self.in_string {
            if ch == '\\' {
                self.escape_next = true;
                return Ok(());
            }
            if ch == quote_char {
                self.in_string = None;
                if self.bracket_stack.is_empty() {
                    self.push_raw_token();
                } else {
                    self.buffer.push('"');
                }
            } else {
                self.buffer.push(ch);
            }
            return Ok(());
        }

        // Handle newline - reset comment state (but not if we're in a string)
        if ch == '\n' || ch == '\r' {
            if self.in_comment {
                self.in_comment = false;
                return Ok(());
            }
        }

        // Skip everything if we're in a comment
        if self.in_comment {
            return Ok(());
        }

        match ch {
            '#' => {
                self.push_current_token()?;
                self.in_comment = true;
            }
            '"' | '\'' => {
                if self.bracket_stack.is_empty() {
                    self.push_current_token()?;
                    self.in_string = Some(ch);
                } else {
                    self.buffer.push('"');
                    self.in_string = Some(ch);
                }
            }
            '(' | '[' | '{' => {
                self.push_current_token()?;
                self.bracket_stack.push(ch);
                self.buffer.push(self.normalize_bracket(ch));
            }
            ')' | ']' | '}' => {
                if self.bracket_stack.is_empty() {
                    return Err("Unexpected closing bracket".to_string());
                }
                let last = self.bracket_stack.last().copied().unwrap();
                if !self.is_matching_bracket(last, ch) {
                    return Err("Mismatched brackets".to_string());
                }
                self.buffer.push(self.normalize_bracket(ch));
                self.bracket_stack.pop();
                if self.bracket_stack.is_empty() {
                    self.push_json_token()?;
                }
            }
            ' ' | '\t' | '\n' | '\r' => {
                if self.bracket_stack.is_empty() {
                    self.push_current_token()?;
                } else {
                    self.buffer.push(ch);
                }
            }
            _ => {
                self.buffer.push(ch);
            }
        }
        Ok(())
    }

    fn push_current_token(&mut self) -> Result<(), String> {
        if !self.buffer.is_empty() {
            if self.bracket_stack.is_empty() {
                self.push_raw_token();
            }
        }
        Ok(())
    }

    fn push_raw_token(&mut self) {
        if !self.buffer.is_empty() {
            let token = Token::Raw(self.buffer.clone());
            self.tokens.push(token);
            self.buffer.clear();
        }
    }

    fn push_json_token(&mut self) -> Result<(), String> {
        if !self.buffer.is_empty() {
            let json_str = self.buffer.clone();
            let token = self.parse_json(&json_str)?;
            self.tokens.push(token);
            self.buffer.clear();
        }
        Ok(())
    }

    fn parse_json(&self, s: &str) -> Result<Token, String> {
        let trimmed = s.trim();

        if trimmed == "null" {
            return Ok(Token::Null);
        }
        if trimmed == "true" {
            return Ok(Token::True);
        }
        if trimmed == "false" {
            return Ok(Token::False);
        }

        if let Ok(num) = trimmed.parse::<f64>() {
            return Ok(Token::Num(num));
        }

        if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
            let content = &trimmed[1..trimmed.len() - 1];
            return Ok(Token::Str(content.to_string()));
        }

        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            let inner = &trimmed[1..trimmed.len() - 1].trim();
            if inner.is_empty() {
                return Ok(Token::Arr(Box::new(Vec::new())));
            }

            let inner_trimmed = inner.trim();
            if !inner_trimmed.contains(',')
                && !inner_trimmed.contains('{')
                && !inner_trimmed.contains('[')
            {
                return self.parse_json(inner_trimmed);
            }

            let elements = self.parse_json_array(inner)?;
            return Ok(Token::Arr(Box::new(elements)));
        }

        if trimmed.starts_with('{') && trimmed.ends_with('}') {
            let inner = &trimmed[1..trimmed.len() - 1].trim();
            if inner.is_empty() {
                return Ok(Token::Obj(Box::new(HashMap::new())));
            }

            let pairs = self.parse_json_object(inner)?;
            return Ok(Token::Obj(Box::new(pairs)));
        }

        Ok(Token::Raw(s.to_string()))
    }

    fn parse_json_array(&self, s: &str) -> Result<Vec<Token>, String> {
        let mut elements = Vec::new();
        let mut current = String::new();
        let mut depth = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for ch in s.chars() {
            if escape_next {
                current.push(ch);
                escape_next = false;
                continue;
            }

            if in_string {
                if ch == '\\' {
                    escape_next = true;
                    current.push(ch);
                } else if ch == '"' {
                    in_string = false;
                    current.push(ch);
                } else {
                    current.push(ch);
                }
                continue;
            }

            match ch {
                '"' => {
                    in_string = true;
                    current.push(ch);
                }
                '[' | '{' => {
                    depth += 1;
                    current.push(ch);
                }
                ']' | '}' => {
                    depth -= 1;
                    current.push(ch);
                }
                ',' if depth == 0 => {
                    if !current.trim().is_empty() {
                        elements.push(self.parse_json(&current)?);
                    }
                    current.clear();
                }
                _ => {
                    current.push(ch);
                }
            }
        }

        if !current.trim().is_empty() {
            elements.push(self.parse_json(&current)?);
        }

        Ok(elements)
    }

    fn parse_json_object(&self, s: &str) -> Result<HashMap<String, Token>, String> {
        let mut map = HashMap::new();
        let mut current = String::new();
        let mut depth = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for ch in s.chars() {
            if escape_next {
                current.push(ch);
                escape_next = false;
                continue;
            }

            if in_string {
                if ch == '\\' {
                    escape_next = true;
                    current.push(ch);
                } else if ch == '"' {
                    in_string = false;
                    current.push(ch);
                } else {
                    current.push(ch);
                }
                continue;
            }

            match ch {
                '"' => {
                    in_string = true;
                    current.push(ch);
                }
                '[' | '{' => {
                    depth += 1;
                    current.push(ch);
                }
                ']' | '}' => {
                    depth -= 1;
                    current.push(ch);
                }
                ',' if depth == 0 => {
                    if !current.trim().is_empty() {
                        let (key, value) = self.parse_key_value(&current)?;
                        map.insert(key, value);
                    }
                    current.clear();
                }
                _ => {
                    current.push(ch);
                }
            }
        }

        if !current.trim().is_empty() {
            let (key, value) = self.parse_key_value(&current)?;
            map.insert(key, value);
        }

        Ok(map)
    }

    fn parse_key_value(&self, s: &str) -> Result<(String, Token), String> {
        let mut colon_pos = None;
        let mut depth = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for (i, ch) in s.chars().enumerate() {
            if escape_next {
                escape_next = false;
                continue;
            }

            if in_string {
                if ch == '\\' {
                    escape_next = true;
                } else if ch == '"' {
                    in_string = false;
                }
                continue;
            }

            match ch {
                '"' => in_string = true,
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                ':' if depth == 0 => {
                    colon_pos = Some(i);
                    break;
                }
                _ => {}
            }
        }

        let colon_pos = colon_pos.ok_or("Missing ':' in key-value pair")?;
        let key_part = s[..colon_pos].trim();
        let value_part = s[colon_pos + 1..].trim();

        let key = if key_part.starts_with('"') && key_part.ends_with('"') && key_part.len() >= 2 {
            key_part[1..key_part.len() - 1].to_string()
        } else {
            key_part.to_string()
        };

        let value = self.parse_json(value_part)?;
        Ok((key, value))
    }

    fn normalize_bracket(&self, ch: char) -> char {
        match ch {
            '(' => '[',
            ')' => ']',
            _ => ch,
        }
    }

    fn is_matching_bracket(&self, open: char, close: char) -> bool {
        matches!((open, close), ('(', ')') | ('[', ']') | ('{', '}'))
    }

    fn unescape_char(&self, ch: char) -> char {
        match ch {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '\\' => '\\',
            '"' => '"',
            '\'' => '\'',
            _ => ch,
        }
    }

    pub fn flush(&mut self) -> Vec<Token> {
        // Only push current token if we're not in the middle of parsing
        if self.bracket_stack.is_empty() && self.in_string.is_none() {
            self.push_current_token().unwrap_or(());
        }
        let mut result = Vec::new();
        result.append(&mut self.tokens);
        result
    }

    pub fn opened(&self) -> String {
        let mut result = self.bracket_stack.iter().collect::<String>();
        if self.in_string.is_some() {
            result.push('"');
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokenization() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("hello world").unwrap();
        let tokens = tokenizer.flush();

        assert_eq!(tokens.len(), 2);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected Raw token"),
        }
        match &tokens[1] {
            Token::Raw(s) => assert_eq!(s, "world"),
            _ => panic!("Expected Raw token"),
        }
    }

    #[test]
    fn test_json_parsing() {
        let mut tokenizer = Tokenizer::new();
        tokenizer
            .push("(42) {a: \"hello\"} [true, false, null]")
            .unwrap();
        let tokens = tokenizer.flush();

        assert_eq!(tokens.len(), 3);
        match &tokens[0] {
            Token::Num(n) => assert_eq!(*n, 42.0),
            _ => panic!("Expected Num token, got {:?}", tokens[0]),
        }
        match &tokens[1] {
            Token::Obj(_) => {}
            _ => panic!("Expected Obj token, got {:?}", tokens[1]),
        }
        match &tokens[2] {
            Token::Arr(_) => {}
            _ => panic!("Expected Arr token, got {:?}", tokens[2]),
        }
    }

    #[test]
    fn test_quoted_strings() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("\"hello world\" 'test string'").unwrap();
        let tokens = tokenizer.flush();

        assert_eq!(tokens.len(), 2);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "hello world"),
            _ => panic!("Expected Raw token"),
        }
        match &tokens[1] {
            Token::Raw(s) => assert_eq!(s, "test string"),
            _ => panic!("Expected Raw token"),
        }
    }

    #[test]
    fn test_unclosed_brackets() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("hello {a: ").unwrap();
        assert_eq!(tokenizer.opened(), "{");

        tokenizer.push("42}").unwrap();
        assert_eq!(tokenizer.opened(), "");

        let tokens = tokenizer.flush();
        assert_eq!(tokens.len(), 2);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected Raw token"),
        }
    }

    #[test]
    fn test_comment_handling() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("hello # this is a comment").unwrap();
        let tokens = tokenizer.flush();

        assert_eq!(tokens.len(), 1);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected Raw token"),
        }
    }

    #[test]
    fn test_multiline_comment() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("hello # comment\n").unwrap(); // Add newline to end comment
        tokenizer.push("world").unwrap();
        let tokens = tokenizer.flush();

        assert_eq!(tokens.len(), 2);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected Raw token"),
        }
        match &tokens[1] {
            Token::Raw(s) => assert_eq!(s, "world"),
            _ => panic!("Expected Raw token"),
        }
    }

    #[test]
    fn test_nested_brackets() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("hello [42, 24]").unwrap(); // Multi-element array
        assert_eq!(tokenizer.opened(), "");

        let tokens = tokenizer.flush();
        assert_eq!(tokens.len(), 2);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected Raw token"),
        }
        match &tokens[1] {
            Token::Arr(arr) => {
                assert_eq!(arr.len(), 2);
                match &arr[0] {
                    Token::Num(n) => assert_eq!(*n, 42.0),
                    _ => panic!("Expected Num token in array"),
                }
                match &arr[1] {
                    Token::Num(n) => assert_eq!(*n, 24.0),
                    _ => panic!("Expected Num token in array"),
                }
            }
            _ => panic!("Expected Arr token, got {:?}", tokens[1]),
        }
    }

    #[test]
    fn test_bracket_state_tracking() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("hello (").unwrap();
        assert_eq!(tokenizer.opened(), "(");

        tokenizer.push("[").unwrap();
        assert_eq!(tokenizer.opened(), "([");

        tokenizer.push("{").unwrap();
        assert_eq!(tokenizer.opened(), "([{");

        tokenizer.push("a: 42}").unwrap();
        assert_eq!(tokenizer.opened(), "([");

        tokenizer.push("]").unwrap();
        assert_eq!(tokenizer.opened(), "(");

        tokenizer.push(")").unwrap();
        assert_eq!(tokenizer.opened(), "");
    }

    #[test]
    fn test_multiline_quoted_strings() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("hello \"line1\n").unwrap();
        assert_eq!(tokenizer.opened(), "\"");

        // flush should not return the incomplete string
        let tokens1 = tokenizer.flush();
        assert_eq!(tokens1.len(), 1); // Only "hello"
        match &tokens1[0] {
            Token::Raw(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected Raw token"),
        }

        tokenizer.push("line2\n").unwrap();
        assert_eq!(tokenizer.opened(), "\"");

        // Still incomplete
        let tokens2 = tokenizer.flush();
        assert_eq!(tokens2.len(), 0); // No new complete tokens

        tokenizer.push("line3\" world").unwrap();
        assert_eq!(tokenizer.opened(), "");

        let tokens3 = tokenizer.flush();
        assert_eq!(tokens3.len(), 2); // The completed string and "world"
        match &tokens3[0] {
            Token::Raw(s) => assert_eq!(s, "line1\nline2\nline3"),
            _ => panic!("Expected Raw token with multiline content"),
        }
        match &tokens3[1] {
            Token::Raw(s) => assert_eq!(s, "world"),
            _ => panic!("Expected Raw token"),
        }
    }

    #[test]
    fn test_multiline_quotes_with_comments() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("start \"hello\n").unwrap();
        assert_eq!(tokenizer.opened(), "\"");

        tokenizer
            .push("# this is inside string, not comment\n")
            .unwrap();
        assert_eq!(tokenizer.opened(), "\"");

        tokenizer.push("world\" end").unwrap();
        assert_eq!(tokenizer.opened(), "");

        let tokens = tokenizer.flush();
        assert_eq!(tokens.len(), 3);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "start"),
            _ => panic!("Expected Raw token"),
        }
        match &tokens[1] {
            Token::Raw(s) => assert_eq!(s, "hello\n# this is inside string, not comment\nworld"),
            _ => panic!("Expected Raw token with comment inside string"),
        }
        match &tokens[2] {
            Token::Raw(s) => assert_eq!(s, "end"),
            _ => panic!("Expected Raw token"),
        }
    }

    #[test]
    fn test_multiline_quotes_with_escapes() {
        let mut tokenizer = Tokenizer::new();
        tokenizer.push("\"line1\\n\n").unwrap();
        assert_eq!(tokenizer.opened(), "\"");

        tokenizer.push("line2\\\"quote\\\"\\n\n").unwrap();
        assert_eq!(tokenizer.opened(), "\"");

        tokenizer.push("line3\"").unwrap();
        assert_eq!(tokenizer.opened(), "");

        let tokens = tokenizer.flush();
        assert_eq!(tokens.len(), 1);
        match &tokens[0] {
            Token::Raw(s) => assert_eq!(s, "line1\n\nline2\"quote\"\n\nline3"),
            _ => panic!("Expected Raw token with escaped content"),
        }
    }

    #[test]
    fn test_json_output() {
        // Test basic types
        assert_eq!(Token::Null.json(0), "null");
        assert_eq!(Token::True.json(0), "true");
        assert_eq!(Token::False.json(0), "false");

        // Test number formatting
        assert_eq!(Token::Num(42.0).json(0), "42");
        assert_eq!(Token::Num(3.14).json(0), "3.14");
        assert_eq!(Token::Num(-0.0).json(0), "0");

        // Test string escaping - always use double quotes for JSON
        assert_eq!(Token::Str("hello".to_string()).json(0), "\"hello\"");
        assert_eq!(Token::Raw("world".to_string()).json(0), "\"world\"");
        assert_eq!(
            Token::Str("line1\nline2\ttab".to_string()).json(0),
            "\"line1\\nline2\\ttab\""
        );
        // Test string with single quote - should still use double quotes
        assert_eq!(
            Token::Str("it's a test".to_string()).json(0),
            "\"it's a test\""
        );

        // Test empty/single element arrays
        let empty_arr = Token::Arr(Box::new(Vec::new()));
        assert_eq!(empty_arr.json(0), "[]");

        let single_arr = Token::Arr(Box::new(vec![Token::Num(42.0)]));
        assert_eq!(single_arr.json(0), "[42]");

        // Test multi-element array
        let multi_arr = Token::Arr(Box::new(vec![
            Token::Num(1.0),
            Token::Str("test".to_string()),
            Token::True,
        ]));
        let expected = "[\n\t1,\n\t\"test\",\n\ttrue\n]";
        assert_eq!(multi_arr.json(0), expected);

        // Test empty/single entry objects
        let empty_obj = Token::Obj(Box::new(HashMap::new()));
        assert_eq!(empty_obj.json(0), "{}");

        let mut single_map = HashMap::new();
        single_map.insert("key".to_string(), Token::Str("value".to_string()));
        let single_obj = Token::Obj(Box::new(single_map));
        assert_eq!(single_obj.json(0), "{\"key\": \"value\"}");

        // Test multi-entry object
        let mut multi_map = HashMap::new();
        multi_map.insert("name".to_string(), Token::Str("test".to_string()));
        multi_map.insert("age".to_string(), Token::Num(25.0));
        multi_map.insert("active".to_string(), Token::True);
        let multi_obj = Token::Obj(Box::new(multi_map));
        let result = multi_obj.json(0);

        // Check that it contains the expected structure (order may vary due to HashMap)
        assert!(result.starts_with("{\n"));
        assert!(result.ends_with("\n}"));
        assert!(result.contains("\"active\": true"));
        assert!(result.contains("\"age\": 25"));
        assert!(result.contains("\"name\": \"test\""));
    }

    #[test]
    fn test_json_nested_indentation() {
        // Test nested structures with proper indentation
        let inner_arr = Token::Arr(Box::new(vec![Token::Num(1.0), Token::Num(2.0)]));
        let mut obj_map = HashMap::new();
        obj_map.insert("numbers".to_string(), inner_arr);
        obj_map.insert("text".to_string(), Token::Str("hello".to_string()));
        let outer_obj = Token::Obj(Box::new(obj_map));

        let result = outer_obj.json(0);
        assert!(result.contains("\t\"numbers\": [\n\t\t1,\n\t\t2\n\t]"));
        assert!(result.contains("\t\"text\": \"hello\""));
    }
}
