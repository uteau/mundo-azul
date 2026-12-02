# 14: Ventas y margen por servicio

**What to build:** En el Dashboard, el administrador ve ventas por servicio en personas que bucearon y en monto neto, por día o mes, y el margen por servicio (ventas netas del servicio menos comisiones de ese servicio). El descuento de cada venta se reparte entre sus ítems en proporción al bruto, por mayor resto, de modo que la suma por servicio es exactamente el neto. El abono retenido no entra en el margen.

**Blocked by:** 13

**Status:** ready-for-human

- [x] Las personas de las ventas por servicio son las que bucearon (sin inasistencias).
- [x] Pruebas del reparto: la suma siempre es el descuento; bruto 0; un solo ítem; empates de resto.
- [x] La suma de ventas netas por servicio es igual al total de ventas netas del período.
- [x] El margen por servicio coincide con el dataset de referencia; el dueño aporta comisión 0.

## Comments

- API: `dash_ventas_por_servicio(desde?, hasta?, periodo, servicio_ids?)` y `dash_margen_servicio(desde?, hasta?, periodo, servicio_ids?)` (docs/02-diseno.md §4). Ambos aceptan el filtro de servicio; `servicio_ids` ausente o vacío = todos.
- Las pruebas del reparto (`src-tauri/tests/reparto.rs`) guardan la venta y leen el reporte de ventas por servicio, como pide el spec.
- Empate de restos en el reparto: el peso va al ítem que viene primero en la venta (documentado en docs/02-diseno.md).
- Los servicios del reporte son los que tienen ventas o comisiones en el rango (un servicio con asignaciones y sin ventas aparece con margen negativo); cada bucket los repite en 0 si no tienen cifras.
- El frontend compila (`npm run typecheck`, `npm run build`); falta la verificación a mano en la app.
- 2026-12-02 (revisión): Pendiente antes de darlo por terminado: (1) verificar a mano en la app de escritorio la pantalla Dashboard (widgets de ventas y margen por servicio, con el filtro de servicio, por día y por mes); (2) que el administrador revise los totales del dataset de referencia del ticket 12, contra los que se verifican estas pruebas.
