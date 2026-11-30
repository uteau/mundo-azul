// Rangos de fechas y sus atajos (RF-36). Las fechas van en ISO.
import { hoyISO } from "./format";
import type { FechaISO } from "./types";

export interface Rango {
  desde: FechaISO | null;
  hasta: FechaISO | null;
}

export type Atajo = "este_mes" | "mes_anterior" | "este_anio" | "anio_anterior" | "todo";

export const ATAJOS: { atajo: Atajo; titulo: string }[] = [
  { atajo: "este_mes", titulo: "Este mes" },
  { atajo: "mes_anterior", titulo: "Mes anterior" },
  { atajo: "este_anio", titulo: "Este año" },
  { atajo: "anio_anterior", titulo: "Año anterior" },
  { atajo: "todo", titulo: "Todo" },
];

function iso(a: number, m: number, d: number): FechaISO {
  return `${a}-${String(m).padStart(2, "0")}-${String(d).padStart(2, "0")}`;
}

/** Último día del mes `m` (1–12). */
function ultimoDia(a: number, m: number): number {
  return new Date(a, m, 0).getDate();
}

/** Rango de un atajo, calculado respecto de `hoy` (por defecto, hoy local). */
export function rangoDeAtajo(atajo: Atajo, hoy: FechaISO = hoyISO()): Rango {
  const [a, m] = hoy.split("-").map(Number);
  switch (atajo) {
    case "este_mes":
      return { desde: iso(a, m, 1), hasta: iso(a, m, ultimoDia(a, m)) };
    case "mes_anterior": {
      const [aa, mm] = m === 1 ? [a - 1, 12] : [a, m - 1];
      return { desde: iso(aa, mm, 1), hasta: iso(aa, mm, ultimoDia(aa, mm)) };
    }
    case "este_anio":
      return { desde: iso(a, 1, 1), hasta: iso(a, 12, 31) };
    case "anio_anterior":
      return { desde: iso(a - 1, 1, 1), hasta: iso(a - 1, 12, 31) };
    case "todo":
      return { desde: null, hasta: null };
  }
}

/** El atajo que produce exactamente `rango`, si hay uno. */
export function atajoDeRango(rango: Rango, hoy: FechaISO = hoyISO()): Atajo | null {
  return (
    ATAJOS.map((a) => a.atajo).find((a) => {
      const r = rangoDeAtajo(a, hoy);
      return r.desde === rango.desde && r.hasta === rango.hasta;
    }) ?? null
  );
}
