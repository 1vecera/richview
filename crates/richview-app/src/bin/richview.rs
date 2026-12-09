use std::io::Write;

#[tokio::main]
async fn main() {
    if let Err(error) = richview_app::cli::run().await {
        // The process ends here either way: a standard error that is closed or full has nobody
        // left to tell.
        let _ = writeln!(std::io::stderr(), "richview: {error}");
        std::process::exit(2);
    }
}
