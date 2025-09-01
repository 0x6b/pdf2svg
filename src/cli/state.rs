use std::path::PathBuf;

use clap::Parser;

pub trait State {}

#[derive(Debug, Parser)]
pub struct Uninitialized {
    /// Path to the input PDF file
    #[clap(value_name = "INPUT PDF FILE")]
    pub input: PathBuf,

    /// Path to the output SVG file. If not specified, the SVG file will be saved in the same
    /// directory as the input with the same name and a .svg extension.
    #[clap(short, long, value_name = "OUTPUT SVG FILE")]
    pub output: Option<PathBuf>,
}

#[derive(Debug)]
pub struct Initialized {
    pub input_path: String,
    pub output_dir: PathBuf,
    pub output_basename: String,
}

impl State for Uninitialized {}
impl State for Initialized {}
