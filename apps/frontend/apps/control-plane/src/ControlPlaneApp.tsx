import { lazy, Suspense, useEffect } from "react";
import { Navigate, Outlet, Route, Routes, useLocation } from "react-router";
import { OperatorSessionProvider } from "@kokonut/operator-client/react";
import { PublicEcosystemPage } from "./modules/public-home/PublicEcosystemPage";
import { SignInPanel, configurationFromEnvironment } from "./modules/auth/SignInPanel";
import { IcpSessionProvider } from "./modules/auth/IcpSessionProvider";

const FieldOperationsModule = lazy(() =>
  import("./modules/field-operations/FieldOperationsModule")
    .then((module) => ({ default: module.FieldOperationsModule })),
);
const GeneralOperationsModule = lazy(() =>
  import("./modules/general-operations/GeneralOperationsModule")
    .then((module) => ({ default: module.GeneralOperationsModule })),
);
const GovernanceModule = lazy(() =>
  import("./modules/governance/GovernanceModule")
    .then((module) => ({ default: module.GovernanceModule })),
);

function WorkspaceLoading() {
  return (
    <main className="main-content" role="status">
      Loading workspace…
    </main>
  );
}

export function ControlPlaneApp() {
  const { pathname } = useLocation();
  const icpConfig = configurationFromEnvironment();

  useEffect(() => {
    document.title = pathname === "/"
      ? "Kokonut Intelligence · A clearer view of a regenerative network"
      : "Kokonut Intelligence · Control Plane";
  }, [pathname]);

  return (
    <IcpSessionProvider config={icpConfig}>
      <Routes>
        <Route path="/" element={<PublicEcosystemPage />} />
        {/*
          Outside the OperatorSessionProvider on purpose: that provider reads the Gateway's
          HTTP session, while this panel reads an Internet Identity session from the canister.
          Putting them under one provider would imply they are the same session, and a user who
          signed in to one would appear signed in to both.
        */}
        <Route path="/session" element={<SignInPanel config={icpConfig} />} />
        <Route element={<OperatorSessionProvider><Outlet /></OperatorSessionProvider>}>
          <Route
            path="/ops/*"
            element={
              <Suspense fallback={<WorkspaceLoading />}>
                <GeneralOperationsModule />
              </Suspense>
            }
          />
          <Route
            path="/field/*"
            element={
              <Suspense fallback={<WorkspaceLoading />}>
                <FieldOperationsModule />
              </Suspense>
            }
          />
          <Route
            path="/governance/*"
            element={
              <Suspense fallback={<WorkspaceLoading />}>
                <GovernanceModule />
              </Suspense>
            }
          />
        </Route>
        <Route path="*" element={<Navigate to="/ops/" replace />} />
      </Routes>
    </IcpSessionProvider>
  );
}
