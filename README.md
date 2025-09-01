# ADDF

A CLI tool for rapidly sending HTTP requests. Parse keywords and generate appropriate shell scripts for curl, wget, or code in various languages.

The name 'ADDF' is used since it may sound similar to 'HTTP'.

## Installation

```bash
cargo install --git https://github.com/lumiknit/addf

addf --help
```

## Usage

- For `addf`, you can cram any keywords / arguments via command-line arguments
  and stdin.
  - URL, method, query params, headers, body, and some options.
- When you put all necessary information and enter double time,
  `addf` will build a command line script (or code) for you.

### Examples

```bash
addf httpbin.org POST
# curl \
#  -X "POST" \
#  "http://httpbin.org"
```

```bash
addf "DELETE"
# From here, `addf` will build a command line script (or code) for you.
www.example.com/main
-jq # Format with jq
auth: 123 # Set auth
{a: 20, b: [1, 2, 3,]} # JSON body

# curl \
#   -H "Authorization: 123" \
#   -H "Content-Type: application/json" \
#   -d '{
#         "a": 20,
#         "b": [
#                 1,
#                 2,
#                 3
#         ]
# }' \
#   "http://www.example.com/main" \
#   | jq
# EOF
```

### Interactive Mode

```bash
addf
```

### Direct Arguments

```bash
addf example.com GET
addf api.github.com/user POST auth: token123 '{"name": "test"}'
```

## Output Options

- `-curl` - Generate curl command (default)
- `-wget` - Generate wget command
- `-httpyac` - Generate httpyac file
- `-js` - Generate JavaScript fetch code
- `-py` - Generate Python requests code
- `-go` - Generate Go net/http code
- `-ruby` - Generate Ruby net/http code

## Format Options

- `-jq` - Format JSON output with jq
- `-yq` - Format YAML output with yq

## CLI Options

- `-i, --interactive` - Force interactive mode
- `-x, --immediate` - Execute generated commands immediately
- `-y, --yes` - Auto-confirm execution prompts
- `-h, --help` - Show help message

## Input Syntax

- **URL**: `example.com`, `https://api.example.com`
- **Method**: `GET`, `POST`, `PUT`, `DELETE`, etc.
- **Headers**: `auth: token`, `content-type: application/json`
- **Query params**: `key=value`, `search=query`
- **JSON body**: `{"key": "value"}`, `[1,2,3]`
- **File upload**: `field=@file.txt`
- **Execute**: `!` (with confirmation), `!!` (without confirmation)
