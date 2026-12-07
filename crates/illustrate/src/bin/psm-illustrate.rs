fn main() {
    if let Err(e) = psm_illustrate::cli::run_env() {
        eprintln!("{e}");
        std::process::exit(2)
    }
}
