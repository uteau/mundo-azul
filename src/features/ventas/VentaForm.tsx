// Formulario de venta con ítems dinámicos y resumen en vivo (RF-10, RF-11).
//
// Puntos de extensión: `ItemBorrador`/`VentaBorrador` guardan lo que se edita,
// `aInput` lo traduce al `VentaInput` del backend y `FilaItem` dibuja un ítem.
// Un campo nuevo se agrega en esos tres lugares (o, si es de la venta, en el
// bloque bajo la tabla, como el descuento); el resumen y los precios salen
// siempre de `venta_calcular`.
import { useEffect, useMemo, useRef, useState } from "react";
import { CreatableSelect } from "../../components/CreatableSelect";
import { DateInput } from "../../components/DateInput";
import { MoneyInput } from "../../components/MoneyInput";
import { formatearFecha, formatearMonto, hoyISO } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import type { FechaISO } from "../../lib/types";
import { useServicios, type Servicio } from "../servicios/api";
import {
  useMotivos,
  useMotivosAcciones,
  useVentaCalculo,
  useVentaGuardar,
  type Venta,
  type VentaInput,
  type VentaItem,
} from "./api";
import { VentaResumen } from "./VentaResumen";

export interface ItemBorrador {
  /** Identifica la fila en React; no es el id del ítem en la base. */
  clave: number;
  servicio_id: number | null;
  cantidad: number | null;
  /** Vacío cuenta como 0. */
  inasistencias: number | null;
  /** `null`: el abono propuesto por el backend (RN-07); un número: el editado. */
  abono_retenido: number | null;
}

export interface VentaBorrador {
  id: number | null;
  fecha: FechaISO | null;
  nota: string;
  items: ItemBorrador[];
  /** Pesos; vacío cuenta como 0. */
  descuento: number | null;
  /** Ayuda para proponer el descuento (RN-13); no se guarda. */
  porcentaje: string;
  motivo_descuento_id: number | null;
}

let siguienteClave = 1;
const itemVacio = (): ItemBorrador => ({
  clave: siguienteClave++,
  servicio_id: null,
  cantidad: 1,
  inasistencias: 0,
  abono_retenido: null,
});

function borradorDesde(venta: Venta | null, fechaInicial: FechaISO): VentaBorrador {
  const sinDescuento = { descuento: 0, porcentaje: "", motivo_descuento_id: null };
  if (!venta) return { id: null, fecha: fechaInicial, nota: "", items: [itemVacio()], ...sinDescuento };
  return {
    id: venta.id,
    fecha: venta.fecha,
    nota: venta.nota ?? "",
    descuento: venta.descuento,
    porcentaje: "",
    motivo_descuento_id: venta.motivo_descuento_id,
    items: venta.items.map((i) => ({
      clave: siguienteClave++,
      servicio_id: i.servicio_id,
      cantidad: i.cantidad,
      inasistencias: i.inasistencias,
      // Al editar se conserva el abono guardado hasta que cambien las inasistencias.
      abono_retenido: i.inasistencias > 0 ? i.abono_retenido : null,
    })),
  };
}

/** El `VentaInput` del borrador, o `null` si aún falta algo por completar. */
function aInput(b: VentaBorrador): VentaInput | null {
  if (b.fecha === null || b.items.length === 0) return null;
  const items = [];
  for (const i of b.items) {
    if (i.servicio_id === null || i.cantidad === null) return null;
    const inasistencias = i.inasistencias ?? 0;
    items.push({
      servicio_id: i.servicio_id,
      cantidad: i.cantidad,
      inasistencias,
      abono_retenido: inasistencias > 0 ? i.abono_retenido : null,
    });
  }
  const nota = b.nota.trim();
  const descuento = b.descuento ?? 0;
  return {
    id: b.id,
    fecha: b.fecha,
    nota: nota === "" ? null : nota,
    items,
    descuento,
    // Sin descuento no viaja motivo (RN-14); el elegido queda en el borrador.
    motivo_descuento_id: descuento > 0 ? b.motivo_descuento_id : null,
  };
}

interface Props {
  /** Venta a editar, o `null` para una nueva. */
  venta: Venta | null;
  /** Fecha propuesta para una venta nueva; por defecto, hoy. */
  fechaInicial?: FechaISO;
  onCerrar: () => void;
}

export function VentaForm({ venta, fechaInicial = hoyISO(), onCerrar }: Props) {
  const [borrador, setBorrador] = useState(() => borradorDesde(venta, fechaInicial));
  const [enfocar, setEnfocar] = useState<number | null>(venta ? null : borrador.items[0].clave);
  const { data: todos } = useServicios(true);
  const guardar = useVentaGuardar();
  const motivos = useMotivos();
  const accionesMotivo = useMotivosAcciones();

  // RN-44: se ofrecen los activos y, al editar, los que ya estaban en la venta.
  const servicios = useMemo(() => {
    const propios = new Set(venta?.items.map((i) => i.servicio_id));
    return (todos ?? []).filter((s) => s.activo || propios.has(s.id));
  }, [todos, venta]);

  const input = aInput(borrador);
  const { calculo, error } = useVentaCalculo(input);
  // Último bruto calculado: la ayuda de % lo usa aunque el borrador actual no sea válido.
  const ultimoBruto = useRef(0);
  if (calculo) ultimoBruto.current = calculo.montos.bruto;
  const cambioDeFecha = venta !== null && borrador.fecha !== null && borrador.fecha !== venta.fecha;

  useEffect(() => {
    if (enfocar === null) return;
    document.getElementById(`venta-servicio-${enfocar}`)?.focus();
    setEnfocar(null);
  }, [enfocar]);

  const cambiarItem = (clave: number, cambio: Partial<ItemBorrador>) =>
    setBorrador((b) => ({ ...b, items: b.items.map((i) => (i.clave === clave ? { ...i, ...cambio } : i)) }));

  function agregarItem() {
    const nuevo = itemVacio();
    setBorrador((b) => ({ ...b, items: [...b.items, nuevo] }));
    setEnfocar(nuevo.clave);
  }

  function quitarItem(clave: number) {
    setBorrador((b) => ({ ...b, items: b.items.filter((i) => i.clave !== clave) }));
  }

  async function enviar() {
    if (!input) return;
    try {
      await guardar.mutateAsync(input);
      mostrarToast(venta ? "Venta actualizada." : "Venta registrada.", "exito");
      onCerrar();
    } catch {
      // El toast global muestra la regla que no se cumple; el borrador queda.
    }
  }

  return (
    <form
      className="mb-6 rounded-lg border border-slate-200 bg-white p-4 shadow-sm"
      aria-label={venta ? "Editar venta" : "Nueva venta"}
      onSubmit={(e) => {
        e.preventDefault();
        void enviar();
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") onCerrar();
        if (e.key === "Enter" && e.ctrlKey) {
          e.preventDefault();
          void enviar();
        }
      }}
    >
      <h2 className="mb-4 text-lg font-semibold text-slate-800">{venta ? "Editar venta" : "Nueva venta"}</h2>
      <div className="flex flex-wrap gap-6">
        <div className="min-w-0 flex-1 space-y-4">
          <label className="flex w-fit flex-col gap-1 text-xs text-slate-500">
            Fecha de la actividad
            <DateInput
              valor={borrador.fecha}
              onChange={(fecha) => setBorrador((b) => ({ ...b, fecha }))}
              className="text-slate-800"
            />
          </label>
          {cambioDeFecha && (
            <p className="rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-800" role="status">
              Cambiaste la fecha: al guardar, todos los servicios toman el precio vigente al{" "}
              {formatearFecha(borrador.fecha!)}, no el que tenían.
            </p>
          )}

          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-slate-200 text-left text-xs text-slate-500">
                <th className="py-2 font-medium">Servicio</th>
                <th className="py-2 font-medium">Personas</th>
                <th className="py-2 font-medium">Inasistencias</th>
                <th className="py-2 text-right font-medium">Precio unitario</th>
                <th className="py-2 text-right font-medium">Subtotal</th>
                <th className="py-2 text-right font-medium">Abono retenido</th>
                <th className="py-2" />
              </tr>
            </thead>
            <tbody>
              {borrador.items.map((item) => (
                <FilaItem
                  key={item.clave}
                  item={item}
                  servicios={servicios}
                  usados={borrador.items.filter((i) => i.clave !== item.clave).map((i) => i.servicio_id)}
                  calculado={calculo?.items.find((c) => c.servicio_id === item.servicio_id)}
                  puedeQuitar={borrador.items.length > 1}
                  onCambiar={(cambio) => cambiarItem(item.clave, cambio)}
                  onQuitar={() => quitarItem(item.clave)}
                />
              ))}
            </tbody>
          </table>
          <button
            type="button"
            onClick={agregarItem}
            className="rounded-md border border-slate-300 px-3 py-1.5 text-sm hover:bg-slate-50"
          >
            + Agregar servicio
          </button>

          <div className="flex flex-wrap items-end gap-4">
            <label className="flex flex-col gap-1 text-xs text-slate-500">
              Descuento (%)
              <input
                aria-label="Porcentaje de descuento"
                inputMode="decimal"
                value={borrador.porcentaje}
                placeholder="0"
                onChange={(e) => {
                  const porcentaje = e.target.value.replace(/[^\d.,]/g, "");
                  const n = Number(porcentaje.replace(",", "."));
                  setBorrador((b) => ({
                    ...b,
                    porcentaje,
                    // Propone el monto; el administrador lo puede ajustar después.
                    descuento: Number.isFinite(n) ? Math.round((ultimoBruto.current * n) / 100) : b.descuento,
                  }));
                }}
                onFocus={(e) => e.target.select()}
                className="w-20 rounded-md border border-slate-300 px-2 py-2 text-right text-sm tabular-nums text-slate-800"
              />
            </label>
            <label className="flex flex-col gap-1 text-xs text-slate-500">
              Descuento ($)
              <MoneyInput
                aria-label="Descuento"
                valor={borrador.descuento}
                onChange={(descuento) => setBorrador((b) => ({ ...b, descuento, porcentaje: "" }))}
                className="w-32 text-slate-800"
              />
            </label>
            {(borrador.descuento ?? 0) > 0 && (
              <label className="flex min-w-56 flex-1 flex-col gap-1 text-xs text-slate-500" htmlFor="venta-motivo">
                Motivo del descuento
                <CreatableSelect
                  id="venta-motivo"
                  opciones={motivos.data ?? []}
                  value={borrador.motivo_descuento_id}
                  onChange={(motivo_descuento_id) => setBorrador((b) => ({ ...b, motivo_descuento_id }))}
                  onCrear={accionesMotivo.crear}
                  conservar={venta?.motivo_descuento_id ?? null}
                  invalido={borrador.motivo_descuento_id === null}
                />
              </label>
            )}
          </div>
          <p className="-mt-2 text-xs text-slate-500">
            El descuento rebaja lo que pagan quienes bucearon, no el abono retenido.
          </p>

          <label className="flex flex-col gap-1 text-xs text-slate-500">
            Nota (opcional)
            <input
              value={borrador.nota}
              onChange={(e) => setBorrador((b) => ({ ...b, nota: e.target.value }))}
              className="rounded-md border border-slate-300 px-3 py-2 text-sm text-slate-800"
            />
          </label>
        </div>

        <div className="w-64 space-y-3">
          <VentaResumen montos={calculo?.montos ?? null} error={error} />
          <div className="flex gap-2">
            <button
              type="submit"
              disabled={!input || guardar.isPending}
              className="flex-1 rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800 disabled:opacity-50"
            >
              Guardar
            </button>
            <button
              type="button"
              onClick={onCerrar}
              className="rounded-md border border-slate-300 px-4 py-2 text-sm hover:bg-slate-50"
            >
              Cancelar
            </button>
          </div>
          <p className="text-xs text-slate-500">Enter o Ctrl+Enter guarda · Esc cancela</p>
        </div>
      </div>
    </form>
  );
}

interface FilaProps {
  item: ItemBorrador;
  servicios: Servicio[];
  /** Servicios elegidos en otras filas: no se repiten (RN-02). */
  usados: (number | null)[];
  /** El ítem tal como lo calculó el backend, con su precio. */
  calculado: VentaItem | undefined;
  puedeQuitar: boolean;
  onCambiar: (cambio: Partial<ItemBorrador>) => void;
  onQuitar: () => void;
}

function FilaItem({ item, servicios, usados, calculado, puedeQuitar, onCambiar, onQuitar }: FilaProps) {
  return (
    <tr className="border-b border-slate-100">
      <td className="py-2 pr-2">
        <select
          id={`venta-servicio-${item.clave}`}
          aria-label="Servicio"
          value={item.servicio_id ?? ""}
          onChange={(e) => onCambiar({ servicio_id: e.target.value === "" ? null : Number(e.target.value) })}
          className="w-full rounded-md border border-slate-300 px-2 py-2 text-sm"
        >
          <option value="">Elige un servicio…</option>
          {servicios.map((s) => (
            <option key={s.id} value={s.id} disabled={usados.includes(s.id)}>
              {s.nombre}
              {s.activo ? "" : " (inactivo)"}
            </option>
          ))}
        </select>
      </td>
      <td className="py-2 pr-2">
        <input
          aria-label="Personas"
          inputMode="numeric"
          value={item.cantidad ?? ""}
          onChange={(e) => {
            const digitos = e.target.value.replace(/\D/g, "");
            onCambiar({ cantidad: digitos === "" ? null : Number(digitos) });
          }}
          onFocus={(e) => e.target.select()}
          className="w-20 rounded-md border border-slate-300 px-2 py-2 text-right text-sm tabular-nums"
        />
      </td>
      <td className="py-2 pr-2">
        <input
          aria-label="Inasistencias"
          inputMode="numeric"
          value={item.inasistencias ?? ""}
          onChange={(e) => {
            const digitos = e.target.value.replace(/\D/g, "");
            // Cambiar las inasistencias vuelve a proponer el abono.
            onCambiar({ inasistencias: digitos === "" ? null : Number(digitos), abono_retenido: null });
          }}
          onFocus={(e) => e.target.select()}
          className="w-20 rounded-md border border-slate-300 px-2 py-2 text-right text-sm tabular-nums"
        />
      </td>
      {/* RN-03: el precio lo fija el catálogo a la fecha; no se edita. */}
      <td className="py-2 text-right tabular-nums text-slate-600">
        {calculado ? formatearMonto(calculado.precio_unitario) : "—"}
      </td>
      <td className="py-2 text-right tabular-nums">{calculado ? formatearMonto(calculado.bruto) : "—"}</td>
      {/* RN-07: con inasistencias se propone el 50 %; vaciar el campo vuelve a la propuesta. */}
      <td className="py-2 pl-2 text-right">
        {(item.inasistencias ?? 0) > 0 ? (
          <MoneyInput
            aria-label="Abono retenido"
            valor={item.abono_retenido ?? calculado?.abono_retenido ?? null}
            onChange={(abono_retenido) => onCambiar({ abono_retenido })}
            className="w-28"
          />
        ) : (
          <span className="text-slate-400">—</span>
        )}
      </td>
      <td className="py-2 pl-2 text-right">
        {puedeQuitar && (
          <button
            type="button"
            onClick={onQuitar}
            aria-label="Quitar servicio"
            className="px-2 text-red-600 hover:underline"
          >
            ×
          </button>
        )}
      </td>
    </tr>
  );
}
