fn main() {
    gpu_tuner::run().unwrap_or_else(|e| {
        eprintln!("Hata: {}", e);
        std::process::exit(1);
    });
}
