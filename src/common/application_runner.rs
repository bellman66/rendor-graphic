
pub trait ApplicationRunner {
    fn run() -> Result<(), Box<dyn std::error::Error>>;
}
