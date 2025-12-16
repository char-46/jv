use anyhow::Result;
use clap::Parser;
use jv::args::Cli;
use jv::commands::JvApp;

#[tokio::main]
async fn main() -> Result<()> {
    // Parse command line arguments
    let cli = Cli::parse();

    // Create and run the application
    let mut app = JvApp::new().await?;
    app.handle_command(cli).await?;

    Ok(())
}
