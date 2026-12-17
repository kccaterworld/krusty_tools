use std::fs;
use std::io::{self};


pub enum BoolOrString { Bool(bool), String(String), }

pub fn make_function(language: String, fn_name: String, fn_args: Vec<[String; 2]>) -> String {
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

pub fn new_project(file_name: String, language: String, init_func: BoolOrString) -> io::Result<()> {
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