use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "--version" | "version" => println!("ara1807 1.0.0"),
        "demo" => {
            let mut lang = "en";
            if let Some(i) = args.iter().position(|x| x == "--lang") {
                if let Some(v) = args.get(i + 1) {
                    lang = v.as_str();
                }
            }
            if !["en", "pt", "es"].contains(&lang) {
                eprintln!("--lang must be en, pt or es");
                exit(2);
            }
            print!("{}", ara1807::nucleo::demo_text(lang));
        }
        "calc" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1807 calc <file.json>");
                exit(2);
            };
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("{e}");
                exit(1);
            });
            match ara1807::json::parse_input(&text)
                .and_then(|i| ara1807::nucleo::compute(&i))
            {
                Ok(r) => println!("{}", ara1807::json::result_json(&r)),
                Err(e) => {
                    eprintln!("{e}");
                    exit(1);
                }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Err(e) = std::fs::write(out, ara1807::grafico::grafico_svg()) {
                eprintln!("{e}");
                exit(1);
            }
            println!("wrote {out}");
        }
        "serve" => {
            if let Err(e) = ara1807::web::serve() {
                eprintln!("{e}");
                exit(1);
            }
        }
        _ => {
            println!("ara1807 Car Trip Fuel Calculator — demo | calc <file.json> | grafico [path] | serve | --version");
            exit(if cmd.is_empty() { 0 } else { 2 });
        }
    }
}
