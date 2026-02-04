use std::io::stdin;

pub fn get_input() -> String {
    let mut input = String::new();
    stdin().read_line(&mut input).expect("\n Invalid Input");
    input.trim().to_string()
}
