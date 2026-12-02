// Utilidad por período (RF-31): tarjetas con los totales del rango y gráfico
// de ingresos (ventas netas, abonos retenidos, otros ingresos) frente a
// egresos (remuneraciones, costos), con la línea de utilidad.
import { useState } from "react";
import {
  Bar,
  CartesianGrid,
  ComposedChart,
  Legend,
  Line,
  ReferenceLine,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { EmptyState } from "../../../components/EmptyState";
import { formatearFecha, formatearMonto } from "../../../lib/format";
import { useDashUtilidad, type Periodo, type Utilidad, type UtilidadPeriodo } from "../api";
import type { Filtros } from "../FiltrosBar";

// Paleta categórica validada (CVD y visión normal) para las cinco series.
const SERIES: { clave: keyof Utilidad; titulo: string; color: string; pila: "ingresos" | "egresos" }[] = [
  { clave: "ventas_netas", titulo: "Ventas netas", color: "#257de0", pila: "ingresos" },
  { clave: "abonos_retenidos", titulo: "Abonos retenidos", color: "#f47230", pila: "ingresos" },
  { clave: "otros_ingresos", titulo: "Otros ingresos", color: "#00b894", pila: "ingresos" },
  { clave: "remuneraciones", titulo: "Remuneraciones", color: "#f2a600", pila: "egresos" },
  { clave: "costos", titulo: "Costos", color: "#ee7fac", pila: "egresos" },
];
const COLOR_UTILIDAD = "#1e293b"; // slate-800: tinta de texto, no un color de serie

/** `2026-03-05` → `05-03-2026`; `2026-03` → `03-2026`. */
export function etiquetaPeriodo(periodo: string): string {
  if (periodo.length === 10) return formatearFecha(periodo);
  const [a, m] = periodo.split("-");
  return `${m}-${a}`;
}

/** Eje compacto: `1.337.500` → `$ 1,3 M`, `45.000` → `$ 45 mil`. */
function montoCorto(v: number): string {
  const abs = Math.abs(v);
  if (abs >= 1_000_000) return `${v < 0 ? "-" : ""}$ ${(abs / 1_000_000).toLocaleString("es-CL", { maximumFractionDigits: 1 })} M`;
  if (abs >= 1_000) return `${v < 0 ? "-" : ""}$ ${Math.round(abs / 1_000)} mil`;
  return formatearMonto(v);
}

export function UtilidadWidget({ filtros }: { filtros: Filtros }) {
  const { rango, periodo } = filtros;
  const consulta = useDashUtilidad(rango.desde, rango.hasta, periodo);
  const [verTabla, setVerTabla] = useState(false);

  if (consulta.isError) return <EmptyState mensaje={`No se pudo calcular la utilidad: ${consulta.error.message}`} />;
  if (!consulta.data) return <p className="text-sm text-slate-500">Calculando…</p>;
  const { periodos, total } = consulta.data;

  return (
    <section className="mb-8">
      <Tarjetas total={total} />

      <div className="rounded-lg border border-slate-200 bg-white p-4">
        <div className="mb-2 flex items-center justify-between">
          <h2 className="text-lg font-semibold text-slate-700">
            Utilidad {periodo === "dia" ? "por día" : "por mes"}
          </h2>
          <button
            type="button"
            onClick={() => setVerTabla((v) => !v)}
            className="rounded-md border border-slate-300 px-3 py-1 text-sm text-slate-700 hover:bg-slate-50"
          >
            {verTabla ? "Ver gráfico" : "Ver tabla"}
          </button>
        </div>

        {periodos.length === 0 ? (
          <EmptyState mensaje="No hay registros para graficar." />
        ) : verTabla ? (
          <TablaUtilidad periodos={periodos} total={total} />
        ) : (
          <Grafico periodos={periodos} periodo={periodo} />
        )}
      </div>
    </section>
  );
}

function Tarjetas({ total }: { total: Utilidad }) {
  const tarjetas: { titulo: string; monto: number; destacada?: boolean }[] = [
    { titulo: "Ventas netas", monto: total.ventas_netas },
    { titulo: "Abonos retenidos", monto: total.abonos_retenidos },
    { titulo: "Otros ingresos", monto: total.otros_ingresos },
    { titulo: "Remuneraciones", monto: total.remuneraciones },
    { titulo: "Costos", monto: total.costos },
    { titulo: "Utilidad", monto: total.utilidad, destacada: true },
  ];
  return (
    <div className="mb-4 grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-6">
      {tarjetas.map((t) => (
        <div
          key={t.titulo}
          className={`rounded-lg border px-4 py-3 ${t.destacada ? "border-sky-200 bg-sky-50" : "border-slate-200 bg-white"}`}
        >
          <div className="text-xs text-slate-500">{t.titulo}</div>
          <div
            className={`text-xl font-semibold tabular-nums ${
              t.destacada && t.monto < 0 ? "text-red-700" : "text-slate-800"
            }`}
          >
            {formatearMonto(t.monto)}
          </div>
        </div>
      ))}
      <div className="col-span-full -mt-1 text-xs text-slate-500">
        Ingresos {formatearMonto(total.ingresos)} = ventas netas + abonos retenidos + otros ingresos. Utilidad =
        ingresos − remuneraciones − costos.
      </div>
    </div>
  );
}

function Grafico({ periodos, periodo }: { periodos: UtilidadPeriodo[]; periodo: Periodo }) {
  return (
    <div className="h-80">
      <ResponsiveContainer width="100%" height="100%">
        <ComposedChart data={periodos} margin={{ top: 8, right: 8, bottom: 0, left: 8 }} barGap={2}>
          <CartesianGrid vertical={false} stroke="#e2e8f0" />
          <XAxis
            dataKey="periodo"
            tickFormatter={(p: string) => (periodo === "dia" ? etiquetaPeriodo(p).slice(0, 5) : etiquetaPeriodo(p))}
            tick={{ fontSize: 12, fill: "#64748b" }}
            axisLine={{ stroke: "#cbd5e1" }}
            tickLine={false}
          />
          <YAxis
            tickFormatter={montoCorto}
            tick={{ fontSize: 12, fill: "#64748b" }}
            axisLine={false}
            tickLine={false}
            width={72}
          />
          <ReferenceLine y={0} stroke="#94a3b8" />
          <Tooltip
            formatter={(valor, nombre) => [formatearMonto(Number(valor)), nombre]}
            labelFormatter={(p) => etiquetaPeriodo(String(p))}
            cursor={{ fill: "#f1f5f9" }}
          />
          <Legend wrapperStyle={{ fontSize: 12, color: "#334155" }} />
          {SERIES.map((s) => (
            <Bar
              key={s.clave}
              dataKey={s.clave}
              name={s.titulo}
              stackId={s.pila}
              fill={s.color}
              stroke="#ffffff"
              strokeWidth={1}
              maxBarSize={28}
            />
          ))}
          <Line
            type="monotone"
            dataKey="utilidad"
            name="Utilidad"
            stroke={COLOR_UTILIDAD}
            strokeWidth={2}
            dot={{ r: 3, fill: COLOR_UTILIDAD }}
            activeDot={{ r: 5 }}
          />
        </ComposedChart>
      </ResponsiveContainer>
    </div>
  );
}

const TH = "px-3 py-2 font-medium text-right";
const MONTO = "px-3 py-2 text-right tabular-nums";

function TablaUtilidad({ periodos, total }: { periodos: UtilidadPeriodo[]; total: Utilidad }) {
  const columnas: { clave: keyof Utilidad; titulo: string }[] = [
    { clave: "ventas_netas", titulo: "Ventas netas" },
    { clave: "abonos_retenidos", titulo: "Abonos retenidos" },
    { clave: "otros_ingresos", titulo: "Otros ingresos" },
    { clave: "ingresos", titulo: "Ingresos" },
    { clave: "remuneraciones", titulo: "Remuneraciones" },
    { clave: "costos", titulo: "Costos" },
    { clave: "utilidad", titulo: "Utilidad" },
  ];
  return (
    <div className="max-h-96 overflow-auto">
      <table className="w-full text-sm">
        <thead className="sticky top-0 bg-slate-100 text-slate-600">
          <tr>
            <th className="px-3 py-2 text-left font-medium">Período</th>
            {columnas.map((c) => (
              <th key={c.clave} className={TH}>
                {c.titulo}
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-slate-100">
          {periodos.map((p) => (
            <tr key={p.periodo}>
              <td className="px-3 py-2">{etiquetaPeriodo(p.periodo)}</td>
              {columnas.map((c) => (
                <td key={c.clave} className={MONTO}>
                  {formatearMonto(p[c.clave])}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
        <tfoot className="border-t border-slate-200 bg-slate-50 font-semibold">
          <tr>
            <td className="px-3 py-2">Total</td>
            {columnas.map((c) => (
              <td key={c.clave} className={MONTO}>
                {formatearMonto(total[c.clave])}
              </td>
            ))}
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
