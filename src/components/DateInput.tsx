import { useEffect, useState } from "react";
import { formatearFecha, parsearFecha } from "../lib/format";
import type { FechaISO } from "../lib/types";

interface Props {
  /** Fecha ISO, o `null` si lo escrito aún no es una fecha válida. */
  valor: FechaISO | null;
  onChange: (valor: FechaISO | null) => void;
  id?: string;
  className?: string;
  "aria-label"?: string;
}

/** Fecha escrita como `dd-mm-aaaa`; entrega ISO o `null` mientras no sea válida. */
export function DateInput({ valor, onChange, id, className = "", ...resto }: Props) {
  const [texto, setTexto] = useState(valor ? formatearFecha(valor) : "");

  // Si la fecha cambia desde fuera, mostrarla.
  useEffect(() => {
    // Solo si `valor` cambió desde fuera: no se pisa un texto a medio escribir.
    if (valor !== null && valor !== parsearFecha(texto)) setTexto(formatearFecha(valor));
    if (valor === null && parsearFecha(texto) !== null) setTexto("");
  }, [valor]);

  const invalida = texto.trim() !== "" && parsearFecha(texto) === null;
  return (
    <input
      id={id}
      aria-label={resto["aria-label"]}
      aria-invalid={invalida}
      value={texto}
      placeholder="dd-mm-aaaa"
      onChange={(e) => {
        setTexto(e.target.value);
        onChange(parsearFecha(e.target.value));
      }}
      className={`w-32 rounded-md border px-3 py-2 text-sm tabular-nums ${
        invalida ? "border-red-400 bg-red-50" : "border-slate-300"
      } ${className}`}
    />
  );
}
