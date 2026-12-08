import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";

import type { Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { listOrganizations } from "./farmRegistryData";
import {
  CoreErrorFailure,
  idempotencyKeyFor,
  type IdempotencyAttempt,
} from "./locationSetupData";
import {
  attestationRequestFingerprint,
  formatWeiAsGwei,
  getAttestationChainConfig,
  getAttestationSignature,
  getAttestationSigner,
  getAttestationSubmission,
  listAttestationIntents,
  reconcileAttestationIntent,
  requestMetricAttestation,
  shortHex,
  signAttestationIntent,
  submitAttestationIntent,
  verifyAttestationClaim,
  type AttestationChainConfigRecord,
  type AttestationClaimVerification,
  type AttestationIntentRecord,
  type AttestationSignerRecord,
  type AttestationSubmissionRecord,
  type SignedAttestationRecord,
} from "./attestationData";
import {
  formatScaledMetricValue,
  getPublicMetricValue,
  listMetricValues,
  type MetricValueRecord,
} from "./metricData";
import { getMyMembership, isOwner } from "./organizationAdminData";

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) return error.message;
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function attestable(value: MetricValueRecord): boolean {
  return (
    value.status === "verified" &&
    value.value !== null &&
    value.periodStartNs !== null &&
    value.periodEndNs !== null &&
    value.publicConsent &&
    Boolean(value.publicSummary?.trim())
  );
}

export function AttestationPage() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [values, setValues] = useState<MetricValueRecord[]>([]);
  const [intents, setIntents] = useState<AttestationIntentRecord[]>([]);
  const [chainConfig, setChainConfig] = useState<AttestationChainConfigRecord | null>(null);
  const [signer, setSigner] = useState<AttestationSignerRecord | null>(null);
  const [membershipRole, setMembershipRole] = useState<"Owner" | "Member" | null>(null);
  const [selectedOrganizationId, setSelectedOrganizationId] = useState("");
  const [selectedValueId, setSelectedValueId] = useState("");
  const [selectedIntentId, setSelectedIntentId] = useState("");
  const [signature, setSignature] = useState<SignedAttestationRecord | null>(null);
  const [submission, setSubmission] = useState<AttestationSubmissionRecord | null>(null);
  const [proof, setProof] = useState<AttestationClaimVerification | null>(null);
  const [proofError, setProofError] = useState("");
  const [gasLimit, setGasLimit] = useState("250000");
  const [maxFeeGwei, setMaxFeeGwei] = useState("30");
  const [priorityFeeGwei, setPriorityFeeGwei] = useState("2");
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const requestAttempt = useRef<IdempotencyAttempt | null>(null);

  const selectedValue = useMemo(
    () => values.find((value) => value.id === selectedValueId) ?? null,
    [values, selectedValueId],
  );
  const selectedIntent = useMemo(
    () => intents.find((intent) => intent.id === selectedIntentId) ?? null,
    [intents, selectedIntentId],
  );
  const attestableValues = useMemo(() => values.filter(attestable), [values]);
  const canApprove =
    membershipRole === "Owner" &&
    chainConfig?.verified === true &&
    selectedValue !== null &&
    attestable(selectedValue);
  const canControllerAct = signer !== null;

  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setChainConfig(null);
      setSigner(null);
      return;
    }
    let active = true;
    void Promise.allSettled([
      listOrganizations(actor),
      getAttestationChainConfig(actor),
      getAttestationSigner(actor),
    ]).then(([organizationResult, configResult, signerResult]) => {
      if (!active) return;
      if (organizationResult.status === "fulfilled") {
        setOrganizations(organizationResult.value);
        setSelectedOrganizationId((current) =>
          organizationResult.value.some((organization) => organization.id === current)
            ? current
            : organizationResult.value[0]?.id ?? "",
        );
      } else {
        setError(errorMessage(organizationResult.reason));
      }
      setChainConfig(configResult.status === "fulfilled" ? configResult.value : null);
      setSigner(signerResult.status === "fulfilled" ? signerResult.value : null);
    });
    return () => {
      active = false;
    };
  }, [actor, signedIn]);

  useEffect(() => {
    if (!actor || !signedIn || !selectedOrganizationId) {
      setValues([]);
      setIntents([]);
      setMembershipRole(null);
      setSelectedValueId("");
      setSelectedIntentId("");
      return;
    }
    let active = true;
    void Promise.all([
      listMetricValues(actor, selectedOrganizationId),
      listAttestationIntents(actor, selectedOrganizationId),
      getMyMembership(actor, selectedOrganizationId),
    ])
      .then(([loadedValues, loadedIntents, membership]) => {
        if (!active) return;
        setValues(loadedValues);
        setIntents(loadedIntents);
        setMembershipRole(isOwner(membership.role) ? "Owner" : "Member");
        setSelectedValueId((current) =>
          loadedValues.some((value) => value.id === current)
            ? current
            : loadedValues[0]?.id ?? "",
        );
        setSelectedIntentId((current) =>
          loadedIntents.some((intent) => intent.id === current)
            ? current
            : loadedIntents[0]?.id ?? "",
        );
      })
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, selectedOrganizationId]);

  useEffect(() => {
    if (!actor || !selectedIntent) {
      setSignature(null);
      setSubmission(null);
      return;
    }
    let active = true;
    void Promise.all([
      getAttestationSignature(actor, selectedIntent.organizationId, selectedIntent.id),
      getAttestationSubmission(actor, selectedIntent.organizationId, selectedIntent.id),
    ])
      .then(([loadedSignature, loadedSubmission]) => {
        if (!active) return;
        setSignature(loadedSignature);
        setSubmission(loadedSubmission);
      })
      .catch((cause: unknown) => {
        if (active) setError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, selectedIntent]);

  useEffect(() => {
    if (!actor || !selectedIntent || submission?.status !== "confirmed") {
      setProof(null);
      setProofError("");
      return;
    }
    let active = true;
    setProof(null);
    setProofError("");
    void getPublicMetricValue(
      actor,
      selectedIntent.organizationId,
      selectedIntent.valueId,
    )
      .then((projection) => verifyAttestationClaim(selectedIntent, projection))
      .then((verification) => {
        if (active) setProof(verification);
      })
      .catch((cause: unknown) => {
        if (active) setProofError(errorMessage(cause));
      });
    return () => {
      active = false;
    };
  }, [actor, selectedIntent, submission?.status]);

  async function handleApprove(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!actor || !selectedValue || !chainConfig) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const fields = {
        organizationId: selectedValue.organizationId,
        valueId: selectedValue.id,
        chainId: chainConfig.chainId,
        easAddress: chainConfig.easAddress,
        resolverAddress: chainConfig.resolverAddress,
      };
      const current = idempotencyKeyFor(
        requestAttempt.current,
        attestationRequestFingerprint(fields),
      );
      requestAttempt.current = current;
      const intent = await requestMetricAttestation(actor, fields, current.key);
      requestAttempt.current = null;
      setIntents((existing) => [intent, ...existing.filter((item) => item.id !== intent.id)]);
      setSelectedIntentId(intent.id);
      setMessage(`Attestation intent ${intent.id} approved.`);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function handleSign() {
    if (!actor || !selectedIntent) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const gas = BigInt(gasLimit);
      const maxFee = BigInt(maxFeeGwei) * 1_000_000_000n;
      const priority = BigInt(priorityFeeGwei) * 1_000_000_000n;
      if (gas <= 0n || maxFee <= 0n || priority > maxFee) {
        throw new Error("Enter valid gas and fee values.");
      }
      const signed = await signAttestationIntent(
        actor,
        selectedIntent.organizationId,
        selectedIntent.id,
        gas,
        maxFee,
        priority,
      );
      setSignature(signed);
      setSigner((current) =>
        current ? { ...current, pendingIntentId: selectedIntent.id } : current,
      );
      setIntents((existing) =>
        existing.map((intent) =>
          intent.id === selectedIntent.id ? { ...intent, status: "signed" } : intent,
        ),
      );
      setMessage(`Intent signed. Transaction ${shortHex(signed.transactionHash)}.`);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function handleSubmit() {
    if (!actor || !selectedIntent) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const result = await submitAttestationIntent(
        actor,
        selectedIntent.organizationId,
        selectedIntent.id,
      );
      setSubmission(result);
      setSigner((current) =>
        current ? { ...current, pendingIntentId: selectedIntent.id } : current,
      );
      setIntents((existing) =>
        existing.map((intent) =>
          intent.id === selectedIntent.id
            ? { ...intent, status: result.status }
            : intent,
        ),
      );
      setMessage(`Submission state: ${result.status}.`);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  async function handleReconcile() {
    if (!actor || !selectedIntent) return;
    setBusy(true);
    setError("");
    setMessage("");
    try {
      const result = await reconcileAttestationIntent(
        actor,
        selectedIntent.organizationId,
        selectedIntent.id,
      );
      setSubmission(result);
      setSigner((current) =>
        current
          ? {
              ...current,
              pendingIntentId:
                result.status === "confirmed" || result.status === "failed"
                  ? null
                  : selectedIntent.id,
            }
          : current,
      );
      setIntents((existing) =>
        existing.map((intent) =>
          intent.id === selectedIntent.id ? { ...intent, status: result.status } : intent,
        ),
      );
      setMessage(`Reconciliation state: ${result.status}.`);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  if (!configured) {
    return (
      <section aria-labelledby="attestation-heading">
        <p className="eyebrow">General Operations · Celo EAS</p>
        <h2 id="attestation-heading">Attestations</h2>
        <p role="alert">
          No core canister is configured. Set VITE_KOKONUT_CORE_CANISTER_ID to use
          attestations.
        </p>
      </section>
    );
  }

  if (restoring) {
    return (
      <section aria-busy="true">
        <p className="eyebrow">General Operations · Celo EAS</p>
        <h2>Attestations</h2>
        <p role="status">Checking your ICP session…</p>
      </section>
    );
  }

  if (sessionState.status === "signed-out" || sessionState.status === "signing-in") {
    return (
      <section aria-labelledby="attestation-heading">
        <p className="eyebrow">General Operations · Celo EAS</p>
        <h2 id="attestation-heading">Attestations</h2>
        <p className="lead">Sign in with Internet Identity to approve and inspect attestations.</p>
        <a className="button-link" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (sessionState.status === "error") {
    return (
      <section aria-labelledby="attestation-heading">
        <p className="eyebrow">General Operations · Celo EAS</p>
        <h2 id="attestation-heading">Attestations</h2>
        <p role="alert">{sessionState.message}</p>
        <a className="button-link" href="/session">Review the ICP session</a>
      </section>
    );
  }

  return (
    <section aria-labelledby="attestation-heading">
      <p className="eyebrow">General Operations · Celo EAS</p>
      <h2 id="attestation-heading">Attestations</h2>
      <p className="lead">
        Approve a verified metric for a specific Celo EAS schema, then follow its
        signature, submission and reconciliation state. No private source records
        are placed on-chain.
      </p>
      <p className="migration-note" role="note">
        Publication requires owner approval after independent review. Signing,
        submission and reconciliation are controller-only. A submission is not
        confirmed until the configured confirmation depth and the expected EAS
        Attested event are observed.
      </p>
      {message ? <p role="status">{message}</p> : null}
      {error ? <p role="alert">{error}</p> : null}

      <section aria-labelledby="attestation-chain-heading">
        <h3 id="attestation-chain-heading">Chain configuration</h3>
        {chainConfig ? (
          <dl>
            <div><dt>Chain ID</dt><dd>{chainConfig.chainId.toString()}</dd></div>
            <div><dt>EAS</dt><dd><code>{chainConfig.easAddress}</code></dd></div>
            <div><dt>Schema UID</dt><dd><code>{chainConfig.schemaUid}</code></dd></div>
            <div><dt>Resolver</dt><dd><code>{chainConfig.resolverAddress}</code></dd></div>
            <div><dt>Confirmations</dt><dd>{chainConfig.requiredConfirmations}</dd></div>
            <div><dt>Status</dt><dd>{chainConfig.verified ? "verified" : "not verified"}</dd></div>
            <div><dt>Signer</dt><dd>{signer ? <code>{signer.address}</code> : "controller only"}</dd></div>
            <div><dt>Pending intent</dt><dd>{signer?.pendingIntentId ?? "none"}</dd></div>
          </dl>
        ) : (
          <p>No Celo chain configuration is stored. A controller must configure and verify it.</p>
        )}
      </section>

      <form className="farm-activity-draft-form" onSubmit={(event) => void handleApprove(event)}>
        <h3>Approve a verified metric</h3>
        <div className="farm-activity-form-grid">
          <div className="farm-activity-field">
            <label htmlFor="attestation-organization">Organization</label>
            <select
              id="attestation-organization"
              value={selectedOrganizationId}
              onChange={(event) => setSelectedOrganizationId(event.target.value)}
              required
            >
              {organizations.map((organization) => (
                <option key={organization.id} value={organization.id}>
                  {organization.name} · {organization.id}
                </option>
              ))}
            </select>
          </div>
          <div className="farm-activity-field">
            <label htmlFor="attestation-value">Verified metric</label>
            <select
              id="attestation-value"
              value={selectedValueId}
              onChange={(event) => setSelectedValueId(event.target.value)}
              required
            >
              {values.map((value) => (
                <option key={value.id} value={value.id}>
                  {value.metricKey} · {formatScaledMetricValue(value.value, value.scale)}% · {value.status}
                </option>
              ))}
            </select>
          </div>
        </div>
        <div className="farm-activity-form-actions">
          <button className="primary-action" type="submit" disabled={busy || !canApprove}>
            {busy ? "Working…" : "Approve attestation intent"}
          </button>
        </div>
        {!canApprove ? (
          <p className="migration-note" role="note">
            Approval needs a verified chain, the owner role, and a verified metric
            with a value, bounded period, public consent and summary.
          </p>
        ) : null}
        {attestableValues.length === 0 ? (
          <p className="migration-note" role="note">
            No eligible metric values are available for this organization.
          </p>
        ) : null}
      </form>

      <section aria-labelledby="attestation-intents-heading">
        <h3 id="attestation-intents-heading">Attestation intents</h3>
        {intents.length === 0 ? <p>No attestation intents exist for this organization.</p> : null}
        <div className="farm-activity-list">
          {intents.map((intent) => (
            <article className="farm-activity-card" key={intent.id}>
              <header>
                <div>
                  <h4>{intent.metricKey}</h4>
                  <p>{intent.id}</p>
                </div>
                <strong>{intent.status}</strong>
              </header>
              <dl>
                <div><dt>Value</dt><dd>{formatScaledMetricValue(intent.value, intent.scale)}%</dd></div>
                <div><dt>Claim digest</dt><dd><code>{intent.claimDigest}</code></dd></div>
                <div><dt>Chain</dt><dd>{intent.chainId.toString()}</dd></div>
                <div><dt>Publisher</dt><dd>{intent.publisher.toText()}</dd></div>
              </dl>
              <button
                className="secondary-action"
                type="button"
                onClick={() => setSelectedIntentId(intent.id)}
              >
                {selectedIntentId === intent.id ? "Selected" : "Select"}
              </button>
            </article>
          ))}
        </div>
      </section>

      {selectedIntent ? (
        <section aria-labelledby="attestation-detail-heading">
          <h3 id="attestation-detail-heading">Selected intent</h3>
          <p><code>{selectedIntent.id}</code> · {selectedIntent.status}</p>
          <dl>
            <div><dt>Claim digest</dt><dd><code>{selectedIntent.claimDigest}</code></dd></div>
            <div><dt>Input digest</dt><dd><code>{selectedIntent.inputDigest}</code></dd></div>
            <div><dt>Schema UID</dt><dd><code>{selectedIntent.schemaUid}</code></dd></div>
            <div><dt>EAS</dt><dd><code>{selectedIntent.easAddress}</code></dd></div>
            <div><dt>Resolver</dt><dd><code>{selectedIntent.resolverAddress}</code></dd></div>
          </dl>

          <h4>Signature</h4>
          {signature ? (
            <dl>
              <div><dt>Signer</dt><dd><code>{signature.signerAddress}</code></dd></div>
              <div><dt>Transaction</dt><dd><code>{signature.transactionHash}</code></dd></div>
              <div><dt>Nonce</dt><dd>{signature.nonce.toString()}</dd></div>
              <div><dt>Gas limit</dt><dd>{signature.gasLimit.toString()}</dd></div>
              <div><dt>Max fee</dt><dd>{formatWeiAsGwei(signature.maxFeePerGasWei)}</dd></div>
              <div><dt>Priority fee</dt><dd>{formatWeiAsGwei(signature.maxPriorityFeePerGasWei)}</dd></div>
              <div><dt>Recovery id</dt><dd>{signature.recoveryId}</dd></div>
            </dl>
          ) : (
            <p>No signature has been recorded.</p>
          )}

          {canControllerAct ? (
            <div className="farm-activity-form-grid">
              <div className="farm-activity-field">
                <label htmlFor="attestation-gas">Gas limit</label>
                <input
                  id="attestation-gas"
                  inputMode="numeric"
                  value={gasLimit}
                  onChange={(event) => setGasLimit(event.target.value)}
                />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="attestation-max-fee">Max fee (gwei)</label>
                <input
                  id="attestation-max-fee"
                  inputMode="numeric"
                  value={maxFeeGwei}
                  onChange={(event) => setMaxFeeGwei(event.target.value)}
                />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="attestation-priority-fee">Priority fee (gwei)</label>
                <input
                  id="attestation-priority-fee"
                  inputMode="numeric"
                  value={priorityFeeGwei}
                  onChange={(event) => setPriorityFeeGwei(event.target.value)}
                />
              </div>
            </div>
          ) : null}
          <div className="farm-activity-form-actions">
            <button
              className="primary-action"
              type="button"
              disabled={busy || !canControllerAct || selectedIntent.status !== "approved"}
              onClick={() => void handleSign()}
            >
              {busy ? "Working…" : "Sign intent"}
            </button>
            <button
              className="secondary-action"
              type="button"
              disabled={
                busy ||
                !canControllerAct ||
                (selectedIntent.status !== "signed" &&
                  selectedIntent.status !== "submitted" &&
                  selectedIntent.status !== "ambiguous")
              }
              onClick={() => void handleSubmit()}
            >
              Submit transaction
            </button>
            <button
              className="secondary-action"
              type="button"
              disabled={
                busy ||
                !canControllerAct ||
                submission === null
              }
              onClick={() => void handleReconcile()}
            >
              Reconcile
            </button>
          </div>
          {!canControllerAct ? (
            <p className="migration-note" role="note">
              Signing, submission and reconciliation require a controller session.
            </p>
          ) : null}

          <h4>Submission</h4>
          {submission ? (
            <dl>
              <div><dt>Status</dt><dd>{submission.status}</dd></div>
              <div><dt>Transaction</dt><dd><code>{submission.transactionHash}</code></dd></div>
              <div><dt>Attempts</dt><dd>{submission.attempts}</dd></div>
              <div><dt>Block</dt><dd>{submission.blockNumber?.toString() ?? "pending"}</dd></div>
              <div><dt>Block hash</dt><dd>{submission.blockHash ? <code>{submission.blockHash}</code> : "pending"}</dd></div>
              <div><dt>Attestation UID</dt><dd>{submission.attestationUid ? <code>{submission.attestationUid}</code> : "not confirmed"}</dd></div>
              {submission.failure ? <div><dt>Failure</dt><dd>{submission.failure}</dd></div> : null}
            </dl>
          ) : (
            <p>No submission has been recorded.</p>
          )}

          {submission?.status === "confirmed" ? (
            <article className="farm-activity-card">
              <h4>Public proof</h4>
              <p>
                The attestation is confirmed on chain {selectedIntent.chainId.toString()} at
                block {submission.blockNumber?.toString() ?? "unknown"}.
              </p>
              {proofError ? (
                <p role="alert">
                  The public claim could not be verified: {proofError}
                </p>
              ) : !proof ? (
                <p role="status">Verifying the public claim digest…</p>
              ) : !proof.matches ? (
                <p role="alert">
                  The public metric projection, approved intent and frozen EAS
                  payload do not carry the same claim digest. Treat this proof as
                  invalid until the discrepancy is resolved.
                </p>
              ) : (
                <>
                  <p role="status">
                    The public metric projection, approved intent and frozen EAS
                    payload all carry this claim digest.
                  </p>
                  <dl>
                    <div><dt>EAS</dt><dd><code>{selectedIntent.easAddress}</code></dd></div>
                    <div><dt>Schema UID</dt><dd><code>{selectedIntent.schemaUid}</code></dd></div>
                    <div><dt>Attestation UID</dt><dd><code>{submission.attestationUid}</code></dd></div>
                    <div><dt>Transaction</dt><dd><code>{submission.transactionHash}</code></dd></div>
                    <div><dt>Claim digest</dt><dd><code>{proof.recomputedClaimDigest}</code></dd></div>
                  </dl>
                </>
              )}
            </article>
          ) : null}
        </section>
      ) : null}
    </section>
  );
}