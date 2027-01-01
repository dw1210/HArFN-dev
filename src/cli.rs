use crate::config::*;
use owo_colors::OwoColorize;

enum MainMenu {
    ReadFile,
    Exit,
}

pub fn print_welcome() {
    println!(
        r#"
{} v{}
AI-Powered Automated File Organizer
Zero data collection - Runs on your local computer
        "#,
        "HArFN".bold(),
        APP_VERSION
    );
}
