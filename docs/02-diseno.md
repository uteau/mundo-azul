# Mundo Azul — Documento de diseño

| Campo | Valor |
|---|---|
| Versión | 2.1 |
| Fecha | 2026-11-27 |
| Requerimientos | `docs/01-requerimientos.md` |
| Glosario | `GLOSSARY.md` |
| ADRs | `docs/adr/` |
| Siguiente documento | `docs/03-tareas.md` |

---

## 1. Decisiones principales

| # | Decisión | Motivo |
|---|---|---|
| D-01 | **Tauri v2** con backend en **Rust** y frontend **React + TypeScript + Tailwind CSS** (Vite). | Stack definido; binario liviano para Windows. |
| D-02 | Acceso a SQLite desde Rust con **`rusqlite`** (features `bundled` y `backup`), no desde el frontend. | La API de backup de SQLite solo está disponible en Rust; las reglas de negocio y transacciones quedan en un único lugar testeable. |
| D-03 | El frontend se comunica solo mediante **comandos Tauri** (`invoke`) tipados. | Frontera clara; el frontend no conoce SQL. |
| D-04 | Montos como `INTEGER` (pesos). Fechas como `TEXT` ISO `YYYY-MM-DD`. | RNF-05; las fechas ISO se ordenan y comparan como texto. |
| D-05 | Histórico de valores mediante tablas de **vigencias** (`vigente_desde`). | S-02: soporta temporadas que cruzan el año. |
| D-06 | El precio unitario se **copia** al ítem de venta y la comisión a la asignación (snapshot). El monto del día trabajado también se guarda. | RN-03, RN-23, RN-29: un cambio de vigencia nunca altera lo ya registrado (ADR-0003). |
| D-07 | Los reportes se calculan **al vuelo** (SQL + combinación en Rust), sin tablas agregadas. | Volumen bajo (RNF-07); evita inconsistencias al editar (RN-43). |
| D-08 | Migraciones con **`rusqlite_migration`**, embebidas en el binario. | RNF-10. |
| D-09 | Frontend: **TanStack Query**, **React Router**, **React Hook Form + Zod**, **Recharts**. | Herramientas estándar; invalidación de caché simple tras cada mutación. |
| D-10 | Base de datos en `app_data_dir()` (`%APPDATA%\cl.mundoazul.app\mundoazul.sqlite`), modo `WAL`, `foreign_keys = ON`. | RNF-08. |
| D-11 | **Asignaciones sin vínculo a ventas ni salidas**: tabla `asignacion(fecha, guia, servicio, cantidad)` y cuadre por día y servicio. | ADR-0001. |
| D-12 | **Inasistencias en el ítem de venta** (`inasistencias`, `abono_retenido`); no hay estado "cancelada". | ADR-0002. |
| D-13 | Montos de venta (bruto, neto, ingreso) **no se almacenan**: se derivan de ítems y descuento. | Una sola fuente de verdad; las ediciones de inasistencias no dejan totales desfasados. |
| D-14 | **Datos iniciales** en un archivo embebido en el instalador, cargado con las funciones de servicio una sola vez, cuando la base se crea. No es una migración. | Requerimientos D-20: una actualización nunca revive ni pisa datos editados. |

## 2. Arquitectura

```
┌──────────────────────────── Ventana Tauri (WebView2) ────────────────────────────┐
│ React + Tailwind                                                                 │
│  pages/ ─► features/*/components ─► features/*/api.ts (TanStack Query)           │
│                                         │  invoke("comando", args)               │
└─────────────────────────────────────────┼────────────────────────────────────────┘
                                          ▼
┌──────────────────────────────── Backend Rust ────────────────────────────────────┐
│ commands/   (capa delgada: deserializa, llama al servicio, mapea errores)        │
│ services/   (reglas de negocio, validaciones, transacciones y su SQL)            │
│ reports/    (consultas agregadas del dashboard y remuneraciones)                 │
│ backup/     (API de backup SQLite, rotación de versiones)                        │
│ db/         (conexión, PRAGMAs, migraciones)                                     │
└─────────────────────────────────────────┬────────────────────────────────────────┘
                                          ▼
                            SQLite (archivo local en AppData)
                                          │  backup API
                                          ▼
                        Carpeta sincronizada (OneDrive / Google Drive)
```

- Una sola conexión `rusqlite::Connection` protegida por `Mutex` en el `State` de Tauri.
- Errores de dominio como `enum AppError` serializable `{ code, message, field? }`, mostrados en español. Los **avisos** (día descuadrado) no son errores: se devuelven como datos.

## 3. Modelo de datos

### 3.1 Diagrama entidad-relación

```mermaid
erDiagram
    servicio ||--o{ precio_servicio : "tiene precios"
    servicio ||--o{ comision : "tiene comisiones"
    servicio ||--o{ venta_item : "se vende en"
    servicio ||--o{ asignacion : "se asigna en"
    venta ||--o{ venta_item : "contiene"
    motivo_descuento |o--o{ venta : "justifica descuento"
    personal ||--o{ asignacion : "guía (rol=guia)"
    personal ||--o{ sueldo_trabajador : "trabajador"
    personal ||--o{ dia_trabajado : "trabajador"
    personal ||--o{ bono : "recibe"
    categoria_costo ||--o{ costo : "clasifica"
    categoria_otro_ingreso ||--o{ otro_ingreso : "clasifica"

    servicio {
        int id PK
        text nombre UK
        int activo
    }
    precio_servicio {
        int id PK
        int servicio_id FK
        text vigente_desde
        int precio
    }
    comision {
        int id PK
        int servicio_id FK
        text vigente_desde
        int monto
    }
    personal {
        int id PK
        text nombre
        text rol "guia | trabajador"
        int es_dueno
        int activo
    }
    sueldo_trabajador {
        int id PK
        int personal_id FK
        text vigente_desde
        int monto_diario
    }
    dia_trabajado {
        int id PK
        int personal_id FK
        text fecha
        int monto
    }
    bono {
        int id PK
        int personal_id FK
        text fecha
        int monto
        text nota
    }
    motivo_descuento {
        int id PK
        text nombre UK
        int activo
    }
    venta {
        int id PK
        text fecha
        int descuento
        int motivo_descuento_id FK
        text nota
    }
    venta_item {
        int id PK
        int venta_id FK
        int servicio_id FK
        int cantidad
        int precio_unitario
        int inasistencias
        int abono_retenido
    }
    asignacion {
        int id PK
        text fecha
        int guia_id FK
        int servicio_id FK
        int cantidad
        int comision
    }
    categoria_costo {
        int id PK
        text nombre UK
        int fija
        int activa
    }
    costo {
        int id PK
        text fecha
        int categoria_id FK
        int monto
        text descripcion
    }
    categoria_otro_ingreso {
        int id PK
        text nombre UK
        int activa
    }
    otro_ingreso {
        int id PK
        text fecha
        int categoria_id FK
        int monto
    }
    configuracion {
        text clave PK
        text valor
    }
```

Claves únicas compuestas (no visibles en el diagrama): `precio_servicio` y `comision` (`servicio_id`, `vigente_desde`), `sueldo_trabajador` (`personal_id`, `vigente_desde`), `dia_trabajado` (`personal_id`, `fecha`), `venta_item` (`venta_id`, `servicio_id`) y `asignacion` (`fecha`, `guia_id`, `servicio_id`). `asignacion` no referencia ventas (ADR-0001) y `configuracion` no se relaciona con ninguna tabla.

### 3.2 Esquema (migración inicial)

```sql
PRAGMA foreign_keys = ON;

CREATE TABLE servicio (
  id        INTEGER PRIMARY KEY,
  nombre    TEXT NOT NULL UNIQUE,
  activo    INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0,1))
);

CREATE TABLE precio_servicio (
  id             INTEGER PRIMARY KEY,
  servicio_id    INTEGER NOT NULL REFERENCES servicio(id) ON DELETE RESTRICT,
  vigente_desde  TEXT NOT NULL,                -- YYYY-MM-DD
  precio         INTEGER NOT NULL CHECK (precio >= 0),
  UNIQUE (servicio_id, vigente_desde)
);

CREATE TABLE comision (
  id             INTEGER PRIMARY KEY,
  servicio_id    INTEGER NOT NULL REFERENCES servicio(id) ON DELETE RESTRICT,
  vigente_desde  TEXT NOT NULL,
  monto          INTEGER NOT NULL CHECK (monto >= 0),
  UNIQUE (servicio_id, vigente_desde)
);

CREATE TABLE personal (
  id        INTEGER PRIMARY KEY,
  nombre    TEXT NOT NULL,
  rol       TEXT NOT NULL CHECK (rol IN ('guia','trabajador')),
  es_dueno  INTEGER NOT NULL DEFAULT 0 CHECK (es_dueno IN (0,1)),
  activo    INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0,1)),
  CHECK (es_dueno = 0 OR rol = 'guia')
);
CREATE UNIQUE INDEX ux_personal_dueno ON personal(es_dueno) WHERE es_dueno = 1;  -- RN-27

CREATE TABLE sueldo_trabajador (
  id             INTEGER PRIMARY KEY,
  personal_id    INTEGER NOT NULL REFERENCES personal(id) ON DELETE CASCADE,
  vigente_desde  TEXT NOT NULL,
  monto_diario   INTEGER NOT NULL CHECK (monto_diario >= 0),
  UNIQUE (personal_id, vigente_desde)
);

CREATE TABLE dia_trabajado (
  id           INTEGER PRIMARY KEY,
  personal_id  INTEGER NOT NULL REFERENCES personal(id) ON DELETE RESTRICT,
  fecha        TEXT NOT NULL,
  monto        INTEGER NOT NULL CHECK (monto >= 0),
  UNIQUE (personal_id, fecha)                    -- RN-29
);

CREATE TABLE bono (
  id           INTEGER PRIMARY KEY,
  personal_id  INTEGER NOT NULL REFERENCES personal(id) ON DELETE RESTRICT,
  fecha        TEXT NOT NULL,
  monto        INTEGER NOT NULL CHECK (monto > 0),
  nota         TEXT
);

CREATE TABLE motivo_descuento (
  id      INTEGER PRIMARY KEY,
  nombre  TEXT NOT NULL UNIQUE,
  activo  INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0,1))
);

CREATE TABLE venta (
  id                   INTEGER PRIMARY KEY,
  fecha                TEXT NOT NULL,          -- fecha de la actividad (RN-01)
  descuento            INTEGER NOT NULL DEFAULT 0 CHECK (descuento >= 0),
  motivo_descuento_id  INTEGER REFERENCES motivo_descuento(id) ON DELETE RESTRICT,
  nota                 TEXT,
  creada_en            TEXT NOT NULL DEFAULT (datetime('now')),
  actualizada_en       TEXT NOT NULL DEFAULT (datetime('now')),
  CHECK ((descuento = 0) = (motivo_descuento_id IS NULL))   -- RN-14
);
CREATE INDEX idx_venta_fecha ON venta(fecha);

CREATE TABLE venta_item (
  id               INTEGER PRIMARY KEY,
  venta_id         INTEGER NOT NULL REFERENCES venta(id) ON DELETE CASCADE,
  servicio_id      INTEGER NOT NULL REFERENCES servicio(id) ON DELETE RESTRICT,
  cantidad         INTEGER NOT NULL CHECK (cantidad >= 1),
  precio_unitario  INTEGER NOT NULL CHECK (precio_unitario >= 0),  -- snapshot (RN-03)
  inasistencias    INTEGER NOT NULL DEFAULT 0 CHECK (inasistencias >= 0),
  abono_retenido   INTEGER NOT NULL DEFAULT 0 CHECK (abono_retenido >= 0),
  CHECK (inasistencias <= cantidad),
  CHECK (inasistencias > 0 OR abono_retenido = 0),                 -- RN-07
  UNIQUE (venta_id, servicio_id)                                   -- RN-02
);
CREATE INDEX idx_venta_item_venta ON venta_item(venta_id);

CREATE TABLE asignacion (
  id           INTEGER PRIMARY KEY,
  fecha        TEXT NOT NULL,
  guia_id      INTEGER NOT NULL REFERENCES personal(id) ON DELETE RESTRICT,
  servicio_id  INTEGER NOT NULL REFERENCES servicio(id) ON DELETE RESTRICT,
  cantidad     INTEGER NOT NULL CHECK (cantidad >= 1),
  comision     INTEGER NOT NULL CHECK (comision >= 0),  -- snapshot, 0 para el dueño (ADR-0003)
  UNIQUE (fecha, guia_id, servicio_id)          -- RN-17
);
CREATE INDEX idx_asignacion_fecha ON asignacion(fecha);

CREATE TABLE categoria_costo (
  id      INTEGER PRIMARY KEY,
  nombre  TEXT NOT NULL UNIQUE,
  fija    INTEGER NOT NULL DEFAULT 0 CHECK (fija IN (0,1)),
  activa  INTEGER NOT NULL DEFAULT 1 CHECK (activa IN (0,1))
);

CREATE TABLE costo (
  id            INTEGER PRIMARY KEY,
  fecha         TEXT NOT NULL,                  -- fecha de pago (RN-35)
  categoria_id  INTEGER NOT NULL REFERENCES categoria_costo(id) ON DELETE RESTRICT,
  monto         INTEGER NOT NULL CHECK (monto > 0),
  descripcion   TEXT
);
CREATE INDEX idx_costo_fecha ON costo(fecha);

CREATE TABLE categoria_otro_ingreso (
  id      INTEGER PRIMARY KEY,
  nombre  TEXT NOT NULL UNIQUE,
  activa  INTEGER NOT NULL DEFAULT 1 CHECK (activa IN (0,1))
);

CREATE TABLE otro_ingreso (
  id            INTEGER PRIMARY KEY,
  fecha         TEXT NOT NULL,
  categoria_id  INTEGER NOT NULL REFERENCES categoria_otro_ingreso(id) ON DELETE RESTRICT,
  monto         INTEGER NOT NULL CHECK (monto > 0)
);
CREATE INDEX idx_otro_ingreso_fecha ON otro_ingreso(fecha);

CREATE TABLE configuracion (
  clave  TEXT PRIMARY KEY,
  valor  TEXT NOT NULL
);
-- claves: backup.carpeta, backup.max_versiones, backup.ultimo_ok, backup.ultimo_error
```

### 3.3 Invariantes validadas en la capa de servicios

| Invariante | Regla | Dónde |
|---|---|---|
| `venta.descuento` ≤ monto bruto (Σ (cantidad − inasistencias) × precio_unitario) | RN-12 | `services::ventas` (también al editar inasistencias) |
| `personal.rol = 'guia'` en `asignacion.guia_id` | RN-17 | `services::dia` |
| Existe vigencia para la fecha (precio al crear ítem; comisión al asignar; sueldo al registrar día) | RN-25 | servicios correspondientes |
| Cuadre por (fecha, servicio): Σ `asignacion.cantidad` = Σ personas que bucearon | RN-20 | `services::dia` — **aviso**, no bloquea |
| Precio de ítems al editar: se conserva si el ítem conserva servicio y la venta su fecha; si no, se toma el vigente | RN-03 | `services::ventas` |
| Comisión al guardar el día: un par (guía, servicio) que ya existía conserva su `comision`; uno nuevo toma la vigente (0 si es dueño) | RN-23, ADR-0003 | `services::dia` |
| El dueño no tiene bonos; `es_dueno` solo cambia si el guía no tiene asignaciones ni bonos; `rol` no cambia | RN-27, RN-32 | `services::personal` |
| Fecha ≤ hoy en ventas, asignaciones, días trabajados, bonos, costos y otros ingresos | RN-01, RN-45 | servicios correspondientes (hoy se recibe como parámetro para poder probarlo) |
| Eliminar servicio, persona, categoría o motivo solo sin registros; categorías fijas no se eliminan ni renombran | RN-42 | servicios correspondientes |
| Elementos inactivos: se rechazan en registros nuevos, se aceptan si ya estaban en el registro editado | RN-44 | servicios correspondientes |

Como las asignaciones no referencian ventas, cambiar la fecha o las cantidades de una venta nunca se bloquea: solo puede descuadrar los días afectados.

### 3.4 Cálculos

**Venta** (`domain::venta::calcular`), función pura:

```
bucearon(item)  = cantidad − inasistencias
bruto           = Σ bucearon × precio_unitario
neto            = bruto − descuento
abonos          = Σ abono_retenido
ingreso         = neto + abonos
abono_propuesto(item) = round_half_up(inasistencias × precio_unitario × 0,5)
```

**Reparto del descuento por servicio** (`domain::venta::repartir_descuento`, RN-16): proporcional al bruto de cada ítem, redondeado por **mayor resto** para que la suma sea exactamente `descuento`: cada ítem recibe la parte entera y los pesos que faltan van, de a uno, a los de mayor resto; con restos iguales, al ítem que viene primero en la venta. Si el bruto es 0, el descuento es 0 (RN-12).

**Valor vigente a una fecha** (precios, comisiones y sueldos):

```sql
SELECT monto FROM comision
WHERE servicio_id = ?1 AND vigente_desde <= ?2
ORDER BY vigente_desde DESC LIMIT 1;
```

**Ventas por ítem** (base de los reportes de ventas): vista SQL.

```sql
CREATE VIEW v_venta_item AS
SELECT v.id AS venta_id, v.fecha, v.descuento, v.motivo_descuento_id,
       vi.id AS item_id, vi.servicio_id, vi.cantidad, vi.inasistencias,
       vi.cantidad - vi.inasistencias AS bucearon,
       (vi.cantidad - vi.inasistencias) * vi.precio_unitario AS bruto,
       vi.abono_retenido
FROM venta v JOIN venta_item vi ON vi.venta_id = v.id;
```

Los reportes por servicio leen `v_venta_item` por rango y aplican `repartir_descuento` en Rust agrupando por `venta_id`.

**Ingresos** (RN-38) = Σ bruto − Σ descuento + Σ abono_retenido (de `v_venta_item` / `venta`) + Σ `otro_ingreso.monto`.

**Comisiones por día** (RN-26, RN-27): vista SQL sobre la comisión guardada en cada asignación (ADR-0003).

```sql
CREATE VIEW v_comision_detalle AS
SELECT a.fecha, a.guia_id, a.servicio_id, a.cantidad AS personas, a.comision,
       a.cantidad * a.comision AS total
FROM asignacion a;
```

Pago del guía en el día = Σ `personas × comision` + Σ bonos de ese guía y fecha (el dueño no tiene bonos).

**Pago a trabajadores por día** (RN-28) = `dia_trabajado.monto` + Σ bonos del día.

**Utilidad** (RN-39) = ingresos − (comisiones + días trabajados + bonos) − Σ `costo.monto`, todo en la misma ventana.

**Margen por servicio** (RN-40) = neto repartido del servicio − Σ `personas × comision` del servicio en el rango.

**Cuadre del día** (RN-20):

```sql
SELECT servicio_id, SUM(vendidas) AS bucearon, SUM(asignadas) AS asignadas FROM (
  SELECT servicio_id, bucearon AS vendidas, 0 AS asignadas FROM v_venta_item WHERE fecha = ?1
  UNION ALL
  SELECT servicio_id, 0, cantidad FROM asignacion WHERE fecha = ?1
) GROUP BY servicio_id HAVING SUM(vendidas) <> SUM(asignadas);
```

**Agrupación por período** (RF-27): diario `fecha`, mensual `substr(fecha,1,7)`. Los reportes del dashboard devuelven un bucket por cada día o mes del rango, aunque no tenga datos (cifras en 0), para que los gráficos muestren los huecos; un mes cortado por el rango solo suma los días dentro del rango.

**Comparación entre años** (RF-28): el rango A es el elegido; el rango B es A trasladado de modo que su inicio caiga en el año de comparación (mismo día y mes; ambos extremos se trasladan la misma cantidad de años, así que un rango que cruza el cambio de año se traslada completo; 29-02 → 28-02 en años no bisiestos). El año de comparación puede ser anterior o posterior. Se ejecuta la misma consulta por servicio para A y B; Rust combina por `servicio_id` (un servicio ausente en un rango aparece con 0) y calcula `diferencia = A − B` y `variacion_pct = (A − B) / B` (nulo, "sin base", si B = 0).

## 4. API de comandos Tauri

Todos devuelven `Result<T, AppError>`. Los tipos de cada área se espejan junto a su envoltorio en `src/features/<área>/api.ts`; `src/lib/types.ts` solo tiene los compartidos (`AppErrorData`, `FechaISO`).

| Módulo | Comandos |
|---|---|
| servicios | `servicios_listar(incluir_inactivos)` (con precio y comisión vigentes hoy), `servicio_guardar`, `servicio_set_activo`, `servicio_eliminar`, `precios_listar(servicio_id)`, `precio_guardar`, `precio_eliminar`, `comisiones_listar(servicio_id)`, `comision_guardar`, `comision_eliminar`, `precio_vigente(servicio_id, fecha)` |
| personal | `personal_listar(rol?)`, `personal_guardar`, `personal_set_activo`, `personal_eliminar`, `sueldos_listar`, `sueldo_guardar`, `sueldo_eliminar`, `dias_trabajados_listar(rango, personal_id?)`, `dias_trabajados_registrar(fecha, [{personal_id, monto}])` (uno por trabajador y fecha; exige sueldo vigente aunque el monto se edite), `dia_trabajado_actualizar(id, monto)`, `dia_trabajado_eliminar`, `bonos_listar(rango, personal_id?)`, `bono_guardar`, `bono_eliminar` |
| ventas | `ventas_listar(filtros)`, `venta_obtener(id)`, `venta_guardar(VentaInput)` (venta + ítems en una transacción), `venta_eliminar(id)`, `venta_calcular(VentaInput)` (previsualización), `motivos_listar`, `motivo_guardar`, `motivo_set_activo`, `motivo_eliminar` |
| dia | `dia_obtener(fecha)` → `{ fecha, ventas, asignaciones, cuadre, dias_trabajados, trabajadores, bonos }` (`trabajadores`: los activos con `monto_propuesto` = sueldo vigente a la fecha, o `null` si no tienen; `cuadre`: un renglón por servicio con ventas o asignaciones, `{ bucearon, asignadas, diferencia = asignadas − bucearon }`; reemplaza a `bucearon_por_servicio` y `descuadres`, que son los renglones con diferencia ≠ 0), `asignaciones_guardar(fecha, [{guia_id, servicio_id, cantidad}])` (reemplaza las del día en una transacción; devuelve el cuadre como aviso), `dias_descuadrados(desde, hasta)` → `[{ fecha, servicios }]` |
| costos | `categorias_costo_listar`, `categoria_costo_guardar`, `categoria_costo_set_activa`, `categoria_costo_eliminar`, `costos_listar(filtros)`, `costo_guardar`, `costo_eliminar` |
| otros_ingresos | `categorias_otro_ingreso_listar`, `categoria_otro_ingreso_guardar`, `categoria_otro_ingreso_set_activa`, `categoria_otro_ingreso_eliminar`, `otros_ingresos_listar(filtros)`, `otro_ingreso_guardar`, `otro_ingreso_eliminar` |
| reportes | `remuneraciones_guias(desde?, hasta?)` → `{ guias: [{ guia_id, nombre, es_dueno, dias: [{ fecha, servicios: [{ servicio_nombre, personas, comision, subtotal }], comisiones, bonos, total }], comisiones, bonos, total }], total }` (el dueño aparece con 0 y sin bonos, RN-27), `remuneraciones_trabajadores(desde?, hasta?)` → `{ trabajadores: [{ personal_id, nombre, dias: [{ fecha, sueldo, bonos, total }], sueldos, bonos, total }], total }` (el total general de la pantalla suma ambos `total`), `dash_ventas_por_servicio(desde?, hasta?, periodo, servicio_ids?)` → `{ periodos: [{ periodo, servicios: [{ servicio_id, nombre, personas, neto }], personas, neto }], servicios: [{ servicio_id, nombre, personas, neto }], total: { personas, neto } }` (`personas` son las que bucearon; `neto` lleva el descuento repartido por mayor resto, así que la suma por servicio es el total de ventas netas; `servicios` trae los totales del rango ordenados por nombre, solo de los servicios con cifras, y cada bucket repite esos servicios en el mismo orden, en 0 si no tienen cifras; `servicio_ids` ausente o vacío = todos; buckets y extremos como en `dash_utilidad`), `dash_comparacion(rango, anio_comparacion)`, `dash_ganancias_personal(rango, periodo)`, `dash_costos(rango, periodo, categoria_ids?)`, `dash_otros_ingresos(rango, periodo)`, `dash_utilidad(desde?, hasta?, periodo)` → `{ periodos: [{ periodo, ventas_netas, abonos_retenidos, otros_ingresos, ingresos, remuneraciones, costos, utilidad }], total: { … las mismas cifras } }` (`periodo` es `"dia"` o `"mes"`; la clave del bucket es `aaaa-mm-dd` o `aaaa-mm`; vienen todos los buckets del rango, también los vacíos en 0; un extremo ausente se toma del primer o último hecho registrado), `dash_margen_servicio(desde?, hasta?, periodo, servicio_ids?)` → la misma forma con `{ neto, comisiones, margen }` por servicio, bucket y total (`margen = neto − comisiones`; la comisión se imputa por la fecha de la asignación y el dueño aporta 0; el abono retenido no entra), `dash_inasistencias(rango, periodo)`, `dash_descuentos(rango, periodo)` |
| respaldo | `respaldo_config_obtener`, `respaldo_config_guardar(carpeta, max_versiones)`, `respaldo_ejecutar` → `{ archivo, fecha }`, `respaldo_estado` |

## 5. Respaldo

1. **Destino**: carpeta elegida con el diálogo nativo (`tauri-plugin-dialog`), guardada en `configuracion`.
2. **Copia**: `rusqlite::backup::Backup` con `run_to_completion(100 páginas, 10 ms, None)` hacia `mundoazul-YYYYMMDD-HHMMSS.sqlite.tmp` en la carpeta destino; luego `PRAGMA integrity_check` sobre la copia, `journal_mode = DELETE` (un solo archivo, sin `-wal`) y `rename` al nombre final. Una carpeta vacía o inexistente se rechaza antes de crear nada; si algo falla después, se borra el `.tmp`. Un `.tmp` con nombre de respaldo que quedó de un respaldo cortado (tiempo límite al cerrar) lo borra la rotación del siguiente respaldo. Todo vive en `backup::ejecutar(conn, ahora)`, que usan el botón y el cierre.
3. **Rotación**: listar los archivos con nombre exacto `mundoazul-AAAAMMDD-HHMMSS.sqlite` (otros archivos de la carpeta no se tocan), ordenar por nombre y borrar los que excedan `max_versiones` (por defecto 30). Corre después del `rename`: si falla, el respaldo igual cuenta como exitoso (se registra `backup.ultimo_ok`) y el resultado trae un `aviso` que el botón muestra; la rotación se reintenta en el próximo respaldo.
4. **Al cerrar**: `WindowEvent::CloseRequested` → `api.prevent_close()` → evento `respaldo-al-cerrar` que muestra el overlay "Respaldando…" (`ClosingOverlay.tsx`) → `backup::cierre::respaldar_al_cerrar` en un hilo → `app.exit(0)` con éxito, fallo o tiempo vencido (RNF-09). Timeout de 30 s (`con_tiempo_limite`). Sin reentrada: `GuardiaCierre` deja que solo el primer pedido de cierre respalde; los siguientes se ignoran hasta salir. Antes de copiar, `respaldar_al_cerrar` registra como último fallo "no terminó dentro del tiempo límite"; el resultado real lo reemplaza, así que si el tiempo vence es ese aviso el que ve la próxima apertura. Si esa marca no se puede escribir, se respalda igual.
5. **Estado**: `ejecutar` registra `backup.ultimo_ok` (fecha y hora ISO) en cada éxito y borra `backup.ultimo_error`; en cada fallo guarda `backup.ultimo_error` como JSON `{fecha, mensaje}` y conserva el último éxito. La barra lateral muestra "Último respaldo: dd-mm-aaaa hh:mm", un aviso en rojo si el último intento falló y otro si no hay carpeta configurada.
6. **Restauración**: manual, guía en [`restaurar-respaldo.md`](restaurar-respaldo.md) (también en la pantalla Respaldo).

## 5.1 Datos iniciales y datos históricos

- **Datos iniciales** (D-14, requerimientos D-20): un archivo de datos (servicios con vigencias, personal con sueldos, categorías y motivos) se embebe al compilar el instalador. Al iniciar, si la base no existía, se aplican las migraciones y luego se carga el archivo con las funciones de servicio, en una transacción que también escribe la marca `datos_iniciales.cargados` en `configuracion`. Si la base existe sin la marca y sin ningún registro (la creación se cortó entre las migraciones y la carga), se carga en esa apertura. Una base con la marca o con registros nunca la vuelve a cargar. El archivo real está en `.gitignore`; el repositorio tiene un ejemplo ficticio que usan las pruebas y el desarrollo. Ambos viven en `src-tauri/datos/` (formato en su `README.md`): `build.rs` embebe el real si existe; si no, el ejemplo en desarrollo, y una compilación de release se detiene, para que el instalador nunca lleve datos ficticios. Si la carga falla, se borra la base recién creada y la app no inicia, con el error que nombra el elemento a corregir.
- **Datos históricos** (requerimientos D-21): un conversor de un solo uso, fuera de la aplicación, que escribe en una base nueva o en una copia respaldada de la base en uso, con el esquema vigente. Respeta las reglas de negocio, salvo que guarda los precios y comisiones realmente cobrados y pagados. Lo que no calce se lista para decidir. El origen es un Excel con totales diarios (requerimientos D-22). Cada venta del día va a un servicio inactivo "Histórico (sin desglose)". Si el ingreso no se divide exacto por los clientes, el día lleva dos ventas, a `p` y `p + 1`. Los pagos a buzos van a `costo`, en una categoría inactiva, sin asignaciones. El mapeo completo está en el ticket 23.

## 6. Frontend

### 6.1 Estructura

```
src/
  main.tsx, App.tsx, router.tsx
  lib/        api.ts, types.ts, format.ts (CLP, fechas), dates.ts (rangos y atajos)
  components/ Button, Input, MoneyInput, DateInput, Select, CreatableSelect, CatalogoEditor, RangoFiltro, Table, Dialog, ConfirmDialog, Toast, EmptyState, PageHeader
  features/
    servicios/      api.ts, ServiciosPage.tsx, VigenciasEditor.tsx (precios, comisiones y sueldos)
    personal/       api.ts, PersonalPage.tsx, BonosPage.tsx (ruta /personal/bonos), BonoForm.tsx
    ventas/         api.ts, VentasPage.tsx, VentaForm.tsx, VentaResumen.tsx
    dia/            api.ts, DiaPage.tsx, AsignacionesEditor.tsx, CuadreServicios.tsx, TrabajadoresYBonos.tsx
    costos/         api.ts, CostosPage.tsx
    otros-ingresos/ api.ts, OtrosIngresosPage.tsx
    remuneraciones/ api.ts, RemuneracionesPage.tsx
    dashboard/      api.ts, DashboardPage.tsx, FiltrosBar.tsx, widgets/*
    respaldo/       api.ts, RespaldoPage.tsx, BackupStatus.tsx, ClosingOverlay.tsx
```

`CreatableSelect` se usa para categorías de costo, categorías de otro ingreso y motivos de descuento (crear al momento).

### 6.2 Navegación

Barra lateral: **Dashboard** · **Día** · Ventas · Costos · Otros ingresos · Remuneraciones · Personal · Servicios · Respaldo. Al pie, el estado del último respaldo y "Respaldar ahora".

### 6.3 Flujo principal: registrar un día

1. Elegir fecha (por defecto hoy; flechas para día anterior/siguiente).
2. **Ventas del día**: lista con "Nueva venta" (`Ctrl+N`, fecha precargada). En el formulario, cada ítem tiene servicio, cantidad e inasistencias; si inasistencias > 0 aparece el abono retenido propuesto. Descuento con ayuda de % y motivo.
3. **Asignaciones**: tabla guía × servicio con la cantidad de personas. Junto a ella, `CuadreServicios` muestra por servicio "bucearon 8 / asignadas 7" y resalta los descuadres.
4. **Trabajadores y bonos**: casillas para marcar quién trabajó (monto precargado) y bonos del día.
5. **Otros ingresos y costos del día**: acceso rápido a registrar.

### 6.4 Convenciones de UI

- `MoneyInput`: solo dígitos, muestra `$ 45.000`, entrega `number` entero.
- Atajos: `Ctrl+N` nueva venta en Día, `Enter` guardar en diálogos, `Esc` cerrar.
- Toda eliminación usa `ConfirmDialog`.
- Tras cada mutación se invalidan `['ventas']`, `['dia', fecha]`, `['reportes']`.

### 6.5 Dashboard

- `FiltrosBar` global: rango con atajos, período (diario / mensual) y filtros contextuales.
- Widgets:
  - Tarjetas KPI: ingresos, remuneraciones, costos, utilidad, personas que bucearon.
  - Utilidad: ingresos (ventas netas, abonos retenidos, otros ingresos) vs remuneraciones vs costos, con línea de utilidad.
  - Ventas por servicio y período (alternar personas / dinero).
  - Margen por servicio.
  - Comparador entre años: mismo rango en el año base y en el de comparación, por servicio (A, B, diferencia, variación %).
  - Ganancias por persona y período.
  - Costos por categoría y período; otros ingresos por categoría y período.
  - Inasistencias (personas, abono retenido, %) y descuentos por motivo.

## 7. Estructura del repositorio

```
mundoazul/
  GLOSSARY.md
  docs/                 requerimientos, diseño, tareas, adr/
  src/                  frontend React
  src-tauri/
    src/
      main.rs, lib.rs, error.rs, state.rs
      db/        mod.rs, migrations/ (001_inicial.sql: tablas, vistas y categorías fijas), datos_iniciales.rs
      domain/    fecha (no futura, rango de filtro), monto (mayor que cero), venta (cálculo y reparto de descuento), vigencia, periodo
      services/  ventas.rs, dia.rs, personal.rs, servicios.rs, costos.rs, otros_ingresos.rs (cada uno con su SQL), vigencias.rs (SQL común de precio, comisión y sueldo), categorias.rs (reglas y SQL comunes de categorías de costo, de otro ingreso y motivos de descuento)
      reports/   ingresos.rs, remuneraciones.rs, dashboard.rs
      backup/    mod.rs
      commands/  un módulo por área
    tests/       pruebas de la costura de servicio, un archivo por área; comun/ es el arnés
    tauri.conf.json, Cargo.toml
  package.json, vite.config.ts, tailwind config
```

## 8. Estrategia de pruebas

| Nivel | Herramienta | Qué cubre |
|---|---|---|
| Costura de servicio | `cargo test` con SQLite en memoria + migraciones | La única costura automática: se llama a las funciones de servicio y se verifican resultados de negocio. Cálculo de venta con inasistencias, abono propuesto, reparto de descuento por mayor resto (a través de los reportes por servicio), vigencias, cuadre del día, duplicados de día trabajado, dueño sin comisión ni bonos, carga de datos iniciales, y reportes contra un **dataset de referencia** con totales calculados a mano. |
| Respaldo | `cargo test` con directorio temporal | `integrity_check`, nombre con fecha, rotación, fallo controlado si la carpeta no existe. |
| Manual | Lista de verificación | Pantallas y flujo de registro (venta en < 30 s), instalador en Windows, cierre con respaldo, funcionamiento sin red. El frontend no tiene pruebas automáticas. |

## 9. Empaquetado

- `tauri build` genera instalador **NSIS** para Windows x64; WebView2 con instalador offline si el equipo no lo tiene.
- Identificador: `cl.mundoazul.app`. Versión semántica en `tauri.conf.json`.
- Desarrollo desde WSL: frontend y pruebas de Rust en Linux; el build final de Windows en Windows (o con `cargo-xwin`).

## 10. Riesgos

| Riesgo | Mitigación |
|---|---|
| El sincronizador de la nube toma el archivo mientras se escribe. | Escribir a `.tmp` y renombrar; la base principal nunca está en la carpeta sincronizada. |
| Errores de ingreso sin vigencia definida. | Validación RN-25 con mensaje que enlaza a Servicios o Personal. |
| Días descuadrados que pasan inadvertidos y distorsionan comisiones. | Aviso en la vista Día, listado de días descuadrados e indicador en el dashboard. |
| Redondeos del reparto de descuento que no cuadran con el total. | Mayor resto + criterio de aceptación 5 en el dataset de referencia. |
