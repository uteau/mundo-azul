// Envoltorios tipados de los comandos de servicios, precios y comisiones.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import type { FechaISO } from "../../lib/types";

/** Espeja `domain::vigencia::Vigencia`: un valor que rige desde una fecha. */
export interface Vigencia {
  id: number;
  vigente_desde: FechaISO;
  valor: number;
}

/** Espeja `VigenciaInput`: `id: null` agrega, con id corrige. */
export interface VigenciaInput {
  id: number | null;
  vigente_desde: FechaISO;
  valor: number;
}

export interface Servicio {
  id: number;
  nombre: string;
  activo: boolean;
  precio_hoy: number | null;
  comision_hoy: number | null;
}

export interface ServicioInput {
  id: number | null;
  nombre: string;
}

export type TipoVigenciaServicio = "precio" | "comision";

const comandos = {
  precio: { listar: "precios_listar", guardar: "precio_guardar", eliminar: "precio_eliminar" },
  comision: { listar: "comisiones_listar", guardar: "comision_guardar", eliminar: "comision_eliminar" },
} as const;

export const serviciosListar = (incluirInactivos: boolean) =>
  llamar<Servicio[]>("servicios_listar", { incluirInactivos });
export const servicioGuardar = (input: ServicioInput) => llamar<number>("servicio_guardar", { input });
export const servicioSetActivo = (id: number, activo: boolean) =>
  llamar<void>("servicio_set_activo", { id, activo });
export const servicioEliminar = (id: number) => llamar<void>("servicio_eliminar", { id });
export const precioVigente = (servicioId: number, fecha: FechaISO) =>
  llamar<number>("precio_vigente", { servicioId, fecha });

/**
 * Servicios para el listado de Servicios (`incluirInactivos: true`) o para
 * ofrecer en formularios nuevos (`false`, RN-44).
 */
export function useServicios(incluirInactivos: boolean) {
  return useQuery({
    queryKey: ["servicios", { incluirInactivos }],
    queryFn: () => serviciosListar(incluirInactivos),
  });
}

/** Mutación que, al terminar, refresca todo lo que depende de los servicios. */
function useMutacionServicios<A, R>(fn: (args: A) => Promise<R>) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => qc.invalidateQueries({ queryKey: ["servicios"] }),
  });
}

export const useServicioGuardar = () => useMutacionServicios(servicioGuardar);
export const useServicioSetActivo = () =>
  useMutacionServicios(({ id, activo }: { id: number; activo: boolean }) => servicioSetActivo(id, activo));
export const useServicioEliminar = () => useMutacionServicios(servicioEliminar);

/** Histórico de precios o comisiones de un servicio. */
export function useVigenciasServicio(tipo: TipoVigenciaServicio, servicioId: number) {
  return useQuery({
    queryKey: ["servicios", servicioId, tipo],
    queryFn: () => llamar<Vigencia[]>(comandos[tipo].listar, { servicioId }),
  });
}

export const useVigenciaServicioGuardar = (tipo: TipoVigenciaServicio, servicioId: number) =>
  useMutacionServicios((input: VigenciaInput) => llamar<number>(comandos[tipo].guardar, { servicioId, input }));

export const useVigenciaServicioEliminar = (tipo: TipoVigenciaServicio) =>
  useMutacionServicios((id: number) => llamar<void>(comandos[tipo].eliminar, { id }));
