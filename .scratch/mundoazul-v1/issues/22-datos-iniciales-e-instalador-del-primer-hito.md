# 22: Datos iniciales e instalador del primer hito

**What to build:** El administrador instala la aplicación en su equipo Windows y la encuentra con sus servicios, precios, comisiones, personal, sueldos, categorías y motivos ya cargados, para registrar días reales (ventas, asignaciones, días trabajados, bonos, costos y otros ingresos) y respaldarlos mientras se construyen los reportes. Los datos iniciales vienen en un archivo embebido en el instalador y se cargan una sola vez, cuando la base se crea; nunca al actualizar.

**Blocked by:** 06, 08, 10, 20, y los datos iniciales del administrador (pregunta abierta P-04) solo para generar el instalador real

**Status:** ready-for-agent

- [x] Los datos iniciales se cargan con las funciones de servicio, en una transacción que también deja una marca de carga, solo cuando la base no tiene esa marca ni registros (una base recién creada, o una cuya creación se interrumpió antes de cargarlos); una base con datos nunca los vuelve a cargar (prueba con el ejemplo ficticio).
- [x] Un archivo de datos iniciales inválido (por ejemplo, un servicio sin precio o dos dueños) impide crear la base con un error legible, sin dejar una base a medias.
- [x] El archivo real de datos iniciales no se versiona; el repositorio tiene un ejemplo ficticio con el mismo formato, documentado.
- [ ] Se genera el instalador NSIS para Windows con el archivo real embebido.
- [ ] Verificación manual del administrador: instalar sin internet, ver los datos iniciales, registrar un día completo, cerrar y encontrar el respaldo en la carpeta sincronizada; instalar una versión nueva encima conserva lo registrado.

## Comments

- Hecho: carga de datos iniciales al crear la base (`db::abrir_con_datos_iniciales`, `db/datos_iniciales.rs`) con las funciones de servicio y en una transacción; un archivo inválido no deja base y el error nombra el elemento. Ejemplo ficticio y formato en `src-tauri/datos/` (el real está en `.gitignore`). `build.rs` embebe el real si existe y una compilación de release sin él se detiene. Pruebas en `src-tauri/tests/datos_iniciales.rs`.
- Revisión: la condición de carga pasó de "la base no existía" a "la base no tiene la marca `datos_iniciales.cargados` ni registros", para que una creación interrumpida entre las migraciones y la carga reciba los datos en la próxima apertura. Sigue sin cargarse nunca al actualizar una base en uso.
- Falta: cuando lleguen los datos de P-04, escribir `src-tauri/datos/datos-iniciales.json`, validarlo con `cargo test --test datos_iniciales` y generar el instalador con `npm run tauri build`; luego la verificación manual del administrador.
- Avance de P-04 (2026-12-02): `datos-iniciales.json` ya tiene los 10 servicios de la hoja Servicio del Excel histórico, con precio y comisión vigentes desde 2026-01-01 (no había fechas). Faltan el personal (con roles, dueño y sueldos), las categorías y los motivos. No generar el instalador hasta completarlos.
