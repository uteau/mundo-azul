import { formatearMonto } from "../lib/format";

interface Props {
  valor: number | null;
  onChange: (valor: number | null) => void;
  id?: string;
  className?: string;
  "aria-label"?: string;
}

/** Monto en pesos enteros: acepta solo dígitos y muestra `$ 45.000` (§6.4). */
export function MoneyInput({ valor, onChange, id, className = "", ...resto }: Props) {
  return (
    <input
      id={id}
      inputMode="numeric"
      aria-label={resto["aria-label"]}
      value={valor === null ? "" : formatearMonto(valor)}
      placeholder="$ 0"
      onChange={(e) => {
        const digitos = e.target.value.replace(/\D/g, "");
        onChange(digitos === "" ? null : Number(digitos));
      }}
      className={`rounded-md border border-slate-300 px-3 py-2 text-right text-sm tabular-nums ${className}`}
    />
  );
}
