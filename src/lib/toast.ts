// Almacén mínimo de toasts, usable desde fuera de React (por ejemplo, desde
// los manejadores globales de TanStack Query en main.tsx).

export type TipoToast = "error" | "exito";

export interface Toast {
  id: number;
  tipo: TipoToast;
  mensaje: string;
}

type Oyente = (toasts: Toast[]) => void;

let toasts: Toast[] = [];
let siguienteId = 1;
const oyentes = new Set<Oyente>();

function emitir() {
  for (const o of oyentes) o(toasts);
}

export function mostrarToast(mensaje: string, tipo: TipoToast = "error", ms = 6000) {
  const id = siguienteId++;
  toasts = [...toasts, { id, tipo, mensaje }];
  emitir();
  setTimeout(() => cerrarToast(id), ms);
}

export function cerrarToast(id: number) {
  toasts = toasts.filter((t) => t.id !== id);
  emitir();
}

export function suscribirToasts(oyente: Oyente): () => void {
  oyentes.add(oyente);
  oyente(toasts);
  return () => oyentes.delete(oyente);
}
