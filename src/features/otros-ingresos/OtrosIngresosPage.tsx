import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function OtrosIngresosPage() {
  return (
    <>
      <PageHeader titulo="Otros ingresos" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
