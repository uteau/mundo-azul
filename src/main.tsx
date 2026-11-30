import React from "react";
import ReactDOM from "react-dom/client";
import { MutationCache, QueryCache, QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider } from "react-router-dom";
import { router } from "./router";
import { Toaster } from "./components/Toast";
import { mensajeDeError } from "./lib/api";
import { mostrarToast } from "./lib/toast";
import "./index.css";

// Todo error de un comando (consulta o mutación) se muestra como toast en
// español; las pantallas no necesitan manejarlo salvo que quieran marcar un campo.
const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: (e) => mostrarToast(mensajeDeError(e)) }),
  mutationCache: new MutationCache({ onError: (e) => mostrarToast(mensajeDeError(e)) }),
  defaultOptions: { queries: { retry: false, refetchOnWindowFocus: false } },
});

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
      <Toaster />
    </QueryClientProvider>
  </React.StrictMode>,
);
