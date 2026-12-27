import { readFileSync } from "node:fs";
import { join } from "node:path";

/** One row of `tests/fixtures/values.tsv`. */
export interface FixtureRow {
  fn: string;
  /** The arguments, split at `;`. */
  args: string[];
  /** Empty, or the kind of the error. */
  error: string;
  /** The expected value as a flat list. */
  value: number[];
  /** The size for the error limit. */
  scale: number;
}

/** A list with commas as numbers. */
export function numbers(text: string | undefined): number[] {
  return (text ?? "")
    .split(",")
    .filter((t) => t !== "")
    .map(Number);
}

/** The rows of the fixture file: `#` lines and the header are skipped. */
export function readFixtures(root: string): FixtureRow[] {
  const text = readFileSync(join(root, "tests", "fixtures", "values.tsv"), "utf8");
  const rows: FixtureRow[] = [];
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#") || line.startsWith("function\t")) continue;
    const [fn = "", args = "", error = "", value = "", scale = "1"] = line.split("\t");
    // A row with an error kind has no value; the rejection tests cover the errors.
    if (error !== "") continue;
    rows.push({ fn, args: args.split(";"), error, value: numbers(value), scale: Number(scale) });
  }
  return rows;
}

/** A flat list as a column range. */
export function col(values: readonly number[]): number[][] {
  return values.map((x) => [x]);
}

/** A flat list as a range of rows with `cols` values. */
export function rowsOf(values: readonly number[], cols: number): number[][] {
  return Array.from({ length: values.length / cols }, (_, i) =>
    values.slice(i * cols, (i + 1) * cols),
  );
}
