use std::io::{prelude::*, BufReader};
use std::net::{TcpListener, TcpStream};
use std::path::{PathBuf, Path};
use std::process::{Command, Stdio};
use std::fs;
use std::time::SystemTime;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub struct HttpServer {
    address: String,
    listener: Option<TcpListener>,
    directory: PathBuf,
    running: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
}

impl HttpServer {
    pub fn new(host: &str, port: u16, directory: &str) -> Self {
        Self {
            address: format!("{}:{}", host, port),
            listener: None,
            // Absolute so script paths still resolve after Command::current_dir changes the cwd
            directory: std::path::absolute(directory).unwrap_or_else(|_| PathBuf::from(directory)),
            running: Arc::new(AtomicBool::new(false)),
            paused: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&mut self) {
        let listener = TcpListener::bind(&self.address).expect("Failed to bind to address");
        let listener = listener.try_clone().expect("Failed to clone listener");

        println!("Server running on http://{}", self.address);
        println!("Type 'help' for available commands\n");
        self.listener = Some(listener);
        self.running.store(true, Ordering::SeqCst);

        let running = self.running.clone();
        let paused = self.paused.clone();
        let address = self.address.clone();
        // The accept loop blocks until a connection arrives, so on exit we connect to
        // ourselves to wake it. 0.0.0.0 can't be connected to on Windows, so use loopback.
        let wake_address = self.address.replacen("0.0.0.0", "127.0.0.1", 1);

        thread::spawn(move || {
            let stdin = std::io::stdin();
            let mut handle = stdin.lock();
            let mut input = String::new();

            while running.load(Ordering::SeqCst) {
                input.clear();
                // Ok(0) means stdin closed (e.g. run in the background); stop reading commands
                if matches!(handle.read_line(&mut input), Ok(0) | Err(_)) {
                    break;
                }
                let cmd = input.trim().to_lowercase();

                match cmd.as_str() {
                    "exit" | "quit" => {
                        println!("\nShutting down server...");
                        running.store(false, Ordering::SeqCst);
                        let _ = TcpStream::connect(&wake_address);
                        break;
                    }
                    "pause" => {
                        if paused.load(Ordering::SeqCst) {
                            println!("Server is already paused");
                        } else {
                            println!("Server paused. Requests will be held until 'resume'.");
                            paused.store(true, Ordering::SeqCst);
                        }
                    }
                    "resume" => {
                        if !paused.load(Ordering::SeqCst) {
                            println!("Server is already running");
                        } else {
                            println!("Server resumed.");
                            paused.store(false, Ordering::SeqCst);
                        }
                    }
                    "status" => {
                        let status = if paused.load(Ordering::SeqCst) { "paused" } else { "running" };
                        println!("Server is {} on http://{}", status, address);
                    }
                    "help" => {
                        println!("Available commands:");
                        println!("  exit, quit  - Stop the server");
                        println!("  pause       - Hold incoming requests until resumed");
                        println!("  resume      - Resume serving requests");
                        println!("  status      - Show server status");
                        println!("  help        - Show this help message");
                    }
                    "" => {}
                    _ => println!("Unknown command: '{}'. Type 'help' for available commands.", cmd),
                }
            }
        });

        if let Some(ref listener) = self.listener {
            for stream in listener.incoming() {
                // Hold the connection while paused instead of dropping it
                while self.paused.load(Ordering::SeqCst) && self.running.load(Ordering::SeqCst) {
                    thread::sleep(std::time::Duration::from_millis(100));
                }

                if !self.running.load(Ordering::SeqCst) {
                    break;
                }

                match stream {
                    Ok(stream) => self.handle_connection(stream),
                    Err(e) => eprintln!("Connection failed: {}", e),
                }
            }
        }

        println!("Server stopped.");
    }

    fn handle_connection(&self, mut stream: TcpStream) {
        let mut buf_reader = BufReader::new(&mut stream);
        let mut request_line = String::new();

        if buf_reader.read_line(&mut request_line).is_err() { return; }

        let parts: Vec<&str> = request_line.split_whitespace().collect();
        if parts.len() < 2 { return; }
        let req_path = parts[1];

        let (req_path_clean, query_string) = if let Some(pos) = req_path.find('?') {
            let (path, qs) = req_path.split_at(pos);
            (path, &qs[1..])
        } else { (req_path, "") };
        let mut req_path = req_path_clean;

        if req_path == "/" {
            let indices = ["/index.shtml", "/index.html", "/index.htm", "/index.js"];
            for index in &indices {
                let safe_path = index.trim_start_matches('/');
                let file_path = self.directory.join(safe_path);
                if file_path.exists() && file_path.is_file() {
                    req_path = index;
                    break;
                }
            }
        }
        let safe_path = req_path.trim_start_matches('/');
        let file_path = self.directory.join(safe_path);

        if file_path.exists() {
            if file_path.is_file() { self.serve_file(stream, &file_path, query_string);
            } else if file_path.is_dir() { self.send_dir(stream, &file_path);
            }
        } else { self.send_404(stream);
        }
    }

    fn content_type(path: &Path) -> &'static str {
        match path.extension().and_then(|e| e.to_str()) {
            Some("html" | "htm") => "text/html",
            Some("css") => "text/css",
            Some("js") => "text/javascript",
            Some("json") => "application/json",
            Some("png") => "image/png",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("svg") => "image/svg+xml",
            Some("ico") => "image/x-icon",
            Some("pdf") => "application/pdf",
            Some("xml") => "application/xml",
            Some("zip") => "application/zip",
            Some("woff2") => "font/woff2",
            Some("woff") => "font/woff",
            Some("ttf") => "font/ttf",
            Some("shtml") => "text/html",
            Some("wasm") => "application/wasm",
            Some("glb" | "gltf") => "model/gltf-binary",
            _ => "text/plain",
        }
    }

    fn serve_file(&self, stream: TcpStream, path: &Path, query_string: &str) {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

        match ext {
            "js" => {
                if Self::has_shebang(path) {
                    self.try_cgi_or_static(stream, path, query_string);
                } else if Self::is_webpack_bundle(path) {
                    self.serve_webpack_bundle(stream, path);
                } else {
                    self.execute_js(stream, path, query_string);
                }
            }
            "shtml" => { self.send_ssi_file(stream, path);
            }
            _ if Self::has_shebang(path) => {
                self.try_cgi_or_static(stream, path, query_string);
            }
            _ if Self::is_webpack_bundle(path) => {
                self.serve_webpack_bundle(stream, path);
            }
            _ => { self.send_static_file(stream, path);
            }
        }
    }

    fn try_cgi_or_static(&self, mut stream: TcpStream, path: &Path, query_string: &str) {
        let interpreter = self.get_interpreter_from_shebang(path);
        let interp_exists = match &interpreter {
            Some(interp) => Self::program_exists(interp),
            None => false,
        };

        if interpreter.is_none() || !interp_exists {
            self.send_static_file(stream, path);
            return;
        }

        let path_str = path.to_string_lossy().to_string();
        let file_dir = path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();

        let script_name = self.url_path(path);

        let mut cmd = Command::new(interpreter.unwrap());
        cmd.arg(&path_str)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("REQUEST_METHOD", "GET")
            .env("QUERY_STRING", query_string)
            .env("SCRIPT_NAME", &script_name)
            .env("SCRIPT_FILENAME", &path_str)
            .env("DOCUMENT_ROOT", self.directory.to_string_lossy().to_string())
            .env("GATEWAY_INTERFACE", "CGI/1.1")
            .env("SERVER_SOFTWARE", "KrustyHTTP/0.1")
            .env("SERVER_NAME", "localhost")
            .env("SERVER_PORT", self.address.split(':').nth(1).unwrap_or("8080"))
            .env("REQUEST_URI", Self::request_uri(&script_name, query_string));

        if !file_dir.is_empty() { cmd.current_dir(&file_dir); }

        match cmd.output() {
            Ok(output) => {
                let body = if output.status.success() {
                    output.stdout
                } else {
                    let err = String::from_utf8_lossy(&output.stderr);
                    eprintln!("CGI execution error for {}: {}", path_str, err);
                    let _ = self.send_static_file(stream, path);
                    return;
                };

                let body_str = String::from_utf8_lossy(&body);
                if let Some(rest) = body_str.strip_prefix("Content-Type:") {
                    if let Some(ct_end) = rest.find("\r\n") {
                        let ct = rest[..ct_end].trim();
                        let actual_body = rest[ct_end+2..].trim_start();
                        let response_headers = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n",
                            ct, actual_body.len()
                        );
                        let _ = stream.write_all(response_headers.as_bytes());
                        let _ = stream.write_all(actual_body.as_bytes());
                        return;
                    }
                }

                let content_type = if Self::output_is_html(&body) { "text/html" } else { "text/plain" };

                let response_headers = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                    content_type, body.len()
                );
                let _ = stream.write_all(response_headers.as_bytes());
                let _ = stream.write_all(&body);
            }
            Err(e) => {
                eprintln!("Failed to execute CGI {}: {}", path_str, e);
                self.send_static_file(stream, path);
            }
        }
    }

    /// URL path of a file under the served directory, e.g. "/img/logo.png"
    fn url_path(&self, path: &Path) -> String {
        let rel = path.strip_prefix(&self.directory).unwrap_or(path);
        format!("/{}", rel.to_string_lossy().replace('\\', "/"))
    }

    fn request_uri(script_name: &str, query_string: &str) -> String {
        if query_string.is_empty() { script_name.to_string() } else { format!("{}?{}", script_name, query_string) }
    }

    fn program_exists(name: &str) -> bool {
        if cfg!(target_os = "windows") {
            Command::new("where")
                .arg(name)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        } else {
            Command::new("which")
                .arg(name)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
    }

    fn output_is_html(output: &[u8]) -> bool {
        let s = String::from_utf8_lossy(output).trim().to_lowercase();
        s.starts_with("<!doctype html")
            || s.starts_with("<html")
            || s.starts_with("<head")
            || s.starts_with("<body")
            || s.starts_with("<!doctype")
            || s.contains("<!doctype html")
            || s.contains("<html")
            || s.contains("content-type: text/html")
    }

    fn has_shebang(path: &Path) -> bool {
        if let Ok(mut file) = fs::File::open(path) {
            let mut first_bytes = [0u8; 2];
            if file.read_exact(&mut first_bytes).is_ok() { return first_bytes == [0x23, 0x21]; }
        }
        false
    }

    fn is_webpack_bundle(path: &Path) -> bool {
        if let Ok(mut file) = fs::File::open(path) {
            let mut first_byte = [0u8; 1];
            if file.read_exact(&mut first_byte).is_ok() { return first_byte == [0x01]; }
        }
        false
    }

    fn serve_webpack_bundle(&self, mut stream: TcpStream, path: &Path) {
        if let Ok(contents) = fs::read(path) {
            let mut content = if contents.starts_with(&[0x01]) { &contents[1..] } else { &contents };
            while !content.is_empty() && content[0] <= 0x20 { content = &content[1..]; }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let content_type = match ext {
                "wasm" => "application/wasm",
                "glb" | "gltf" => "model/gltf-binary",
                _ => "text/javascript",
            };
            let response_headers = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                content_type, content.len()
            );
            let _ = stream.write_all(response_headers.as_bytes());
            let _ = stream.write_all(content);
        } else { self.send_404(stream); }
    }

    fn execute_js(&self, mut stream: TcpStream, path: &Path, query_string: &str) {
        let path_str = path.to_string_lossy().to_string();
        let _file_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("script");
        let file_dir = path.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();

        if !Self::program_exists("node") {
            self.send_static_file(stream, path);
            return;
        }

        let script_name = self.url_path(path);

        let mut cmd = Command::new("node");
        cmd.arg(&path_str)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("REQUEST_METHOD", "GET")
            .env("QUERY_STRING", query_string)
            .env("SCRIPT_NAME", &script_name)
            .env("SCRIPT_FILENAME", &path_str)
            .env("DOCUMENT_ROOT", self.directory.to_string_lossy().to_string())
            .env("GATEWAY_INTERFACE", "CGI/1.1")
            .env("SERVER_SOFTWARE", "KrustyHTTP/0.1")
            .env("SERVER_NAME", "localhost")
            .env("SERVER_PORT", self.address.split(':').nth(1).unwrap_or("8080"))
            .env("REQUEST_URI", Self::request_uri(&script_name, query_string));

        if !query_string.is_empty() {
            cmd.env("QUERY_STRING", query_string);
            for pair in query_string.split('&') { if let Some((key, val)) = pair.split_once('=') { cmd.env(format!("QUERY_{}", key.to_uppercase()), val); } }
        }

        if !file_dir.is_empty() { cmd.current_dir(&file_dir); }

        match cmd.output() {
            Ok(output) => {
                let status_code = if output.status.success() { 200 } else { 500 };
                let body = if output.status.success() {
                    output.stdout
                } else {
                    let err = String::from_utf8_lossy(&output.stderr);
                    eprintln!("JS execution error for {}: {}", path_str, err);
                    self.send_static_file(stream, path);
                    return;
                };

                let content_type = if status_code == 200 {
                    let body_str = String::from_utf8_lossy(&body);
                    if let Some(rest) = body_str.strip_prefix("Content-Type:") {
                        if let Some(ct_end) = rest.find("\r\n") {
                            let ct = rest[..ct_end].trim();
                            let actual_body = rest[ct_end+2..].trim_start();
                            let response_headers = format!(
                                "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n",
                                status_code, ct, actual_body.len()
                            );
                            let _ = stream.write_all(response_headers.as_bytes());
                            let _ = stream.write_all(actual_body.as_bytes());
                            return;
                        }
                    }
                    if Self::output_is_html(&body) { "text/html" } else { Self::content_type(path) }
                } else { "text/html" };

                let response_headers = format!(
                    "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                    status_code,
                    if status_code == 200 { "OK" } else { "Internal Server Error" },
                    content_type,
                    body.len()
                );
                let _ = stream.write_all(response_headers.as_bytes());
                let _ = stream.write_all(&body);
            }
            Err(e) => {
                eprintln!("Failed to execute JS file {}: {}", path_str, e);
                self.send_static_file(stream, path);
            }
        }
    }

    fn get_interpreter_from_shebang(&self, path: &Path) -> Option<String> {
        if let Ok(mut file) = fs::File::open(path) {
            let mut first_line = String::new();
            use std::io::BufRead;
            let mut reader = BufReader::new(&mut file);
            if reader.read_line(&mut first_line).is_ok() {
                let line = first_line.trim();
                if line.starts_with("#!") {
                    let shebang = &line[2..].trim();
                    let parts: Vec<&str> = shebang.split_whitespace().collect();
                    if let Some(interp) = parts.first() {
                        let basename = Path::new(interp).file_name()?.to_str()?.to_string();
                        return Some(match basename.as_str() {
                            "node" => "node".to_string(),
                            "python" | "python3" => "python".to_string(),
                            "bash" | "sh" | "zsh" => {
                                if cfg!(target_os = "windows") {
                                    let bash_paths = [
                                        r"C:\Program Files\Git\bin\bash.exe",
                                        r"C:\Program Files (x86)\Git\bin\bash.exe",
                                        r"C:\Windows\System32\bash.exe",
                                    ];
                                    bash_paths.iter()
                                        .find(|p| Path::new(p).exists())
                                        .map(|p| p.to_string())
                                        .unwrap_or_else(|| "bash".to_string())
                                } else { basename }
                            }
                            _ => basename,
                        });
                    }
                }
            }
        }
        None
    }

    fn send_ssi_file(&self, mut stream: TcpStream, path: &Path) {
        if let Ok(contents) = fs::read_to_string(path) {
            let processed = self.process_ssi(&contents, path);
            let response_headers = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                processed.len()
            );
            let _ = stream.write_all(response_headers.as_bytes());
            let _ = stream.write_all(processed.as_bytes());
        } else {
            self.send_404(stream);
        }
    }

    fn process_ssi(&self, content: &str, current_path: &Path) -> String {
        let mut result = String::new();
        let mut vars: HashMap<String, String> = HashMap::new();
        let current_dir = current_path.parent().unwrap_or(Path::new(""));

        vars.insert("DATE_LOCAL".to_string(), self::current_date_time_local());
        vars.insert("DATE_GMT".to_string(), self::current_date_time_gmt());
        vars.insert("DOCUMENT_NAME".to_string(),
            current_path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string());
        vars.insert("DOCUMENT_URI".to_string(), format!("/{}",
            current_path.strip_prefix(&self.directory)
                .ok()
                .and_then(|p| p.to_str())
                .unwrap_or("")));
        vars.insert("LAST_MODIFIED".to_string(),
            fs::metadata(current_path)
                .and_then(|m| m.modified())
                .map(|t| {
                    let duration = t.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
                    format!("{}", duration.as_secs())
                })
                .unwrap_or_else(|_| "unknown".to_string()));

        let mut rest = content;
        while let Some(start) = rest.find("<!--#") {
            result.push_str(&rest[..start]);
            let after_start = &rest[start + 5..];
            if let Some(end) = after_start.find("-->") {
                let directive = after_start[..end].trim();
                let replacement = self.evaluate_ssi_directive(directive, current_dir, &mut vars);
                result.push_str(&replacement);
                rest = &after_start[end + 3..];
            } else {
                result.push_str(&rest[start..]);
                break;
            }
        }
        result.push_str(rest);
        result
    }

    fn evaluate_ssi_directive(&self, directive: &str, current_dir: &Path, vars: &mut HashMap<String, String>) -> String {
        let directive = directive.trim();
        if directive.starts_with("include") { self.ssi_include(directive, current_dir)
        } else if directive.starts_with("exec") { self.ssi_exec(directive, current_dir)
        } else if directive.starts_with("echo") { self.ssi_echo(directive, vars)
        } else if directive.starts_with("set") { self.ssi_set(directive, vars); String::new()
        } else if directive.starts_with("fsize") { self.ssi_fsize(directive, current_dir)
        } else if directive.starts_with("flastmod") { self.ssi_flastmod(directive, current_dir)
        } else if directive.starts_with("printenv") { self.ssi_printenv(vars)
        } else if directive.starts_with("config") { String::new()
        } else { format!("<!-- SSI directive not supported: {} -->", directive) }
    }

    fn ssi_include(&self, directive: &str, current_dir: &Path) -> String {
        if let Some(virtual_path) = self.extract_attr(directive, "virtual") {
            let safe_path = virtual_path.trim_start_matches('/');
            let include_path = self.directory.join(safe_path);
            if include_path.exists() && include_path.is_file() {
                match fs::read_to_string(&include_path) {
                    Ok(content) => self.process_ssi(&content, &include_path),
                    Err(_) => format!("<!-- Error including {} -->", virtual_path),
                }
            } else { format!("<!-- File not found: {} -->", virtual_path) }
        } else if let Some(file_path) = self.extract_attr(directive, "file") {
            let include_path = current_dir.join(&file_path);
            if include_path.exists() && include_path.is_file() {
                match fs::read_to_string(&include_path) {
                    Ok(content) => self.process_ssi(&content, &include_path),
                    Err(_) => format!("<!-- Error including {} -->", file_path),
                }
            } else { format!("<!-- File not found: {} -->", file_path) }
        } else { "<!-- Invalid include directive -->".to_string() }
    }

    fn ssi_exec(&self, directive: &str, current_dir: &Path) -> String {
        if let Some(cmd) = self.extract_attr(directive, "cmd") {
            let output = if cfg!(target_os = "windows") {
                Command::new("cmd").args(["/C", &cmd]).current_dir(current_dir).output()
            } else {
                Command::new("sh").args(["-c", &cmd]).current_dir(current_dir).output()
            };
            match output {
                Ok(output) => {
                    if output.status.success() { String::from_utf8_lossy(&output.stdout).to_string()
                    } else { format!("<!-- exec cmd error: {} -->", String::from_utf8_lossy(&output.stderr)) }
                }
                Err(e) => format!("<!-- exec cmd failed: {} -->", e),
            }
        } else if let Some(cgi_path) = self.extract_attr(directive, "cgi") {
            let safe_path = cgi_path.trim_start_matches('/');
            let script_path = self.directory.join(safe_path);
            if script_path.exists() {
                let output = if cfg!(target_os = "windows") {
                    Command::new("cmd").args(["/C", &script_path.to_string_lossy()]).current_dir(current_dir).output()
                } else {
                    Command::new("sh").args(["-c", &script_path.to_string_lossy()]).current_dir(current_dir).output()
                };
                match output {
                    Ok(output) => {
                        if output.status.success() {
                            let body_str = String::from_utf8_lossy(&output.stdout);
                            if let Some(rest) = body_str.strip_prefix("Content-Type:") {
                                if let Some(ct_end) = rest.find("\r\n") { return rest[ct_end+2..].trim_start().to_string(); }
                            }
                            body_str.to_string()
                        } else { String::from_utf8_lossy(&output.stderr).to_string() }
                    }
                    Err(e) => format!("<!-- exec cgi error: {} -->", e),
                }
            } else { format!("<!-- cgi script not found: {} -->", cgi_path) }
        } else { "<!-- Invalid exec directive -->".to_string() }
    }

    fn ssi_echo(&self, directive: &str, vars: &HashMap<String, String>) -> String {
        if let Some(var_name) = self.extract_attr(directive, "var") {
            vars.get(&var_name.to_uppercase()).cloned().unwrap_or_else(|| format!("(none)"))
        } else { "<!-- Invalid echo directive -->".to_string() }
    }

    fn ssi_set(&self, directive: &str, vars: &mut HashMap<String, String>) {
        if let (Some(var_name), Some(value)) = (self.extract_attr(directive, "var"), self.extract_attr(directive, "value")) {
            vars.insert(var_name.to_uppercase(), value);
        }
    }

    fn ssi_fsize(&self, directive: &str, current_dir: &Path) -> String {
        if let Some(file_path) = self.extract_attr(directive, "file").or_else(|| self.extract_attr(directive, "virtual")) {
            let full_path = if directive.contains("virtual") { self.directory.join(file_path.trim_start_matches('/'))
            } else { current_dir.join(&file_path) };
            if let Ok(metadata) = fs::metadata(&full_path) {
                let size = metadata.len();
                if size < 1024 { format!("{} bytes", size)
                } else if size < 1024 * 1024 { format!("{:.1}K", size as f64 / 1024.0)
                } else { format!("{:.1}M", size as f64 / (1024.0 * 1024.0)) }
            } else { "(none)".to_string() }
        } else { "(none)".to_string() }
    }

    fn ssi_flastmod(&self, directive: &str, current_dir: &Path) -> String {
        if let Some(file_path) = self.extract_attr(directive, "file").or_else(|| self.extract_attr(directive, "virtual")) {
            let full_path = if directive.contains("virtual") { self.directory.join(file_path.trim_start_matches('/'))
            } else { current_dir.join(&file_path) };
            if let Ok(metadata) = fs::metadata(&full_path) {
                if let Ok(modified) = metadata.modified() {
                    if let Ok(duration) = modified.duration_since(SystemTime::UNIX_EPOCH) {
                        return format!("{}", duration.as_secs());
                    }
                }
            }
        }
        "(none)".to_string()
    }

    fn ssi_printenv(&self, vars: &HashMap<String, String>) -> String {
        let mut result = String::new();
        let mut sorted_vars: Vec<(&String, &String)> = vars.iter().collect();
        sorted_vars.sort_by(|a, b| a.0.cmp(b.0));
        for (key, value) in &sorted_vars { result.push_str(&format!("{} = {}<br>\n", key, value)); }
        result
    }

    fn extract_attr(&self, directive: &str, attr_name: &str) -> Option<String> {
        let search = format!("{}=", attr_name);
        if let Some(pos) = directive.find(&search) {
            let after_eq = &directive[pos + search.len()..];
            let value = if after_eq.starts_with('"') || after_eq.starts_with('\'') {
                let start = 1;
                if let Some(end) = after_eq[start..].find(after_eq.chars().next().unwrap()) { &after_eq[start..start + end]
                } else { return None; }
            } else {
                if let Some(end) = after_eq.find(|c: char| c.is_whitespace()) { &after_eq[..end]
                } else { after_eq }
            };
            return Some(value.to_string());
        } None
    }

    fn send_dir(&self, mut stream: TcpStream, path: &Path) {
        let mut body = String::from("<!DOCTYPE html><html><head><meta charset='UTF-8'><title>Directory Listing</title>");
        body.push_str("<style>body{font-family:Arial,sans-serif;margin:40px}h1{color:#333}");
        body.push_str("ul{list-style:none;padding:0}li{padding:4px 0}a{color:#06c;text-decoration:none}");
        body.push_str("a:hover{text-decoration:underline}</style></head><body>");
        body.push_str(&format!("<h1>Directory Listing: /{}</h1><ul>",
            path.strip_prefix(&self.directory)
                .ok()
                .and_then(|p| p.to_str())
                .unwrap_or("")));

        let mut entries: Vec<_> = fs::read_dir(path)
            .map(|entries| entries.filter_map(|e| e.ok()).collect())
            .unwrap_or_default();

        entries.sort_by(|a, b| {
            let a_is_dir = a.path().is_dir();
            let b_is_dir = b.path().is_dir();
            if a_is_dir != b_is_dir { b_is_dir.cmp(&a_is_dir)
            } else { a.file_name().cmp(&b.file_name()) }
        });

        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_string();
            let file_type = if entry.path().is_dir() { "dir" } else { "file" };
            let icon = if entry.path().is_dir() { "📁" } else { "📄" };
            let full_path = format!("/{}", entry.path().strip_prefix(&self.directory)
                    .ok()
                    .and_then(|p| p.to_str())
                    .unwrap_or(&name));
            body.push_str(&format!("<li>{} <a href=\"{}\">{}</a> <span style='color:#999'>({})</span></li>", icon, full_path, name, file_type));
        }

        body.push_str("</ul></body></html>");
        let response_headers = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n", body.len());
        let _ = stream.write_all(response_headers.as_bytes());
        let _ = stream.write_all(body.as_bytes());
    }

    fn send_static_file(&self, mut stream: TcpStream, path: &Path) {
        if let Ok(contents) = fs::read(path) {
            let content_type = Self::content_type(path);
            let response_headers = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
                content_type, contents.len()
            );
            let _ = stream.write_all(response_headers.as_bytes());
            let _ = stream.write_all(&contents);
        } else { self.send_404(stream); }
    }

    fn send_code(&self, mut stream: TcpStream, code: u16, body: &str) {
        let status_text = match code {
            200 => "OK",
            404 => "Not Found",
            500 => "Internal Server Error",
            _ => "Unknown",
        };
        let response_body = if code == 404 { format!("<html><body><h1>404 - Not Found</h1><p>The requested resource was not found on this server.</p></body></html>")
        } else if code == 500 { format!("<html><body><h1>500 - Internal Server Error</h1><p>{}</p></body></html>", body)
        } else { body.to_string() };
        let _ = stream.write_all(
            format!("HTTP/1.1 {} {}\r\nContent-Type: text/html\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n{}",
                code, status_text, response_body.len(), response_body)
            .as_bytes());
    }

    fn send_404(&self, stream: TcpStream) { self.send_code(stream, 404, "404 Not Found"); }
}

fn current_date_time_local() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let seconds_in_day = 86400;
    let days = now / seconds_in_day;
    let time_secs = now % seconds_in_day;
    let hours = time_secs / 3600;
    let minutes = (time_secs % 3600) / 60;
    let secs = time_secs % 60;

    let mut y = 1970i64;
    let mut remaining_days = days as i64;
    loop {
        let days_in_year = if is_leap_year(y) { 366 } else { 365 };
        if remaining_days < days_in_year { break; }
        remaining_days -= days_in_year;
        y += 1;
    }
    let months_days: [i64; 12] = if is_leap_year(y) { [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else { [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] };
    let mut m = 0;
    for (i, &md) in months_days.iter().enumerate() {
        if remaining_days < md { m = i + 1; break; }
        remaining_days -= md;
    }
    if m == 0 { m = 12; remaining_days += months_days[11]; }
    let d = remaining_days + 1;
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, hours, minutes, secs)
}

fn is_leap_year(y: i64) -> bool { (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 }
fn current_date_time_gmt() -> String { current_date_time_local() + " GMT" }