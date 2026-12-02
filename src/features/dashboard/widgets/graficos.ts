// Utilidades compartidas por los gráficos del dashboard.
import { formatearFecha, formatearMonto } from "../../../lib/format";
import type { Periodo } from "../api";

/** Paleta categórica validada (CVD y visión normal), en orden de uso. */
export const PALETA = ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#7c5cd6", "#8a9a2b", "#0aa2c0"];

/** Color de la serie `i`; pasado el largo de la paleta, se repite. */
export const colorSerie = (i: number) => PALETA[i % PALETA.length];

/** `2026-03-05` → `05-03-2026`; `2026-03` → `03-2026`. */
export function etiquetaPeriodo(periodo: string): string {
  if (periodo.length === 10) return formatearFecha(periodo);
  const [a, m] = periodo.split("-");
  return `${m}-${a}`;
}

/** Etiqueta corta del eje X: `05-03` por día, `03-2026` por mes. */
export const etiquetaEje = (periodo: Periodo) => (p: string) =>
  periodo === "dia" ? etiquetaPeriodo(p).slice(0, 5) : etiquetaPeriodo(p);

/** Eje compacto: `1.337.500` → `$ 1,3 M`, `45.000` → `$ 45 mil`. */
export function montoCorto(v: number): string {
  const abs = Math.abs(v);
  if (abs >= 1_000_000)
    return `${v < 0 ? "-" : ""}$ ${(abs / 1_000_000).toLocaleString("es-CL", { maximumFractionDigits: 1 })} M`;
  if (abs >= 1_000) return `${v < 0 ? "-" : ""}$ ${Math.round(abs / 1_000)} mil`;
  return formatearMonto(v);
}

/** Estilo común de los ejes. */
export const EJE = { tick: { fontSize: 12, fill: "#64748b" }, tickLine: false } as const;
