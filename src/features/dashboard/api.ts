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
export const useDashUtilidad = (desde: FechaISO | null, hasta: FechaISO | null, periodo: Periodo) =>
  useQuery({
    queryKey: ["reportes", "utilidad", desde, hasta, periodo],
    queryFn: () => dashUtilidad(desde, hasta, periodo),
    staleTime: 0,
  });
