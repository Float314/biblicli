use colorize::AnsiColor;
use inquire::Editor;

pub fn confess() -> Result<(), Box<dyn std::error::Error>> {
    let _desc = Editor::new("Confess to your sins. ")
        .with_help_message("Enter help to launch text editor")
        .with_file_extension("md")
        .with_predefined_text(
            "Sorry god for that i have sinned. I want to confess that... [type from thisonward]",
        )
        .prompt()?;
    println!("{}", "Go/Work in peace.".blue());
    println!("If you are still not feeling peaceful, you must go to your church!");
    Ok(())
}
