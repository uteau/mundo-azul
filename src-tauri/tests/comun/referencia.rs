//! Dataset de referencia (ticket 12): dos semanas de un centro de buceo,
//! registradas con las funciones de servicio, y sus totales calculados a mano.
//! Es la verdad de referencia de las remuneraciones y de todos los reportes
//! del dashboard (tickets 13 y siguientes).
//!
//! Uso desde una prueba:
//!
//! ```ignore
//! mod comun;
//! use comun::referencia::{self, esperado};
//! let mut conn = comun::base();
//! let ids = referencia::cargar(&mut conn);
//! let (desde, hasta) = referencia::rango(); // 01-03-2026 a 14-03-2026
//! ```
//!
//! Los totales esperados están en el módulo [`esperado`] como literales
//! escritos a mano; ninguno se calcula con el código de la aplicación. Si
//! cambias el escenario, rehaz el cálculo de abajo y los literales.
//!
//! # Escenario
//!
//! Período: domingo 01-03-2026 a sábado 14-03-2026. El 01-03 y el 08-03
//! (domingos) no tienen ningún registro. "Hoy" de las pruebas es 15-03-2026.
//!
//! ## Catálogo y vigencias
//!
//! | Servicio         | Precio                                  | Comisión                              |
//! |------------------|-----------------------------------------|---------------------------------------|
//! | Bautizo          | 40.000 desde 01-01; **45.000 desde 09-03** | 8.000 desde 01-01                  |
//! | Curso Open Water | 250.000 desde 01-01                     | 40.000 desde 01-01                    |
//! | Inmersión guiada | 30.000 desde 01-01                      | 5.000 desde 01-01; **6.000 desde 09-03** |
//!
//! Personal: guías Ana, Beto y Carla; Diego, guía y dueño; trabajadores Luis
//! (sueldo 30.000 desde 01-01, **35.000 desde 09-03**) y Rosa (25.000).
//!
//! Categorías de costo: las fijas Luz, Agua y Bencina, y Mantención (nueva).
//! Categorías de otro ingreso: Arriendo de equipos y Carga de botellas.
//! Motivos de descuento: Promoción y Fecha especial.
//!
//! ## Ventas
//!
//! B = Bautizo, I = Inmersión guiada, C = Curso Open Water. "bucearon" =
//! cantidad − inasistencias; bruto = bucearon × precio unitario.
//!
//! | Venta | Fecha | Ítems (cantidad / inasistencias × precio)        | Bruto   | Descuento            | Neto    | Abono retenido |
//! |-------|-------|--------------------------------------------------|---------|----------------------|---------|----------------|
//! | V1    | 02-03 | B 4 × 40.000                                      | 160.000 | —                    | 160.000 | —              |
//! | V2    | 02-03 | I 3 × 30.000                                      |  90.000 | —                    |  90.000 | —              |
//! | V3    | 03-03 | B 3 × 40.000; I 2 × 30.000                        | 180.000 | 10.000 Promoción     | 170.000 | —              |
//! | V4    | 03-03 | C 1 × 250.000                                     | 250.000 | —                    | 250.000 | —              |
//! | V5    | 04-03 | I 4, 1 inasistencia → 3 × 30.000                  |  90.000 | —                    |  90.000 | 15.000 (propuesto: 50 % de 30.000) |
//! | V6    | 04-03 | B 2, 2 inasistencias (nadie se presentó)          |       0 | —                    |       0 | 20.000 (fijado por el administrador; el propuesto era 40.000) |
//! | V7    | 05-03 | B 5 × 40.000                                      | 200.000 | —                    | 200.000 | —              |
//! | V8    | 07-03 | I 5 × 30.000; B 2 × 40.000                        | 230.000 | 7.000 Fecha especial | 223.000 | —              |
//! | V9    | 09-03 | B 2 × 45.000 (precio nuevo)                       |  90.000 | —                    |  90.000 | —              |
//! | V10   | 09-03 | I 2 × 30.000                                      |  60.000 | —                    |  60.000 | —              |
//! | V11   | 10-03 | B 3, 1 inasistencia → 2 × 45.000; I 3 × 30.000; C 1 × 250.000 | 430.000 | 20.000 Promoción | 410.000 | 22.500 (propuesto: 50 % de 45.000) |
//! | V12   | 11-03 | I 4 × 30.000                                      | 120.000 | —                    | 120.000 | —              |
//! | V13   | 12-03 | B 2 × 45.000                                      |  90.000 | —                    |  90.000 | —              |
//! | V14   | 14-03 | I 6 × 30.000                                      | 180.000 | 5.000 Fecha especial | 175.000 | —              |
//!
//! Totales: bruto 2.170.000; descuentos 42.000; **ventas netas 2.128.000**;
//! **abonos retenidos 57.500** (15.000 + 20.000 + 22.500).
//!
//! ## Reparto del descuento por servicio (RN-16, mayor resto)
//!
//! Parte de cada ítem = descuento × bruto del ítem / bruto de la venta. Se
//! toma la parte entera y el peso que falta va al ítem de mayor resto.
//!
//! - V3: 10.000 × 120.000/180.000 = 6.666,67 (B); 10.000 × 60.000/180.000 =
//!   3.333,33 (I). Enteros 6.666 + 3.333 = 9.999; el peso que falta va a B
//!   (resto 0,67). **B 6.667, I 3.333.**
//! - V8: 7.000 × 150.000/230.000 = 4.565,22 (I); 7.000 × 80.000/230.000 =
//!   2.434,78 (B). Enteros 4.565 + 2.434 = 6.999; el peso va a B (resto
//!   0,78). **I 4.565, B 2.435.**
//! - V11: 20.000 × 90.000/430.000 = 4.186,05 (B); 4.186,05 (I); 20.000 ×
//!   250.000/430.000 = 11.627,91 (C). Enteros 4.186 + 4.186 + 11.627 =
//!   19.999; el peso va a C (resto 0,91). **B 4.186, I 4.186, C 11.628.**
//! - V14: un solo ítem, **I 5.000.**
//!
//! ## Ventas por servicio
//!
//! | Servicio | Personas que bucearon | Inasistencias | Bruto | Descuento repartido | Neto | Abonos |
//! |---|---|---|---|---|---|---|
//! | Bautizo | 4+3+0+5+2+2+2+2 = 20 | 2 (V6) + 1 (V11) = 3 | 160+120+200+80+90+90+90 = 830.000 | 6.667+2.435+4.186 = 13.288 | 816.712 | 20.000+22.500 = 42.500 |
//! | Curso Open Water | 1+1 = 2 | 0 | 500.000 | 11.628 | 488.372 | 0 |
//! | Inmersión guiada | 3+2+3+5+2+3+4+6 = 28 | 1 (V5) | 90+60+90+150+60+90+120+180 = 840.000 | 3.333+4.565+4.186+5.000 = 17.084 | 822.916 | 15.000 |
//! | **Total** | **50** | **4** | **2.170.000** | **42.000** | **2.128.000** | **57.500** |
//!
//! ## Asignaciones (comisión guardada en cada una)
//!
//! | Fecha | Asignaciones | Comisiones |
//! |---|---|---|
//! | 02-03 | Ana B 4 × 8.000; Beto I 3 × 5.000 | 32.000 + 15.000 |
//! | 03-03 | Diego B 3 × 0 (dueño); Ana I 2 × 5.000; Ana C 1 × 40.000 | 0 + 10.000 + 40.000 |
//! | 04-03 | Beto I 3 × 5.000 (Ana no tiene asignaciones, pero sí un bono) | 15.000 |
//! | 05-03 | Ana B 2 × 8.000; Beto B 2 × 8.000 → **descuadrado**: bucearon 5 de Bautizo, asignadas 4 | 16.000 + 16.000 |
//! | 07-03 | Ana I 3 × 5.000; Diego I 2 × 0; Beto B 2 × 8.000 | 15.000 + 0 + 16.000 |
//! | 09-03 | Ana B 2 × 8.000; Beto I 2 × 6.000 (comisión nueva) | 16.000 + 12.000 |
//! | 10-03 | Ana C 1 × 40.000; Beto B 2 × 8.000; Diego I 3 × 0 | 40.000 + 16.000 + 0 |
//! | 11-03 | Ana I 2 × 6.000; Beto I 2 × 6.000 | 12.000 + 12.000 |
//! | 12-03 | Diego B 2 × 0 | 0 |
//! | 14-03 | Ana I 3 × 6.000; Beto I 3 × 6.000 | 18.000 + 18.000 |
//!
//! Todos los demás días y servicios cuadran (el 04-03, Bautizo tiene 0
//! personas que bucearon y 0 asignadas).
//!
//! Comisiones por servicio (el dueño aporta 0):
//! - Bautizo: 32.000 + 16.000 + 16.000 + 16.000 + 16.000 + 16.000 = 112.000.
//! - Curso Open Water: 40.000 + 40.000 = 80.000.
//! - Inmersión guiada: 15.000 + 10.000 + 15.000 + 15.000 + 12.000 + 12.000 +
//!   12.000 + 18.000 + 18.000 = 127.000.
//! - Total: 319.000.
//!
//! ## Margen por servicio (RN-40) = neto − comisiones
//!
//! - Bautizo: 816.712 − 112.000 = 704.712.
//! - Curso Open Water: 488.372 − 80.000 = 408.372.
//! - Inmersión guiada: 822.916 − 127.000 = 695.916.
//! - Total: 1.809.000 (= 2.128.000 − 319.000).
//!
//! ## Remuneraciones por persona
//!
//! Bonos: Ana 5.000 el 04-03 (día sin asignaciones); Beto 10.000 el 11-03;
//! Carla 8.000 el 13-03 (guía sin ninguna asignación en el período); Luis
//! 5.000 el 07-03; Rosa 3.000 el 14-03 (día que no trabajó).
//!
//! | Persona | Comisiones o sueldos | Bonos | Total |
//! |---|---|---|---|
//! | Ana | 32.000+50.000+16.000+15.000+16.000+40.000+12.000+18.000 = 199.000 | 5.000 | 204.000 |
//! | Beto | 15.000+15.000+16.000+16.000+12.000+16.000+12.000+18.000 = 120.000 | 10.000 | 130.000 |
//! | Carla | 0 | 8.000 | 8.000 |
//! | Diego (dueño) | 0 | 0 | 0 |
//! | **Guías** | **319.000** | **23.000** | **342.000** |
//! | Luis | días 02, 03, 05, 07 a 30.000 + días 09, 10, 12, 14 a 35.000 = 260.000 | 5.000 | 265.000 |
//! | Rosa | días 02, 04, 05, 10, 13 a 25.000 = 125.000 | 3.000 | 128.000 |
//! | **Trabajadores** | **385.000** | **8.000** | **393.000** |
//!
//! **Remuneraciones: 735.000** (comisiones 319.000 + sueldos 385.000 + bonos 31.000).
//!
//! ## Costos y otros ingresos
//!
//! Costos: Bencina 20.000 (02-03), Luz 45.000 (04-03), Agua 12.000 (06-03),
//! Mantención 60.000 (10-03), Bencina 25.000 (12-03). Por categoría: Agua
//! 12.000, Bencina 45.000, Luz 45.000, Mantención 60.000. **Total 162.000.**
//!
//! Otros ingresos: Arriendo de equipos 15.000 (03-03) y 20.000 (11-03); Carga
//! de botellas 8.000 (05-03) y 6.000 (13-03). Por categoría: Arriendo de
//! equipos 35.000, Carga de botellas 14.000. **Total 49.000.**
//!
//! Descuentos por motivo: Promoción 2 ventas, 30.000 (V3, V11); Fecha
//! especial 2 ventas, 12.000 (V8, V14).
//!
//! ## Utilidad por día
//!
//! Ingresos = ventas netas + abonos retenidos + otros ingresos (RN-38).
//! Utilidad = ingresos − remuneraciones − costos (RN-39).
//!
//! | Día | Ventas netas | Abonos | Otros ingresos | Ingresos | Remuneraciones | Costos | Utilidad |
//! |---|---|---|---|---|---|---|---|
//! | 01-03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
//! | 02-03 | 250.000 | 0 | 0 | 250.000 | 47.000 + 30.000 + 25.000 = 102.000 | 20.000 | 128.000 |
//! | 03-03 | 420.000 | 0 | 15.000 | 435.000 | 50.000 + 30.000 = 80.000 | 0 | 355.000 |
//! | 04-03 | 90.000 | 35.000 | 0 | 125.000 | 15.000 + 5.000 + 25.000 = 45.000 | 45.000 | 35.000 |
//! | 05-03 | 200.000 | 0 | 8.000 | 208.000 | 32.000 + 30.000 + 25.000 = 87.000 | 0 | 121.000 |
//! | 06-03 | 0 | 0 | 0 | 0 | 0 | 12.000 | −12.000 |
//! | 07-03 | 223.000 | 0 | 0 | 223.000 | 31.000 + 30.000 + 5.000 = 66.000 | 0 | 157.000 |
//! | 08-03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
//! | 09-03 | 150.000 | 0 | 0 | 150.000 | 28.000 + 35.000 = 63.000 | 0 | 87.000 |
//! | 10-03 | 410.000 | 22.500 | 0 | 432.500 | 56.000 + 35.000 + 25.000 = 116.000 | 60.000 | 256.500 |
//! | 11-03 | 120.000 | 0 | 20.000 | 140.000 | 24.000 + 10.000 = 34.000 | 0 | 106.000 |
//! | 12-03 | 90.000 | 0 | 0 | 90.000 | 35.000 | 25.000 | 30.000 |
//! | 13-03 | 0 | 0 | 6.000 | 6.000 | 8.000 + 25.000 = 33.000 | 0 | −27.000 |
//! | 14-03 | 175.000 | 0 | 0 | 175.000 | 36.000 + 35.000 + 3.000 = 74.000 | 0 | 101.000 |
//! | **Total** | **2.128.000** | **57.500** | **49.000** | **2.234.500** | **735.000** | **162.000** | **1.337.500** |
//!
//! Agrupado por mes, todo cae en 2026-03.
#![allow(dead_code)]

use chrono::NaiveDate;
use mundoazul_lib::domain::vigencia::VigenciaInput;
use mundoazul_lib::services::costos::{self, CostoInput};
use mundoazul_lib::services::dia::{self, AsignacionInput};
use mundoazul_lib::services::otros_ingresos::{self, OtroIngresoInput};
use mundoazul_lib::services::personal::{self, BonoInput, DiaTrabajadoInput, PersonaInput, Rol};
use mundoazul_lib::services::servicios::{self, ServicioInput};
use mundoazul_lib::services::ventas::{self, ItemInput, VentaInput};
use rusqlite::Connection;

use super::{f, hoy};

/// Período del escenario: 01-03-2026 a 14-03-2026, inclusive.
pub fn rango() -> (Option<NaiveDate>, Option<NaiveDate>) {
    (Some(f(esperado::DESDE)), Some(f(esperado::HASTA)))
}

/// Ids de lo que crea el escenario, para filtrar en las pruebas.
#[derive(Debug, Clone, Copy)]
pub struct Ids {
    pub bautizo: i64,
    pub curso: i64,
    pub inmersion: i64,
    pub ana: i64,
    pub beto: i64,
    pub carla: i64,
    pub diego: i64,
    pub luis: i64,
    pub rosa: i64,
    pub luz: i64,
    pub agua: i64,
    pub bencina: i64,
    pub mantencion: i64,
    pub arriendo: i64,
    pub carga: i64,
    pub promocion: i64,
    pub fecha_especial: i64,
}

/// Registra el escenario completo en `conn` (una base recién creada).
pub fn cargar(conn: &mut Connection) -> Ids {
    // Catálogo y vigencias, cambios del 09-03 incluidos.
    let bautizo = servicio(conn, "Bautizo", 40000, 8000);
    vigencia(
        servicios::precio_guardar,
        conn,
        bautizo,
        "2026-03-09",
        45000,
    );
    let curso = servicio(conn, "Curso Open Water", 250000, 40000);
    let inmersion = servicio(conn, "Inmersión guiada", 30000, 5000);
    vigencia(
        servicios::comision_guardar,
        conn,
        inmersion,
        "2026-03-09",
        6000,
    );

    let ana = persona(conn, "Ana", Rol::Guia, false);
    let beto = persona(conn, "Beto", Rol::Guia, false);
    let carla = persona(conn, "Carla", Rol::Guia, false);
    let diego = persona(conn, "Diego", Rol::Guia, true);
    let luis = persona(conn, "Luis", Rol::Trabajador, false);
    vigencia(personal::sueldo_guardar, conn, luis, "2026-01-01", 30000);
    vigencia(personal::sueldo_guardar, conn, luis, "2026-03-09", 35000);
    let rosa = persona(conn, "Rosa", Rol::Trabajador, false);
    vigencia(personal::sueldo_guardar, conn, rosa, "2026-01-01", 25000);

    let categoria_costo = |conn: &Connection, nombre: &str| {
        costos::categorias_listar(conn)
            .unwrap()
            .into_iter()
            .find(|c| c.nombre == nombre)
            .expect("categoría fija")
            .id
    };
    let luz = categoria_costo(conn, "Luz");
    let agua = categoria_costo(conn, "Agua");
    let bencina = categoria_costo(conn, "Bencina");
    let mantencion = costos::categoria_guardar(conn, None, "Mantención")
        .unwrap()
        .id;
    let arriendo = otros_ingresos::categoria_guardar(conn, None, "Arriendo de equipos")
        .unwrap()
        .id;
    let carga = otros_ingresos::categoria_guardar(conn, None, "Carga de botellas")
        .unwrap()
        .id;
    let promocion = ventas::motivo_guardar(conn, None, "Promoción").unwrap().id;
    let fecha_especial = ventas::motivo_guardar(conn, None, "Fecha especial")
        .unwrap()
        .id;

    let ids = Ids {
        bautizo,
        curso,
        inmersion,
        ana,
        beto,
        carla,
        diego,
        luis,
        rosa,
        luz,
        agua,
        bencina,
        mantencion,
        arriendo,
        carga,
        promocion,
        fecha_especial,
    };
    let (b, c, i) = (bautizo, curso, inmersion);

    // Lunes 02-03.
    venta(conn, "2026-03-02", vec![item(b, 4)], None);
    venta(conn, "2026-03-02", vec![item(i, 3)], None);
    asignaciones(conn, "2026-03-02", &[(ana, b, 4), (beto, i, 3)]);
    trabajaron(conn, "2026-03-02", &[luis, rosa]);
    costo(conn, "2026-03-02", bencina, 20000);

    // Martes 03-03.
    venta(
        conn,
        "2026-03-03",
        vec![item(b, 3), item(i, 2)],
        Some((10000, promocion)),
    );
    venta(conn, "2026-03-03", vec![item(c, 1)], None);
    asignaciones(
        conn,
        "2026-03-03",
        &[(diego, b, 3), (ana, i, 2), (ana, c, 1)],
    );
    trabajaron(conn, "2026-03-03", &[luis]);
    otro_ingreso(conn, "2026-03-03", arriendo, 15000);

    // Miércoles 04-03: una inasistencia parcial y una venta sin nadie.
    venta(conn, "2026-03-04", vec![inasistentes(i, 4, 1, None)], None);
    venta(
        conn,
        "2026-03-04",
        vec![inasistentes(b, 2, 2, Some(20000))],
        None,
    );
    asignaciones(conn, "2026-03-04", &[(beto, i, 3)]);
    trabajaron(conn, "2026-03-04", &[rosa]);
    bono(conn, "2026-03-04", ana, 5000);
    costo(conn, "2026-03-04", luz, 45000);

    // Jueves 05-03: descuadrado (Bautizo: bucearon 5, asignadas 4).
    venta(conn, "2026-03-05", vec![item(b, 5)], None);
    asignaciones(conn, "2026-03-05", &[(ana, b, 2), (beto, b, 2)]);
    trabajaron(conn, "2026-03-05", &[luis, rosa]);
    otro_ingreso(conn, "2026-03-05", carga, 8000);

    // Viernes 06-03: solo un costo.
    costo(conn, "2026-03-06", agua, 12000);

    // Sábado 07-03.
    venta(
        conn,
        "2026-03-07",
        vec![item(i, 5), item(b, 2)],
        Some((7000, fecha_especial)),
    );
    asignaciones(
        conn,
        "2026-03-07",
        &[(ana, i, 3), (diego, i, 2), (beto, b, 2)],
    );
    trabajaron(conn, "2026-03-07", &[luis]);
    bono(conn, "2026-03-07", luis, 5000);

    // Lunes 09-03: rigen el precio del Bautizo, la comisión de la Inmersión
    // guiada y el sueldo de Luis nuevos.
    venta(conn, "2026-03-09", vec![item(b, 2)], None);
    venta(conn, "2026-03-09", vec![item(i, 2)], None);
    asignaciones(conn, "2026-03-09", &[(ana, b, 2), (beto, i, 2)]);
    trabajaron(conn, "2026-03-09", &[luis]);

    // Martes 10-03: descuento sobre tres servicios, uno con inasistencia.
    venta(
        conn,
        "2026-03-10",
        vec![inasistentes(b, 3, 1, None), item(i, 3), item(c, 1)],
        Some((20000, promocion)),
    );
    asignaciones(
        conn,
        "2026-03-10",
        &[(ana, c, 1), (beto, b, 2), (diego, i, 3)],
    );
    trabajaron(conn, "2026-03-10", &[luis, rosa]);
    costo(conn, "2026-03-10", mantencion, 60000);

    // Miércoles 11-03.
    venta(conn, "2026-03-11", vec![item(i, 4)], None);
    asignaciones(conn, "2026-03-11", &[(ana, i, 2), (beto, i, 2)]);
    bono(conn, "2026-03-11", beto, 10000);
    otro_ingreso(conn, "2026-03-11", arriendo, 20000);

    // Jueves 12-03.
    venta(conn, "2026-03-12", vec![item(b, 2)], None);
    asignaciones(conn, "2026-03-12", &[(diego, b, 2)]);
    trabajaron(conn, "2026-03-12", &[luis]);
    costo(conn, "2026-03-12", bencina, 25000);

    // Viernes 13-03: sin ventas; Carla recibe un bono sin asignaciones.
    trabajaron(conn, "2026-03-13", &[rosa]);
    bono(conn, "2026-03-13", carla, 8000);
    otro_ingreso(conn, "2026-03-13", carga, 6000);

    // Sábado 14-03.
    venta(
        conn,
        "2026-03-14",
        vec![item(i, 6)],
        Some((5000, fecha_especial)),
    );
    asignaciones(conn, "2026-03-14", &[(ana, i, 3), (beto, i, 3)]);
    trabajaron(conn, "2026-03-14", &[luis]);
    bono(conn, "2026-03-14", rosa, 3000);

    ids
}

/// Totales del escenario calculados a mano (ver el cálculo arriba).
pub mod esperado {
    pub const DESDE: &str = "2026-03-01";
    pub const HASTA: &str = "2026-03-14";

    pub const VENTAS_BRUTAS: i64 = 2_170_000;
    pub const DESCUENTOS: i64 = 42_000;
    pub const VENTAS_NETAS: i64 = 2_128_000;
    pub const ABONOS_RETENIDOS: i64 = 57_500;
    pub const OTROS_INGRESOS: i64 = 49_000;
    pub const INGRESOS: i64 = 2_234_500;
    pub const COMISIONES: i64 = 319_000;
    pub const SUELDOS: i64 = 385_000;
    pub const BONOS: i64 = 31_000;
    pub const TOTAL_GUIAS: i64 = 342_000;
    pub const TOTAL_TRABAJADORES: i64 = 393_000;
    pub const REMUNERACIONES: i64 = 735_000;
    pub const COSTOS: i64 = 162_000;
    pub const UTILIDAD: i64 = 1_337_500;
    pub const PERSONAS_QUE_BUCEARON: i64 = 50;
    pub const INASISTENCIAS: i64 = 4;
    pub const VENTAS: i64 = 14;

    /// Por servicio, en orden de nombre.
    pub struct Servicio {
        pub nombre: &'static str,
        /// Personas que bucearon.
        pub personas: i64,
        pub inasistencias: i64,
        pub bruto: i64,
        /// Descuento repartido por mayor resto (RN-16).
        pub descuento: i64,
        pub neto: i64,
        pub abonos: i64,
        pub comisiones: i64,
        /// Neto − comisiones (RN-40).
        pub margen: i64,
    }

    pub const SERVICIOS: [Servicio; 3] = [
        Servicio {
            nombre: "Bautizo",
            personas: 20,
            inasistencias: 3,
            bruto: 830_000,
            descuento: 13_288,
            neto: 816_712,
            abonos: 42_500,
            comisiones: 112_000,
            margen: 704_712,
        },
        Servicio {
            nombre: "Curso Open Water",
            personas: 2,
            inasistencias: 0,
            bruto: 500_000,
            descuento: 11_628,
            neto: 488_372,
            abonos: 0,
            comisiones: 80_000,
            margen: 408_372,
        },
        Servicio {
            nombre: "Inmersión guiada",
            personas: 28,
            inasistencias: 1,
            bruto: 840_000,
            descuento: 17_084,
            neto: 822_916,
            abonos: 15_000,
            comisiones: 127_000,
            margen: 695_916,
        },
    ];

    /// Lo ganado por una persona: comisiones (guías) o sueldos (trabajadores).
    pub struct Persona {
        pub nombre: &'static str,
        pub base: i64,
        pub bonos: i64,
        pub total: i64,
    }

    /// Guías en orden de nombre; Diego es el dueño.
    pub const GUIAS: [Persona; 4] = [
        Persona {
            nombre: "Ana",
            base: 199_000,
            bonos: 5_000,
            total: 204_000,
        },
        Persona {
            nombre: "Beto",
            base: 120_000,
            bonos: 10_000,
            total: 130_000,
        },
        Persona {
            nombre: "Carla",
            base: 0,
            bonos: 8_000,
            total: 8_000,
        },
        Persona {
            nombre: "Diego",
            base: 0,
            bonos: 0,
            total: 0,
        },
    ];

    pub const TRABAJADORES: [Persona; 2] = [
        Persona {
            nombre: "Luis",
            base: 260_000,
            bonos: 5_000,
            total: 265_000,
        },
        Persona {
            nombre: "Rosa",
            base: 125_000,
            bonos: 3_000,
            total: 128_000,
        },
    ];

    /// (categoría, total), en orden de nombre.
    pub const COSTOS_POR_CATEGORIA: [(&str, i64); 4] = [
        ("Agua", 12_000),
        ("Bencina", 45_000),
        ("Luz", 45_000),
        ("Mantención", 60_000),
    ];

    /// (categoría, total), en orden de nombre.
    pub const OTROS_INGRESOS_POR_CATEGORIA: [(&str, i64); 2] = [
        ("Arriendo de equipos", 35_000),
        ("Carga de botellas", 14_000),
    ];

    /// (motivo, ventas, monto), en orden de nombre.
    pub const DESCUENTOS_POR_MOTIVO: [(&str, i64, i64); 2] =
        [("Fecha especial", 2, 12_000), ("Promoción", 2, 30_000)];

    /// (fecha, servicio, bucearon, asignadas) de cada servicio descuadrado.
    pub const DESCUADRES: [(&str, &str, i64, i64); 1] = [("2026-03-05", "Bautizo", 5, 4)];

    /// Un día del período; los días sin registros van en 0.
    pub struct Dia {
        pub fecha: &'static str,
        pub ventas_netas: i64,
        pub abonos: i64,
        pub otros_ingresos: i64,
        pub ingresos: i64,
        pub remuneraciones: i64,
        pub costos: i64,
        pub utilidad: i64,
    }

    #[allow(clippy::too_many_arguments)]
    const fn dia(
        fecha: &'static str,
        ventas_netas: i64,
        abonos: i64,
        otros_ingresos: i64,
        ingresos: i64,
        remuneraciones: i64,
        costos: i64,
        utilidad: i64,
    ) -> Dia {
        Dia {
            fecha,
            ventas_netas,
            abonos,
            otros_ingresos,
            ingresos,
            remuneraciones,
            costos,
            utilidad,
        }
    }

    pub const DIAS: [Dia; 14] = [
        dia("2026-03-01", 0, 0, 0, 0, 0, 0, 0),
        dia(
            "2026-03-02",
            250_000,
            0,
            0,
            250_000,
            102_000,
            20_000,
            128_000,
        ),
        dia(
            "2026-03-03",
            420_000,
            0,
            15_000,
            435_000,
            80_000,
            0,
            355_000,
        ),
        dia(
            "2026-03-04",
            90_000,
            35_000,
            0,
            125_000,
            45_000,
            45_000,
            35_000,
        ),
        dia("2026-03-05", 200_000, 0, 8_000, 208_000, 87_000, 0, 121_000),
        dia("2026-03-06", 0, 0, 0, 0, 0, 12_000, -12_000),
        dia("2026-03-07", 223_000, 0, 0, 223_000, 66_000, 0, 157_000),
        dia("2026-03-08", 0, 0, 0, 0, 0, 0, 0),
        dia("2026-03-09", 150_000, 0, 0, 150_000, 63_000, 0, 87_000),
        dia(
            "2026-03-10",
            410_000,
            22_500,
            0,
            432_500,
            116_000,
            60_000,
            256_500,
        ),
        dia(
            "2026-03-11",
            120_000,
            0,
            20_000,
            140_000,
            34_000,
            0,
            106_000,
        ),
        dia("2026-03-12", 90_000, 0, 0, 90_000, 35_000, 25_000, 30_000),
        dia("2026-03-13", 0, 0, 6_000, 6_000, 33_000, 0, -27_000),
        dia("2026-03-14", 175_000, 0, 0, 175_000, 74_000, 0, 101_000),
    ];
}

// Ayudantes del escenario: todo pasa por las funciones de servicio.

fn servicio(conn: &Connection, nombre: &str, precio: i64, comision: i64) -> i64 {
    let id = servicios::servicio_guardar(
        conn,
        ServicioInput {
            id: None,
            nombre: nombre.into(),
        },
    )
    .unwrap();
    vigencia(servicios::precio_guardar, conn, id, "2026-01-01", precio);
    vigencia(
        servicios::comision_guardar,
        conn,
        id,
        "2026-01-01",
        comision,
    );
    id
}

fn vigencia(
    guardar: fn(&Connection, i64, VigenciaInput) -> mundoazul_lib::AppResult<i64>,
    conn: &Connection,
    id: i64,
    desde: &str,
    valor: i64,
) {
    guardar(
        conn,
        id,
        VigenciaInput {
            id: None,
            vigente_desde: f(desde),
            valor,
        },
    )
    .unwrap();
}

fn persona(conn: &Connection, nombre: &str, rol: Rol, es_dueno: bool) -> i64 {
    personal::personal_guardar(
        conn,
        PersonaInput {
            id: None,
            nombre: nombre.into(),
            rol,
            es_dueno,
        },
    )
    .unwrap()
}

fn item(servicio_id: i64, cantidad: i64) -> ItemInput {
    ItemInput {
        servicio_id,
        cantidad,
        ..Default::default()
    }
}

/// Ítem con inasistencias; `abono = None` toma el abono propuesto.
fn inasistentes(
    servicio_id: i64,
    cantidad: i64,
    inasistencias: i64,
    abono: Option<i64>,
) -> ItemInput {
    ItemInput {
        servicio_id,
        cantidad,
        inasistencias,
        abono_retenido: abono,
    }
}

/// `descuento`: (monto, motivo).
fn venta(conn: &mut Connection, fecha: &str, items: Vec<ItemInput>, descuento: Option<(i64, i64)>) {
    ventas::venta_guardar(
        conn,
        VentaInput {
            id: None,
            fecha: f(fecha),
            nota: None,
            items,
            descuento: descuento.map_or(0, |d| d.0),
            motivo_descuento_id: descuento.map(|d| d.1),
        },
        hoy(),
    )
    .unwrap();
}

/// Las asignaciones del día: (guía, servicio, personas).
fn asignaciones(conn: &mut Connection, fecha: &str, filas: &[(i64, i64, i64)]) {
    let entradas: Vec<AsignacionInput> = filas
        .iter()
        .map(|&(guia_id, servicio_id, cantidad)| AsignacionInput {
            guia_id,
            servicio_id,
            cantidad,
        })
        .collect();
    dia::asignaciones_guardar(conn, f(fecha), &entradas, hoy()).unwrap();
}

/// Días trabajados por el sueldo vigente a la fecha.
fn trabajaron(conn: &mut Connection, fecha: &str, trabajadores: &[i64]) {
    let entradas: Vec<DiaTrabajadoInput> = trabajadores
        .iter()
        .map(|&personal_id| DiaTrabajadoInput {
            personal_id,
            monto: personal::sueldo_vigente(conn, personal_id, f(fecha)).unwrap(),
        })
        .collect();
    personal::dias_trabajados_registrar(conn, f(fecha), &entradas, hoy()).unwrap();
}

fn bono(conn: &Connection, fecha: &str, personal_id: i64, monto: i64) {
    personal::bono_guardar(
        conn,
        BonoInput {
            id: None,
            personal_id,
            fecha: f(fecha),
            monto,
            nota: None,
        },
        hoy(),
    )
    .unwrap();
}

fn costo(conn: &Connection, fecha: &str, categoria_id: i64, monto: i64) {
    costos::costo_guardar(
        conn,
        &CostoInput {
            id: None,
            fecha: f(fecha),
            categoria_id: Some(categoria_id),
            monto,
            descripcion: None,
        },
        hoy(),
    )
    .unwrap();
}

fn otro_ingreso(conn: &Connection, fecha: &str, categoria_id: i64, monto: i64) {
    otros_ingresos::otro_ingreso_guardar(
        conn,
        &OtroIngresoInput {
            id: None,
            fecha: f(fecha),
            categoria_id: Some(categoria_id),
            monto,
        },
        hoy(),
    )
    .unwrap();
}
