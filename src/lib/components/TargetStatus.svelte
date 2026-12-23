<script lang="ts">
  import { tr, locale } from "../i18n";

  import type { ForwardConfig, ForwardStatus, TargetStatus } from "../types";
  import { targetStatus, refreshTarget } from "../ipc";
  let { forward, status }: { forward: ForwardConfig; status: ForwardStatus } =
    $props();
  let snapshot = $state<TargetStatus | null>(null);
  let error = $state("");
  let refreshing = $state(false);
  $effect(() => {
    const id = forward.id;
    snapshot = null;
    error = "";
    if (status !== "connected") return;
    let stopped = false,
      timer: ReturnType<typeof setTimeout>;
    async function load() {
      try {
        const s = await targetStatus(id);
        if (!stopped) {
          snapshot = s;
          error = "";
        }
      } catch (e) {
        if (!stopped) {
          error = String(e);
          snapshot = null;
        }
      }
      if (!stopped) timer = setTimeout(load, 1000);
    }
    void load();
    return () => {
      stopped = true;
      clearTimeout(timer);
    };
  });
  async function refresh() {
    refreshing = true;
    try {
      await refreshTarget(forward.id);
    } catch (e) {
      error = String(e);
    } finally {
      refreshing = false;
    }
  }
  const stamp = (v?: string | null) =>
    v ? new Date(v).toLocaleString($locale) : "—";
</script>

<details>
  <summary
    >SSH {$tr(status.slice(0, 1).toUpperCase() + status.slice(1))} · {snapshot?.available
      ? $tr("Active")
      : snapshot?.checked
        ? $tr("Unavailable")
        : $tr("Waiting")}{snapshot?.port
      ? " · " +
        (snapshot.available ? "" : $tr("Last ")) +
        forward.remoteHost +
        ":" +
        snapshot.port
      : ""}</summary
  >
  {#if snapshot?.message || error}<p role="status">
      {error || $tr(snapshot?.message ?? "")}
    </p>{/if}
  {#each snapshot?.candidates ?? [] as c (c.port)}
    <p class="mono">
      {c.port} · {c.healthy === null
        ? $tr("Unchecked")
        : c.healthy
          ? $tr("Healthy")
          : $tr("Unhealthy")}
      {c.successes || c.failures || ""}
    </p>
  {/each}
  <p>
    {$tr("Checked")}
    {stamp(snapshot?.checked)}
    {$tr("· Switched")}
    {stamp(snapshot?.switched)}
  </p>
  <button
    type="button"
    disabled={status !== "connected" || refreshing}
    onclick={refresh}>{$tr("Refresh now")}</button
  >
  {#if snapshot?.history.length}<h4>{$tr("Switch history")}</h4>
    {#each snapshot.history as change, i (i)}<p>{change}</p>{/each}{/if}
</details>

<style>
  details {
    grid-column: 2/-1;
    min-width: 0;
    overflow-wrap: anywhere;
    font-size: var(--fs-body);
    color: var(--text-2);
  }
  summary,
  button {
    cursor: pointer;
    color: var(--accent);
  }
  p,
  h4 {
    margin: var(--sp-2) 0;
  }
  button {
    background: var(--surface-2);
    border-radius: var(--radius-sm);
    padding: var(--sp-2);
  }
</style>
