use std::{fs, path::Path};

use fs::read_to_string;
use pdf2svg::{ConversionOptions, OutputPlan, convert_pdf};
use tempfile::tempdir;

#[test]
fn converts_gjstu_fixture_pdf() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture_dir = manifest_dir.join("tests");
    let pdf_path = fixture_dir.join("GJSTU-2.0-ja.pdf");
    assert!(pdf_path.exists(), "fixture PDF missing: {}", pdf_path.display());

    let tempdir = tempdir().expect("create temp dir");
    let output_plan = OutputPlan::new(tempdir.path().to_path_buf(), "GJSTU-2.0-ja");

    let results = convert_pdf(&pdf_path, &output_plan, &ConversionOptions::default())
        .expect("PDF conversion succeeds");
    assert_eq!(results.len(), 3, "expected three pages in fixture");

    for (index, page) in results.iter().enumerate() {
        assert_eq!(page.page_number, index + 1);
        let expected_name = format!("GJSTU-2.0-ja_{}.svg", index + 1);
        assert_eq!(
            page.output_path
                .file_name()
                .and_then(|name| name.to_str())
                .expect("file name is UTF-8"),
            expected_name
        );

        let contents = read_to_string(&page.output_path).expect("read svg output");
        assert!(
            contents.contains("<svg"),
            "SVG output for page {} missing <svg tag",
            page.page_number
        );
        assert!(
            !contents.trim().is_empty(),
            "SVG output for page {} should not be empty",
            page.page_number
        );
    }
}
