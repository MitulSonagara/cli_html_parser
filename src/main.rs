use clap::Parser;
use maud::{DOCTYPE, Markup, html};
use pulldown_cmark::{Options, Parser as MarkdownParser, html};
use std::{fs, path::PathBuf};

#[derive(Parser, Debug)]
#[command(version, about = "A fast CLI Markdown to HTML parser", long_about = None)]
struct Args {
    /// Input markdown file path
    #[arg(short, long)]
    input: PathBuf,

    /// Output html file path. If not provided, defaults to the input filename with a .html extension.
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn render_html_page(content: &str) -> Markup {
    html! {
        (DOCTYPE)
        html {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title {"Markdown Preview"}
                style {
                    (maud::PreEscaped("
                        body { font-family: system-ui, -apple-system, sans-serif; line-height: 1.6; max-width: 800px; margin: 0 auto; padding: 2rem; color: #333; }
                        h1, h2, h3 { color: #111; border-bottom: 1px solid #eee; padding-bottom: 0.3em; }
                        pre { background: #f6f8fa; padding: 1rem; border-radius: 4px; overflow-x: auto; }
                        code { background: #f6f8fa; padding: 0.2em 0.4em; border-radius: 3px; font-family: monospace; }
                        blockquote { border-left: 4px solid #dfe2e5; margin: 0; padding-left: 1rem; color: #6a737d; }
                        table { border-collapse: collapse; width: 100%; margin-bottom: 1rem; }
                        th, td { border: 1px solid #dfe2e5; padding: 6px 13px; }
                        th { background: #f6f8fa; }
                        img { max-width: 100%; border-radius: 4px; }
                    "))
                }
            }
            body {
                (maud::PreEscaped(content.to_string()))
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let markdown_input = fs::read_to_string(&args.input).map_err(|e| {
        format!(
            "Failed to read input file '{}': {}",
            args.input.display(),
            e
        )
    })?;

    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_SMART_PUNCTUATION);
    options.insert(Options::ENABLE_HEADING_ATTRIBUTES);

    let parser = MarkdownParser::new_ext(&markdown_input, options);

    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    let final_html = render_html_page(&html_output).into_string();

    let output_path = match args.output {
        Some(path) => path,
        None => args.input.with_extension("html"),
    };

    fs::write(&output_path, final_html).map_err(|e| {
        format!(
            "Failed to write output file '{}': {}",
            output_path.display(),
            e
        )
    })?;

    println!(
        "Successfully converted markdown to {}",
        output_path.display()
    );

    Ok(())
}
