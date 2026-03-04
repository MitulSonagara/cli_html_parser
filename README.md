# CLI HTML Parser

A fast and simple Rust command-line tool that converts Markdown files into standalone, well-formatted HTML documents.

Built with performance and simplicity in mind, it uses `pulldown-cmark` for parsing Markdown and `maud` for templating the HTML output.

## Features

This parser supports standard Markdown along with several powerful extensions:

- **Tables**: Easily render tabular data.
- **Footnotes**: Add references and notes at the bottom of your documents.
- **Strikethrough**: Strike out text using `~~`.
- **Tasklists**: Render GitHub-style checkboxes (`[ ]` and `[x]`).
- **Smart Punctuation**: Automatically converts straight quotes to curly quotes, `--` to en-dashes, etc.
- **Heading Attributes**: Add custom IDs and classes to your headings.

## Requirements

- **Rust** and **Cargo** (Edition 2024 or later) installed on your system.

## Installation

1. Clone or download this repository.
2. Navigate to the project directory:
   ```bash
   cd cli_html_parser
   ```
3. Build the project using Cargo:
   ```bash
   cargo build --release
   ```
   The compiled binary will be available at `target/release/cli_html_parser`.

## Usage

The CLI tool requires an input Markdown file and an output HTML file path.

### Basic Command

```bash
cargo run -- --input <INPUT_FILE> --output <OUTPUT_FILE>
```

Or using the compiled binary directly:

```bash
./target/release/cli_html_parser -i <INPUT_FILE> -o <OUTPUT_FILE>
```

### Options

| Flag | Long Flag  | Description                             | Required |
| ---- | ---------- | --------------------------------------- | -------- |
| `-i` | `--input`  | Path to the source `.md` file to parse. | Yes      |
| `-o` | `--output` | Path to the output `.html` file.        | No\*     |

_\* Note: If the output path is not provided, the program will automatically generate an output file using the input filename with an `.html` extension._

## Example

We have provided sample files in the `examples/` directory to help you get started.

To convert the feature-rich sample to HTML:

```bash
cargo run -- -i examples/advanced.md -o examples/advanced.html
```

When you open `examples/advanced.html` in your web browser, you will see a fully rendered webpage containing your Markdown content!

## License

This project is open-source and available under the MIT License.
