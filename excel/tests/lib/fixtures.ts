import { readFile } from "node:fs/promises";

/** One `R` line of the native results file. */
export interface ResultLine {
  readonly precision: string;
  readonly fn: number;
  readonly label: string;
  readonly args: readonly number[];
  readonly out: readonly number[];
  readonly status: number;
  readonly field: string;
}

/** A fixture row: column name to text. */
export type Row = Readonly<Record<string, string>>;

const view = new DataView(new ArrayBuffer(8));

/** The 16 hex digits of a double. */
export function bitsOf(x: number): string {
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

function fromBits(hex: string): number {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}

/** A comma list of hex words; `-` is the empty list and is never parsed as hex. */
export function hexList(text: string): number[] {
  return text === "-" || text === "" ? [] : text.split(",").map(fromBits);
}

/** The `f64` result lines of the results file; other lines (END, f32) are not returned. */
export async function readResults(path: string): Promise<ResultLine[]> {
  const text = await readFile(path, "utf8");
  const lines: ResultLine[] = [];
  for (const line of text.split("\n")) {
    const f = line.split("\t");
    if (f[0] !== "R" || f[1] !== "f64") {
      continue;
    }
    lines.push({
      precision: f[1],
      fn: Number(f[2]),
      label: f[3] ?? "",
      args: hexList(f[4] ?? "-"),
      out: hexList(f[5] ?? "-"),
      status: Number(f[6]),
      field: f[7] ?? "-",
    });
  }
  return lines;
}

/** A tab separated fixture file: the `#` lines and empty lines are skipped, the first line is the header. */
export async function readTsv(path: string): Promise<Row[]> {
  const text = await readFile(path, "utf8");
  const lines = text.split("\n").filter((l) => l !== "" && !l.startsWith("#"));
  const header = (lines.shift() ?? "").split("\t");
  return lines.map((l) => {
    const f = l.split("\t");
    return Object.fromEntries(header.map((h, i) => [h, f[i] ?? ""]));
  });
}
