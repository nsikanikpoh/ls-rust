use clap::{Command, Arg, ColorChoice};


pub fn parser_args() -> String {
    let mut path = ".";
    let matches = Command::new("ls-rust")
        .version("0.0.1")
        .author("Nsikan Ikpoh")
        .about("A simple ls command in Rust")
        .color(ColorChoice::Auto)
        .arg(Arg::new("path")
            .help("Sets the path to list")
            .required(false)
        .index(1)
    )
            
        .get_matches();

    if let Some(p) = matches.get_one::<String>("path") {
        path = p;
    }

    path.to_string()
}