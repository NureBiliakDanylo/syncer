pub fn confirm() -> bool {
    use std::io::{self, Write};

    print!("Proceed? (y/N): ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().eq_ignore_ascii_case("y")
}