// Tipos compartidos con el backend. Los tipos de cada área viven junto a su
// envoltorio en `features/<area>/api.ts`, para que los tickets no choquen aquí.

/** Error de dominio serializado por Rust (`src-tauri/src/error.rs`). */
export interface AppErrorData {
  code: "validacion" | "no_encontrado" | "conflicto" | "interno";
  message: string;
  field: string | null;
}

/** Fecha ISO `YYYY-MM-DD`, como la guarda y espera el backend. */
export type FechaISO = string;
