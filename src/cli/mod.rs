use std::{
    fs::canonicalize,
    path::{Path, PathBuf},
};

use anyhow::{Result, anyhow};
use cairo::{Context, SvgSurface};
use clap::Parser;
use poppler::Document;

#[derive(Debug)]
pub struct Cli {
    config: Config,
}

#[derive(Debug)]
struct Config {
    input_uri: String,
    output_dir: PathBuf,
    output_basename: String,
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
}

impl Cli {
    pub fn try_new() -> Result<Self> {
        let Args { input, output } = Args::parse();

        let output_path = output.unwrap_or_else(|| input.with_extension("svg"));
        let output_dir = output_path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        let output_basename = output_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        Ok(Self {
            config: Config {
                input_uri: format!(
                    "file://{}",
                    canonicalize(&input)?
                        .to_str()
                        .ok_or_else(|| anyhow!("Invalid path"))?
                ),
                output_dir,
                output_basename,
            },
        })
    }

    pub fn convert(&self) -> Result<()> {
        let document = Document::from_file(&self.config.input_uri, None)?;
        let page_count = document.n_pages();

        for page_num in 0..page_count {
            let page = document
                .page(page_num)
                .ok_or_else(|| anyhow!("Failed to get page {page_num}"))?;
            let (width, height) = page.size();

            let output_path = if page_count > 1 {
                self.config
                    .output_dir
                    .join(format!("{}_{}.svg", self.config.output_basename, page_num + 1))
                    .to_string_lossy()
                    .into_owned()
            } else {
                self.config
                    .output_dir
                    .join(format!("{}.svg", self.config.output_basename))
                    .to_string_lossy()
                    .into_owned()
            };

            let svg_surface = SvgSurface::new(width, height, Some(&output_path))?;
            let context = Context::new(&svg_surface)?;
            page.render(&context);
            svg_surface.finish();

            println!("PDF page {} converted to SVG: {output_path}", page_num + 1);
        }

        println!("Converted {page_count} pages total");
        Ok(())
    }
}
