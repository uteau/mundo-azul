// Envoltorios tipados de los reportes de remuneraciones. Los tipos espejan
// las structs de `reports::remuneraciones`.
import { useQuery } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import type { FechaISO } from "../../lib/types";

export interface ServicioGuia {
  servicio_id: number;
  servicio_nombre: string;
  personas: number;
  comision: number;
  subtotal: number;
}

export interface DiaGuia {
  fecha: FechaISO;
  servicios: ServicioGuia[];
  comisiones: number;
  bonos: number;
  total: number;
}

export interface RemuneracionGuia {
  guia_id: number;
  nombre: string;
  es_dueno: boolean;
  dias: DiaGuia[];
  comisiones: number;
  bonos: number;
  total: number;
}

export interface RemuneracionesGuias {
  guias: RemuneracionGuia[];
  total: number;
}

export interface DiaTrabajador {
  fecha: FechaISO;
  sueldo: number;
  bonos: number;
  total: number;
}

export interface RemuneracionTrabajador {
  personal_id: number;
  nombre: string;
  dias: DiaTrabajador[];
  sueldos: number;
  bonos: number;
  total: number;
}

export interface RemuneracionesTrabajadores {
  trabajadores: RemuneracionTrabajador[];
  total: number;
}

export const remuneracionesGuias = (desde: FechaISO | null, hasta: FechaISO | null) =>
  llamar<RemuneracionesGuias>("remuneraciones_guias", { desde, hasta });
export const remuneracionesTrabajadores = (desde: FechaISO | null, hasta: FechaISO | null) =>
  llamar<RemuneracionesTrabajadores>("remuneraciones_trabajadores", { desde, hasta });

// Los registros del día cambian lo ganado, así que la consulta se vuelve a
// pedir al volver a la pantalla (staleTime 0).
export const useRemuneracionesGuias = (desde: FechaISO | null, hasta: FechaISO | null) =>
  useQuery({
    queryKey: ["remuneraciones", "guias", desde, hasta],
    queryFn: () => remuneracionesGuias(desde, hasta),
    staleTime: 0,
  });

export const useRemuneracionesTrabajadores = (desde: FechaISO | null, hasta: FechaISO | null) =>
  useQuery({
    queryKey: ["remuneraciones", "trabajadores", desde, hasta],
    queryFn: () => remuneracionesTrabajadores(desde, hasta),
    staleTime: 0,
  });
