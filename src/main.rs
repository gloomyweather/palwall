mod pictures;
mod recolor;
mod themes;

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use anyhow::{Context, Result, ensure};
use clap::{ArgGroup, Args, Parser, Subcommand, ValueEnum};
use image::ImageFormat;

use crate::{recolor::ColorMap, themes::Theme};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List built-in theme names
    ListThemes,
    /// Recolor image files or the images directly inside directories
    Convert(ConvertArgs),
}

#[derive(Args)]
#[command(group(ArgGroup::new("palette_source").required(true).args(["theme", "palette", "color"])))]
struct ConvertArgs {
    /// Built-in theme
    #[arg(long, value_enum)]
    theme: Option<Theme>,
    /// Custom TOML palette with a colors array
    #[arg(long, value_name = "TOML")]
    palette: Option<PathBuf>,
    /// Custom RGB hex color (repeat for each color)
    #[arg(long, value_name = "HEX")]
    color: Vec<String>,
    /// Save PNGs in this directory instead of next to their inputs
    #[arg(short, long, value_name = "DIR")]
    output_dir: Option<PathBuf>,
    /// Input files and directories
    #[arg(required = true, value_name = "INPUT")]
    inputs: Vec<PathBuf>,
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::ListThemes => {
            for theme in Theme::value_variants() {
                println!("{}", theme.name());
            }
            Ok(())
        }
        Command::Convert(args) => convert(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("palwall: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn convert(args: ConvertArgs) -> Result<()> {
    let (name, colors) = if let Some(theme) = args.theme {
        (theme.name(), theme.colors())
    } else {
        let colors = match args.palette {
            Some(path) => themes::load_palette(&path)?,
            None => themes::parse_colors(args.color.iter().map(String::as_str))?,
        };
        ("custom".into(), colors)
    };

    let mut seen = HashSet::new();
    let mut inputs = Vec::new();
    let mut failed = 0;
    for path in args.inputs {
        match expand(&path) {
            Ok(files) => {
                for file in files {
                    match file.canonicalize() {
                        Ok(canonical) => {
                            if seen.insert(canonical) {
                                inputs.push(file);
                            }
                        }
                        Err(error) => {
                            eprintln!("palwall: {}: {error:#}", file.display());
                            failed += 1;
                        }
                    }
                }
            }
            Err(error) => {
                eprintln!("palwall: {}: {error:#}", path.display());
                failed += 1;
            }
        }
    }
    ensure!(!inputs.is_empty(), "no supported image files to process");

    let output_dir = args
        .output_dir
        .as_deref()
        .map(|path| {
            fs::create_dir_all(path)
                .and_then(|()| path.canonicalize())
                .with_context(|| format!("could not prepare output directory {}", path.display()))
        })
        .transpose()?;

    let mut destinations = HashMap::new();
    let mut jobs = Vec::with_capacity(inputs.len());
    for input in inputs {
        match output_path(&input, output_dir.as_deref(), &name) {
            Ok(output) => {
                *destinations.entry(output.clone()).or_insert(0) += 1;
                jobs.push((input, output));
            }
            Err(error) => {
                eprintln!("palwall: {}: {error:#}", input.display());
                failed += 1;
            }
        }
    }

    let map = ColorMap::new(&colors);
    let mut converted = 0;
    for (input, output) in jobs {
        let result = if destinations[&output] > 1 {
            Err(anyhow::anyhow!(
                "output path collision at {}",
                output.display()
            ))
        } else {
            pictures::convert(&input, &output, &map)
        };
        match result {
            Ok(()) => {
                println!("{} -> {}", input.display(), output.display());
                converted += 1;
            }
            Err(error) => {
                eprintln!("palwall: {}: {error:#}", input.display());
                failed += 1;
            }
        }
    }
    ensure!(
        failed == 0,
        "converted {converted} image(s), {failed} error(s)"
    );
    Ok(())
}

fn expand(path: &Path) -> Result<Vec<PathBuf>> {
    let metadata = path.metadata()?;
    if metadata.is_file() {
        return Ok(vec![path.to_path_buf()]);
    }
    ensure!(metadata.is_dir(), "expected a file or directory");

    let mut files = Vec::new();
    for entry in fs::read_dir(path)? {
        let path = entry?.path();
        if ImageFormat::from_path(&path).is_ok_and(pictures::supported)
            && path.metadata().is_ok_and(|metadata| metadata.is_file())
        {
            files.push(path);
        }
    }
    files.sort_unstable();
    Ok(files)
}

fn output_path(input: &Path, output_dir: Option<&Path>, theme: &str) -> Result<PathBuf> {
    let mut name = input
        .file_stem()
        .context("input has no filename")?
        .to_os_string();
    name.push(format!("-{theme}.png"));

    let directory = match output_dir {
        Some(path) => path.to_path_buf(),
        None => input
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .canonicalize()
            .context("could not resolve the input's directory")?,
    };
    Ok(directory.join(name))
}
