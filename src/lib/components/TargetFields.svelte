<script lang="ts">
  import { tr } from "../i18n";

  import type { Draft } from "../target";
  import { readTarget, targetError } from "../target";
  import { testTarget } from "../ipc";
  let {
    draft = $bindable(),
    review = $bindable(),
    reviewKey,
    id,
    endpoint,
    canTest,
  }: {
    draft: Draft;
    review: string;
    reviewKey: string;
    id?: string;
    endpoint: string;
    canTest: boolean;
  } = $props();
  let busy = $state(false);
  let result = $state("");
  let tested = $state("");
  const target = $derived(readTarget(draft, review === reviewKey));
  const error = $derived($tr(targetError(target)));
  async function test() {
    if (!id || !target || error || busy || !canTest) return;
    busy = true;
    result = "";
    tested = reviewKey;
    try {
      result = $tr("Resolved port: {0}", await testTarget(id, target));
    } catch (e) {
      result = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="fields">
  <label
    >{$tr("Target mode")}<select bind:value={draft.mode}>
      <option value="static">{$tr("Static")}</option><option value="tcp_probe"
        >{$tr("TCP Probe")}</option
      ><option value="http_probe">{$tr("HTTP Probe")}</option><option
        value="remote_command">{$tr("Remote Command")}</option
      >
    </select></label
  >
  {#if target}
    <label
      >{$tr("Candidate ports")}<input
        placeholder="8000, 8001"
        bind:value={draft.ports}
      /></label
    >
    <label
      >{$tr("Refresh interval (s)")}<input
        type="number"
        min="1"
        max="3600"
        bind:value={draft.intervalSeconds}
      /></label
    >
    <label
      >{$tr("Timeout (s)")}<input
        type="number"
        min="1"
        max="60"
        bind:value={draft.timeoutSeconds}
      /></label
    >
    {#if draft.mode !== "remote_command"}
      <label
        >{$tr("Failure threshold")}<input
          type="number"
          min="1"
          bind:value={draft.failureThreshold}
        /></label
      >
      <label
        >{$tr("Success threshold")}<input
          type="number"
          min="1"
          bind:value={draft.successThreshold}
        /></label
      >
      <p>
        {$tr(
          "Healthy ports may not be live in production. The first eligible port wins until it fails.",
        )}
      </p>
    {/if}
    {#if draft.mode === "http_probe"}
      <label>{$tr("GET path")}<input bind:value={draft.path} /></label>
      <label
        >{$tr("Host header")}<input
          placeholder={$tr("Remote host")}
          bind:value={draft.host}
        /></label
      >
      <label
        >{$tr("Expected status")}<input
          type="number"
          min="100"
          max="599"
          bind:value={draft.expectedStatus}
        /></label
      >
    {:else if draft.mode === "remote_command"}
      <label class="wide"
        >{$tr("Resolver command")}<textarea
          rows="2"
          spellcheck="false"
          bind:value={draft.command}
        ></textarea></label
      >
      <p>
        {$tr("Runs repeatedly as")}
        {endpoint}{$tr(
          ". Commands are saved and exported in plain text. Never include secrets. TunnelFlow cannot enforce read-only behavior.",
        )}
      </p>
      <label
        >{$tr("Use last valid port (s)")}<input
          type="number"
          min="0"
          max="3600"
          bind:value={draft.staleSeconds}
        /></label
      >
      <label class="check"
        ><input type="checkbox" bind:checked={draft.verifyTcp} />{$tr(
          "Verify TCP reachability",
        )}</label
      >
      <p>
        {$tr(
          "0 rejects new connections on failure. A positive limit may send traffic to an old deployment.",
        )}
      </p>
    {/if}
    {#if draft.mode !== "tcp_probe"}
      <label class="check wide"
        ><input
          type="checkbox"
          checked={review === reviewKey}
          onchange={(e) => (review = e.currentTarget.checked ? reviewKey : "")}
        />{draft.mode === "http_probe"
          ? $tr(
              "I verified that this GET endpoint exists and has no side effects.",
            )
          : $tr("I reviewed this command and confirm it is read-only.")}</label
      >
    {/if}
    {#if draft.mode === "remote_command"}
      <button
        type="button"
        disabled={busy || !!error || !canTest}
        onclick={test}
        >{busy ? $tr("Testing…") : $tr("Run test on connected tunnel")}</button
      >
      {#if !canTest}<p>
          {$tr(
            "Open an existing tunnel with the same SSH login to test without saving.",
          )}
        </p>{/if}
      {#if result && tested === reviewKey}<p role="status">{result}</p>{/if}
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  {/if}
</div>

<style>
  .fields {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-3);
    margin-top: var(--sp-3);
    font-size: var(--fs-body);
  }
  label {
    display: grid;
    gap: var(--sp-1);
    min-width: 0;
  }
  input:not([type="checkbox"]),
  select,
  textarea,
  button {
    min-width: 0;
    width: 100%;
    font: inherit;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    padding: var(--sp-2);
    border-radius: var(--radius-sm);
  }
  .check {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
  }
  .wide,
  p {
    grid-column: 1/-1;
  }
  p {
    color: var(--text-2);
    margin: 0;
    overflow-wrap: anywhere;
  }
  button {
    cursor: pointer;
    color: var(--accent);
  }
  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .error {
    color: var(--status-error-fg);
  }
</style>
