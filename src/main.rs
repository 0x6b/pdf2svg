use anyhow::Result;
use pdf2svg::Cli;
fn main() -> Result<()> {
    Cli::try_new()?.convert()
}
