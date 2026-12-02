# 12: Dataset de referencia

**What to build:** Un escenario de unas dos semanas, armado con las funciones de servicio, que sirve de verdad de referencia para las remuneraciones y para todos los reportes del dashboard. Sus totales esperados se calculan a mano y quedan documentados junto a la prueba.

**Blocked by:** 05, 06, 10, 11

**Status:** ready-for-human

- [x] Incluye cambios de vigencia de precio, comisión y sueldo dentro del período.
- [x] Incluye inasistencias parciales y una venta con todas sus personas inasistentes.
- [x] Incluye descuentos sobre ventas de varios servicios, con resto no divisible.
- [x] Incluye al dueño con asignaciones, un día descuadrado, bonos (uno a un guía sin asignaciones), costos y otros ingresos.
- [ ] Los totales esperados (por persona, por servicio, por categoría, utilidad) están calculados a mano y documentados, y el administrador los revisa antes de cerrar el ticket.
- [x] La prueba de remuneraciones contra este dataset pasa.
- [x] El dataset es reutilizable por las pruebas de los reportes del dashboard.

## Comments

- 2026-12-02 (agente): Solo falta que el administrador revise los totales esperados (último criterio sin marcar). El escenario, el cálculo a mano en tablas y los totales esperados están en `src-tauri/tests/comun/referencia.rs` (comentario del módulo y módulo `esperado`); las pruebas están en `src-tauri/tests/referencia.rs`. "Un guía sin asignaciones" se cubre de dos formas: Ana recibe un bono un día en que no tiene asignaciones y Carla, guía sin ninguna asignación en el período, recibe un bono.
