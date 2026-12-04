import { createContext, useContext, type ReactNode } from "react";

import { useIcpSession, type IcpSessionConfig, type UseIcpSession } from "./useIcpSession";

// One ICP session for the whole control plane.
//
// The operator session provider and the ICP session provider are deliberately
// separate: one reads a Gateway cookie, the other an Internet Identity
// delegation. Sharing a provider would imply they are the same session, and a
// user signed in to one would appear signed in to both.
const IcpSessionContext = createContext<UseIcpSession | null>(null);

export function IcpSessionProvider({
  config,
  children,
}: {
  config: IcpSessionConfig;
  children: ReactNode;
}) {
  const session = useIcpSession(config);
  return <IcpSessionContext.Provider value={session}>{children}</IcpSessionContext.Provider>;
}

export function useIcpSessionContext(): UseIcpSession {
  const session = useContext(IcpSessionContext);
  if (session === null) {
    throw new Error("useIcpSessionContext must be used within IcpSessionProvider");
  }
  return session;
}