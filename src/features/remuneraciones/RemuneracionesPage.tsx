import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function RemuneracionesPage() {
  return (
    <>
      <PageHeader titulo="Remuneraciones" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
