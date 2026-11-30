// Envoltorios tipados de los comandos del día. Los tipos espejan las structs
// de `services::dia`.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import type { FechaISO } from "../../lib/types";
import type { Bono, DiaTrabajado, TrabajadorDelDia } from "../personal/api";
import type { Venta } from "../ventas/api";

/** Una fila del editor guía × servicio. */
export interface AsignacionInput {
  guia_id: number;
  servicio_id: number;
  cantidad: number;
}

/** Asignación guardada, con la comisión copiada al registrarla (ADR-0003). */
export interface Asignacion {
  guia_id: number;
  guia_nombre: string;
  servicio_id: number;
  servicio_nombre: string;
  cantidad: number;
  comision: number;
}

/** Cuadre de un servicio en un día (RN-20). */
export interface CuadreServicio {
  servicio_id: number;
  servicio_nombre: string;
  bucearon: number;
  asignadas: number;
  /** `asignadas − bucearon`: 0 cuadra, > 0 sobran asignadas, < 0 faltan. */
  diferencia: number;
}

export interface Dia {
  fecha: FechaISO;
  ventas: Venta[];
  asignaciones: Asignacion[];
  /** Un renglón por servicio con ventas o asignaciones en el día. */
  cuadre: CuadreServicio[];
  dias_trabajados: DiaTrabajado[];
  /** Trabajadores activos para marcar, con el sueldo vigente a la fecha. */
  trabajadores: TrabajadorDelDia[];
  bonos: Bono[];
}

export interface DiaDescuadrado {
  fecha: FechaISO;
  servicios: CuadreServicio[];
}

export const diaObtener = (fecha: FechaISO) => llamar<Dia>("dia_obtener", { fecha });
export const asignacionesGuardar = (fecha: FechaISO, asignaciones: AsignacionInput[]) =>
  llamar<CuadreServicio[]>("asignaciones_guardar", { fecha, asignaciones });
export const diasDescuadrados = (desde: FechaISO, hasta: FechaISO) =>
  llamar<DiaDescuadrado[]>("dias_descuadrados", { desde, hasta });

export function useDia(fecha: FechaISO) {
  return useQuery({ queryKey: ["dia", fecha], queryFn: () => diaObtener(fecha) });
}

export function useDiasDescuadrados(desde: FechaISO | null, hasta: FechaISO | null) {
  return useQuery({
    queryKey: ["dia", "descuadrados", { desde, hasta }],
    queryFn: () => diasDescuadrados(desde!, hasta!),
    enabled: desde !== null && hasta !== null,
  });
}

/** Guarda el conjunto de asignaciones del día; devuelve su cuadre (aviso). */
export function useAsignacionesGuardar() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: ({ fecha, asignaciones }: { fecha: FechaISO; asignaciones: AsignacionInput[] }) =>
      asignacionesGuardar(fecha, asignaciones),
    onSuccess: () =>
      Promise.all([
        qc.invalidateQueries({ queryKey: ["dia"] }),
        qc.invalidateQueries({ queryKey: ["reportes"] }),
        // La marca de dueño depende de si el guía tiene asignaciones.
        qc.invalidateQueries({ queryKey: ["personal"] }),
      ]),
  });
}
