import { invoke } from "@tauri-apps/api/core";
import type { AppErrorData } from "./types";

/** Error de un comando, con el mensaje en español listo para mostrar. */
export class AppError extends Error {
  readonly code: AppErrorData["code"];
  readonly field: string | null;

  constructor(data: AppErrorData) {
    super(data.message);
    this.name = "AppError";
    this.code = data.code;
    this.field = data.field;
  }
}

function esAppErrorData(e: unknown): e is AppErrorData {
  return typeof e === "object" && e !== null && "code" in e && "message" in e;
}

/**
 * Llama a un comando Tauri. Los argumentos van en camelCase (Tauri los pasa a
 * snake_case en Rust); la respuesta llega con los nombres de campo de Rust.
 * Si el comando falla, lanza un `AppError`.
 */
export async function llamar<T>(comando: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(comando, args);
  } catch (e) {
    if (esAppErrorData(e)) throw new AppError(e);
    throw new AppError({ code: "interno", message: `Error inesperado: ${String(e)}`, field: null });
  }
}

/** Texto legible de cualquier error, para el toast. */
export function mensajeDeError(e: unknown): string {
  if (e instanceof Error) return e.message;
  return String(e);
}
