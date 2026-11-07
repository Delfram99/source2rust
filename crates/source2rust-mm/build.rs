mod builder;

fn main() {
    if let Err(error) = builder::run(None, None, None) {
        eprintln!("source2rust build failed: {error}");
        std::process::exit(1);
    }
}
