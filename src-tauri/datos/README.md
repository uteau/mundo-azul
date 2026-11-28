# Datos iniciales

Los servicios, precios, comisiones, personal, sueldos, categorías y motivos con que el administrador encuentra la aplicación recién instalada (D-14 en `docs/02-diseno.md`, D-20 en `docs/01-requerimientos.md`).

- `datos-iniciales.json`: los datos reales del administrador (P-04). **No se versiona** (está en `.gitignore`).
- `datos-iniciales.ejemplo.json`: ejemplo ficticio con el mismo formato. Lo usan las pruebas y el desarrollo.

## Cómo se usan

`build.rs` embebe en el binario `datos-iniciales.json` si existe; si no, en una compilación de desarrollo embebe el ejemplo, y una de release (la de `npm run tauri build`) se detiene pidiendo el archivo real. Así el instalador NSIS nunca sale con datos ficticios.

Al iniciar, si la base no existía, se aplican las migraciones y se cargan los datos con las mismas funciones de servicio que usan las pantallas, en una transacción (`db::abrir_con_datos_iniciales`) que también deja la marca `datos_iniciales.cargados` en `configuracion`. Si la creación se cortó antes de cargarlos (la base existe sin la marca y sin ningún registro), la apertura siguiente los carga. Una base con la marca o con registros nunca los recibe: actualizar la aplicación no revive ni pisa lo que el administrador editó. Si un dato no cumple una regla, la base no se crea y el error dice qué elemento corregir.

## Generar el instalador con los datos reales

1. Escribir `src-tauri/datos/datos-iniciales.json` con el formato de abajo.
2. Validarlo: `cd src-tauri && cargo test --test datos_iniciales` (la prueba `los_datos_iniciales_embebidos_en_esta_compilacion_son_validos` carga el archivo real).
3. `npm run tauri build`: deja el instalador en `src-tauri/target/release/bundle/nsis/`.

## Formato

Un objeto JSON; todas las listas son opcionales y no se aceptan campos desconocidos. Fechas `AAAA-MM-DD`, montos en pesos enteros.

```json
{
  "servicios": [
    {
      "nombre": "Bautizo",
      "precios": [{ "vigente_desde": "2026-01-01", "valor": 40000 }],
      "comisiones": [{ "vigente_desde": "2026-01-01", "valor": 8000 }]
    }
  ],
  "personal": [
    { "nombre": "Nombre del dueño", "rol": "guia", "es_dueno": true },
    { "nombre": "Un guía", "rol": "guia" },
    {
      "nombre": "Un trabajador",
      "rol": "trabajador",
      "sueldos": [{ "vigente_desde": "2026-01-01", "valor": 25000 }]
    }
  ],
  "categorias_costo": ["Arriendo"],
  "categorias_otro_ingreso": ["Arriendo de equipo"],
  "motivos_descuento": ["Promoción"]
}
```

Reglas (las mismas de las pantallas):

- Cada servicio tiene al menos un precio; las comisiones son opcionales, pero sin comisión vigente no se pueden asignar personas del servicio a un guía que no sea el dueño.
- `rol` es `"guia"` o `"trabajador"`. Solo un guía puede ser el dueño (`"es_dueno": true`) y hay como máximo uno. Solo los trabajadores llevan `sueldos`, y necesitan uno vigente para registrarles días trabajados.
- Los nombres de servicios, categorías y motivos no se repiten dentro de su lista (sin distinguir mayúsculas). Las categorías de costo fijas Luz, Agua y Bencina ya vienen en la base: no se repiten aquí.
- Dos precios, comisiones o sueldos de un mismo elemento no comparten fecha de vigencia.
