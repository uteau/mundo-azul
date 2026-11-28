// Envoltorios tipados de los comandos de personal y sueldos diarios.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import type { FechaISO } from "../../lib/types";
import type { Vigencia, VigenciaInput } from "../servicios/api";

/** Espeja `services::personal::Rol`. Se fija al crear la persona. */
export type Rol = "guia" | "trabajador";

export interface Persona {
  id: number;
  nombre: string;
  rol: Rol;
  es_dueno: boolean;
  activo: boolean;
  /** Sueldo diario vigente hoy; solo trabajadores. */
  sueldo_hoy: number | null;
}

/** `id: null` crea; con id edita (el rol debe ser el mismo). */
export interface PersonaInput {
  id: number | null;
  nombre: string;
  rol: Rol;
  es_dueno: boolean;
}

export const personalListar = (rol: Rol | null, incluirInactivos: boolean) =>
  llamar<Persona[]>("personal_listar", { rol, incluirInactivos });
export const personalGuardar = (input: PersonaInput) => llamar<number>("personal_guardar", { input });
export const personalSetActivo = (id: number, activo: boolean) =>
  llamar<void>("personal_set_activo", { id, activo });
export const personalEliminar = (id: number) => llamar<void>("personal_eliminar", { id });

/**
 * Personas de un rol (o todas con `null`) para el listado de Personal
 * (`incluirInactivos: true`) o para formularios nuevos (`false`, RN-44).
 */
export function usePersonal(rol: Rol | null, incluirInactivos: boolean) {
  return useQuery({
    queryKey: ["personal", { rol, incluirInactivos }],
    queryFn: () => personalListar(rol, incluirInactivos),
  });
}

/** Mutación que, al terminar, refresca todo lo que depende del personal. */
function useMutacionPersonal<A, R>(fn: (args: A) => Promise<R>) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () => qc.invalidateQueries({ queryKey: ["personal"] }),
  });
}

export const usePersonalGuardar = () => useMutacionPersonal(personalGuardar);
export const usePersonalSetActivo = () =>
  useMutacionPersonal(({ id, activo }: { id: number; activo: boolean }) => personalSetActivo(id, activo));
export const usePersonalEliminar = () => useMutacionPersonal(personalEliminar);

/** Histórico de sueldo diario de un trabajador. */
export function useSueldos(personalId: number) {
  return useQuery({
    queryKey: ["personal", personalId, "sueldos"],
    queryFn: () => llamar<Vigencia[]>("sueldos_listar", { personalId }),
  });
}

export const useSueldoGuardar = (personalId: number) =>
  useMutacionPersonal((input: VigenciaInput) => llamar<number>("sueldo_guardar", { personalId, input }));

export const useSueldoEliminar = () => useMutacionPersonal((id: number) => llamar<void>("sueldo_eliminar", { id }));

// Días trabajados y bonos (ticket 08). Cambian el día, los reportes y, los
// bonos, si un guía puede cambiar su marca de dueño.

/** Espeja `services::personal::DiaTrabajado`. */
export interface DiaTrabajado {
  id: number;
  personal_id: number;
  personal_nombre: string;
  fecha: FechaISO;
  monto: number;
}

export interface DiaTrabajadoInput {
  personal_id: number;
  monto: number;
}

/** Trabajador activo que se ofrece en el día, con su sueldo vigente a esa fecha. */
export interface TrabajadorDelDia {
  personal_id: number;
  nombre: string;
  /** `null`: no tiene sueldo vigente a la fecha y no se puede marcar. */
  monto_propuesto: number | null;
}

/** Espeja `services::personal::Bono`. */
export interface Bono {
  id: number;
  personal_id: number;
  personal_nombre: string;
  rol: Rol;
  fecha: FechaISO;
  monto: number;
  nota: string | null;
}

/** `id: null` crea; con id edita. */
export interface BonoInput {
  id: number | null;
  personal_id: number;
  fecha: FechaISO;
  monto: number;
  nota: string | null;
}

export interface FiltrosBonos {
  desde: FechaISO | null;
  hasta: FechaISO | null;
  personal_id: number | null;
}

export const bonosListar = ({ desde, hasta, personal_id }: FiltrosBonos) =>
  llamar<Bono[]>("bonos_listar", { desde, hasta, personalId: personal_id });

export function useBonos(filtros: FiltrosBonos) {
  return useQuery({ queryKey: ["bonos", filtros], queryFn: () => bonosListar(filtros) });
}

/** Mutación de días trabajados o bonos: refresca día, bonos, reportes y personal. */
function useMutacionRemuneracion<A, R>(fn: (args: A) => Promise<R>) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: fn,
    onSuccess: () =>
      Promise.all(
        [["dia"], ["bonos"], ["reportes"], ["personal"]].map((queryKey) => qc.invalidateQueries({ queryKey })),
      ),
  });
}

export const useDiasTrabajadosRegistrar = () =>
  useMutacionRemuneracion(({ fecha, entradas }: { fecha: FechaISO; entradas: DiaTrabajadoInput[] }) =>
    llamar<number[]>("dias_trabajados_registrar", { fecha, entradas }),
  );
export const useDiaTrabajadoActualizar = () =>
  useMutacionRemuneracion(({ id, monto }: { id: number; monto: number }) =>
    llamar<void>("dia_trabajado_actualizar", { id, monto }),
  );
export const useDiaTrabajadoEliminar = () =>
  useMutacionRemuneracion((id: number) => llamar<void>("dia_trabajado_eliminar", { id }));

export const useBonoGuardar = () =>
  useMutacionRemuneracion((input: BonoInput) => llamar<number>("bono_guardar", { input }));
export const useBonoEliminar = () => useMutacionRemuneracion((id: number) => llamar<void>("bono_eliminar", { id }));
