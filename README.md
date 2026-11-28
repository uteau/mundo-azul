# Mundo Azul

Aplicación de escritorio para Windows con la que el administrador de un centro de buceo registra al final de cada día las ventas, las asignaciones de los guías, los días trabajados y bonos, los costos y los otros ingresos. Con esos datos la aplicación calcula las remuneraciones y muestra un dashboard del negocio. La usa una sola persona, sin conexión a internet, y la base de datos se respalda en una carpeta sincronizada con la nube.

## Estado

El **primer hito** está construido en la rama `integracion/primer-hito`. Incluye catálogo de servicios, personal, ventas (con inasistencias y descuentos), la pantalla Día (asignaciones y cuadre), días trabajados y bonos, costos, otros ingresos, respaldo manual y al cerrar, y la carga de datos iniciales. Falta generar el instalador con los datos reales (P-04) y verificarlo a mano.

Las remuneraciones, el dashboard y la conversión de datos históricos vienen después: tickets 11 a 23. El índice de tickets está en [docs/03-tareas.md](docs/03-tareas.md) y el estado de cada uno, en su propio archivo.

## Stack

- **Backend:** Tauri v2 con Rust. SQLite con `rusqlite` (`bundled`, `backup`) en modo WAL, y migraciones con `rusqlite_migration`.
- **Frontend:** React, TypeScript, Vite y Tailwind, con TanStack Query, React Router, React Hook Form con Zod, y Recharts.
- **Instalador:** NSIS.

Todos los montos son enteros en pesos. La interfaz está en español, con fechas `dd-mm-aaaa`.

## Requisitos

- Windows 10 u 11 con WebView2.
- Rust estable con la toolchain MSVC (Visual Studio Build Tools).
- Node.js 24 y npm.

## Comandos

```sh
npm install

npm run tauri dev        # abre la aplicación en modo desarrollo
npm run build            # revisa tipos (tsc) y compila el frontend

cd src-tauri
cargo test               # toda la suite; cargo test --test ventas para un archivo
cargo clippy --all-targets
```

En desarrollo, la base se crea en `%APPDATA%\cl.mundoazul.app\mundoazul.sqlite` y se carga con el ejemplo ficticio de datos iniciales.

> **Control de aplicaciones de Windows.** A veces Windows bloquea un ejecutable de prueba recién compilado y aparece `os error 4551`. No es un error del código. Se soluciona borrando ese `.exe` de `target/debug/deps` o de `target/debug/build/mundoazul/<hash>/out` y volviendo a correr `cargo test`.

## Estructura

```
src-tauri/
  src/
    commands/      comandos Tauri: envoltorios delgados, sin lógica
    services/      lógica de negocio por área; reciben una conexión SQLite
    domain/        reglas puras: cálculo de venta, vigencias, fechas, montos
    reports/       remuneraciones y dashboard (pendientes)
    backup/        respaldo en línea, rotación y respaldo al cerrar
    db/            apertura de la base, migraciones y datos iniciales
  tests/           pruebas de la costura de servicio, un archivo por área
  datos/           formato y ejemplo de los datos iniciales
src/
  features/<área>/ pantalla y api.ts de cada sección
  components/      componentes compartidos (editor de vigencias, selector creable…)
  lib/             formato de fechas y montos, toasts
docs/              requerimientos, diseño, tareas, ADR
.scratch/          spec y tickets
```

## Pruebas

Hay una sola costura de pruebas: las funciones de servicio en Rust, ejecutadas sobre una base SQLite en memoria con todas las migraciones aplicadas (`comun::base()` en `src-tauri/tests/comun/mod.rs`). Las pruebas verifican resultados de negocio, es decir, valores devueltos, operaciones rechazadas y totales, y no detalles internos. Las funciones de servicio reciben la fecha de hoy como parámetro para poder probar el rechazo de fechas futuras. El frontend se prueba a mano.

## Datos iniciales e instalador

Los servicios, precios, comisiones, personal, sueldos, categorías y motivos del administrador viajan embebidos en el instalador. Se cargan una sola vez, cuando la base se crea, y nunca al actualizar. El archivo real (`src-tauri/datos/datos-iniciales.json`) no se versiona. Para generar el instalador:

1. Escribe el archivo real con el formato descrito en [src-tauri/datos/README.md](src-tauri/datos/README.md).
2. Valídalo con `cargo test --test datos_iniciales`.
3. Ejecuta `npm run tauri build`. El instalador queda en `src-tauri/target/release/bundle/nsis/`.

Si el archivo real falta, la compilación de release se detiene, para que nunca se distribuya un instalador con datos ficticios.

## Respaldo

La aplicación se respalda sola al cerrarse y también con el botón «Respaldar ahora». El respaldo se guarda en la carpeta elegida en la sección Respaldo, con fecha y hora en el nombre, y se conservan las 30 versiones más recientes. Para restaurar un respaldo, sigue [docs/restaurar-respaldo.md](docs/restaurar-respaldo.md).

## Documentación

- [docs/01-requerimientos.md](docs/01-requerimientos.md): reglas de negocio (RN), requerimientos (RF/RNF), decisiones (D) y preguntas abiertas (P).
- [docs/02-diseno.md](docs/02-diseno.md): esquema, vistas, comandos y pantallas.
- [docs/03-tareas.md](docs/03-tareas.md): índice de tickets y ruta crítica.
- [docs/adr/](docs/adr/): decisiones de arquitectura.
- [GLOSSARY.md](GLOSSARY.md): vocabulario del dominio. Usa *guía*, *inasistencia*, *asignación*, *costo* y *otro ingreso*; nunca buzo, cancelación, salida, gasto ni utilidad.
- [CLAUDE.md](CLAUDE.md): convenciones para trabajar en el repositorio.
