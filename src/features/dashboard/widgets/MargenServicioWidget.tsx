// Margen por servicio y período (RF-32, RN-40): ventas netas del servicio,
// con el descuento repartido, menos las comisiones de sus asignaciones. El
// dueño aporta comisión 0 y el abono retenido no entra.
import { useState } from "react";
import { Bar, BarChart, CartesianGrid, Legend, ReferenceLine, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { EmptyState } from "../../../components/EmptyState";
import { formatearMonto } from "../../../lib/format";
import { useDashMargenServicio, type MargenServicio, type PeriodoPorServicio, type PorServicio } from "../api";
import type { Filtros } from "../FiltrosBar";
import { colorSerie, EJE, etiquetaEje, etiquetaPeriodo, montoCorto } from "./graficos";

export function MargenServicioWidget({ filtros }: { filtros: Filtros }) {
  const { rango, periodo, seleccion } = filtros;
  const consulta = useDashMargenServicio(rango.desde, rango.hasta, periodo, seleccion.servicios ?? []);
  const [verPeriodos, setVerPeriodos] = useState(false);

  return (
    <section className="mb-8 rounded-lg border border-slate-200 bg-white p-4">
      <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
        <h2 className="text-lg font-semibold text-slate-700">Margen por servicio</h2>
        <button
          type="button"
          onClick={() => setVerPeriodos((v) => !v)}
          className="rounded-md border border-slate-300 px-3 py-1 text-sm text-slate-700 hover:bg-slate-50"
        >
          {verPeriodos ? "Ver total del rango" : periodo === "dia" ? "Ver por día" : "Ver por mes"}
        </button>
      </div>

      {consulta.isError ? (
        <EmptyState mensaje={`No se pudo calcular el margen por servicio: ${consulta.error.message}`} />
      ) : !consulta.data ? (
        <p className="text-sm text-slate-500">Calculando…</p>
      ) : consulta.data.servicios.length === 0 ? (
        <EmptyState mensaje="No hay ventas ni comisiones en el rango." />
      ) : verPeriodos ? (
        <GraficoPeriodos
          periodos={consulta.data.periodos}
          servicios={consulta.data.servicios}
          etiqueta={etiquetaEje(periodo)}
        />
      ) : (
        <Totales servicios={consulta.data.servicios} total={consulta.data.total} />
      )}
      <p className="mt-2 text-xs text-slate-500">
        Margen = ventas netas del servicio (con el descuento de cada venta repartido) − comisiones del servicio. El
        abono retenido no entra.
      </p>
    </section>
  );
}

const CIFRA = "px-3 py-2 text-right tabular-nums";

/** Margen sobre el neto, en %; sin neto no hay porcentaje. */
const porcentaje = (m: MargenServicio) =>
  m.neto === 0 ? "—" : `${((m.margen / m.neto) * 100).toLocaleString("es-CL", { maximumFractionDigits: 1 })} %`;

function Totales({ servicios, total }: { servicios: PorServicio<MargenServicio>[]; total: MargenServicio }) {
  return (
    <div className="grid gap-4 lg:grid-cols-2">
      <div className="h-64">
        <ResponsiveContainer width="100%" height="100%">
          <BarChart data={servicios} layout="vertical" margin={{ top: 8, right: 16, bottom: 0, left: 8 }}>
            <CartesianGrid horizontal={false} stroke="#e2e8f0" />
            <XAxis type="number" tickFormatter={montoCorto} axisLine={false} {...EJE} />
            <YAxis type="category" dataKey="nombre" width={128} axisLine={{ stroke: "#cbd5e1" }} {...EJE} />
            <ReferenceLine x={0} stroke="#94a3b8" />
            <Tooltip formatter={(valor, nombre) => [formatearMonto(Number(valor)), nombre]} cursor={{ fill: "#f1f5f9" }} />
            <Legend wrapperStyle={{ fontSize: 12, color: "#334155" }} />
            <Bar dataKey="neto" name="Ventas netas" fill={colorSerie(0)} maxBarSize={14} />
            <Bar dataKey="comisiones" name="Comisiones" fill={colorSerie(3)} maxBarSize={14} />
            <Bar dataKey="margen" name="Margen" fill={colorSerie(2)} maxBarSize={14} />
          </BarChart>
        </ResponsiveContainer>
      </div>
      <div className="overflow-auto">
        <table className="w-full text-sm">
          <thead className="bg-slate-100 text-slate-600">
            <tr>
              <th className="px-3 py-2 text-left font-medium">Servicio</th>
              <th className="px-3 py-2 text-right font-medium">Ventas netas</th>
              <th className="px-3 py-2 text-right font-medium">Comisiones</th>
              <th className="px-3 py-2 text-right font-medium">Margen</th>
              <th className="px-3 py-2 text-right font-medium">% del neto</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {servicios.map((s) => (
              <tr key={s.servicio_id}>
                <td className="px-3 py-2">{s.nombre}</td>
                <td className={CIFRA}>{formatearMonto(s.neto)}</td>
                <td className={CIFRA}>{formatearMonto(s.comisiones)}</td>
                <td className={`${CIFRA} ${s.margen < 0 ? "text-red-700" : ""}`}>{formatearMonto(s.margen)}</td>
                <td className={CIFRA}>{porcentaje(s)}</td>
              </tr>
            ))}
          </tbody>
          <tfoot className="border-t border-slate-200 bg-slate-50 font-semibold">
            <tr>
              <td className="px-3 py-2">Total</td>
              <td className={CIFRA}>{formatearMonto(total.neto)}</td>
              <td className={CIFRA}>{formatearMonto(total.comisiones)}</td>
              <td className={`${CIFRA} ${total.margen < 0 ? "text-red-700" : ""}`}>{formatearMonto(total.margen)}</td>
              <td className={CIFRA}>{porcentaje(total)}</td>
            </tr>
          </tfoot>
        </table>
      </div>
    </div>
  );
}

function GraficoPeriodos({
  periodos,
  servicios,
  etiqueta,
}: {
  periodos: PeriodoPorServicio<MargenServicio>[];
  servicios: PorServicio<MargenServicio>[];
  etiqueta: (p: string) => string;
}) {
  // Barras agrupadas (no apiladas): el margen de un servicio puede ser negativo.
  const datos = periodos.map((p) => ({
    periodo: p.periodo,
    ...Object.fromEntries(p.servicios.map((s) => [`s${s.servicio_id}`, s.margen])),
  }));
  return (
    <div className="h-80">
      <ResponsiveContainer width="100%" height="100%">
        <BarChart data={datos} margin={{ top: 8, right: 8, bottom: 0, left: 8 }} barGap={1}>
          <CartesianGrid vertical={false} stroke="#e2e8f0" />
          <XAxis dataKey="periodo" tickFormatter={etiqueta} axisLine={{ stroke: "#cbd5e1" }} {...EJE} />
          <YAxis tickFormatter={montoCorto} axisLine={false} width={72} {...EJE} />
          <ReferenceLine y={0} stroke="#94a3b8" />
          <Tooltip
            formatter={(valor, nombre) => [formatearMonto(Number(valor)), nombre]}
            labelFormatter={(p) => etiquetaPeriodo(String(p))}
            cursor={{ fill: "#f1f5f9" }}
          />
          <Legend wrapperStyle={{ fontSize: 12, color: "#334155" }} />
          {servicios.map((s, i) => (
            <Bar key={s.servicio_id} dataKey={`s${s.servicio_id}`} name={s.nombre} fill={colorSerie(i)} maxBarSize={18} />
          ))}
        </BarChart>
      </ResponsiveContainer>
    </div>
  );
}
