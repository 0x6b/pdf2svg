use std::{
    fs,
    fs::canonicalize,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

use anyhow::{Context as AnyhowContext, Result, anyhow};
use cairo::{Context as CairoContext, SvgSurface};
use poppler::Document;
use url::Url;
use usvg::{Options as UsvgOptions, WriteOptions, fontdb};

static FONT_DB: LazyLock<Arc<fontdb::Database>> = LazyLock::new(|| {
    let mut db = fontdb::Database::new();
    db.load_system_fonts();
    Arc::new(db)
});

#[derive(Debug, Clone)]
pub struct OutputPlan {
    directory: PathBuf,
    basename: String,
}

impl OutputPlan {
    pub fn new(directory: PathBuf, basename: impl Into<String>) -> Self {
        Self { directory, basename: basename.into() }
    }

    pub fn basename(&self) -> &str {
        &self.basename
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

#[derive(Debug, Clone, Copy)]
pub struct ConversionOptions {
    pub optimize: bool,
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self { optimize: true }
    }
}

pub fn convert_pdf(
    input: &Path,
    plan: &OutputPlan,
    options: &ConversionOptions,
) -> Result<Vec<PageResult>> {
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
        let mut svg_bytes = render_page(&page, width, height)?;

        if options.optimize {
            svg_bytes = optimize_bytes(&svg_bytes, &output_path)?;
        }
        fs::write(&output_path, &svg_bytes)
            .with_context(|| format!("Failed to write {}", output_path.display()))?;

        results.push(PageResult {
            page_number: (page_index + 1) as usize,
            output_path,
        });
    }

    Ok(results)
}

fn render_page(page: &poppler::Page, width: f64, height: f64) -> Result<Vec<u8>> {
    let surface = SvgSurface::for_stream(width, height, Vec::<u8>::new())?;
    let context = CairoContext::new(&surface)?;
    page.render(&context);

    let stream = surface
        .finish_output_stream()
        .map_err(|_| anyhow!("Failed to finalize SVG stream"))?;
    let buffer = stream
        .downcast::<Vec<u8>>()
        .map_err(|_| anyhow!("Failed to recover SVG buffer"))?;

    Ok(*buffer)
}

fn optimize_bytes(data: &[u8], output_path: &Path) -> Result<Vec<u8>> {
    let mut opt = UsvgOptions::default();
    opt.fontdb = FONT_DB.clone();
    let tree = usvg::Tree::from_data(data, &opt)
        .with_context(|| format!("Failed to parse generated SVG for {}", output_path.display()))?;
    Ok(tree.to_string(&WriteOptions::default()).into_bytes())
}
