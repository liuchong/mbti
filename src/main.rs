fn main() {
    if let Err(error) = mbti::run_desktop_server() {
        eprintln!("MBTI server failed: {error}");
        std::process::exit(1);
    }
}
