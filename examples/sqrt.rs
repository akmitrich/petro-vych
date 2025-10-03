fn main() {
    let input = "sqrt(77.88) - 1 + sqrt(-2 * (3.00 - -4.72)) + sqrt(1+2/3)";
    println!("Source code: {input}");
    match petro_vych::expression(input) {
        Ok((rest, ast)) => println!("[{rest}] Parsed AST: {:#?}", ast),
        Err(e) => println!("Parsing error: {:?}", e),
    }
}
