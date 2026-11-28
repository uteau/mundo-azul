import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function DiaPage() {
  return (
    <>
      <PageHeader titulo="Día" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
