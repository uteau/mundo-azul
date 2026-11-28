import { useEffect, useState } from "react";
import { formatearFecha, parsearFecha } from "../lib/format";
import type { FechaISO } from "../lib/types";

interface Props {
  /** Fecha en ISO, o `null` si está vacía. */
  value: FechaISO | null;
  onChange: (fecha: FechaISO | null) => void;
  id?: string;
  invalido?: boolean;
  className?: string;
}

/**
 * Campo de fecha que se escribe y se muestra como `dd-mm-aaaa`. Avisa el
 * cambio en cada edición: la fecha ISO si es válida, `null` si no.
 */
export function FechaInput({ value, onChange, id, invalido = false, className = "" }: Props) {
  const [texto, setTexto] = useState(value ? formatearFecha(value) : "");

  useEffect(() => {
    if ((value ?? null) !== (texto ? parsearFecha(texto) : null)) {
      setTexto(value ? formatearFecha(value) : "");
    }
    // Solo sincroniza cuando cambia el valor desde fuera.
  }, [value]);

  const malo = texto !== "" && parsearFecha(texto) === null;

  return (
    <input
      id={id}
      inputMode="numeric"
      placeholder="dd-mm-aaaa"
      aria-invalid={invalido || malo}
      className={`w-32 rounded-md border px-3 py-2 text-sm ${
        invalido || malo ? "border-red-500" : "border-slate-300"
      } ${className}`}
      value={texto}
      onChange={(e) => {
        const t = e.target.value;
        setTexto(t);
        // Vacía o incompleta: `null`, para no seguir usando la fecha anterior.
        onChange(t.trim() === "" ? null : parsearFecha(t));
      }}
    />
  );
}
