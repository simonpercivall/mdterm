mod config;
mod diagram;
mod export;
mod image;
mod json;
mod markdown;
mod style;
mod theme;
mod viewer;

use std::io::{self, IsTerminal, Read};
use std::{fs, process};

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "mdterm",
    version,
    about = "Terminal Markdown viewer with style"
)]
struct Cli {
    /// Markdown file(s) to view
    files: Vec<String>,

    /// Theme
    #[arg(long, short = 'T', value_enum)]
    theme: Option<theme::ThemeKind>,

    /// Display width override (0 = auto)
    #[arg(long, short = 'w', default_value = "0")]
    width: usize,

    /// Slide mode (horizontal rules become slide separators)
    #[arg(long, short = 's')]
    slides: bool,

    /// Deprecated: file watching is now always active
    #[arg(long, short = 'f', hide = true)]
    follow: bool,

    /// Show line numbers in code blocks
    #[arg(long, short = 'l')]
    line_numbers: bool,

    /// Export format instead of interactive view (html)
    #[arg(long)]
    export: Option<String>,

    /// Disable colors
    #[arg(long)]
    no_color: bool,
}

/// A CLI override bypasses config theme validation and its warning.
fn initial_theme(cli: Option<theme::ThemeKind>, config: &config::Config) -> theme::Theme {
    match cli {
        Some(kind) => kind.theme(),
        None => match theme::ThemeKind::from_name(&config.theme) {
            Some(kind) => kind.theme(),
            None => {
                let fallback = theme::ThemeKind::default();
                let expected = theme::ThemeKind::ALL
                    .iter()
                    .map(|kind| kind.name())
                    .collect::<Vec<_>>()
                    .join(", ");
                eprintln!(
                    "mdterm: unknown theme '{}' in config, using {} (expected {})",
                    config.theme,
                    fallback.name(),
                    expected
                );
                fallback.theme()
            }
        },
    }
}

fn main() {
    let cli = Cli::parse();
    let config = config::Config::load();

    let initial_theme = initial_theme(cli.theme, &config);

    let line_numbers = cli.line_numbers || config.line_numbers;
    let width = if cli.width > 0 {
        cli.width
    } else if config.width > 0 {
        config.width
    } else {
        0
    };

    // Read content: stdin or file(s)
    let (content, filename) = if cli.files.is_empty() {
        if io::stdin().is_terminal() {
            eprintln!("Usage: mdterm [OPTIONS] <FILE>...");
            eprintln!("       command | mdterm");
            eprintln!();
            eprintln!("Try 'mdterm --help' for more information.");
            process::exit(1);
        }
        const MAX_STDIN_BYTES: u64 = 100 * 1024 * 1024; // 100 MB
        let mut buf = String::new();
        let n = io::stdin()
            .take(MAX_STDIN_BYTES + 1)
            .read_to_string(&mut buf)
            .unwrap_or_else(|e| {
                eprintln!("Error reading stdin: {}", e);
                process::exit(1);
            });
        if n as u64 > MAX_STDIN_BYTES {
            eprintln!("Error: stdin input exceeds 100 MB limit");
            process::exit(1);
        }
        (buf, "<stdin>".to_string())
    } else {
        let path = &cli.files[0];
        let c = fs::read_to_string(path).unwrap_or_else(|e| {
            eprintln!("Error reading '{}': {}", path, e);
            process::exit(1);
        });
        (c, path.clone())
    };

    let is_json = filename.ends_with(".json");

    // Export mode
    if let Some(ref fmt) = cli.export {
        match fmt.as_str() {
            "html" => {
                let w = if width > 0 { width } else { 80 };
                export::to_html(&content, w, &initial_theme, &filename);
            }
            _ => {
                eprintln!("Unknown export format '{}'. Supported: html", fmt);
                process::exit(1);
            }
        }
        return;
    }

    // Interactive or piped
    if io::stdout().is_terminal() && !cli.no_color {
        let opts = viewer::ViewerOptions {
            files: cli.files,
            initial_content: content,
            filename,
            theme: initial_theme,
            slide_mode: cli.slides,
            line_numbers,
            width_override: if width > 0 { Some(width) } else { None },
        };
        if let Err(e) = viewer::run(opts) {
            eprintln!("Viewer error: {}", e);
            process::exit(1);
        }
    } else {
        let w = if width > 0 {
            width
        } else {
            crossterm::terminal::size()
                .map(|(c, _)| c as usize)
                .unwrap_or(80)
        };
        let (lines, _) = if is_json {
            match json::render(&content, w, &initial_theme) {
                Ok(result) => result,
                Err(e) => {
                    eprintln!("JSON parse error: {}", e);
                    process::exit(1);
                }
            }
        } else {
            markdown::render(&content, w, &initial_theme, line_numbers)
        };
        let wrapped = style::wrap_lines(&lines, w);
        if cli.no_color {
            viewer::print_lines_plain(&wrapped);
        } else {
            viewer::print_lines(&wrapped);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::ThemeKind;

    fn config_with_theme(name: &str) -> config::Config {
        config::Config {
            theme: name.to_string(),
            line_numbers: false,
            width: 0,
        }
    }

    #[test]
    fn paper_is_default_with_or_without_a_config_file() {
        let partial: config::Config = toml::from_str("width = 80").unwrap();
        for config in [config::Config::default(), partial] {
            assert_eq!(config.theme, "paper");
            assert_eq!(initial_theme(None, &config).name(), "paper");
        }
    }

    #[test]
    fn cli_theme_overrides_config() {
        let t = initial_theme(Some(ThemeKind::Light), &config_with_theme("dark"));
        assert_eq!(t.name(), "light");
    }

    #[test]
    fn unknown_config_theme_falls_back_to_paper() {
        let t = initial_theme(None, &config_with_theme("latte"));
        assert_eq!(t.name(), "paper");
    }

    #[test]
    fn config_dark_name_selects_dark() {
        let t = initial_theme(None, &config_with_theme("dark"));
        assert_eq!(t.name(), "dark");
    }
}
