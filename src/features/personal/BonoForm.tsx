// Formulario de un bono (RF-09), compartido por la pantalla Día y el listado
// de bonos. El dueño no se ofrece (RN-27); una persona desactivada solo
// aparece si ya era la del bono que se edita (RN-44).
import { useState, type FormEvent, type ReactNode } from "react";
import { DateInput } from "../../components/DateInput";
import { MoneyInput } from "../../components/MoneyInput";
import { AppError } from "../../lib/api";
import { hoyISO } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import type { FechaISO } from "../../lib/types";
import { useBonoGuardar, usePersonal, type Bono } from "./api";

interface Props {
  /** `null`: bono nuevo. */
  bono: Bono | null;
  /** Fecha fija (pantalla Día); sin ella, la fecha se edita en el formulario. */
  fechaFija?: FechaISO;
  onCerrar: () => void;
}

export function BonoForm({ bono, fechaFija, onCerrar }: Props) {
  const personal = usePersonal(null, true);
  const guardar = useBonoGuardar();

  const [personalId, setPersonalId] = useState<number | null>(bono?.personal_id ?? null);
  const [fecha, setFecha] = useState<FechaISO | null>(fechaFija ?? bono?.fecha ?? hoyISO());
  const [monto, setMonto] = useState<number | null>(bono?.monto ?? null);
  const [nota, setNota] = useState(bono?.nota ?? "");
  const [errores, setErrores] = useState<Record<string, string>>({});

  const opciones = (personal.data ?? []).filter(
    (p) => !p.es_dueno && (p.activo || p.id === bono?.personal_id),
  );

  function alGuardar(e: FormEvent) {
    e.preventDefault();
    const locales: Record<string, string> = {};
    if (personalId === null) locales.personal_id = "Elige a quién se le da el bono.";
    if (!fecha) locales.fecha = "Escribe la fecha del bono (dd-mm-aaaa).";
    if (!monto || monto <= 0) locales.monto = "El monto debe ser mayor que cero.";
    setErrores(locales);
    if (Object.keys(locales).length > 0 || personalId === null || !fecha || !monto) return;

    guardar.mutate(
      { id: bono?.id ?? null, personal_id: personalId, fecha, monto, nota: nota.trim() || null },
      {
        onSuccess: () => {
          mostrarToast(bono ? "Bono actualizado." : "Bono registrado.", "exito");
          onCerrar();
        },
        onError: (err) => {
          if (err instanceof AppError && err.field) setErrores({ [err.field]: err.message });
        },
      },
    );
  }

  const borde = (campo: string) => (errores[campo] ? "border-red-500" : "");
  return (
    <form
      onSubmit={alGuardar}
      onKeyDown={(e) => e.key === "Escape" && onCerrar()}
      className="mb-4 rounded-lg border border-slate-200 bg-slate-50 p-4"
    >
      <h3 className="mb-3 font-semibold text-slate-800">{bono ? "Editar bono" : "Nuevo bono"}</h3>
      <div className="flex flex-wrap items-start gap-4">
        <Campo etiqueta="Persona" htmlFor="bono-persona" error={errores.personal_id}>
          <select
            id="bono-persona"
            autoFocus
            value={personalId ?? ""}
            onChange={(e) => setPersonalId(e.target.value ? Number(e.target.value) : null)}
            className={`rounded-md border border-slate-300 bg-white px-3 py-2 text-sm ${borde("personal_id")}`}
          >
            <option value="">Elegir…</option>
            {opciones.map((p) => (
              <option key={p.id} value={p.id}>
                {p.nombre} ({p.rol === "guia" ? "guía" : "trabajador"})
                {p.activo ? "" : " (desactivado)"}
              </option>
            ))}
          </select>
        </Campo>
        {!fechaFija && (
          <Campo etiqueta="Fecha" htmlFor="bono-fecha" error={errores.fecha}>
            <DateInput id="bono-fecha" valor={fecha} onChange={setFecha} className={borde("fecha")} />
          </Campo>
        )}
        <Campo etiqueta="Monto ($)" htmlFor="bono-monto" error={errores.monto}>
          <MoneyInput id="bono-monto" valor={monto} onChange={setMonto} className={`w-36 ${borde("monto")}`} />
        </Campo>
        <div className="min-w-48 flex-1">
          <Campo etiqueta="Nota (opcional)" htmlFor="bono-nota">
            <input
              id="bono-nota"
              value={nota}
              onChange={(e) => setNota(e.target.value)}
              className="w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
            />
          </Campo>
        </div>
      </div>
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={onCerrar}
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm hover:bg-slate-50"
        >
          Cancelar
        </button>
        <button
          type="submit"
          disabled={guardar.isPending}
          className="rounded-md bg-sky-700 px-3 py-2 text-sm font-medium text-white hover:bg-sky-800 disabled:opacity-60"
        >
          Guardar
        </button>
      </div>
    </form>
  );
}

function Campo({
  etiqueta,
  htmlFor,
  error,
  children,
}: {
  etiqueta: string;
  htmlFor: string;
  error?: string;
  children: ReactNode;
}) {
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={htmlFor} className="text-xs font-medium text-slate-600">
        {etiqueta}
      </label>
      {children}
      {error && <p className="text-xs text-red-600">{error}</p>}
    </div>
  );
}
