//! Consultas agregadas del dashboard y de remuneraciones, calculadas al vuelo
//! (docs/02-diseno.md D-07).

pub mod dashboard;
pub mod ingresos;
pub mod remuneraciones;

/// `JOIN` con `personal p` que deja fuera al dueño, que no cobra comisión ni
/// recibe bonos (RN-27). `persona` es la columna con el id del personal.
fn sin_dueno(persona: &str) -> String {
    format!("JOIN personal p ON p.id = {persona} AND p.es_dueno = 0")
}
