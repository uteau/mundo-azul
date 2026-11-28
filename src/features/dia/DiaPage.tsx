// Pantalla Día (§6.3): todo lo registrado en una fecha, para cerrar el día.
//
// Cada sección es un componente que recibe `{ dia }` (lo que devuelve
// `dia_obtener`) y se dibuja dentro de `<Seccion>`. Para agregar una sección
// (p. ej. días trabajados y bonos, ticket 08) se agrega su componente a
// `SECCIONES`, en el orden en que debe aparecer.
import { useEffect, useState, type ComponentType, type ReactNode } from "react";
import { DateInput } from "../../components/DateInput";
import { PageHeader } from "../../components/PageHeader";
import { RangoFiltro } from "../../components/RangoFiltro";
import { rangoDeAtajo, type Rango } from "../../lib/dates";
import { formatearFecha, formatearMonto, hoyISO } from "../../lib/format";
import type { FechaISO } from "../../lib/types";
import { VentaForm } from "../ventas/VentaForm";
import type { Venta } from "../ventas/api";
import { AsignacionesEditor } from "./AsignacionesEditor";
import { useDia, useDiasDescuadrados, type Dia } from "./api";
import { textoDescuadre } from "./CuadreServicios";
import { TrabajadoresYBonos } from "./TrabajadoresYBonos";

/** Una sección de la pantalla Día. */
interface DefinicionSeccion {
  titulo: string;
  Componente: ComponentType<{ dia: Dia }>;
}

const SECCIONES: DefinicionSeccion[] = [
  { titulo: "Ventas del día", Componente: VentasDelDia },
  { titulo: "Asignaciones", Componente: AsignacionesDelDia },
  { titulo: "Trabajadores y bonos", Componente: TrabajadoresYBonos },
];

function Seccion({ titulo, children }: { titulo: string; children: ReactNode }) {
  return (
    <section className="mb-6 rounded-lg bg-white p-4 shadow-sm">
      <h2 className="mb-3 text-lg font-semibold text-slate-800">{titulo}</h2>
      {children}
    </section>
  );
}

function sumarDias(fecha: FechaISO, n: number): FechaISO {
  const [a, m, d] = fecha.split("-").map(Number);
  const f = new Date(a, m - 1, d + n);
  return `${f.getFullYear()}-${String(f.getMonth() + 1).padStart(2, "0")}-${String(f.getDate()).padStart(2, "0")}`;
}

export function DiaPage() {
  const [fecha, setFecha] = useState<FechaISO>(hoyISO());
  const { data: dia } = useDia(fecha);
  const esHoy = fecha >= hoyISO();

  return (
    <>
      <PageHeader titulo="Día">
        <button
          type="button"
          aria-label="Día anterior"
          onClick={() => setFecha((f) => sumarDias(f, -1))}
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm hover:bg-slate-50"
        >
          ←
        </button>
        <DateInput valor={fecha} onChange={(f) => f && setFecha(f)} aria-label="Fecha del día" />
        <button
          type="button"
          aria-label="Día siguiente"
          disabled={esHoy}
          onClick={() => setFecha((f) => sumarDias(f, 1))}
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm hover:bg-slate-50 disabled:opacity-40"
        >
          →
        </button>
        {fecha !== hoyISO() && (
          <button
            type="button"
            onClick={() => setFecha(hoyISO())}
            className="rounded-md px-3 py-2 text-sm text-sky-700 hover:bg-sky-50"
          >
            Hoy
          </button>
        )}
      </PageHeader>

      {dia &&
        SECCIONES.map(({ titulo, Componente }) => (
          <Seccion key={titulo} titulo={titulo}>
            {/* `key` por fecha: al cambiar de día, cada sección parte de cero. */}
            <Componente key={dia.fecha} dia={dia} />
          </Seccion>
        ))}

      <Seccion titulo="Días descuadrados">
        <DiasDescuadrados onElegir={setFecha} />
      </Seccion>
    </>
  );
}

const detalle = (v: Venta) =>
  v.items
    .map((i) => `${i.servicio_nombre} × ${i.cantidad}${i.inasistencias > 0 ? ` (${i.inasistencias} inasist.)` : ""}`)
    .join(", ");

function VentasDelDia({ dia }: { dia: Dia }) {
  // `undefined`: sin formulario; `null`: venta nueva; una venta: editarla.
  const [formulario, setFormulario] = useState<Venta | null | undefined>(undefined);

  // Ctrl+N: nueva venta con la fecha del día (§6.4).
  useEffect(() => {
    const alTeclear = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setFormulario(null);
      }
    };
    window.addEventListener("keydown", alTeclear);
    return () => window.removeEventListener("keydown", alTeclear);
  }, []);

  const total = dia.ventas.reduce((s, v) => s + v.montos.ingreso, 0);
  return (
    <>
      {formulario !== undefined && (
        <VentaForm
          key={formulario?.id ?? "nueva"}
          venta={formulario}
          fechaInicial={dia.fecha}
          onCerrar={() => setFormulario(undefined)}
        />
      )}
      {dia.ventas.length === 0 ? (
        <p className="text-sm text-slate-500">No hay ventas el {formatearFecha(dia.fecha)}.</p>
      ) : (
        <table className="w-full text-sm">
          <tbody>
            {dia.ventas.map((v) => (
              <tr key={v.id} className="border-b border-slate-100">
                <td className="py-1.5 pr-4">{detalle(v)}</td>
                <td className="max-w-48 truncate py-1.5 pr-4 text-slate-500" title={v.nota ?? undefined}>
                  {v.nota}
                </td>
                <td className="py-1.5 pr-4 text-right tabular-nums">{formatearMonto(v.montos.ingreso)}</td>
                <td className="py-1.5 text-right">
                  <button type="button" onClick={() => setFormulario(v)} className="px-2 text-sky-700 hover:underline">
                    Editar
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
          <tfoot>
            <tr className="text-xs text-slate-500">
              <td className="py-1.5" colSpan={2}>
                {dia.ventas.length} {dia.ventas.length === 1 ? "venta" : "ventas"}
              </td>
              <td className="py-1.5 pr-4 text-right font-semibold tabular-nums text-slate-700">
                {formatearMonto(total)}
              </td>
              <td />
            </tr>
          </tfoot>
        </table>
      )}
      <button
        type="button"
        onClick={() => setFormulario(null)}
        title="Ctrl+N"
        className="mt-3 rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800"
      >
        Nueva venta
      </button>
    </>
  );
}

function AsignacionesDelDia({ dia }: { dia: Dia }) {
  // `key` por lo guardado: tras guardar, el editor parte de lo que quedó en la
  // base. Editar una venta no lo reinicia (el cuadre en vivo se actualiza).
  return <AsignacionesEditor key={JSON.stringify(dia.asignaciones)} dia={dia} />;
}

function DiasDescuadrados({ onElegir }: { onElegir: (fecha: FechaISO) => void }) {
  const [rango, setRango] = useState<Rango>(() => rangoDeAtajo("este_mes"));
  const { data: dias } = useDiasDescuadrados(rango.desde, rango.hasta);
  return (
    <>
      <div className="mb-3">
        <RangoFiltro value={rango} onChange={setRango} />
      </div>
      {rango.desde === null || rango.hasta === null ? (
        <p className="text-sm text-slate-500">Elige un rango con inicio y fin.</p>
      ) : dias && dias.length === 0 ? (
        <p className="text-sm text-emerald-700">Todos los días del rango cuadran.</p>
      ) : (
        <ul className="space-y-1 text-sm">
          {dias?.map((d) => (
            <li key={d.fecha}>
              <button
                type="button"
                onClick={() => onElegir(d.fecha)}
                className="font-medium text-sky-700 tabular-nums hover:underline"
              >
                {formatearFecha(d.fecha)}
              </button>
              <span className="ml-2 text-slate-600">
                {d.servicios.map((c) => `${c.servicio_nombre}: ${textoDescuadre(c)}`).join(" · ")}
              </span>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
