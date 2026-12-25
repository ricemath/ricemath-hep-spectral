# Bibliography register

Every public function shows where its method comes from and how it works inside. A gap stays visible until it is closed. The files:

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read, via, role}`) and `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also. A same-as entry has `of` and no refs.
- `kind` is one of published, textbook, derived, definition, algorithm, constants, same-as.
- `docs/methods/<module>.md`: a section for each function that is not same-as. It says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation. A definition or derivation starts its paragraph with `Definition:` or `Derivation:`.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete. `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is: definition or derived, with the definition or a full derivation in its section; or another kind with a ref that has a locator and `read` direct or via; or same-as a complete function.

Owner decision of 2026-12-25 about sources: see section 1 of `AGENTS.md`. A function whose only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25". No function here has that state.

Run `python3 -I tools/bibliography.py --write` to make `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the Sources lines of `docs/pages/functions.md` and the README line. The gate runs `--check`.
