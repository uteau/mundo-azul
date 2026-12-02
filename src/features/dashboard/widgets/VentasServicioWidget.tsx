// Ventas por servicio y período (RF-27): personas que bucearon (sin
// inasistencias) o monto neto, con el descuento de cada venta repartido entre sus
// servicios, así que la suma de los servicios es el total de ventas netas.
import { useState } from "react";
import { Bar, BarChart, CartesianGrid, Legend, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { EmptyState } from "../../../components/EmptyState";
import { formatearMonto } from "../../../lib/format";
import { useDashVentasPorServicio, type PeriodoPorServicio, type PorServicio, type VentasServicio } from "../api";
import type { Filtros } from "../FiltrosBar";
import { colorSerie, EJE, etiquetaEje, etiquetaPeriodo, montoCorto } from "./graficos";

type Medida = "personas" | "neto";

const MEDIDAS: { medida: Medida; titulo: string }[] = [
  { medida: "personas", titulo: "Personas" },
  { medida: "neto", titulo: "Dinero" },
];

const formatear = (medida: Medida, v: number) =>
  medida === "neto" ? formatearMonto(v) : v.toLocaleString("es-CL");

export function VentasServicioWidget({ filtros }: { filtros: Filtros }) {
  const { rango, periodo, seleccion } = filtros;
  const consulta = useDashVentasPorServicio(rango.desde, rango.hasta, periodo, seleccion.servicios ?? []);
  const [medida, setMedida] = useState<Medida>("neto");
  const [verTabla, setVerTabla] = useState(false);

  return (
    <section className="mb-8 rounded-lg border border-slate-200 bg-white p-4">
      <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-lg font-semibold text-slate-700">
          Ventas por servicio {periodo === "dia" ? "por día" : "por mes"}
        </h2>
        <div className="flex items-center gap-2">
          <div className="flex overflow-hidden rounded-md border border-slate-300 text-sm">
            {MEDIDAS.map((m) => (
              <button
                key={m.medida}
                type="button"
                onClick={() => setMedida(m.medida)}
                className={`px-3 py-1 ${
                  medida === m.medida ? "bg-sky-700 text-white" : "bg-white text-slate-700 hover:bg-slate-50"
                }`}
              >
                {m.titulo}
              </button>
            ))}
          </div>
          <button
            type="button"
            onClick={() => setVerTabla((v) => !v)}
            className="rounded-md border border-slate-300 px-3 py-1 text-sm text-slate-700 hover:bg-slate-50"
          >
            {verTabla ? "Ver gráfico" : "Ver tabla"}
          </button>
        </div>
      </div>

      {consulta.isError ? (
        <EmptyState mensaje={`No se pudieron calcular las ventas por servicio: ${consulta.error.message}`} />
      ) : !consulta.data ? (
        <p className="text-sm text-slate-500">Calculando…</p>
      ) : consulta.data.servicios.length === 0 ? (
        <EmptyState mensaje="No hay ventas en el rango." />
      ) : (
        <>
          <Resumen servicios={consulta.data.servicios} total={consulta.data.total} />
          {verTabla ? (
            <Tabla
              periodos={consulta.data.periodos}
              servicios={consulta.data.servicios}
              total={consulta.data.total}
              medida={medida}
            />
          ) : (
            <Grafico
              periodos={consulta.data.periodos}
              servicios={consulta.data.servicios}
              medida={medida}
              etiqueta={etiquetaEje(periodo)}
            />
          )}
        </>
      )}
    </section>
  );
}

function Resumen({ servicios, total }: { servicios: PorServicio<VentasServicio>[]; total: VentasServicio }) {
  return (
    <div className="mb-4 flex flex-wrap gap-3">
      {servicios.map((s, i) => (
        <div key={s.servicio_id} className="min-w-40 rounded-md border border-slate-200 px-3 py-2">
          <div className="flex items-center gap-2 text-xs text-slate-500">
            <span className="inline-block h-2.5 w-2.5 rounded-sm" style={{ background: colorSerie(i) }} />
            {s.nombre}
          </div>
          <div className="font-semibold tabular-nums text-slate-800">{formatearMonto(s.neto)}</div>
          <div className="text-xs tabular-nums text-slate-500">
            {s.personas.toLocaleString("es-CL")} personas
          </div>
        </div>
      ))}
      <div className="min-w-40 rounded-md border border-sky-200 bg-sky-50 px-3 py-2">
        <div className="text-xs text-slate-500">Total</div>
        <div className="font-semibold tabular-nums text-slate-800">{formatearMonto(total.neto)}</div>
        <div className="text-xs tabular-nums text-slate-500">{total.personas.toLocaleString("es-CL")} personas</div>
      </div>
    </div>
  );
}

function Grafico({
  periodos,
  servicios,
  medida,
  etiqueta,
}: {
  periodos: PeriodoPorServicio<VentasServicio>[];
  servicios: PorServicio<VentasServicio>[];
  medida: Medida;
  etiqueta: (p: string) => string;
}) {
  // Una fila por bucket, una columna por servicio (`s<id>`).
  const datos = periodos.map((p) => ({
    periodo: p.periodo,
    ...Object.fromEntries(p.servicios.map((s) => [`s${s.servicio_id}`, s[medida]])),
  }));
  return (
    <div className="h-80">
      <ResponsiveContainer width="100%" height="100%">
        <BarChart data={datos} margin={{ top: 8, right: 8, bottom: 0, left: 8 }}>
          <CartesianGrid vertical={false} stroke="#e2e8f0" />
          <XAxis dataKey="periodo" tickFormatter={etiqueta} axisLine={{ stroke: "#cbd5e1" }} {...EJE} />
          <YAxis
            tickFormatter={medida === "neto" ? montoCorto : (v: number) => v.toLocaleString("es-CL")}
            allowDecimals={false}
            axisLine={false}
            width={72}
            {...EJE}
          />
          <Tooltip
            formatter={(valor, nombre) => [formatear(medida, Number(valor)), nombre]}
            labelFormatter={(p) => etiquetaPeriodo(String(p))}
            cursor={{ fill: "#f1f5f9" }}
          />
          <Legend wrapperStyle={{ fontSize: 12, color: "#334155" }} />
          {servicios.map((s, i) => (
            <Bar
              key={s.servicio_id}
              dataKey={`s${s.servicio_id}`}
              name={s.nombre}
              stackId="servicios"
              fill={colorSerie(i)}
              stroke="#ffffff"
              strokeWidth={1}
              maxBarSize={32}
            />
          ))}
        </BarChart>
      </ResponsiveContainer>
    </div>
  );
}

const CIFRA = "px-3 py-2 text-right tabular-nums";

function Tabla({
  periodos,
  servicios,
  total,
  medida,
}: {
  periodos: PeriodoPorServicio<VentasServicio>[];
  servicios: PorServicio<VentasServicio>[];
  total: VentasServicio;
  medida: Medida;
}) {
  return (
    <div className="max-h-96 overflow-auto">
      <table className="w-full text-sm">
        <thead className="sticky top-0 bg-slate-100 text-slate-600">
          <tr>
            <th className="px-3 py-2 text-left font-medium">Período</th>
            {servicios.map((s) => (
              <th key={s.servicio_id} className="px-3 py-2 text-right font-medium">
                {s.nombre}
              </th>
            ))}
            <th className="px-3 py-2 text-right font-medium">Total</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-slate-100">
          {periodos.map((p) => (
            <tr key={p.periodo}>
              <td className="px-3 py-2">{etiquetaPeriodo(p.periodo)}</td>
              {p.servicios.map((s) => (
                <td key={s.servicio_id} className={CIFRA}>
                  {formatear(medida, s[medida])}
                </td>
              ))}
              <td className={`${CIFRA} font-medium`}>{formatear(medida, p[medida])}</td>
            </tr>
          ))}
        </tbody>
        <tfoot className="border-t border-slate-200 bg-slate-50 font-semibold">
          <tr>
            <td className="px-3 py-2">Total</td>
            {servicios.map((s) => (
              <td key={s.servicio_id} className={CIFRA}>
                {formatear(medida, s[medida])}
              </td>
            ))}
            <td className={CIFRA}>{formatear(medida, total[medida])}</td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
