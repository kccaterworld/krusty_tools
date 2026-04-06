use core::panic;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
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

/* fn parse_args() {
    
}*/ 

fn make_function(language: String, fn_name: String, fn_args: Vec<[String; 2]>) -> String {
    let func;
    let mut args = String::new();
    match language.as_str() {
        "java" => {
            for arg_pair in fn_args { args += &format!("{} {}, ", arg_pair[1], arg_pair[0]) }
            func = format!("{}({}) {{\n\t\n}}", fn_name, args.trim_end_matches(", "));
        }
        "rust" => {
            for arg_pair in fn_args { args += &format!("{}:{}, ", arg_pair[0], arg_pair[1]) }
            func = format!("fn {}({}) {{\n\t\n}}", fn_name, args.trim_end_matches(", "));
        }
        "python" => {
            for arg_pair in fn_args { args += &format!("{}:{}, ", arg_pair[0], arg_pair[1]) }
            func = format!("def {}({}):", fn_name, args.trim_end_matches(", "));
        }
        _ => panic!("Unsupported language: {language}")
    }
    func
}

enum BoolOrString { Bool(bool), String(String), }
fn new_project(file_name: String, language: String, init_func: BoolOrString) -> io::Result<()> {
    let mut file_text = String::new(); // Keeping the text in scope
    match language.as_str() {
        "java" => {
            let func = match init_func {
                BoolOrString::Bool(b) => if b { "public static void main(String[] args)" } else { &String::new() },
                BoolOrString::String(s) => panic!("Expected a boolean for include_main, got a string: {s}")
            };
            let class_name = format!("{file_name}.java");
            if !func.is_empty() { file_text = format!("public class {} {{\n\t{} {{\n\t\t\n\t}}\n}}", class_name, func) }
            else { file_text = format!("public class {} {{\n\n}}", class_name) }
        }
        "rust" => {
            let func = match init_func {
                BoolOrString::Bool(b) => if b { "fn main() {\n\t\n}" } else { &String::new() },
                BoolOrString::String(s) => &format!("fn {} {{\n\t\n}}", s)
            };
            file_text = func.into();
        }
        "python" => {

        }
        _ => panic!("Unsupported language: {language}")
    }

    fs::write(&file_name, file_text.replace("\t", "    ") + "\n")?;
    Ok(())
}

/*fn c1omprun(class_name: String) -> io::Result<()> {
    let input_name = class_name;
    let file_name = if input_name.ends_with(".java") { input_name.clone() } else { format!("{}.java", input_name) };
    if !fs::metadata(&file_name).is_ok() { return Err(io::Error::new(io::ErrorKind::NotFound, format!("File not found: {file_name}"))); }
    let class_name = file_name.strip_suffix(".java").unwrap_or(&file_name);
    Command::new("javac").arg(&file_name).status()?;
    Command::new("java").arg(class_name).status()?;
    Ok(())
}*/

fn comprun(lang: String, run_file: String, dir: String) -> io::Result<()> {
    let mut num_files = 0;
    let run_file_exist = std::path::Path::new(&dir).join(&run_file).is_file();
    let mut num_comped = 0;
    let mut comp_stat = false;

    if run_file_exist { println!("Found file: {}", run_file) }
    else { println!("Could not find {} in {}", run_file, &dir) }
    match lang.as_str() {
        "java" => {
            for file in Path::new(&dir).read_dir()? {
                let entry = file?;
                if entry.file_name().to_string_lossy().ends_with(".java") {
                    num_files += 1;
                    println!("{}", entry.path().display());
                    let comp = Command::new("javac").arg(entry.path()).output()?;
                    comp_stat = comp.status.success();
                    if comp_stat {
                        num_comped += 1;
                        println!("Compiled: {}", entry.file_name().to_string_lossy());
                    } else {
                        println!("Failed to compile: {}", entry.file_name().to_string_lossy());
                        println!("Error: {}", String::from_utf8_lossy(&comp.stderr));
                    }
                }
            }
            if num_files != num_comped {
                println!("{num_files} files found but only {num_comped} compiled");
            }
            println!("Listing compiled files: {}",
                Path::new(&dir).read_dir()?.filter_map(|entry| {
                    let e = entry.ok()?;
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.ends_with(".class") {
                        Some(name)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join("\t"));
            println!("Compilation time: {}", std::time::Instant::now().elapsed().as_secs_f32());
            while comp_stat {
                if !run_file_exist {
                    //Prompt for classname
                }
                if run_file == "exit" {
                    println!("Exiting..."); exit(0);
                }
                if true /* Can't find class file */ {
                    println!("Could not find {} class file. Please try again.", run_file);
                } else {
                    break;
                }
                
            }
        }
        "rust" => {
            //Rust implementation
        }
        "python" => {
            //Python implementation
        }
        _ => panic!("{lang} is not yet supported")
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-h") | Some("--help") => { println!("{}", include_str!("helppage.txt").replace("\t", "\t")) }
        Some("--exit") | Some("exit") => {
            println!("Exiting..."); exit(0);
        }
        Some("comprun") => {
            let class_name = args.get(1).cloned()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput,
                        "Expected a class name after comprun"))?;
            comprun("java".into(), class_name, ".".into())?;
        }
        Some("new-project") => {
            let file_name = args.get(1).cloned()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Expected a file name after newproject"))?;
            let language = args.get(2).cloned()
                .unwrap_or_else(|| "java".to_string());
            let include_main = args.get(3).map(|s| s == "true")
                .unwrap_or(true);
            new_project(file_name, language, BoolOrString::Bool(include_main))?;
        }
        _ => {}
    }
    Ok(())
}
