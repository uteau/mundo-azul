// Envoltorios tipados de los comandos de respaldo.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import { formatearFecha } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";

/** Fecha y hora local como la serializa Rust: `2026-03-15T14:30:05`. */
export type FechaHoraISO = string;

export interface ConfigRespaldo {
  carpeta: string | null;
  max_versiones: number;
}

export interface FalloRespaldo {
  fecha: FechaHoraISO;
  mensaje: string;
}

export interface EstadoRespaldo {
  carpeta: string | null;
  ultimo_ok: FechaHoraISO | null;
  ultimo_error: FalloRespaldo | null;
}

export interface ResultadoRespaldo {
  archivo: string;
  fecha: FechaHoraISO;
  /** Problema que no impidió el respaldo (p. ej. no se borraron versiones antiguas). */
  aviso: string | null;
}

/** `2026-03-15T14:30:05` → `15-03-2026 14:30`. */
export function formatearFechaHora(valor: FechaHoraISO): string {
  const [fecha, hora = ""] = valor.split("T");
  return `${formatearFecha(fecha)} ${hora.slice(0, 5)}`.trim();
}

export const respaldoConfigObtener = () => llamar<ConfigRespaldo>("respaldo_config_obtener");
export const respaldoConfigGuardar = (carpeta: string, maxVersiones: number) =>
  llamar<ConfigRespaldo>("respaldo_config_guardar", { carpeta, maxVersiones });
export const respaldoEjecutar = () => llamar<ResultadoRespaldo>("respaldo_ejecutar");
export const respaldoEstado = () => llamar<EstadoRespaldo>("respaldo_estado");

export function useConfigRespaldo() {
  return useQuery({ queryKey: ["respaldo", "config"], queryFn: respaldoConfigObtener });
}

export function useEstadoRespaldo() {
  return useQuery({ queryKey: ["respaldo", "estado"], queryFn: respaldoEstado });
}

export function useGuardarConfigRespaldo() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (v: { carpeta: string; maxVersiones: number }) =>
      respaldoConfigGuardar(v.carpeta, v.maxVersiones),
    onSuccess: () => mostrarToast("Configuración de respaldo guardada.", "exito"),
    onSettled: () => qc.invalidateQueries({ queryKey: ["respaldo"] }),
  });
}

export function useRespaldarAhora() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: respaldoEjecutar,
    onSuccess: (r) =>
      r.aviso
        ? mostrarToast(`Respaldo creado: ${r.archivo}. ${r.aviso}`, "error", 10000)
        : mostrarToast(`Respaldo creado: ${r.archivo}`, "exito"),
    // Un fallo también cambia el estado (queda registrado).
    onSettled: () => qc.invalidateQueries({ queryKey: ["respaldo"] }),
  });
}
