import { confirm } from "@tauri-apps/plugin-dialog";

/**
 * Pide confirmación con el diálogo nativo antes de una operación destructiva
 * (RN-42). Devuelve `true` si el administrador acepta.
 */
export function confirmar(mensaje: string, titulo = "Confirmar"): Promise<boolean> {
  return confirm(mensaje, { title: titulo, kind: "warning", okLabel: "Sí", cancelLabel: "Cancelar" });
}
