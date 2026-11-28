// Envoltorios tipados de los comandos de ventas. Los tipos espejan las structs
// de `services::ventas` y `domain::venta`.
import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar, mensajeDeError } from "../../lib/api";
import type { FechaISO } from "../../lib/types";

/** Montos derivados de una venta: nunca se guardan (D-13). */
export interface Montos {
  bruto: number;
  descuento: number;
  neto: number;
  abonos: number;
  ingreso: number;
}

export interface VentaItem {
  servicio_id: number;
  servicio_nombre: string;
  cantidad: number;
  precio_unitario: number;
  inasistencias: number;
  abono_retenido: number;
  bucearon: number;
  bruto: number;
}

export interface Venta {
  id: number;
  fecha: FechaISO;
  nota: string | null;
  items: VentaItem[];
  montos: Montos;
}

/** Lo que el formulario envía. El precio unitario no viaja: lo fija el backend (RN-03). */
export interface ItemInput {
  servicio_id: number;
  cantidad: number;
  /** Personas que no se presentaron (0 ≤ inasistencias ≤ cantidad). */
  inasistencias: number;
  /** Abono retenido de las inasistencias; `null` toma el propuesto (50 %, RN-07). */
  abono_retenido: number | null;
}

export interface VentaInput {
  id: number | null;
  fecha: FechaISO;
  nota: string | null;
  items: ItemInput[];
}

/** Resultado de `venta_calcular`: lo que se guardaría, para el resumen en vivo. */
export interface VentaCalculada {
  items: VentaItem[];
  montos: Montos;
  /** Al editar cambió la fecha: todos los ítems toman el precio vigente a la nueva fecha. */
  precios_por_cambio_de_fecha: boolean;
}

export interface FiltrosVentas {
  desde: FechaISO | null;
  hasta: FechaISO | null;
  servicio_id: number | null;
  /** `true`: solo con inasistencias; `false`: solo sin; `null`: todas. */
  con_inasistencias: boolean | null;
}

export const ventasListar = (filtros: FiltrosVentas) => llamar<Venta[]>("ventas_listar", { filtros });
export const ventaObtener = (id: number) => llamar<Venta>("venta_obtener", { id });
export const ventaCalcular = (input: VentaInput) => llamar<VentaCalculada>("venta_calcular", { input });
export const ventaGuardar = (input: VentaInput) => llamar<number>("venta_guardar", { input });
export const ventaEliminar = (id: number) => llamar<void>("venta_eliminar", { id });

export function useVentas(filtros: FiltrosVentas) {
  return useQuery({ queryKey: ["ventas", "listado", filtros], queryFn: () => ventasListar(filtros) });
}

/** Mutación de ventas: al terminar refresca ventas, días y reportes (§6.4). */
function useMutacionVentas<A, R>(fn: (args: A) => Promise<R>) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () =>
      Promise.all([
        qc.invalidateQueries({ queryKey: ["ventas"] }),
        qc.invalidateQueries({ queryKey: ["dia"] }),
        qc.invalidateQueries({ queryKey: ["reportes"] }),
      ]),
  });
}

export const useVentaGuardar = () => useMutacionVentas(ventaGuardar);
export const useVentaEliminar = () => useMutacionVentas(ventaEliminar);

/**
 * Resumen en vivo: pide al backend el cálculo de la venta cada vez que cambia
 * el borrador (`null` mientras esté incompleto). No usa TanStack Query para que
 * un borrador inválido no dispare el toast global: el error se muestra en el
 * resumen.
 */
export function useVentaCalculo(input: VentaInput | null) {
  const [estado, setEstado] = useState<{ calculo: VentaCalculada | null; error: string | null }>({
    calculo: null,
    error: null,
  });
  const clave = input === null ? null : JSON.stringify(input);

  useEffect(() => {
    if (input === null) {
      setEstado({ calculo: null, error: null });
      return;
    }
    let vigente = true;
    ventaCalcular(input).then(
      (calculo) => vigente && setEstado({ calculo, error: null }),
      (e) => vigente && setEstado({ calculo: null, error: mensajeDeError(e) }),
    );
    return () => {
      vigente = false;
    };
    // `clave` resume `input`: se recalcula solo si el contenido cambió.
  }, [clave]);

  return estado;
}
