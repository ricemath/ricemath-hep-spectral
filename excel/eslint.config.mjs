import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";

const prefix = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(prefix, "node_modules", "_"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");

const here = import.meta.dirname;
const program = typescript.createProgram(
  [
    join(here, "src/engine.ts"),
    join(here, "src/functions.ts"),
    join(here, "src/register.ts"),
    join(here, "tests/addin.test.ts"),
    join(here, "tests/dispatch.test.ts"),
    join(here, "tests/docs.test.ts"),
    join(here, "tests/replay.test.ts"),
    join(here, "tests/lib/fixtures.ts"),
  ],
  {
    strict: true,
    noEmit: true,
    target: typescript.ScriptTarget.ES2022,
    module: typescript.ModuleKind.NodeNext,
    moduleResolution: typescript.ModuleResolutionKind.NodeNext,
    erasableSyntaxOnly: true,
    allowImportingTsExtensions: true,
    verbatimModuleSyntax: true,
    noUncheckedIndexedAccess: true,
    types: ["node"],
    typeRoots: [join(prefix, "node_modules", "@types")],
  },
);

export default tseslint.config({
  files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
  extends: [tseslint.configs.strictTypeChecked, tseslint.configs.stylisticTypeChecked],
  languageOptions: {
    parserOptions: {
      programs: [program],
      tsconfigRootDir: import.meta.dirname,
    },
  },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
