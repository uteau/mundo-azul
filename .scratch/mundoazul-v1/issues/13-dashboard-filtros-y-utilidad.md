# 13: Dashboard: filtros y utilidad

**What to build:** En la pantalla Dashboard, el administrador usa una barra de filtros con atajos de rango (este mes, mes anterior, este año, año anterior, personalizado) y agrupación por día o mes. Ve tarjetas con ventas netas, abonos retenidos, otros ingresos, remuneraciones, costos y utilidad, más un gráfico de utilidad por período. Todo se imputa por la fecha del hecho.

**Blocked by:** 12

**Status:** ready-for-human

- [x] Ingresos = ventas netas + abonos retenidos + otros ingresos; utilidad = ingresos − remuneraciones − costos.
- [x] Los períodos sin datos aparecen como buckets vacíos en el gráfico.
- [x] El reporte de utilidad coincide con los totales del dataset de referencia.
- [x] La barra de filtros es reutilizable y admite filtros contextuales (servicio, persona, categoría).

## Comments

- Reporte: `reports::dashboard::dash_utilidad(conn, desde?, hasta?, Periodo)` y comando `dash_utilidad`; la agrupación vive en `domain::periodo::Periodo` (`dia` / `mes`, con `clave` y `claves` para los buckets vacíos). Pruebas en `src-tauri/tests/utilidad.rs` contra el dataset de referencia.
- Con el atajo "Todo" (sin extremos) los buckets van del primer al último hecho registrado.
- La barra (`features/dashboard/FiltrosBar.tsx`) recibe `contextuales: [{ dimension: "servicios" | "personas" | "categorias", titulo, opciones }]` y guarda la elección en `filtros.seleccion[dimension]` (vacío = todos). El widget de utilidad no usa filtros contextuales; los tickets 14 y siguientes los pasan.
- El rango personalizado es el que no coincide con ningún atajo: se edita en los campos Desde/Hasta y la barra lo indica.
- La pantalla no se ha verificado a mano en la app de escritorio: falta que el administrador la revise.
- 2026-12-02 (revisión): Pendiente antes de darlo por terminado: (1) verificar a mano en la app de escritorio la pantalla Dashboard (barra de filtros con sus atajos, tarjetas y gráfico o tabla de utilidad por día y por mes); (2) que el administrador revise los totales del dataset de referencia del ticket 12, contra los que se verifican estas pruebas.
