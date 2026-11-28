import { createHashRouter, Navigate } from "react-router-dom";
import { Layout } from "./App";
import { BonosPage } from "./features/personal/BonosPage";
import { secciones } from "./secciones";

// Rutas hijas de una sección (por ejemplo, /personal/bonos) se agregan aquí,
// después de las secciones, sin cambiar la barra lateral.
export const router = createHashRouter([
  {
    path: "/",
    element: <Layout />,
    children: [
      { index: true, element: <Navigate to="/dia" replace /> },
      ...secciones.map((s) => ({ path: s.ruta, element: s.pagina })),
      { path: "/personal/bonos", element: <BonosPage /> },
    ],
  },
]);
