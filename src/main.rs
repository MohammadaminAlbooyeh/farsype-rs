use clap::Parser;
use farsype::{app, config, corpus};

#[derive(Parser, Debug)]
#[command(
    name = "farsype",
    about = "A terminal typing test with native Persian RTL support"
)]
struct Cli {
    /// Test duration in seconds
    #[arg(short, long, default_value_t = 30)]
    duration: u64,

    /// Number of words for word-mode tests
    #[arg(short, long, default_value_t = 25)]
    words: usize,

    /// Corpus to draw text from: "common" or "poetry"
    #[arg(short, long, default_value = "common")]
    corpus: String,
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();

    let corpus_kind = corpus::CorpusKind::parse(&cli.corpus);
    let text = corpus::load(corpus_kind, cli.words);

    let config = config::Config::default();
    let mut app = app::App::new(text, cli.duration, config);

    let terminal = ratatui::init();
    let result = app.run(terminal);
    ratatui::restore();

    result
}
