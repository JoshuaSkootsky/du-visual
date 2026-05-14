use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "du-visual")]
#[command(about = "A disk usage analyzer with TUI", long_about = None)]
pub struct Cli {
    #[arg(default_value = ".")]
    pub path: String,

    #[arg(short, long, default_value_t = 10)]
    pub max_depth: usize,
}