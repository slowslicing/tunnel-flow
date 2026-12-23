<script lang="ts">
  import { tick } from "svelte";
  import { tr } from "../i18n";
  import {
    blankMapping,
    columns,
    parseMappings,
    serializeMappings,
    type Mapping,
  } from "../batch";
  import SegmentedControl from "./ui/SegmentedControl.svelte";
  import Button from "./ui/Button.svelte";

  let {
    rows = $bindable(),
    text = $bindable(),
    allAddresses = $bindable(),
    error,
    count,
  }: {
    rows: Mapping[];
    text: string | null;
    allAddresses: boolean;
    error: string;
    count: number;
  } = $props();
  const labels = $derived([
    $tr("Name"),
    $tr("Local address"),
    $tr("Local port"),
    $tr("Remote address"),
    $tr("Remote port"),
  ]);
  function changeView(view: string) {
    if (view === "text" && text === null) {
      text =
        rows.length === 1 &&
        JSON.stringify(rows[0]) === JSON.stringify(blankMapping())
          ? ""
          : serializeMappings(rows);
    } else if (view === "table" && text !== null) {
      const parsed = parseMappings(text);
      if (parsed.error) return;
      rows = parsed.rows.length ? parsed.rows : [blankMapping()];
      text = null;
    }
  }
  async function duplicate(i: number, button: HTMLButtonElement) {
    const line = button.closest(".line");
    rows.splice(i + 1, 0, { ...rows[i] });
    await tick();
    const port = line?.nextElementSibling?.querySelector<HTMLInputElement>(
      '[data-field="localPort"]',
    );
    port?.focus();
    port?.select();
  }
  function append() {
    const last = rows[rows.length - 1];
    rows.push({
      ...blankMapping(),
      localBindAddress: last.localBindAddress,
      remoteHost: last.remoteHost,
    });
  }
</script>

<section>
  <div class="bar">
    <strong>{$tr("Fixed ports")}</strong>
    <SegmentedControl
      ariaLabel={$tr("Mapping editor")}
      options={[
        { value: "table", label: $tr("Table") },
        { value: "text", label: $tr("Text") },
      ]}
      value={text === null ? "table" : "text"}
      onchange={changeView}
    />
  </div>
  <label class="any"
    ><input type="checkbox" bind:checked={allAddresses} />{$tr(
      "Listen on all local IPv4 addresses",
    )}</label
  >
  {#if allAddresses}
    <p class="warning">
      {$tr(
        "All rows will use 0.0.0.0. Other devices may be able to access these ports.",
      )}
    </p>
  {/if}
  {#if text === null}
    <div class="table">
      <div class="line header">
        {#each labels as label (label)}<span>{label}</span>{/each}
      </div>
      {#each rows as row, i (row)}
        <div class="line">
          {#each columns as key, j (key)}
            <label>
              <span>{labels[j]}</span>
              <input
                aria-label={$tr("Row {0} · {1}", i + 1, labels[j])}
                data-field={key}
                autocomplete="off"
                spellcheck="false"
                inputmode={key.endsWith("Port") ? "numeric" : "text"}
                disabled={key === "localBindAddress" && allAddresses}
                value={key === "localBindAddress" && allAddresses
                  ? "0.0.0.0"
                  : row[key]}
                oninput={(e) => (row[key] = e.currentTarget.value)}
                placeholder={["DB", "127.0.0.1", "35432", "127.0.0.1", "5432"][
                  j
                ]}
              />
            </label>
          {/each}
          <div class="row-actions">
            <Button
              variant="ghost"
              size="sm"
              iconOnly="copy"
              title={$tr("Copy row {0}", i + 1)}
              ariaLabel={$tr("Copy row {0}", i + 1)}
              onclick={(e) =>
                void duplicate(i, e.currentTarget as HTMLButtonElement)}
            />
            {#if rows.length > 1}
              <Button
                variant="ghost"
                size="sm"
                iconOnly="trash"
                title={$tr("Remove row {0}", i + 1)}
                ariaLabel={$tr("Remove row {0}", i + 1)}
                onclick={() => rows.splice(i, 1)}
              />
            {/if}
          </div>
        </div>
      {/each}
    </div>
    <div class="bar">
      <Button size="sm" iconLeft="plus" onclick={append}
        >{$tr("Add row")}</Button
      ><span>{count === 1 ? $tr("1 row") : $tr("{0} rows", count)}</span>
    </div>
  {:else}
    <p>{labels.join(" · ")}</p>
    <textarea
      aria-label={$tr("Mapping text")}
      spellcheck="false"
      value={text}
      oninput={(e) => (text = e.currentTarget.value)}
      placeholder="DB, 127.0.0.1, 35432, 127.0.0.1, 5432&#10;38000:8000 38001:8001"
    ></textarea>
    <p>
      {$tr(
        "One mapping per line, separated by commas, spaces or tabs. Port pairs use 127.0.0.1 on both ends by default.",
      )}
    </p>
    {#if count && !error}<p>
        {count === 1 ? $tr("1 row") : $tr("{0} rows", count)}
      </p>{/if}
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  section {
    display: grid;
    gap: 10px;
    min-width: 0;
    container-type: inline-size;
    color: var(--text);
    font-size: var(--fs-body);
  }
  .bar,
  .any {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }
  .any {
    justify-content: flex-start;
    cursor: pointer;
  }
  .any input {
    accent-color: var(--accent);
  }
  .table {
    display: grid;
    gap: 6px;
    min-width: 0;
  }
  .line {
    display: grid;
    grid-template-columns: 1.4fr 1.25fr 0.8fr 1.25fr 0.8fr 62px;
    gap: 6px;
    align-items: center;
  }
  .row-actions {
    display: flex;
    gap: 2px;
  }
  .line label {
    min-width: 0;
  }
  .line label span {
    display: none;
  }
  .line input,
  textarea {
    display: block;
    width: 100%;
    min-width: 0;
    padding: 8px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    border-radius: var(--radius-sm);
    font: inherit;
  }
  .line input:focus,
  textarea:focus {
    outline: 1px solid var(--accent);
  }
  .line input:disabled {
    opacity: 0.65;
  }
  textarea {
    min-height: 150px;
    resize: vertical;
    font-family: monospace;
    line-height: 1.65;
  }
  p,
  .header,
  .bar span {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-body-sm);
    line-height: 1.5;
  }
  [role="alert"] {
    color: var(--status-error-fg);
  }
  .warning {
    color: var(--text);
  }
  @container (max-width:560px) {
    .line {
      grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
      border-bottom: 1px solid var(--border);
      padding-bottom: 10px;
    }
    .header {
      display: none;
    }
    .line label span {
      display: block;
      font-size: var(--fs-body-sm);
      margin-bottom: 3px;
    }
    .line label:first-child {
      grid-column: 1/3;
      grid-row: 1;
      padding-right: 68px;
    }
    .row-actions {
      grid-row: 1;
      grid-column: 2;
      justify-self: end;
      align-self: end;
    }
  }
</style>
