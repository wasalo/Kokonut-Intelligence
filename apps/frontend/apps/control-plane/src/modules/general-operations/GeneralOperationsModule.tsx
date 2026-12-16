import { Link, Route, Routes } from "react-router";
import { VerticalShell, type NavigationItem } from "@kokonut/ui";
import { ReportReviewPage } from "./ReportReviewPage";
import { ReportExportPage } from "./ReportExportPage";
import { MetricListPage } from "./MetricListPage";
import { MetricEnginePage } from "./MetricEnginePage";
import { AttestationPage } from "./AttestationPage";
import { CoordinationSummaryPage } from "./CoordinationSummaryPage";
import { FarmRegistryPage } from "./FarmRegistryPage";
import { LocationSetupPage } from "./LocationSetupPage";
import { ObservationPage } from "./ObservationPage";
import { OrganizationAdminPage } from "./OrganizationAdminPage";
import { GovernanceScreen } from "./GovernanceScreen";
import { AgentScreen } from "./AgentScreen";
import { FarmOperationsScreen } from "./FarmOperationsScreen";
import { FormsPage } from "./FormsPage";
import { TrueCostPage } from "./TrueCostPage";
import { GeoPage } from "./GeoPage";
import { AnalyticsPage } from "./AnalyticsPage";
import { ImportPage } from "./ImportPage";
import { ProviderOutboxPage } from "./ProviderOutboxPage";
import { OpsRecoveryPage } from "./OpsRecoveryPage";
import "./app.css";

const navigation: NavigationItem[] = [
  { to: "/ops/", label: "Overview", end: true },
  { to: "/ops/reports", label: "Report review" },
  { to: "/ops/exports", label: "Private exports" },
  { to: "/ops/metrics", label: "Metrics" },
  { to: "/ops/attestations", label: "Attestations" },
  { to: "/ops/programs", label: "Programs and solutions" },
  { to: "/ops/planning", label: "Planning and coordination" },
  { to: "/ops/insights", label: "Insights and analysis" },
  { to: "/ops/administration", label: "Administration" },
  { to: "/ops/organizations", label: "Organizations" },
  { to: "/ops/governance", label: "Governance" },
  { to: "/ops/agents", label: "Agents" },
  { to: "/ops/farm-operations", label: "Farm operations" },
  { to: "/ops/registry", label: "Farm registry" },
  { to: "/ops/observations", label: "Observations" },
  { to: "/ops/forms", label: "Forms of Capital" },
  { to: "/ops/true-cost", label: "True cost" },
  { to: "/ops/geospatial", label: "Geospatial" },
  { to: "/ops/analytics", label: "Analytics" },
  { to: "/ops/import", label: "Candidate import" },
  { to: "/ops/providers", label: "Providers and outbox" },
  { to: "/ops/recovery", label: "Controller recovery" },
];

function GeneralOperationsHome() {
  return (
    <section aria-labelledby="operations-home-heading">
      <p className="eyebrow">General Operations</p>
      <h2 id="operations-home-heading">
        Coordinate work across Kokonut Intelligence
      </h2>
      <p className="lead">
        Reports, planning, programs, and analysis are being moved into this
        modular workspace. The current operator console remains available while
        each workflow is migrated and accepted.
      </p>
      <div className="workflow-grid">
        <article className="workflow-card">
          <div>
            <p className="eyebrow">Farm onboarding</p>
            <h3>Set up a location</h3>
            <p>
              Register a location and farm, confirm its tenant, and prepare
              draft-only field entry.
            </p>
          </div>
          <Link className="button-link" to="/ops/administration">
            Open location setup
          </Link>
        </article>
        <article className="workflow-card">
          <div>
            <p className="eyebrow">Existing workspace</p>
            <h3>Operator console</h3>
            <p>
              Continue current location-scoped operations and review workflows.
            </p>
          </div>
          <a className="button-link" href="/operator/">
            Open current console
          </a>
        </article>
        <article className="workflow-card workflow-card-muted">
          <div>
            <p className="eyebrow">Next migration slices</p>
            <h3>Reports, planning, and analysis</h3>
            <p>
              The legacy feature inventory is mapped to direct routes before the
              corresponding workflow is replaced.
            </p>
          </div>
          <span className="status-label">In migration</span>
        </article>
      </div>
      <p className="migration-note" role="note">
        This candidate shell does not grant access. The Gateway continues to
        enforce operator identity, capabilities, and location scope.
      </p>
    </section>
  );
}

function WorkflowLanding({
  title,
  description,
}: {
  title: string;
  description: string;
}) {
  return (
    <section aria-labelledby="workflow-heading">
      <p className="eyebrow">General Operations</p>
      <h2 id="workflow-heading">{title}</h2>
      <p className="lead">{description}</p>
      <p className="migration-note" role="status">
        This route is reserved for the feature-preserving migration. Existing
        workflows are still available in the operator console.
      </p>
      <a className="button-link" href="/operator/">
        Open current console
      </a>
    </section>
  );
}

export function GeneralOperationsModule() {
  return (
    <VerticalShell
      name="General Operations"
      summary="Reports, programs, planning, and analysis"
      basePath="/ops/"
      navigation={navigation}
    >
      <Routes>
        <Route index element={<GeneralOperationsHome />} />
        <Route path="reports" element={<ReportReviewPage />} />
        <Route path="exports" element={<ReportExportPage />} />
        <Route path="metrics" element={<MetricEnginePage />} />
        <Route path="attestations" element={<AttestationPage />} />
        <Route path="metrics/legacy" element={<MetricListPage />} />
        <Route path="planning" element={<CoordinationSummaryPage />} />
        <Route
          path="programs"
          element={
            <WorkflowLanding
              title="Programs and solutions"
              description="Coordinate operating programs and solution lifecycles."
            />
          }
        />
        <Route
          path="insights"
          element={
            <WorkflowLanding
              title="Insights and analysis"
              description="Explore location-scoped trends and analytical summaries."
            />
          }
        />
        <Route path="administration" element={<LocationSetupPage />} />
        <Route path="governance" element={<GovernanceScreen />} />
        <Route path="agents" element={<AgentScreen />} />
        <Route path="farm-operations" element={<FarmOperationsScreen />} />
        <Route path="organizations" element={<OrganizationAdminPage />} />
        <Route path="registry" element={<FarmRegistryPage />} />
        <Route path="observations" element={<ObservationPage />} />
        <Route path="forms" element={<FormsPage />} />
        <Route path="true-cost" element={<TrueCostPage />} />
        <Route path="geospatial" element={<GeoPage />} />
        <Route path="analytics" element={<AnalyticsPage />} />
        <Route path="import" element={<ImportPage />} />
        <Route path="providers" element={<ProviderOutboxPage />} />
        <Route path="recovery" element={<OpsRecoveryPage />} />
        <Route
          path="*"
          element={
            <section>
              <h2>Page not found</h2>
              <Link to="/ops/">Return to overview</Link>
            </section>
          }
        />
      </Routes>
    </VerticalShell>
  );
}
