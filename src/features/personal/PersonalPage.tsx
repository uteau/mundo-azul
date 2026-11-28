import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function PersonalPage() {
  return (
    <>
      <PageHeader titulo="Personal" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
