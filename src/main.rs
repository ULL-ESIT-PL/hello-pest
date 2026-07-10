use pest::Parser;
use pest_derive::Parser;
use std::env;

// Asociamos el archivo .pest con nuestra estructura de Rust
#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct MiParser;

fn main() {
    // Leemos la expresion desde la linea de comandos.
    // Ejemplo: cargo run -- "4 * 2 - 3"
    let entrada = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Uso: cargo run -- \"4 * 2 - 3\"");
        std::process::exit(1);
    });

    // Intentamos parsear la entrada usando la regla 'expr'
    match MiParser::parse(Rule::expr, &entrada) {
        Ok(mut pares) => {
            // Obtenemos el primer par emparejado (la expr completa)
            let expr_par = pares.next().unwrap();
            println!("¡Texto válido analizado correctamente!");

            // Recorremos los componentes internos de la expresión (los sub-tokens)
            for componente in expr_par.into_inner() {
                match componente.as_rule() {
                    Rule::num => {
                        println!("Lexer detectó Número: {}", componente.as_str());
                    }
                    Rule::operation => {
                        println!("Lexer detectó Operador: {}", componente.as_str());
                    }
                    _ => {}
                }
            }
        }
        Err(error) => {
            eprintln!("Error de sintaxis: {}", error);
        }
    }
}
