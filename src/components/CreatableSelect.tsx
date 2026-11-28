import { useId, useMemo, useState, type KeyboardEvent } from "react";
import { mensajeDeError } from "../lib/api";
import { mostrarToast } from "../lib/toast";

/**
 * Elemento de un catálogo que se crea al momento (categoría de costo, de otro
 * ingreso, motivo de descuento). Espeja `services::categorias::Categoria`.
 */
export interface ElementoCatalogo {
  id: number;
  nombre: string;
  fija: boolean;
  activa: boolean;
  en_uso: boolean;
}

interface Props {
  opciones: ElementoCatalogo[];
  value: number | null;
  onChange: (id: number | null) => void;
  /** Crea el elemento en el backend y lo devuelve; queda elegido. */
  onCrear: (nombre: string) => Promise<ElementoCatalogo>;
  /**
   * Id que el registro ya tenía al editarlo: se ofrece aunque esté inactivo
   * (RN-44). Los demás inactivos no se ofrecen.
   */
  conservar?: number | null;
  placeholder?: string;
  /** Id del input, para un `<label htmlFor>`. */
  id?: string;
  invalido?: boolean;
}

type Item = { tipo: "elegir"; elemento: ElementoCatalogo } | { tipo: "crear"; nombre: string };

/**
 * Selector con búsqueda que permite crear un elemento nuevo escribiendo su
 * nombre y eligiendo "Crear «…»". Reutilizable para cualquier catálogo.
 */
export function CreatableSelect({
  opciones,
  value,
  onChange,
  onCrear,
  conservar = null,
  placeholder = "Elegir o escribir para crear…",
  id,
  invalido = false,
}: Props) {
  const listaId = useId();
  const [abierto, setAbierto] = useState(false);
  const [texto, setTexto] = useState("");
  const [resaltado, setResaltado] = useState(0);
  const [creando, setCreando] = useState(false);

  const elegido = opciones.find((o) => o.id === value) ?? null;
  const ofrecibles = useMemo(
    () => opciones.filter((o) => o.activa || o.id === conservar),
    [opciones, conservar],
  );

  const items: Item[] = useMemo(() => {
    const t = texto.trim().toLowerCase();
    const filtrados = ofrecibles
      .filter((o) => o.nombre.toLowerCase().includes(t))
      .map((elemento): Item => ({ tipo: "elegir", elemento }));
    const existe = opciones.some((o) => o.nombre.toLowerCase() === t);
    return t && !existe ? [...filtrados, { tipo: "crear", nombre: texto.trim() }] : filtrados;
  }, [texto, ofrecibles, opciones]);

  // Un nombre que ya existe pero está desactivado no se ofrece ni se puede crear.
  const desactivadoIgual = opciones.find(
    (o) => !o.activa && o.id !== conservar && o.nombre.toLowerCase() === texto.trim().toLowerCase(),
  );

  function abrir() {
    setTexto("");
    setResaltado(0);
    setAbierto(true);
  }

  function cerrar() {
    setAbierto(false);
    setTexto("");
  }

  async function activar(item: Item) {
    if (item.tipo === "elegir") {
      onChange(item.elemento.id);
      cerrar();
      return;
    }
    setCreando(true);
    try {
      const nuevo = await onCrear(item.nombre);
      onChange(nuevo.id);
      mostrarToast(`Se creó «${nuevo.nombre}».`, "exito");
      cerrar();
    } catch (e) {
      mostrarToast(mensajeDeError(e));
    } finally {
      setCreando(false);
    }
  }

  function alTeclear(e: KeyboardEvent<HTMLInputElement>) {
    if (!abierto && (e.key === "ArrowDown" || e.key === "Enter")) {
      e.preventDefault();
      abrir();
      return;
    }
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setResaltado((i) => Math.min(i + 1, items.length - 1));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setResaltado((i) => Math.max(i - 1, 0));
    } else if (e.key === "Enter") {
      e.preventDefault();
      const item = items[resaltado];
      if (item && !creando) void activar(item);
    } else if (e.key === "Escape") {
      cerrar();
    }
  }

  const mostrado = abierto ? texto : (elegido?.nombre ?? "");

  return (
    <div className="relative">
      <input
        id={id}
        role="combobox"
        aria-expanded={abierto}
        aria-controls={listaId}
        aria-autocomplete="list"
        aria-invalid={invalido}
        autoComplete="off"
        className={`w-full rounded-md border px-3 py-2 text-sm ${
          invalido ? "border-red-500" : "border-slate-300"
        } ${elegido && !elegido.activa && !abierto ? "text-slate-500 italic" : ""}`}
        placeholder={elegido && abierto ? elegido.nombre : placeholder}
        value={mostrado}
        disabled={creando}
        onFocus={abrir}
        onBlur={cerrar}
        onChange={(e) => {
          setTexto(e.target.value);
          setResaltado(0);
          setAbierto(true);
        }}
        onKeyDown={alTeclear}
      />
      {abierto && (
        <ul
          id={listaId}
          role="listbox"
          className="absolute z-20 mt-1 max-h-60 w-full overflow-y-auto rounded-md border border-slate-200 bg-white py-1 text-sm shadow-lg"
        >
          {items.map((item, i) => (
            <li
              key={item.tipo === "elegir" ? item.elemento.id : "crear"}
              role="option"
              aria-selected={item.tipo === "elegir" && item.elemento.id === value}
              // mousedown en vez de click: se dispara antes del blur del input.
              onMouseDown={(e) => {
                e.preventDefault();
                void activar(item);
              }}
              onMouseEnter={() => setResaltado(i)}
              className={`cursor-pointer px-3 py-1.5 ${i === resaltado ? "bg-sky-100" : ""}`}
            >
              {item.tipo === "elegir" ? (
                <>
                  {item.elemento.nombre}
                  {!item.elemento.activa && <span className="ml-2 text-xs text-slate-500">(fuera de uso)</span>}
                </>
              ) : (
                <span className="font-medium text-sky-700">Crear «{item.nombre}»</span>
              )}
            </li>
          ))}
          {items.length === 0 && (
            <li className="px-3 py-1.5 text-slate-500">
              {desactivadoIgual
                ? `«${desactivadoIgual.nombre}» existe pero está fuera de uso.`
                : "Sin coincidencias. Escriba un nombre y elija «Crear»."}
            </li>
          )}
        </ul>
      )}
    </div>
  );
}
