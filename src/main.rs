fn main() -> anyhow::Result<()> {
    pdf2svg::Cli::try_new()?.convert()
}
