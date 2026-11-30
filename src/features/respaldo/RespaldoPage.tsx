import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { PageHeader } from "../../components/PageHeader";
import {
  type ConfigRespaldo,
  formatearFechaHora,
  useConfigRespaldo,
  useEstadoRespaldo,
  useGuardarConfigRespaldo,
  useRespaldarAhora,
} from "./api";

export function RespaldoPage() {
  const { data: config } = useConfigRespaldo();
  const { data: estado } = useEstadoRespaldo();
  const respaldar = useRespaldarAhora();

  return (
    <>
      <PageHeader titulo="Respaldo">
        <button
          type="button"
          onClick={() => respaldar.mutate()}
          disabled={respaldar.isPending || !config?.carpeta}
          className="rounded-md bg-sky-700 px-4 py-2 text-sm font-semibold text-white hover:bg-sky-600 disabled:opacity-50"
        >
          {respaldar.isPending ? "Respaldando…" : "Respaldar ahora"}
        </button>
      </PageHeader>

      <div className="flex max-w-3xl flex-col gap-6">
        {/* La clave remonta el formulario cuando llega la configuración guardada. */}
        {config && <FormularioConfig key={JSON.stringify(config)} config={config} />}

        {estado && (
          <section className="rounded-lg border border-slate-200 bg-white p-5 text-sm">
            <h2 className="mb-2 font-semibold">Estado</h2>
            <p>
              Último respaldo exitoso:{" "}
              <strong>{estado.ultimo_ok ? formatearFechaHora(estado.ultimo_ok) : "nunca"}</strong>
            </p>
            {estado.ultimo_error && (
              <p className="mt-2 rounded bg-red-50 p-2 text-red-700">
                El último intento falló el {formatearFechaHora(estado.ultimo_error.fecha)}:{" "}
                {estado.ultimo_error.mensaje}
              </p>
            )}
          </section>
        )}

        <section className="rounded-lg border border-slate-200 bg-white p-5 text-sm">
          <h2 className="mb-2 font-semibold">Restaurar un respaldo</h2>
          <p className="mb-2 text-slate-600">La restauración es manual:</p>
          <ol className="list-decimal space-y-1 pl-5">
            <li>Cierra Mundo Azul.</li>
            <li>
              Abre la carpeta de datos escribiendo <code>%APPDATA%\cl.mundoazul.app</code> en la
              barra de direcciones del Explorador de archivos.
            </li>
            <li>
              Renombra <code>mundoazul.sqlite</code> a <code>mundoazul-anterior.sqlite</code> y
              borra <code>mundoazul.sqlite-wal</code> y <code>mundoazul.sqlite-shm</code> si
              existen.
            </li>
            <li>
              Copia el respaldo elegido (por ejemplo <code>mundoazul-20260315-143005.sqlite</code>)
              a esa carpeta y renómbralo <code>mundoazul.sqlite</code>.
            </li>
            <li>Abre Mundo Azul y revisa que estén los últimos registros.</li>
          </ol>
        </section>
      </div>
    </>
  );
}

function FormularioConfig({ config }: { config: ConfigRespaldo }) {
  const [carpeta, setCarpeta] = useState(config.carpeta ?? "");
  const [maxVersiones, setMaxVersiones] = useState(String(config.max_versiones));
  const guardar = useGuardarConfigRespaldo();

  async function elegirCarpeta() {
    const elegida = await open({
      directory: true,
      multiple: false,
      defaultPath: carpeta || undefined,
      title: "Carpeta de respaldo",
    });
    if (typeof elegida === "string") setCarpeta(elegida);
  }

  return (
    <form
      className="rounded-lg border border-slate-200 bg-white p-5 text-sm"
      onSubmit={(e) => {
        e.preventDefault();
        guardar.mutate({ carpeta, maxVersiones: Number(maxVersiones) });
      }}
    >
      <h2 className="mb-3 font-semibold">Configuración</h2>
      <label className="mb-1 block font-medium" htmlFor="carpeta">
        Carpeta de respaldo (idealmente sincronizada con OneDrive o Google Drive)
      </label>
      <div className="mb-4 flex gap-2">
        <input
          id="carpeta"
          readOnly
          value={carpeta}
          placeholder="Sin carpeta"
          className="flex-1 rounded-md border border-slate-300 bg-slate-50 px-3 py-2"
        />
        <button
          type="button"
          onClick={elegirCarpeta}
          className="rounded-md border border-slate-300 px-3 py-2 hover:bg-slate-100"
        >
          Elegir carpeta…
        </button>
      </div>
      <label className="mb-1 block font-medium" htmlFor="max-versiones">
        Versiones a conservar
      </label>
      <input
        id="max-versiones"
        type="number"
        min={1}
        step={1}
        value={maxVersiones}
        onChange={(e) => setMaxVersiones(e.target.value)}
        className="mb-4 w-32 rounded-md border border-slate-300 px-3 py-2"
      />
      <p className="mb-4 text-slate-500">
        Al respaldar se borran las versiones más antiguas que excedan esta cantidad.
      </p>
      <button
        type="submit"
        disabled={guardar.isPending || !carpeta}
        className="rounded-md bg-sky-700 px-4 py-2 font-semibold text-white hover:bg-sky-600 disabled:opacity-50"
      >
        Guardar
      </button>
    </form>
  );
}
