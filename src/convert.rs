use std::{
    fs::canonicalize,
    path::{Path, PathBuf},
};

use anyhow::{Result, anyhow};
use cairo::{Context, SvgSurface};
use poppler::Document;
use url::Url;

#[derive(Debug, Clone)]
pub struct OutputPlan {
    directory: PathBuf,
    basename: String,
}

impl OutputPlan {
    pub fn new(directory: PathBuf, basename: impl Into<String>) -> Self {
        Self { directory, basename: basename.into() }
    }

    fn output_path(&self, total_pages: i32, page_index: i32) -> PathBuf {
        if total_pages > 1 {
            self.directory
                .join(format!("{}_{}.svg", self.basename, page_index + 1))
        } else {
            self.directory.join(format!("{}.svg", self.basename))
        }
    }
}

#[derive(Debug, Clone)]
pub struct PageResult {
    pub page_number: usize,
    pub output_path: PathBuf,
}

pub fn convert_pdf(input: &Path, plan: &OutputPlan) -> Result<Vec<PageResult>> {
    let canonical_input = canonicalize(input)?;
    let input_uri =
        Url::from_file_path(&canonical_input).map_err(|_| anyhow!("Invalid input path"))?;
    let document = Document::from_file(input_uri.as_str(), None)?;
    let page_count = document.n_pages();

    let mut results = Vec::with_capacity(page_count.max(0) as usize);

    for page_index in 0..page_count {
        let page = document
            .page(page_index)
            .ok_or_else(|| anyhow!("Failed to get page {page_index}"))?;
        let (width, height) = page.size();
        let output_path = plan.output_path(page_count, page_index);
        let output_path_string = output_path.as_os_str().to_string_lossy().into_owned();

        let svg_surface = SvgSurface::new(width, height, Some(&output_path_string))?;
        let context = Context::new(&svg_surface)?;
        page.render(&context);
        svg_surface.finish();

        results.push(PageResult {
            page_number: (page_index + 1) as usize,
            output_path,
        });
    }

    Ok(results)
}
