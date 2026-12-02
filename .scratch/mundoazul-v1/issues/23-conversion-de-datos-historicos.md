# 23: Conversión de datos históricos

**What to build:** Los datos históricos del administrador se cargan una sola vez con un conversor fuera de la aplicación. Si llegan antes del primer uso, el conversor escribe en una base nueva, que se instala con el procedimiento de restauración. Si llegan después, escribe en una copia respaldada de la base en uso, mientras no se registra nada en la aplicación. Se guardan los montos realmente cobrados y pagados, y no se inventa lo que falta. Lo que no calce con las reglas se lista para que el administrador decida. No hay pantalla de importación.

**Blocked by:** 22

**Status:** ready-for-agent

## Origen (P-07, cerrada por D-22)

`data/Ventas Mundo Azul.xlsm` (fuera del repositorio), hoja **Ventas**: una fila por día y concepto, con columnas `ID, Dia, Mes, Año, Clientes, Buzos, Ingresos, Costos, Utilidad, Descripcion`. Cubre enero a marzo de 2022 a 2025: 345 filas, de las cuales 224 son días con venta y 118 son costos. Las hojas Pagos y Participaciones están vacías; Personal, Servicio, Dashboard, Config y Menú no se convierten. El Excel nunca separó servicios ni buzos.

Totales de origen: ingresos $82.294.500; costos $39.656.470 ($34.787.334 en pagos a buzos y $4.869.136 en costos sueltos).

## Mapeo (D-22)

- **Fila con Clientes > 0** (venta del día):
  - **Venta**: servicio `Histórico (sin desglose)`, creado inactivo, con cantidad = Clientes y precio unitario = Ingresos ÷ Clientes. Si la división no es exacta, el día lleva dos ventas, una a precio `p = Ingresos div Clientes` y la otra a `p + 1`, con cantidades tales que la suma da Ingresos exacto. No hay descuentos, inasistencias ni asignaciones, así que el día queda descuadrado.
  - **Pago a buzos**: el Costo de la fila, si es > 0, es solo pago a buzos. Se guarda como `costo` en la categoría `Pagos a buzos (histórico)`, creada inactiva, con la misma fecha.
- **Fila con Clientes = 0 y Costos > 0** (costo suelto): pasa a `costo` en su fecha según la Descripción. Combustible va a Bencina; Luz y Agua van a sus categorías fijas. `Otro: arriendo …` va a la categoría `Arriendo`, porque son gastos según confirmó el administrador, con el texto tras "Otro: " como descripción.
- **Se descartan**: las filas sin montos (las del 30-07-2025) y las columnas Utilidad (la calcula la app; trae errores de fórmula en enero de 2025) y Buzos (sin lugar en el modelo).
- **Se listan para decidir**:
  - Filas que no calcen: el 20-01-2025, con 0 clientes, 1 buzo, costo $21.400 y sin descripción; descripciones desconocidas; fechas inválidas.
  - Días con clientes y costo 0: 11-01-2023 y 21-03-2023. Se importa la venta sin costo.

## Criterios

- [ ] El conversor produce una base con el esquema vigente que la aplicación abre sin errores.
- [ ] Ingresos y costos por año y categoría coinciden con los totales de origen, y el administrador los revisa en el dashboard.
- [ ] La cantidad de personas por año coincide con la suma de Clientes del origen.
- [ ] El servicio y la categoría históricos quedan inactivos: no se ofrecen en registros nuevos.
- [ ] El conversor informa lo que no calzó, fila por fila, sin importarlo.
- [ ] Los datos históricos no se versionan.
