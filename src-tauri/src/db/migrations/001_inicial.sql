-- 001_inicial: esquema completo del diseño (docs/02-diseno.md §3.2 y §3.4).
-- Montos en pesos enteros; fechas TEXT ISO YYYY-MM-DD.
-- PRAGMA foreign_keys se activa en cada conexión (db::abrir), no aquí.

CREATE TABLE servicio (
  id        INTEGER PRIMARY KEY,
  nombre    TEXT NOT NULL UNIQUE,
  activo    INTEGER NOT NULL DEFAULT 1 CHECK (activo IN (0,1))
);

CREATE TABLE precio_servicio (
  id             INTEGER PRIMARY KEY,
  servicio_id    INTEGER NOT NULL REFERENCES servicio(id) ON DELETE RESTRICT,
  vigente_desde  TEXT NOT NULL,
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
-- RN-27: como máximo un dueño.
CREATE UNIQUE INDEX ux_personal_dueno ON personal(es_dueno) WHERE es_dueno = 1;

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
  UNIQUE (personal_id, fecha)                                      -- RN-29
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
  fecha                TEXT NOT NULL,                              -- fecha de la actividad (RN-01)
  descuento            INTEGER NOT NULL DEFAULT 0 CHECK (descuento >= 0),
  motivo_descuento_id  INTEGER REFERENCES motivo_descuento(id) ON DELETE RESTRICT,
  nota                 TEXT,
  creada_en            TEXT NOT NULL DEFAULT (datetime('now')),
  actualizada_en       TEXT NOT NULL DEFAULT (datetime('now')),
  CHECK ((descuento = 0) = (motivo_descuento_id IS NULL))         -- RN-14
);
CREATE INDEX idx_venta_fecha ON venta(fecha);

CREATE TABLE venta_item (
  id               INTEGER PRIMARY KEY,
  venta_id         INTEGER NOT NULL REFERENCES venta(id) ON DELETE CASCADE,
  servicio_id      INTEGER NOT NULL REFERENCES servicio(id) ON DELETE RESTRICT,
  cantidad         INTEGER NOT NULL CHECK (cantidad >= 1),
  precio_unitario  INTEGER NOT NULL CHECK (precio_unitario >= 0),  -- copia del vigente (RN-03)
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
  comision     INTEGER NOT NULL CHECK (comision >= 0),             -- copia, 0 para el dueño (ADR-0003)
  UNIQUE (fecha, guia_id, servicio_id)                             -- RN-17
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
  fecha         TEXT NOT NULL,                                     -- fecha de pago (RN-35)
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

-- Claves: backup.carpeta, backup.max_versiones, backup.ultimo_ok, backup.ultimo_error.
CREATE TABLE configuracion (
  clave  TEXT PRIMARY KEY,
  valor  TEXT NOT NULL
);

-- Ventas por ítem con sus montos derivados: base de los reportes de ventas.
CREATE VIEW v_venta_item AS
SELECT v.id AS venta_id, v.fecha, v.descuento, v.motivo_descuento_id,
       vi.id AS item_id, vi.servicio_id, vi.cantidad, vi.inasistencias,
       vi.cantidad - vi.inasistencias AS bucearon,
       (vi.cantidad - vi.inasistencias) * vi.precio_unitario AS bruto,
       vi.abono_retenido
FROM venta v JOIN venta_item vi ON vi.venta_id = v.id;

-- Comisiones por día sobre la comisión guardada en cada asignación (ADR-0003).
CREATE VIEW v_comision_detalle AS
SELECT a.fecha, a.guia_id, a.servicio_id, a.cantidad AS personas, a.comision,
       a.cantidad * a.comision AS total
FROM asignacion a;

-- RN-34: categorías de costo fijas.
INSERT INTO categoria_costo (nombre, fija) VALUES ('Luz', 1), ('Agua', 1), ('Bencina', 1);
