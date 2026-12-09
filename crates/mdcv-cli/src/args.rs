use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "mdcv",
    version,
    about = "Markdown to HTML, PowerPoint and Word"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Render a Markdown file.
    Build(BuildArgs),
    /// Check that a Markdown file renders, without writing anything.
    Validate(ValidateArgs),
    /// Show the structure of a Markdown file.
    Inspect {
        /// Markdown file to read, or a directory to list the files of.
        input: PathBuf,
        /// Project settings file; its `files` list sets the order for a directory.
        #[arg(long, value_name = "FILE")]
        config: Option<PathBuf>,
    },
    /// List, inspect, check and create themes.
    #[command(subcommand)]
    Theme(ThemeCommand),
    /// Print the version and what Mermaid rendering will use.
    Version {
        /// Mermaid CLI executable. Defaults to `mmdc` on PATH.
        #[arg(long, value_name = "PATH")]
        mmdc: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum ThemeCommand {
    /// List built-in themes and those found on disk.
    List(ThemeDirs),
    /// Show a theme after inheritance is applied.
    Inspect {
        /// Theme name or directory.
        theme: String,
        #[command(flatten)]
        dirs: ThemeDirs,
    },
    /// Check a theme and its layouts.
    Validate {
        /// Theme name or directory.
        theme: String,
        #[command(flatten)]
        dirs: ThemeDirs,
    },
    /// Start a new theme based on an existing one.
    Create {
        /// Lowercase letters, digits and `-`.
        name: String,
        /// Theme to start from.
        #[arg(long, default_value = "default")]
        extends: String,
        /// Directory the theme's own directory is created in.
        #[arg(long, default_value = "themes")]
        dir: PathBuf,
        #[command(flatten)]
        dirs: ThemeDirs,
    },
}

#[derive(Debug, Args)]
pub struct ThemeDirs {
    /// Additional directory to search for themes (repeatable).
    #[arg(long = "theme-dir", value_name = "DIR")]
    pub theme_dirs: Vec<PathBuf>,
}

impl ThemeDirs {
    /// `--theme-dir` first, then `./themes`.
    pub fn search_path(&self) -> Vec<PathBuf> {
        let mut dirs = self.theme_dirs.clone();
        dirs.push(PathBuf::from("themes"));
        dirs
    }
}

#[derive(Debug, Args)]
pub struct ValidateArgs {
    /// Markdown file, or directory of them, to check.
    pub input: PathBuf,

    /// Output format whose limitations are checked.
    #[arg(long, value_enum, default_value = "pptx")]
    pub to: Format,

    /// Theme name or directory. Overrides the `theme` frontmatter key.
    #[arg(long)]
    pub theme: Option<String>,

    /// Additional directory to search for themes (repeatable).
    #[arg(long = "theme-dir", value_name = "DIR")]
    pub theme_dirs: Vec<PathBuf>,

    /// Additional directory to load images from (repeatable).
    #[arg(long = "asset-dir", value_name = "DIR")]
    pub asset_dirs: Vec<PathBuf>,

    /// Project settings file.
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Download `https://` images with curl. Only for documents you trust.
    #[arg(long)]
    pub allow_remote_images: bool,

    /// Mermaid CLI executable. Defaults to `mmdc` on PATH.
    #[arg(long, value_name = "PATH", conflicts_with = "no_mermaid")]
    pub mmdc: Option<String>,

    /// Do not run Mermaid CLI.
    #[arg(long)]
    pub no_mermaid: bool,

    /// Fail when there are warnings.
    #[arg(long)]
    pub strict: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    Html,
    Pptx,
    Docx,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Pptx => "pptx",
            Self::Docx => "docx",
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct BuildArgs {
    /// Markdown file to render, or a directory of them to join into one document.
    pub input: PathBuf,

    /// Output format.
    #[arg(long, value_enum)]
    pub to: Format,

    /// Output file, or output directory with --assets. Defaults to the input path
    /// with the new extension, or `dist` with --assets.
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Theme name or directory. Overrides the `theme` frontmatter key.
    #[arg(long)]
    pub theme: Option<String>,

    /// Additional directory to search for themes (repeatable).
    #[arg(long = "theme-dir", value_name = "DIR")]
    pub theme_dirs: Vec<PathBuf>,

    /// Additional directory to load images from (repeatable).
    #[arg(long = "asset-dir", value_name = "DIR")]
    pub asset_dirs: Vec<PathBuf>,

    /// HTML only: write a directory with separate asset files.
    #[arg(long)]
    pub assets: bool,

    /// PPTX only: layout for every slide.
    #[arg(long)]
    pub layout: Option<String>,

    /// PPTX only: layout for one slide, as NUMBER=NAME (repeatable).
    #[arg(long = "slide-layout", value_name = "N=NAME", value_parser = parse_slide_layout)]
    pub slide_layouts: Vec<(u32, String)>,

    /// PPTX only: continue content that does not fit on further slides.
    #[arg(long)]
    pub split_overflow: bool,

    /// DOCX only: start a new page at every `---`.
    #[arg(long)]
    pub page_breaks: bool,

    /// Leave `::: notes` out of the output.
    #[arg(long)]
    pub no_notes: bool,

    /// Project settings file.
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Download `https://` images with curl. Only for documents you trust.
    #[arg(long)]
    pub allow_remote_images: bool,

    /// Mermaid CLI executable. Defaults to `mmdc` on PATH.
    #[arg(long, value_name = "PATH", conflicts_with = "no_mermaid")]
    pub mmdc: Option<String>,

    /// Do not run Mermaid CLI. HTML renders diagrams in the browser; PPTX and DOCX
    /// omit them.
    #[arg(long)]
    pub no_mermaid: bool,

    /// Print errors only.
    #[arg(short, long, conflicts_with = "verbose")]
    pub quiet: bool,

    /// Also print what is being used and how long it took.
    #[arg(short, long)]
    pub verbose: bool,
}

impl ValidateArgs {
    pub fn as_build(&self) -> BuildArgs {
        BuildArgs {
            input: self.input.clone(),
            to: self.to,
            output: None,
            theme: self.theme.clone(),
            theme_dirs: self.theme_dirs.clone(),
            asset_dirs: self.asset_dirs.clone(),
            assets: false,
            layout: None,
            slide_layouts: Vec::new(),
            page_breaks: false,
            split_overflow: false,
            no_notes: false,
            config: self.config.clone(),
            allow_remote_images: self.allow_remote_images,
            mmdc: self.mmdc.clone(),
            no_mermaid: self.no_mermaid,
            quiet: false,
            verbose: false,
        }
    }
}

fn parse_slide_layout(value: &str) -> Result<(u32, String), String> {
    value
        .split_once('=')
        .and_then(|(number, name)| Some((number.parse().ok()?, name)))
        .filter(|(number, name)| *number > 0 && !name.is_empty())
        .map(|(number, name)| (number, name.to_string()))
        .ok_or_else(|| "expected NUMBER=NAME, for example 2=closing".to_string())
}
