// Cuadre por servicio (RN-20): personas que bucearon contra asignadas.
import type { CuadreServicio } from "./api";

/** Texto del descuadre de un servicio, o `null` si cuadra. */
export function textoDescuadre(c: CuadreServicio): string | null {
  if (c.diferencia > 0) return `sobran ${c.diferencia} asignadas`;
  if (c.diferencia < 0) return `faltan ${-c.diferencia} por asignar`;
  return null;
}

export function CuadreServicios({ cuadre }: { cuadre: CuadreServicio[] }) {
  if (cuadre.length === 0) {
    return <p className="text-sm text-slate-500">Sin ventas ni asignaciones en el día.</p>;
  }
  const descuadrado = cuadre.some((c) => c.diferencia !== 0);
  return (
    <div>
      <ul className="space-y-1 text-sm">
        {cuadre.map((c) => {
          const aviso = textoDescuadre(c);
          return (
            <li
              key={c.servicio_id}
              className={`flex items-baseline justify-between gap-3 rounded-md px-3 py-1.5 ${
                aviso ? "bg-amber-50 text-amber-900" : "text-slate-700"
              }`}
            >
              <span className="font-medium">{c.servicio_nombre}</span>
              <span className="tabular-nums">
                bucearon {c.bucearon} / asignadas {c.asignadas}
                {aviso && <span className="ml-2 font-semibold">({aviso})</span>}
              </span>
            </li>
          );
        })}
      </ul>
      <p className={`mt-2 text-xs ${descuadrado ? "text-amber-700" : "text-emerald-700"}`}>
        {descuadrado ? "El día está descuadrado. Se puede guardar igual." : "El día cuadra."}
      </p>
    </div>
  );
}
