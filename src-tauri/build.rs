use std::path::Path;

/// Datos iniciales que se embeben en el binario (D-14, requerimientos D-20).
/// El archivo real no se versiona; sin él, una compilación de desarrollo usa
/// el ejemplo ficticio y una de release (la del instalador) se detiene.
fn elegir_datos_iniciales() {
    println!("cargo:rerun-if-changed=datos");
    let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("datos");
    let real = carpeta.join("datos-iniciales.json");
    let ejemplo = carpeta.join("datos-iniciales.ejemplo.json");
    let elegido = if real.exists() {
        real
    } else if std::env::var("PROFILE").as_deref() == Ok("release") {
        panic!(
            "Falta {}: el instalador lleva los datos iniciales reales del administrador. \
             Cópialo ahí con el formato de datos-iniciales.ejemplo.json (ver datos/README.md).",
            real.display()
        );
    } else {
        ejemplo
    };
    println!(
        "cargo:rustc-env=MUNDOAZUL_DATOS_INICIALES={}",
        elegido.display()
    );
}

fn main() {
    elegir_datos_iniciales();
    tauri_build::build()
}
