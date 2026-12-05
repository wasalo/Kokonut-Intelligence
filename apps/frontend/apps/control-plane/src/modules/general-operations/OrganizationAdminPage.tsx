import { useEffect, useRef, useState, type FormEvent } from "react";

import { Principal } from "@icp-sdk/core/principal";
import type { Membership, MembershipRole, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import {
  CoreErrorFailure,
  idempotencyKeyFor,
  type IdempotencyAttempt,
} from "./locationSetupData";
import {
  createOrganization,
  getMyMembership,
  grantMember,
  isOwner,
  listMembers,
  listOrganizations,
  revokeMember,
  roleLabel,
} from "./organizationAdminData";

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) {
    return error.message;
  }
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function shortPrincipal(principal: Principal): string {
  const text = principal.toText();
  return text.length <= 15 ? text : `${text.slice(0, 8)}…${text.slice(-5)}`;
}

export function OrganizationAdminPage() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [organizationsLoading, setOrganizationsLoading] = useState(false);
  const [organizationsError, setOrganizationsError] = useState("");
  const [selectedOrganizationId, setSelectedOrganizationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [members, setMembers] = useState<Membership[]>([]);
  const [membersLoading, setMembersLoading] = useState(false);
  const [membersError, setMembersError] = useState("");
  const [newOrganizationName, setNewOrganizationName] = useState("");
  const [creatingOrganization, setCreatingOrganization] = useState(false);
  const [createOrganizationError, setCreateOrganizationError] = useState("");
  const [grantPrincipal, setGrantPrincipal] = useState("");
  const [granting, setGranting] = useState(false);
  const [grantError, setGrantError] = useState("");
  const [revoking, setRevoking] = useState<string | null>(null);
  const [revokeError, setRevokeError] = useState("");
  const createAttempt = useRef<IdempotencyAttempt | null>(null);
  const grantAttempt = useRef<IdempotencyAttempt | null>(null);
  const revokeAttempts = useRef(new Map<string, IdempotencyAttempt>());

  const selectedOrganization =
    organizations.find((organization) => organization.id === selectedOrganizationId) ?? null;
  const callerIsOwner =
    selectedOrganization !== null &&
    signedIn &&
    (selectedOrganization.owner.toText() === sessionState.principal ||
      (membership !== null && isOwner(membership.role)));

  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setOrganizationsError("");
      setOrganizationsLoading(false);
      return;
    }
    let active = true;
    setOrganizationsLoading(true);
    setOrganizationsError("");
    void listOrganizations(actor)
      .then((loaded) => {
        if (!active) return;
        setOrganizations(loaded);
        setSelectedOrganizationId((selected) =>
          loaded.some((organization) => organization.id === selected)
            ? selected
            : loaded[0]?.id ?? "",
        );
      })
      .catch((error: unknown) => {
        if (!active) return;
        setOrganizations([]);
        setOrganizationsError(errorMessage(error));
      })
      .finally(() => {
        if (active) setOrganizationsLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn]);

  useEffect(() => {
    if (!actor || !signedIn || !selectedOrganizationId) {
      setMembership(null);
      setMembers([]);
      setMembersError("");
      setMembersLoading(false);
      return;
    }
    let active = true;
    setMembersLoading(true);
    setMembersError("");
    setMembership(null);
    setMembers([]);
    void getMyMembership(actor, selectedOrganizationId)
      .then(async (mine) => {
        if (!active) return;
        setMembership(mine);
        if (!isOwner(mine.role)) {
          return;
        }
        const directory = await listMembers(actor, selectedOrganizationId);
        if (active) {
          setMembers(directory);
        }
      })
      .catch((error: unknown) => {
        if (!active) return;
        setMembersError(errorMessage(error));
      })
      .finally(() => {
        if (active) setMembersLoading(false);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedOrganizationId]);

  async function handleCreateOrganization(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor) return;
    setCreatingOrganization(true);
    setCreateOrganizationError("");
    try {
      const payload = { name: newOrganizationName.trim() };
      const current = idempotencyKeyFor(createAttempt.current, payload);
      createAttempt.current = current;
      const created = await createOrganization(actor, payload.name, current.key);
      createAttempt.current = null;
      setNewOrganizationName("");
      setOrganizations((currentOrganizations) => [...currentOrganizations, created]);
      setSelectedOrganizationId(created.id);
    } catch (error) {
      setCreateOrganizationError(errorMessage(error));
    } finally {
      setCreatingOrganization(false);
    }
  }

  async function handleGrantMember(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedOrganization) return;
    setGranting(true);
    setGrantError("");
    try {
      const principal = Principal.fromText(grantPrincipal.trim());
      const payload = { organizationId: selectedOrganization.id, principal: principal.toText() };
      const current = idempotencyKeyFor(grantAttempt.current, payload);
      grantAttempt.current = current;
      await grantMember(actor, selectedOrganization.id, principal, current.key);
      grantAttempt.current = null;
      setGrantPrincipal("");
      const directory = await listMembers(actor, selectedOrganization.id);
      setMembers(directory);
    } catch (error) {
      setGrantError(errorMessage(error));
    } finally {
      setGranting(false);
    }
  }

  async function handleRevokeMember(principal: Principal) {
    if (!actor || !selectedOrganization) return;
    const principalText = principal.toText();
    setRevoking(principalText);
    setRevokeError("");
    try {
      const payload = { organizationId: selectedOrganization.id, principal: principalText };
      const previous = revokeAttempts.current.get(principalText) ?? null;
      const current = idempotencyKeyFor(previous, payload);
      revokeAttempts.current.set(principalText, current);
      await revokeMember(actor, selectedOrganization.id, principal, current.key);
      revokeAttempts.current.delete(principalText);
      const directory = await listMembers(actor, selectedOrganization.id);
      setMembers(directory);
    } catch (error) {
      setRevokeError(errorMessage(error));
    } finally {
      setRevoking(null);
    }
  }

  if (!configured) {
    return (
      <section aria-labelledby="organization-admin-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="organization-admin-heading">Organizations</h2>
        <p className="location-setup__alert" role="alert">
          No core canister is configured. Set VITE_KOKONUT_CORE_CANISTER_ID to use the
          ICP registry.
        </p>
      </section>
    );
  }

  if (restoring) {
    return (
      <section aria-busy="true">
        <p className="eyebrow">Administration</p>
        <h2>Organizations</h2>
        <p role="status">Checking your ICP session…</p>
      </section>
    );
  }

  if (sessionState.status === "signed-out" || sessionState.status === "signing-in") {
    return (
      <section aria-labelledby="organization-admin-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="organization-admin-heading">Organizations</h2>
        <p className="lead">Sign in with Internet Identity to administer organizations.</p>
        <a className="button-link" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (sessionState.status === "error") {
    return (
      <section aria-labelledby="organization-admin-heading">
        <p className="eyebrow">Administration</p>
        <h2 id="organization-admin-heading">Organizations</h2>
        <p className="location-setup__alert" role="alert">{sessionState.message}</p>
        <a className="button-link" href="/session">Review the ICP session</a>
      </section>
    );
  }

  return (
    <section aria-labelledby="organization-admin-heading">
      <p className="eyebrow">Administration · Organizations</p>
      <h2 id="organization-admin-heading">Organizations</h2>
      <p className="lead">
        Create an organization, review its members, and grant or revoke membership. Every
        change is authorized by the canister against the caller's own membership.
      </p>

      {sessionState.profile === null ? (
        <p className="migration-note" role="note">
          This principal has no Kokonut profile yet. Create one before creating an
          organization.
          <button
            type="button"
            className="button-link"
            onClick={() => void (async () => {
              if (!actor) return;
              await actor.create_my_profile();
              window.location.reload();
            })()}
          >
            Create my profile
          </button>
        </p>
      ) : null}

      {organizationsError ? (
        <p className="location-setup__alert" role="alert">{organizationsError}</p>
      ) : null}
      {organizationsLoading ? <p role="status">Loading your organizations…</p> : null}

      <div className="workflow-grid">
        <article className="workflow-card">
          <div>
            <p className="eyebrow">Your organizations</p>
            <h3>Choose an organization</h3>
          </div>
          {organizations.length === 0 && !organizationsLoading ? (
            <p className="location-setup__help">No organizations yet. Create the first one.</p>
          ) : (
            <ul>
              {organizations.map((organization) => (
                <li key={organization.id}>
                  <button
                    type="button"
                    className="location-setup__secondary-action"
                    onClick={() => setSelectedOrganizationId(organization.id)}
                    aria-pressed={organization.id === selectedOrganizationId}
                  >
                    {organization.name} · {organization.id}
                  </button>
                </li>
              ))}
            </ul>
          )}
          <form className="location-setup__form" onSubmit={(event) => void handleCreateOrganization(event)}>
            <div className="location-setup__field">
              <label htmlFor="organization-name">New organization name</label>
              <input
                id="organization-name"
                value={newOrganizationName}
                onChange={(event) => setNewOrganizationName(event.target.value)}
                required
                maxLength={120}
              />
            </div>
            {createOrganizationError ? (
              <p className="location-setup__alert" role="alert">{createOrganizationError}</p>
            ) : null}
            <div className="location-setup__actions">
              <button className="button-link" type="submit" disabled={creatingOrganization}>
                {creatingOrganization ? "Creating…" : "Create organization"}
              </button>
            </div>
          </form>
        </article>

        <article className="workflow-card">
          <div>
            <p className="eyebrow">Selected organization</p>
            <h3>{selectedOrganization?.name ?? "Choose an organization"}</h3>
          </div>
          {selectedOrganization ? (
            <dl className="location-setup__result">
              <div><dt>Organization ID</dt><dd>{selectedOrganization.id}</dd></div>
              <div><dt>Owner</dt><dd title={selectedOrganization.owner.toText()}>{shortPrincipal(selectedOrganization.owner)}</dd></div>
              <div><dt>Your role</dt><dd>{membership ? roleLabel(membership.role) : "unknown"}</dd></div>
            </dl>
          ) : (
            <p className="location-setup__help">Select an organization to see its details.</p>
          )}
        </article>
      </div>

      {selectedOrganization && callerIsOwner ? (
        <section aria-labelledby="organization-members-heading">
          <h3 id="organization-members-heading">Members</h3>
          {membersError ? (
            <p className="location-setup__alert" role="alert">{membersError}</p>
          ) : null}
          {revokeError ? (
            <p className="location-setup__alert" role="alert">{revokeError}</p>
          ) : null}
          {membersLoading ? <p role="status">Loading members…</p> : null}
          {!membersLoading && members.length > 0 ? (
            <ul>
              {members.map((member) => (
                <li key={member.principal_id.toText()}>
                  <code title={member.principal_id.toText()}>
                    {shortPrincipal(member.principal_id)}
                  </code>
                  {": "}
                  {roleLabel(member.role)}
                  {member.principal_id.toText() === selectedOrganization.owner.toText() ? null : (
                    <button
                      type="button"
                      className="location-setup__secondary-action"
                      disabled={revoking === member.principal_id.toText()}
                      onClick={() => void handleRevokeMember(member.principal_id)}
                    >
                      {revoking === member.principal_id.toText() ? "Revoking…" : "Revoke"}
                    </button>
                  )}
                </li>
              ))}
            </ul>
          ) : null}

          <form className="location-setup__form" onSubmit={(event) => void handleGrantMember(event)}>
            <div className="location-setup__field">
              <label htmlFor="grant-principal">Grant membership to a principal</label>
              <input
                id="grant-principal"
                value={grantPrincipal}
                onChange={(event) => setGrantPrincipal(event.target.value)}
                placeholder="aaaaa-aa"
                required
              />
              <span className="location-setup__help">
                Grants registry read access and independent evidence review. Ownership
                and registry administration cannot be granted here.
              </span>
            </div>
            {grantError ? (
              <p className="location-setup__alert" role="alert">{grantError}</p>
            ) : null}
            <div className="location-setup__actions">
              <button className="button-link" type="submit" disabled={granting}>
                {granting ? "Granting…" : "Grant membership"}
              </button>
            </div>
          </form>
        </section>
      ) : null}
    </section>
  );
}

// Keep the role type nameable for consumers that render it.
export type { MembershipRole };