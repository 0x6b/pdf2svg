mod state;
use std::{fs::canonicalize, ops::Deref, path::Path};

use anyhow::{Result, anyhow};
use cairo::{Context, SvgSurface};
use clap::Parser;
use poppler::Document;
use state::{Initialized, State, Uninitialized};

#[derive(Debug)]
pub struct Cli<S>
where
    S: State,
{
    state: S,
}

impl<S> Deref for Cli<S>
where
    S: State,
{
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl Cli<Uninitialized> {
    pub fn try_new() -> Result<Cli<Initialized>> {
        let Uninitialized { input, output } = Uninitialized::parse();

        let output_path = output.clone().unwrap_or_else(|| input.with_extension("svg"));
        let output_dir = output_path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        let output_basename = output_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        Ok(Cli {
            state: Initialized {
                input_path: format!(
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
}

impl Cli<Initialized> {
    pub fn convert(&self) -> Result<()> {
        let document = Document::from_file(&self.input_path, None)?;
        let page_count = document.n_pages();

        for page_num in 0..page_count {
            let page = document
                .page(page_num)
                .ok_or_else(|| anyhow!("Failed to get page {page_num}"))?;
            let (width, height) = page.size();

            let output_path = if page_count > 1 {
                self.output_dir
                    .join(format!("{}_{}.svg", self.output_basename, page_num + 1))
                    .to_string_lossy()
                    .into_owned()
            } else {
                self.output_dir
                    .join(format!("{}.svg", self.output_basename))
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
