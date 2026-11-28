import type { FechaISO } from "./types";

/** `2026-03-05` → `05-03-2026`. */
export function formatearFecha(iso: FechaISO): string {
  const [a, m, d] = iso.split("-");
  return `${d}-${m}-${a}`;
}

/** `dd-mm-aaaa` → ISO, o `null` si no es una fecha válida. */
export function parsearFecha(texto: string): FechaISO | null {
  const m = /^(\d{2})-(\d{2})-(\d{4})$/.exec(texto.trim());
  if (!m) return null;
  const [, d, mes, a] = m;
  const fecha = new Date(Number(a), Number(mes) - 1, Number(d));
  if (fecha.getMonth() !== Number(mes) - 1 || fecha.getDate() !== Number(d)) return null;
  return `${a}-${mes}-${d}`;
}

/** Pesos enteros con separador de miles: `45000` → `$ 45.000`, `-1500` → `-$ 1.500`. */
export function formatearMonto(pesos: number): string {
  const entero = Math.round(pesos);
  const miles = Math.abs(entero)
    .toString()
    .replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  return `${entero < 0 ? "-" : ""}$ ${miles}`;
}

/** Fecha de hoy (reloj local) en ISO. */
export function hoyISO(): FechaISO {
  const h = new Date();
  const mm = String(h.getMonth() + 1).padStart(2, "0");
  const dd = String(h.getDate()).padStart(2, "0");
  return `${h.getFullYear()}-${mm}-${dd}`;
}
