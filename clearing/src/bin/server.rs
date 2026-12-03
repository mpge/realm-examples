//! Launches the Clearing Laravel Rust application and its console commands.
fn main() -> std::process::ExitCode {
    app::configure().run()
}
