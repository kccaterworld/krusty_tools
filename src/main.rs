mod new_project;
mod comprun;
mod ketch;
mod http;

use core::panic;
use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, exit};
use terminal_size::{terminal_size, Width};


use new_project::{new_project, BoolOrString};
use comprun::*;
use ketch::*;
use http::{HttpServer, };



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
            Some("ketch" | "fetch") => {
                println!("{}", include_str!("helppages/ketch.txt").replace("\t", "\t"));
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
        Some("http" | "server" | "http.server" | "http-server") => {
            match args.get(1).map(String::as_str) {
                Some("-h") | Some("--help") => {
                    println!("{}", include_str!("helppages/http.txt").replace("\t", "\t"));
                    return Ok(());
                }
                _ => {
                    let public = args.contains(&"-p".to_string()) || args.contains(&"--public".to_string());
                    let host = if public { "0.0.0.0" } else { "localhost" };
                    let port = args.iter().skip(1).find(|a| !a.starts_with('-') && a.parse::<u16>().is_ok()).cloned()
                        .unwrap_or_else(|| prompt_user("Enter the port to listen on: "));
                    let directory = args.iter()
                        .skip(1)
                        .filter(|a| !a.starts_with('-') && *a != &port)
                        .cloned()
                        .next()
                        .unwrap_or_else(|| prompt_user("Enter the directory to serve: "));
                    HttpServer::new(host, port.parse().unwrap_or(8080), &directory).start();
                }
            }
        }
        _ => {}
    }
    Ok(())
}