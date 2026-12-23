import { translate } from "./i18n";
import { isValidPort } from "./validation";
import type { ForwardConfig } from "./types";

export const columns = [
  "name",
  "localBindAddress",
  "localPort",
  "remoteHost",
  "remotePort",
] as const;
export type Mapping = Record<(typeof columns)[number], string>;
export const blankMapping = (): Mapping => ({
  name: "",
  localBindAddress: "127.0.0.1",
  localPort: "",
  remoteHost: "127.0.0.1",
  remotePort: "",
});

export function serializeMappings(rows: Mapping[]) {
  return rows
    .map((row) => columns.map((key) => row[key]).join("\t"))
    .join("\n");
}

export function parseMappings(source: string) {
  const rows: Mapping[] = [];
  for (const [i, line] of source.split(/\r?\n/).entries()) {
    if (!line.trim()) continue;
    const pairs = line.trim().split(/[\s,，]+/);
    if (pairs.every((x) => /^\d+:\d+$/.test(x))) {
      for (const pair of pairs) {
        const [localPort, remotePort] = pair.split(":");
        rows.push({
          ...blankMapping(),
          name: `${localPort} → ${remotePort}`,
          localPort,
          remotePort,
        });
      }
      continue;
    }
    const parts = (
      line.includes("\t")
        ? line.split("\t")
        : /[,，]/.test(line)
          ? line.split(/[,，]/)
          : line.trim().split(/\s+/)
    ).map((x) => x.trim());
    if (parts.length !== 5)
      return {
        rows,
        error: translate("Line {0}: enter five columns or port pairs.", i + 1),
      };
    const [name, localBindAddress, localPort, remoteHost, remotePort] = parts;
    rows.push({ name, localBindAddress, localPort, remoteHost, remotePort });
  }
  return { rows, error: "" };
}

export function mappingError(rows: Mapping[], existing: ForwardConfig[]) {
  const endpoints = new Map<number, Set<string>>();
  function record(host: string, port: number) {
    const addr = host.trim().toLowerCase();
    const set = endpoints.get(port) ?? new Set<string>();
    const conflict =
      set.has(addr) ||
      set.has("0.0.0.0") ||
      (addr === "0.0.0.0" && set.size > 0);
    set.add(addr);
    endpoints.set(port, set);
    return conflict;
  }
  for (const f of existing) record(f.localBindAddress, f.localPort);
  for (const [i, row] of rows.entries()) {
    if (columns.some((k) => !row[k].trim()))
      return translate("Row {0}: complete all five fields.", i + 1);
    if (
      [row.localPort, row.remotePort].some(
        (v) => !/^\d+$/.test(v) || !isValidPort(Number(v)),
      )
    )
      return translate("Row {0}: use ports from 1 to 65535.", i + 1);
    if (
      [row.localBindAddress, row.remoteHost].some((v) =>
        /[\s,，]/.test(v.trim()),
      )
    )
      return translate("Row {0}: check the addresses.", i + 1);
    if (record(row.localBindAddress, Number(row.localPort)))
      return translate(
        "Row {0}: local binding conflicts with another tunnel on port {1}.",
        i + 1,
        row.localPort,
      );
  }
  return "";
}

export function mappingInput(row: Mapping) {
  return {
    ...row,
    name: row.name.trim(),
    localBindAddress: row.localBindAddress.trim(),
    remoteHost: row.remoteHost.trim(),
    localPort: Number(row.localPort),
    remotePort: Number(row.remotePort),
  };
}
