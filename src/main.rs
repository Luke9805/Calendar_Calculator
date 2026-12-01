use clap::Parser;
mod calculator; // assume che la tua funzione sia in calculator.rs

#[derive(Parser)]
#[command(name = "calculator", about = "Trova anni con lo stesso calendario")]
struct Args {
    /// Anno di partenza
    #[arg(short = 'y', long = "year")]
    year: u32,

    /// Intervallo di ricerca nel passato
    #[arg(short = 'r', long = "range", default_value_t = 30)]
    range: i32,
}

fn main() {
    let args = Args::parse();
    calculator::calculate_similar_years(args.year, args.range);
}