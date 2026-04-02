use std::env;
use std::fs;
use std::io::{self, Write};
use std::process::{Command, exit};

fn prompt_user() -> io::Result<String> {
    let mut valid = false;
    let mut input = String::new();
    while !valid {
        print!("Enter class or filename: ");
        io::stdout().flush()?;
        io::stdin().read_line(&mut input)?;
        input = input.trim().to_string();
        if input.is_empty() { valid = false; println!("You must enter a class or filename"); }
        else { valid = true; }
    }
    Ok(input)
}

fn parse_args() -> io::Result<(String, bool)> {
    let mut file_or_class: Option<String> = None;
    let mut include_main = false;
    let mut args = env::args().skip(1).peekable();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-m" | "--main" => include_main = true,
            "-f" | "--file" => {
                let Some(next) = args.next() else {
                    return Err(io::Error::new( io::ErrorKind::InvalidInput, "Expected a value after -f/--file"));
                }; file_or_class = Some(next); }
            _ if arg.starts_with('-') => { return Err(io::Error::new( io::ErrorKind::InvalidInput, format!("Unknown flag: {arg}"))); }
            _ => file_or_class = Some(arg),
        }
    }
    let input_name = match file_or_class { Some(name) => name, None => prompt_user()?};
    Ok((input_name, include_main))
}

fn main() -> io::Result<()> {
    let (input_name, include_main) = parse_args()?;
    let status = Command::new("sh").arg("prerunner.sh")
        .status().expect("Failed to execute script");
    if !status.success() { panic!("Script failed with status {}", status) };
    

    if input_name == "exit" { exit(0) };
    let (file_name, class_name) = if let Some(stripped) = input_name.strip_suffix(".java") { (input_name.clone(), stripped.to_string()) }
        else { (format!("{input_name}.java"), input_name) };
    let file_text = if include_main { format!("public class {} {{\n\tpublic static void main(String[] args) {{\n\t\t\n\t}}\n}}", class_name) }
        else { format!("public class {} {{\n\n}}", class_name) };

    fs::write(&file_name, file_text.replace("\t", "    ") + "\n")?;
    Ok(())
}
