use std::process::{Command, exit};
use std::path::Path;
use core::panic;
use std::io::{self, Write};


pub fn prompt_user(prompt: &str) -> String {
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

pub fn comprun(lang: String, run_file: String, dir: String, args: Vec<String>) -> io::Result<()> {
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