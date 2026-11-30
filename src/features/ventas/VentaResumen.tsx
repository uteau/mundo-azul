import { formatearMonto } from "../../lib/format";
import type { Montos } from "./api";

interface Props {
  /** `null` mientras el borrador está incompleto o no es válido. */
  montos: Montos | null;
  /** Por qué no se puede calcular (regla que no se cumple), si aplica. */
  error: string | null;
}

/** Resumen en vivo de una venta (RF-10): bruto, descuento, neto, abonos e ingreso. */
export function VentaResumen({ montos, error }: Props) {
  const filas: { etiqueta: string; valor: number | undefined; total?: boolean; resta?: boolean }[] = [
    { etiqueta: "Monto bruto", valor: montos?.bruto },
    { etiqueta: "Descuento", valor: montos?.descuento, resta: true },
    { etiqueta: "Monto neto", valor: montos?.neto },
    { etiqueta: "Abonos retenidos", valor: montos?.abonos },
    { etiqueta: "Ingreso", valor: montos?.ingreso, total: true },
  ];
  return (
    <aside className="rounded-lg border border-slate-200 bg-slate-50 p-4 text-sm" aria-live="polite">
      <h3 className="mb-2 font-semibold text-slate-700">Resumen</h3>
      <dl className="space-y-1">
        {filas.map((f) => (
          <div
            key={f.etiqueta}
            className={`flex justify-between gap-4 ${f.total ? "border-t border-slate-300 pt-1 font-semibold" : ""}`}
          >
            <dt className="text-slate-600">{f.etiqueta}</dt>
            <dd className="tabular-nums">
              {f.valor === undefined ? "—" : `${f.resta && f.valor > 0 ? "−" : ""}${formatearMonto(f.valor)}`}
            </dd>
          </div>
        ))}
      </dl>
      {error && <p className="mt-3 text-xs text-red-700">{error}</p>}
    </aside>
  );
}
