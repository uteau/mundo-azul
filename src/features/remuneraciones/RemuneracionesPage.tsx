import { useState } from "react";
import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";
import { RangoFiltro } from "../../components/RangoFiltro";
import { rangoDeAtajo, type Rango } from "../../lib/dates";
import { formatearFecha, formatearMonto } from "../../lib/format";
import {
  useRemuneracionesGuias,
  useRemuneracionesTrabajadores,
  type RemuneracionGuia,
  type RemuneracionTrabajador,
} from "./api";

const TH = "px-4 py-2 font-medium";
const MONTO = "px-4 py-2 text-right tabular-nums";

export function RemuneracionesPage() {
  const [rango, setRango] = useState<Rango>(() => rangoDeAtajo("este_mes"));
  const guias = useRemuneracionesGuias(rango.desde, rango.hasta);
  const trabajadores = useRemuneracionesTrabajadores(rango.desde, rango.hasta);

  const totalGeneral = (guias.data?.total ?? 0) + (trabajadores.data?.total ?? 0);
  const vacio = guias.data?.guias.length === 0 && trabajadores.data?.trabajadores.length === 0;

  return (
    <>
      <PageHeader titulo="Remuneraciones" />
      <div className="mb-4">
        <RangoFiltro value={rango} onChange={setRango} />
      </div>
      <p className="mb-4 text-xs text-slate-500">
        Es lo que ganó cada persona; el sistema no registra si ya se le pagó.
      </p>

      {vacio ? (
        <EmptyState mensaje="No hay comisiones, días trabajados ni bonos en este rango." />
      ) : (
        <>
          <section className="mb-8">
            <h2 className="mb-2 text-lg font-semibold text-slate-700">Guías</h2>
            {guias.data?.guias.map((g) => <GuiaDetalle key={g.guia_id} guia={g} />)}
            <Total etiqueta="Total guías" monto={guias.data?.total ?? 0} />
          </section>

          <section className="mb-8">
            <h2 className="mb-2 text-lg font-semibold text-slate-700">Trabajadores</h2>
            {trabajadores.data?.trabajadores.map((t) => (
              <TrabajadorDetalle key={t.personal_id} trabajador={t} />
            ))}
            <Total etiqueta="Total trabajadores" monto={trabajadores.data?.total ?? 0} />
          </section>

          <div className="rounded-lg border border-sky-200 bg-sky-50 px-4 py-3">
            <Total etiqueta="Total general" monto={totalGeneral} grande />
          </div>
        </>
      )}
    </>
  );
}

function Total({ etiqueta, monto, grande }: { etiqueta: string; monto: number; grande?: boolean }) {
  return (
    <div className={`flex justify-between ${grande ? "text-lg" : "px-4 text-sm"} font-semibold text-slate-800`}>
      <span>{etiqueta}</span>
      <span className="tabular-nums">{formatearMonto(monto)}</span>
    </div>
  );
}

function GuiaDetalle({ guia }: { guia: RemuneracionGuia }) {
  return (
    <div className="mb-4">
      <h3 className="mb-1 font-medium text-slate-800">
        {guia.nombre}
        {guia.es_dueno && <span className="ml-2 text-xs font-normal text-slate-500">(dueño: sin comisión)</span>}
      </h3>
      <table className="w-full overflow-hidden rounded-lg border border-slate-200 bg-white text-sm">
        <thead className="bg-slate-100 text-left text-slate-600">
          <tr>
            <th className={TH}>Fecha</th>
            <th className={TH}>Servicios (personas × comisión)</th>
            <th className={`${TH} text-right`}>Comisiones</th>
            <th className={`${TH} text-right`}>Bonos</th>
            <th className={`${TH} text-right`}>Total</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-slate-100">
          {guia.dias.map((d) => (
            <tr key={d.fecha}>
              <td className="px-4 py-2">{formatearFecha(d.fecha)}</td>
              <td className="px-4 py-2 text-slate-600">
                {d.servicios
                  .map((s) => `${s.servicio_nombre}: ${s.personas} × ${formatearMonto(s.comision)}`)
                  .join(" · ") || "—"}
              </td>
              <td className={MONTO}>{formatearMonto(d.comisiones)}</td>
              <td className={MONTO}>{formatearMonto(d.bonos)}</td>
              <td className={MONTO}>{formatearMonto(d.total)}</td>
            </tr>
          ))}
        </tbody>
        <tfoot className="border-t border-slate-200 bg-slate-50 font-semibold">
          <tr>
            <td className="px-4 py-2" colSpan={2}>
              Total de {guia.nombre}
            </td>
            <td className={MONTO}>{formatearMonto(guia.comisiones)}</td>
            <td className={MONTO}>{formatearMonto(guia.bonos)}</td>
            <td className={MONTO}>{formatearMonto(guia.total)}</td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}

function TrabajadorDetalle({ trabajador }: { trabajador: RemuneracionTrabajador }) {
  return (
    <div className="mb-4">
      <h3 className="mb-1 font-medium text-slate-800">{trabajador.nombre}</h3>
      <table className="w-full overflow-hidden rounded-lg border border-slate-200 bg-white text-sm">
        <thead className="bg-slate-100 text-left text-slate-600">
          <tr>
            <th className={TH}>Fecha</th>
            <th className={`${TH} text-right`}>Sueldo del día</th>
            <th className={`${TH} text-right`}>Bonos</th>
            <th className={`${TH} text-right`}>Total</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-slate-100">
          {trabajador.dias.map((d) => (
            <tr key={d.fecha}>
              <td className="px-4 py-2">{formatearFecha(d.fecha)}</td>
              <td className={MONTO}>{formatearMonto(d.sueldo)}</td>
              <td className={MONTO}>{formatearMonto(d.bonos)}</td>
              <td className={MONTO}>{formatearMonto(d.total)}</td>
            </tr>
          ))}
        </tbody>
        <tfoot className="border-t border-slate-200 bg-slate-50 font-semibold">
          <tr>
            <td className="px-4 py-2">Total de {trabajador.nombre}</td>
            <td className={MONTO}>{formatearMonto(trabajador.sueldos)}</td>
            <td className={MONTO}>{formatearMonto(trabajador.bonos)}</td>
            <td className={MONTO}>{formatearMonto(trabajador.total)}</td>
          </tr>
        </tfoot>
      </table>
    </div>
  );
}
