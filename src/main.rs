use clap::Parser;
mod calculator; // assume che la tua funzione sia in calculator.rs

#[derive(Parser)]
#[command(name = "calculator", about = "Trova anni con lo stesso calendario")]
struct Args {
    /// Anno di partenza
    #[arg(short = 'y', long = "year")]
    year: i32,

    /// Intervallo di ricerca
    #[arg(short = 'r', long = "range", default_value_t = 30)]
    range: i32,

    /// Forward, per controllare in futuro
    #[arg(short = 'f', long = "forward", default_value_t = false)]
    ff: bool
}

fn main() {
    let args = Args::parse();
    calculator::calculate_similar_years(args.year, args.range, args.ff);
}