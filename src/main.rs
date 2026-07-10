use pest::iterators::Pairs;
use pest::Parser;
use pest_derive::Parser;
use pest::pratt_parser::{Assoc, Op, PrattParser};
use std::sync::LazyLock;
use std::env;

// Asociamos el archivo .pest con nuestra estructura de Rust
#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct MiParser;

// Definimos el motor de precedencia (Pratt Parser)
// Los operadores en el mismo nivel tienen la misma prioridad.
static PRATT_PARSER: LazyLock<PrattParser<Rule>> = LazyLock::new(|| {
    PrattParser::new()
        // Nivel 1 (Menor prioridad): Suma y Resta
        .op(Op::infix(Rule::op_add, Assoc::Left))
        // Nivel 2 (Mayor prioridad): Multiplicación y División
        .op(Op::infix(Rule::op_mul, Assoc::Left))
});

// Función recursiva que evalúa el árbol matemático respetando las prioridades
fn evaluar(pares: Pairs<Rule>) -> i32 {
    PRATT_PARSER
        .map_primary(|primario| match primario.as_rule() {
            Rule::num => primario.as_str().parse::<i32>().unwrap(),
            Rule::expr => evaluar(primario.into_inner()),
            _ => unreachable!("Token no esperado en primario"),
        })
        .map_infix(|izq, op, der| {
            match op.as_str() {
                "+" => izq + der,
                "-" => izq - der,
                "*" => izq * der,
                "/" => izq / der,
                _ => unreachable!("Operador desconocido"),
            }
        })
        .parse(pares)
}

fn main() {
    // Leemos la expr desde la linea de comandos.
    // Ejemplo: cargo run -- "4 * 2 - 3"
    let entrada = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Uso: cargo run -- \"4 * 2 - 3\"");
        std::process::exit(1);
    });

    match MiParser::parse(Rule::expr, &entrada) {
        Ok(pares) => {
            let resultado = evaluar(pares);
            println!("Expresión: {}", entrada);
            println!("Resultado calculado: {}", resultado);
        }
        Err(error) => {
            eprintln!("Error de sintaxis: {}", error);
        }
    }    
}
