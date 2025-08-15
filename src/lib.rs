
mod arg_parser;
mod file_handler;

pub fn run_app() {
    let path = arg_parser::parser_args();
    file_handler::list_files(&path);
}   