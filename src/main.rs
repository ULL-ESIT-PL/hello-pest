use pest::Parser;
use pest_derive::Parser;

// Asociamos el archivo .pest con nuestra estructura de Rust
#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct MiParser;

fn main() {
    // El texto que queremos analizar
    let entrada = "42 + 7";

    // Intentamos parsear la entrada usando la regla 'expresion'
    match MiParser::parse(Rule::expresion, entrada) {
        Ok(mut pares) => {
            // Obtenemos el primer par emparejado (la expresion completa)
            let expresion_par = pares.next().unwrap();
            println!("¡Texto válido analizado correctamente!");

            // Recorremos los componentes internos de la expresión (los sub-tokens)
            for componente in expresion_par.into_inner() {
                match componente.as_rule() {
                    Rule::numero => {
                        println!("Lexer detectó Número: {}", componente.as_str());
                    }
                    Rule::operador => {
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
