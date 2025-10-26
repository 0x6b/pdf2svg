use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::Parser;

use crate::{ConversionOptions, OutputPlan, convert_pdf};

#[derive(Debug)]
pub struct Cli {
    config: Config,
}

#[derive(Debug)]
struct Config {
    input_path: PathBuf,
    output_plan: OutputPlan,
    optimize: bool,
}

#[derive(Debug, Parser)]
struct Args {
    /// Path to the input PDF file
    #[clap(value_name = "INPUT PDF FILE")]
    input: PathBuf,

    /// Path to the output SVG file. If not specified, the SVG file will be saved in the same
    /// directory as the input with the same name and a .svg extension.
    #[clap(short, long, value_name = "OUTPUT SVG FILE")]
    output: Option<PathBuf>,

    /// Skip usvg optimization (enabled by default)
    #[clap(long = "no-optimize")]
    no_optimize: bool,
}

impl Cli {
    pub fn try_new() -> Result<Self> {
        let Args { input, output, no_optimize } = Args::parse();

        let output_path = output.unwrap_or_else(|| input.with_extension("svg"));
        let output_dir = output_path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        let output_basename = output_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        Ok(Self {
            config: Config {
                input_path: input,
                output_plan: OutputPlan::new(output_dir, output_basename),
                optimize: !no_optimize,
            },
        })
    }

    pub fn convert(&self) -> Result<()> {
        let options = ConversionOptions { optimize: self.config.optimize };
        let results = convert_pdf(&self.config.input_path, &self.config.output_plan, &options)?;

        for page in &results {
            println!(
                "PDF page {} converted to SVG: {}",
                page.page_number,
                page.output_path.display()
            );
        }

        println!("Converted {} pages total", results.len());
        Ok(())
    }
}
