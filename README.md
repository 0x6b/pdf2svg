# pdf2svg

Converts a PDF file to an SVG format.

## Prerequisites

Might be cross-platform, but I only tested it on macOS. Install [pkg-config](https://github.com/pkgconf/pkgconf) and [poppler](https://poppler.freedesktop.org/) on macOS:

```console
$ brew install pkg-config poppler
```

## Usage

```console
$ pdf2svg --help
Usage: pdf2svg [OPTIONS] <INPUT PDF FILE>

Arguments:
  <INPUT PDF FILE>  Path to the input PDF file

Options:
  -o, --output <OUTPUT SVG FILE>
          Path to the output SVG file. If not
          specified, the SVG file will be saved in
          the same directory as the input with the
          same name and a .svg extension
      --no-optimize
          Skip usvg optimization (enabled by default)
  -h, --help
          Print help
```

This will convert `Airplane.pdf` to `airplane.svg` in the current directory.

### Multi-page PDFs

When the source PDF has multiple pages, each page is converted to a separate SVG file:

- Multi-page PDFs: Output files are named `{basename}_{page_number}.svg` (e.g., `report_1.svg`, `report_2.svg`)
- Single-page PDFs: Output file uses the original basename `{basename}.svg`

## License

MIT. See [LICENSE](LICENSE) for detail.
