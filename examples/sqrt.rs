fn main() {
    let input = "1 + sqrt(2 * (3.00 - 4.1))";
    println!("Source code: {input}");
    match petro_vych::expression(input) {
        Ok((_, ast)) => println!("Parsed AST: {:#?}", ast),
        Err(e) => println!("Parsing error: {:?}", e),
    }
}
