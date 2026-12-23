<script lang="ts">
  import { tr } from "../i18n";

  import { allowVariableEndpoint, retryForward, trustHostKey } from "../ipc";
  import { isWeb } from "../runtime";
  import Input from "./ui/Input.svelte";
  import { clearHostKeyMismatch } from "../stores/forwards";
  import type { ForwardConfig, HostKeyMismatch } from "../types";
  import { formatHostPort } from "../ui/format";
  import { pushToast } from "../ui/toast";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import HostKeyFingerprint from "./HostKeyFingerprint.svelte";

  /**
   * Confirm before replacing a tunnel's host-key pin (spec 03 §23). Shows the
   * key exactly as the backend will pin it (`trust_host_key` pins the key from
   * the last refusal, never "whatever the next connection sees"), then
   * reconnects. Cancel is the default focus; nothing is sent until confirm.
   */
  interface Props {
    forward: ForwardConfig;
    mismatch: HostKeyMismatch;
    onClose: () => void;
    /** After a successful trust, before the reconnect resolves; the parent
        should unmount the dialog and move focus. */
    onTrusted?: (id: string) => void;
  }

  const { forward, mismatch, onClose, onTrusted }: Props = $props();

  let busy = $state(false);
  // Web UI: trusting a new key for a tunnel that sends a secret variable is,
  // in effect, sending it to a new server — confirm the value (spec 03 §24).
  const needsProof = $derived(isWeb && !!forward.passwordVariable);
  let proof = $state("");
  let proofError = $state<string | null>(null);

  const hostPort = $derived(formatHostPort(forward.sshHost, forward.sshPort));

  async function confirm(): Promise<void> {
    if (busy) return;
    busy = true;
    // `forward` is a prop; capture the id so the reconnect below targets the
    // tunnel the user confirmed even if the parent unmounts us first.
    const id = forward.id;
    if (needsProof && proof === "") {
      proofError = $tr(
        "Enter the value of {0} to trust this key.",
        forward.passwordVariable,
      );
      busy = false;
      return;
    }
    try {
      if (needsProof) {
        try {
          await allowVariableEndpoint({
            name: forward.passwordVariable ?? "",
            sshHost: forward.sshHost,
            sshPort: forward.sshPort,
            value: proof,
          });
        } finally {
          proof = "";
        }
      }
      await trustHostKey(id);
    } catch (err) {
      pushToast($tr("Couldn't trust the new key: {0}", String(err)), {
        tone: "error",
      });
      busy = false;
      return;
    }
    // The backend cleared the pending refusal without a status event.
    clearHostKeyMismatch(id);
    onTrusted?.(id);
    try {
      await retryForward(id);
    } catch (err) {
      pushToast($tr("Key trusted, but reconnecting failed: {0}", String(err)), {
        tone: "error",
      });
    }
  }
</script>

<ConfirmDialog
  title={$tr("Trust the new host key?")}
  confirmLabel={$tr("Trust and reconnect")}
  confirmVariant="primary"
  {busy}
  onConfirm={() => void confirm()}
  {onClose}
>
  <p>
    <strong>{forward.name}</strong>
    {$tr("connects to")}
    <span class="mono host">{hostPort}</span>{$tr(
      ", which now presents this key:",
    )}
  </p>
  <dl class="keys">
    <HostKeyFingerprint
      label={$tr("Server now presents")}
      pin={mismatch.presented}
      copyLabel="Copy the fingerprint {forward.name} now presents"
    />
  </dl>
  <p>
    {$tr(
      "Before you trust it, compare this fingerprint with the one the server's administrator gives you. If the key changed without a reason you know of, someone may be intercepting the connection.",
    )}
  </p>
  {#if needsProof}
    <label class="lbl" for="hk-proof"
      >{$tr("Value of")} {forward.passwordVariable}</label
    >
    <Input
      id="hk-proof"
      type="password"
      bind:value={proof}
      placeholder={$tr("Confirm the secret this tunnel sends")}
      autocomplete="off"
      describedby="hk-proof-hint"
      invalid={!!proofError}
      errorText={proofError ?? undefined}
    />
    <p class="muted" id="hk-proof-hint">
      {$tr("This tunnel sends the secret variable")}
      {forward.passwordVariable}{$tr(
        ", so the web UI asks for its value before trusting a new key.",
      )}
    </p>
  {/if}
  <p class="muted">
    {#if mismatch.source === "knownHosts"}
      {$tr("Trusting pins this key for this tunnel and reconnects. Your")}
      <span class="mono">~/.ssh/known_hosts</span>
      {$tr("is not changed.")}
    {:else}
      {$tr("Trusting replaces the pinned key for this tunnel and reconnects.")}
    {/if}
  </p>
</ConfirmDialog>

<style>
  .keys {
    margin: 0;
  }
  .host {
    overflow-wrap: anywhere;
  }
  .lbl {
    display: block;
    margin-bottom: var(--sp-1);
    font-weight: 500;
  }
</style>
