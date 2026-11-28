// Envoltorios tipados de los comandos de personal y sueldos diarios.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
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
