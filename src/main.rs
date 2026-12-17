use core::panic;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, exit};
use terminal_size::{terminal_size, Width};

mod http;
use http::HttpServer;

fn prompt_user(prompt: &str) -> String {
    let mut valid = false;
    let mut input = String::new();
    while !valid {
        print!("{}", prompt);
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        input = input.trim().to_string();
        if input.is_empty() { valid = false; print!("You must enter a class or filename"); }
        else { valid = true; }
    }
    input
}

/* fn parse_args() {
    
}*/ 

fn make_function(language: String, fn_name: String, fn_args: Vec<[String; 2]>) -> String {
    let func;
    let mut args = String::new();
    match language.as_str() {
        "java" => {
            if fn_name == "main" && fn_args.is_empty() { return "public static void main(String[] args)".to_string(); }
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
                BoolOrString::Bool(b) => {
                    if b { Some(make_function(language.clone(), "main".into(), vec![])) }
                    else { None }
                }
                BoolOrString::String(s) => Some(make_function(language.clone(), s, vec![])),
            };
            let class_name = format!("{file_name}.java");
            file_text = match func {
                Some(func) => format!("public class {} {{\n\t{} {{\n\t\t\n\t}}\n}}", class_name, func),
                None => format!("public class {} {{\n\n}}", class_name),
            };
        }
        "rust" => {
            let func = match init_func {
                BoolOrString::Bool(b) => {
                    if b { Some(make_function(language.clone(), "main".into(), vec![])) } else { None }
                }
                BoolOrString::String(s) => Some(make_function(language.clone(), s, vec![])),
            };
            file_text = func.unwrap_or_default();
        }
        "python" => {

        }
        _ => panic!("Unsupported language: {language}")
    }

    fs::write(&file_name, file_text.replace("\t", "    ") + "\n")?;
    Ok(())
}

fn comprun(lang: String, run_file: String, dir: String, args: Vec<String>) -> io::Result<()> {
    let mut num_files = 0;
    let run_file_exist = std::path::Path::new(&dir).join(&run_file).is_file();
    let mut num_comped = 0;
    let mut comp_stat = false;
    let mut runner = run_file.clone();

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
                runner = run_file.clone();
                if run_file == "exit" { println!("Exiting...");
                    exit(0); }
                if !run_file_exist {
                    println!("Could not find {} class file. Please try again.", run_file);
                    runner = prompt_user(&format!("Could not find {} class file. Please input valid class name: ", run_file));
                }
                if std::path::Path::new(&dir).join(&runner).is_file() { break }
            }
            if !comp_stat { println!("Some files failed to compile."); }
            else {
                println!("All files compiled successfully");
                println!("Running class {}", runner);
                let run = Command::new("java").arg(runner.strip_suffix(".class").unwrap_or(&runner)).args(args).status()?;
                if !run.success() { println!("Class {} failed to run", runner); }
                else { println!("Class {} ran successfully", runner); }
            }
            println!("Execution finished.");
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

fn ketch() -> io::Result<()> {
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("No arguments provided. Use -h or --help for usage information.");
        if let Some((Width(w), _)) = terminal_size() { println!("{}", "-".repeat(w as usize)); }
        else { println!("{}", "-".repeat(80)); }
        println!("\nKrusty Tools - A collection of utilities for developers\n\n");
        println!("{}", include_str!("helppages/default.txt").replace("\t", "\t"));
        return Ok(());
    }
    if args.get(2).map(String::as_str) == Some("-h") || args.get(2).map(String::as_str) == Some("--help") {
        match args.first().map(String::as_str) {
            Some("comprun") => {
                println!("{}", include_str!("helppages/comprun.txt").replace("\t", "\t"));
            }
            Some("new-project") => {
                println!("{}", include_str!("helppages/newproject.txt").replace("\t", "\t"));
            }
            Some("ketch") => {
                println!("{}", include_str!("helppages/ketch.txt").replace("\t", "\t"));
            }
            Some("http") => {
                println!("{}", include_str!("helppages/http.txt").replace("\t", "\t"));
            }
            _ => {
                println!("{}", include_str!("helppages/default.txt").replace("\t", "\t"))
            }
        }
        return Ok(());
    }
    match args.first().map(String::as_str) {
        Some("-h") | Some("--help") => {
            println!("{}", include_str!("helppages/default.txt").replace("\t", "\t"))
        }
        Some("--exit") | Some("exit") => {
            println!("Exiting..."); exit(0);
        }
        Some("comprun") => {
            match args.get(1).map(String::as_str) {
                Some("-h") | Some("--help") => {
                    println!("{}", include_str!("helppages/comprun.txt").replace("\t", "\t"));
                    return Ok(());
                }
                _ => {
                    let class_name = args.get(1).cloned()
                        .unwrap_or_else(|| prompt_user("Enter the class name to run: "));
                    comprun("java".into(), class_name, ".".into(), if args.len() > 2 { args[2..].to_vec() } else { Vec::new() })?;
                }
            }
        }
        Some("new-project") => {
            let file_name = args.get(1).cloned()
                .unwrap_or_else(|| prompt_user("Enter the file name for the new project: "));
            let language = args.get(2).cloned()
                .unwrap_or_else(|| prompt_user("Please enter the language for this project: "));
            let func = match args.get(3) {
                Some(value) if value == "0" => BoolOrString::Bool(false),
                Some(value) if value == "1" => BoolOrString::Bool(true),
                Some(value) => BoolOrString::String(value.clone()),
                None => BoolOrString::Bool(false),
            };
            new_project(file_name, language, func)?;
        }
        Some("ketch") => {
            match args.get(1).map(String::as_str) {
                Some("-h") | Some("--help") => {
                    println!("{}", include_str!("helppages/ketch.txt").replace("\t", "\t"));
                    return Ok(());
                }
                _ => {
                    ketch()?;
                }
            }
        }
        Some("http") => {
            let mut directory = ".".to_string();
            let mut host = "127.0.0.1";
            let mut port: u16 = 8080;
            let mut rest = args[1..].iter();
            while let Some(arg) = rest.next() {
                match arg.as_str() {
                    "-h" | "--help" => {
                        println!("{}", include_str!("helppages/http.txt").replace("\t", "\t"));
                        return Ok(());
                    }
                    "-d" | "--directory" => {
                        match rest.next() {
                            Some(dir) => directory = dir.clone(),
                            None => { println!("Missing value for {arg}"); exit(1); }
                        }
                    }
                    "-p" | "--public" => host = "0.0.0.0",
                    value => match value.parse() {
                        Ok(p) => port = p,
                        Err(_) => { println!("Invalid port or option: {value}"); exit(1); }
                    }
                }
            }
            if !Path::new(&directory).is_dir() {
                println!("Directory not found: {directory}");
                exit(1);
            }
            HttpServer::new(host, port, &directory).start();
        }
        _ => {}
    }
    Ok(())
}