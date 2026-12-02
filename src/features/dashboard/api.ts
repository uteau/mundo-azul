// Envoltorios tipados de los reportes del dashboard. Los tipos espejan las
// structs de `reports::dashboard` y `domain::periodo`.
import { useQuery } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import type { FechaISO } from "../../lib/types";

/** Agrupación de las cifras: un bucket por día o por mes calendario. */
export type Periodo = "dia" | "mes";

export interface Utilidad {
  ventas_netas: number;
  abonos_retenidos: number;
  otros_ingresos: number;
  ingresos: number;
  remuneraciones: number;
  costos: number;
  utilidad: number;
}

/** Un bucket: `periodo` es `aaaa-mm-dd` (diario) o `aaaa-mm` (mensual). */
export interface UtilidadPeriodo extends Utilidad {
  periodo: string;
}

export interface DashUtilidad {
  /** Todos los buckets del rango, también los vacíos (en 0). */
  periodos: UtilidadPeriodo[];
  total: Utilidad;
}

export const dashUtilidad = (desde: FechaISO | null, hasta: FechaISO | null, periodo: Periodo) =>
  llamar<DashUtilidad>("dash_utilidad", { desde, hasta, periodo });

// Cualquier registro cambia las cifras: se vuelve a pedir al volver a la
// pantalla (staleTime 0) y las mutaciones invalidan `['reportes']`.
const useReporte = <T>(clave: string, argumentos: unknown[], pedir: () => Promise<T>) =>
  useQuery({ queryKey: ["reportes", clave, ...argumentos], queryFn: pedir, staleTime: 0 });

export const useDashUtilidad = (desde: FechaISO | null, hasta: FechaISO | null, periodo: Periodo) =>
  useReporte("utilidad", [desde, hasta, periodo], () => dashUtilidad(desde, hasta, periodo));

// Reportes por servicio (RF-27, RF-32). `servicioIds` vacío = todos.

/** Las cifras `C` de un servicio. */
export type PorServicio<C> = C & { servicio_id: number; nombre: string };

/** Un bucket: cada servicio del reporte (en 0 si no tiene cifras) y la suma. */
export type PeriodoPorServicio<C> = C & { periodo: string; servicios: PorServicio<C>[] };

export interface DashPorServicio<C> {
  /** Todos los buckets del rango, también los vacíos (en 0). */
  periodos: PeriodoPorServicio<C>[];
  /** Totales del rango por servicio, ordenados por nombre; solo los que tienen cifras. */
  servicios: PorServicio<C>[];
  total: C;
}

export interface VentasServicio {
  /** Personas que bucearon (sin inasistencias). */
  personas: number;
  /** Neto con el descuento de cada venta repartido entre sus ítems. */
  neto: number;
}

export interface MargenServicio {
  neto: number;
  /** Comisiones de las asignaciones del servicio; el dueño aporta 0. */
  comisiones: number;
  /** neto − comisiones; el abono retenido no entra. */
  margen: number;
}

export const dashVentasPorServicio = (
  desde: FechaISO | null,
  hasta: FechaISO | null,
  periodo: Periodo,
  servicioIds: number[],
) => llamar<DashPorServicio<VentasServicio>>("dash_ventas_por_servicio", { desde, hasta, periodo, servicioIds });

export const dashMargenServicio = (
  desde: FechaISO | null,
  hasta: FechaISO | null,
  periodo: Periodo,
  servicioIds: number[],
) => llamar<DashPorServicio<MargenServicio>>("dash_margen_servicio", { desde, hasta, periodo, servicioIds });

export const useDashVentasPorServicio = (
  desde: FechaISO | null,
  hasta: FechaISO | null,
  periodo: Periodo,
  servicioIds: number[],
) =>
  useReporte("ventas_por_servicio", [desde, hasta, periodo, servicioIds], () =>
    dashVentasPorServicio(desde, hasta, periodo, servicioIds),
  );

export const useDashMargenServicio = (
  desde: FechaISO | null,
  hasta: FechaISO | null,
  periodo: Periodo,
  servicioIds: number[],
) =>
  useReporte("margen_servicio", [desde, hasta, periodo, servicioIds], () =>
    dashMargenServicio(desde, hasta, periodo, servicioIds),
  );
