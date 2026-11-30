import { NavLink, Outlet } from "react-router-dom";
import { secciones } from "./secciones";
import { BackupStatus } from "./features/respaldo/BackupStatus";
import { ClosingOverlay } from "./features/respaldo/ClosingOverlay";

/** Marco de la app: barra lateral con las secciones y el contenido a la derecha. */
export function Layout() {
  return (
    <div className="flex h-screen bg-slate-50 text-slate-800">
      <nav className="flex w-56 shrink-0 flex-col bg-sky-900 text-sky-50">
        <div className="px-5 py-6 text-xl font-bold tracking-tight">Mundo Azul</div>
        <ul className="flex flex-1 flex-col gap-1 px-3">
          {secciones.map((s) => (
            <li key={s.ruta}>
              <NavLink
                to={s.ruta}
                className={({ isActive }) =>
                  `block rounded-md px-3 py-2 text-sm ${
                    isActive ? "bg-sky-700 font-semibold text-white" : "hover:bg-sky-800"
                  }`
                }
              >
                {s.titulo}
              </NavLink>
            </li>
          ))}
        </ul>
        <BackupStatus />
      </nav>
      <main className="flex-1 overflow-y-auto p-8">
        <Outlet />
      </main>
      <ClosingOverlay />
    </div>
  );
}
