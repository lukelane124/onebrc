use std::io::Read;
use std::fs::File;
use std::io::{self, Write};

fn handle_row(s: &str) {
	let _ = io::stdout().write_all(s.as_bytes());
}

fn main() {
	let mut f = 
		match File::open("/tmp/file_data.raw") {
			Ok(f) => f,
			Err(e) => {
				eprintln!("this is dumb... {:?}", e);
				panic!("This is dumb...");
			}
		};
	let mut d = vec![];
	let _ = f.read_to_end(&mut d);
	//let _ = io::stdout().write_all(&d);
	for line in d.split("\n") {
		handle_row(line);
	}


	
return;
}
