import { ATAJOS, atajoDeRango, rangoDeAtajo, type Rango } from "../lib/dates";
import { FechaInput } from "./FechaInput";

/** Rango de fechas con atajos (este mes, mes anterior, ...) y extremos editables. */
export function RangoFiltro({ value, onChange }: { value: Rango; onChange: (r: Rango) => void }) {
  const actual = atajoDeRango(value);
  return (
    <div className="flex flex-wrap items-center gap-2">
      <div className="flex overflow-hidden rounded-md border border-slate-300 text-sm">
        {ATAJOS.map(({ atajo, titulo }) => (
          <button
            key={atajo}
            type="button"
            onClick={() => onChange(rangoDeAtajo(atajo))}
            className={`px-3 py-2 ${
              actual === atajo ? "bg-sky-700 text-white" : "bg-white text-slate-700 hover:bg-slate-50"
            }`}
          >
            {titulo}
          </button>
        ))}
      </div>
      <label className="flex items-center gap-1 text-sm text-slate-600">
        Desde
        <FechaInput value={value.desde} onChange={(desde) => onChange({ ...value, desde })} />
      </label>
      <label className="flex items-center gap-1 text-sm text-slate-600">
        Hasta
        <FechaInput value={value.hasta} onChange={(hasta) => onChange({ ...value, hasta })} />
      </label>
    </div>
  );
}
