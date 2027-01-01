use crate::config::*;
use owo_colors::OwoColorize;

pub fn print_welcome() {
    println!(
        r#"
{} v{}
AI-Powered Automated File Organizer
        "#,
        "HArFN".bold(),
        APP_VERSION
    );
}
