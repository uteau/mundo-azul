// Barra de filtros del dashboard (RF-36): rango con atajos, período y los
// filtros contextuales que pida cada indicador (servicio, persona, categoría).
import { RangoFiltro } from "../../components/RangoFiltro";
import { atajoDeRango, rangoDeAtajo, type Rango } from "../../lib/dates";
import type { Periodo } from "./api";

/** Dimensiones por las que un indicador puede filtrar. */
export type Dimension = "servicios" | "personas" | "categorias";

export interface Opcion {
  id: number;
  nombre: string;
}

/** Un filtro contextual: qué dimensión, cómo se titula y qué opciones ofrece. */
export interface FiltroContextual {
  dimension: Dimension;
  titulo: string;
  opciones: Opcion[];
}

export interface Filtros {
  rango: Rango;
  periodo: Periodo;
  /** Ids elegidos por dimensión; ausente o vacío = todos. */
  seleccion: Partial<Record<Dimension, number[]>>;
}

export const filtrosIniciales = (): Filtros => ({
  rango: rangoDeAtajo("este_mes"),
  periodo: "dia",
  seleccion: {},
});

const PERIODOS: { periodo: Periodo; titulo: string }[] = [
  { periodo: "dia", titulo: "Por día" },
  { periodo: "mes", titulo: "Por mes" },
];

export function FiltrosBar({
  value,
  onChange,
  contextuales = [],
}: {
  value: Filtros;
  onChange: (f: Filtros) => void;
  contextuales?: FiltroContextual[];
}) {
  const personalizado = atajoDeRango(value.rango) === null;
  return (
    <div className="mb-6 flex flex-wrap items-center gap-3 rounded-lg border border-slate-200 bg-white p-3">
      <RangoFiltro value={value.rango} onChange={(rango) => onChange({ ...value, rango })} />
      {personalizado && <span className="text-xs font-medium text-sky-700">Rango personalizado</span>}

      <div className="flex overflow-hidden rounded-md border border-slate-300 text-sm">
        {PERIODOS.map(({ periodo, titulo }) => (
          <button
            key={periodo}
            type="button"
            onClick={() => onChange({ ...value, periodo })}
            className={`px-3 py-2 ${
              value.periodo === periodo ? "bg-sky-700 text-white" : "bg-white text-slate-700 hover:bg-slate-50"
            }`}
          >
            {titulo}
          </button>
        ))}
      </div>

      {contextuales.map((c) => (
        <SelectorMultiple
          key={c.dimension}
          filtro={c}
          elegidos={value.seleccion[c.dimension] ?? []}
          onChange={(ids) => onChange({ ...value, seleccion: { ...value.seleccion, [c.dimension]: ids } })}
        />
      ))}
    </div>
  );
}

function SelectorMultiple({
  filtro,
  elegidos,
  onChange,
}: {
  filtro: FiltroContextual;
  elegidos: number[];
  onChange: (ids: number[]) => void;
}) {
  const resumen =
    elegidos.length === 0
      ? "Todos"
      : elegidos.length === 1
        ? (filtro.opciones.find((o) => o.id === elegidos[0])?.nombre ?? "1 elegido")
        : `${elegidos.length} elegidos`;

  function alternar(id: number) {
    onChange(elegidos.includes(id) ? elegidos.filter((e) => e !== id) : [...elegidos, id]);
  }

  return (
    <details className="relative text-sm">
      <summary className="cursor-pointer list-none rounded-md border border-slate-300 bg-white px-3 py-2 text-slate-700 hover:bg-slate-50">
        {filtro.titulo}: <span className="font-medium">{resumen}</span>
      </summary>
      <div className="absolute z-10 mt-1 max-h-64 w-56 overflow-auto rounded-md border border-slate-200 bg-white p-2 shadow-lg">
        <button
          type="button"
          onClick={() => onChange([])}
          className="mb-1 w-full rounded px-2 py-1 text-left text-sky-700 hover:bg-slate-50"
        >
          Todos
        </button>
        {filtro.opciones.map((o) => (
          <label key={o.id} className="flex items-center gap-2 rounded px-2 py-1 hover:bg-slate-50">
            <input type="checkbox" checked={elegidos.includes(o.id)} onChange={() => alternar(o.id)} />
            {o.nombre}
          </label>
        ))}
      </div>
    </details>
  );
}
