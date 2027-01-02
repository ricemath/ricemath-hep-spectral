Status: draft for the owner. Not posted.

Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists. Replace `FULL_COMMIT` in the install line with the 40-digit commit, or with a tag that `git tag -l` shows, and check that it exists.
- The rules of each venue were read again on the day of the post.
- The Blood version of the text is still the tested one (Blood 0.0.25).
- The fault-report link is checked. No issues page of this repository is named in the repository yet.

Nothing was posted, sent or submitted in this run. No account was made and no log-in was made.

## Venues

The run could not read web pages. Each venue below is therefore marked `not read in this run`. No rule or link below is a fact from the run.

What the compiler and the repository state:

- `blood guide packages` (Blood 0.0.25, read on 2027-01-01) prints the package manual of Blood. In the part read in this run (the top 60 lines) it names no news place, no forum, no chat and no discussion page.
- `blood/README.md` names no venue for announcements. It names the package folder and the source folder only.
- `blood/README.md`, the section `Source`, links to the folder `blood/`. It names no issues page for this package.

Venues of the Blood project (the pages named in the task; not read in this run):

### Blood project README

- Name: Blood project README.
- Link: https://github.com/anomalyco/blood
- What it is: the main page of the Blood project.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date read: not read in this run.

### Blood contribution rules

- Name: contribution rules of the Blood project.
- Link: not read in this run.
- What it is: the page that states who may post and how.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted: not read in this run.
- Date read: not read in this run.

### Blood discussions

- Name: discussions of the Blood project.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted: not read in this run.
- Date read: not read in this run.

### List of packages of Blood

- Name: list of packages of the Blood project.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted: not read in this run.
- Date read: not read in this run.

### Chat or forum of Blood

- Name: chat or forum of the Blood project, if the Blood project names one.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted: not read in this run.
- Date read: not read in this run.

### General news place for programming languages

- No such place is named by a page of the Blood project in this run. Not read in this run.

## Texts

### Short text (at most 280 characters)

ricemath-hep-spectral now has a native Blood package in blood/hep_spectral. It has no C code and no dependencies. Each ported function gives the same bits as the Rust library in the tests. Tested with Blood 0.0.25. Blood is pre-alpha. MIT or Apache-2.0.

### Paragraph

ricemath-hep-spectral turns measured signals of a particle-physics experiment into the numbers a physicist wants. The Blood port is a native Blood package in the folder blood/hep_spectral. It calls no C library and no Rust library, and it needs no host access (caps: []). Each ported function gives the same bits as the Rust library in the tests of the repository. Thirty-nine functions are in the package. The functions named in the line `Not in this language:` of blood/README.md are not. The package is tested with Blood 0.0.25 only. Blood is pre-alpha, and this package is young. The library is under the MIT licence or the Apache Licence 2.0, at your option. To add the package, run `blood pkg add github:ricemath/ricemath-hep-spectral@FULL_COMMIT --path blood/hep_spectral`. Report a fault on the issues page of the repository.

### Long text

Title: ricemath-hep-spectral: a native Blood package for particle-physics signals

ricemath-hep-spectral is a library for particle-physics data. It smears curves like a real detector. It models pileup. It reads pulses and beam frequencies from noisy samples.

Now there is a port in Blood. The port is a native Blood package. It lives in the folder blood/hep_spectral. It has no C code. It calls no Rust library. It has no dependencies, and it needs no host access. Its capability list is empty: caps: [].

Each ported function gives the same bits as the Rust library. The tests of the repository check this. The package has 39 functions. Some functions of the Rust library are not yet in the package. The line "Not in this language:" in the Blood README lists them. Most of them need a square-root or hypot kernel that Blood 0.0.25 does not yet have.

Blood is pre-alpha. It changes often. It is not for production use. This package is young. It is tested with Blood 0.0.25 only.

The licence is MIT or Apache Licence 2.0, at your option.

To add the package, run:

blood pkg add github:ricemath/ricemath-hep-spectral@FULL_COMMIT --path blood/hep_spectral

If you find a fault, report it on the issues page of the repository.

## Truth: what proves each statement

- Native Blood package, folder blood/hep_spectral: `blood/README.md` line 24 and the folder listing of `blood/hep_spectral/`.
- No C code: `find blood/hep_spectral -name "*.c" -o -name "*.h"` gives no output (run 2027-01-01); `blood/README.md` line 11 says the package calls no C library and no Rust library.
- No dependencies and `caps: []`: `blood/README.md` line 24.
- Same bits as the Rust library in the tests: `blood/README.md` (for example lines 191, 296 and 356: "has the same bits as"); the test files `blood/hep_spectral/error_tests.blood`, `blood/hep_spectral/image_tests.blood` and `blood/hep_spectral/inversion_tests.blood`.
- 39 functions: `python3 -I tools/check_blood.py --names` prints `Blood names: ok, 39 functions` (run 2027-01-01).
- Functions not in the package: the line `Not in this language:` in `blood/README.md` line 119.
- Tested with Blood 0.0.25: `blood/README.md` line 9; `blood --version` prints `blood 0.0.25` (run 2027-01-01).
- Blood is pre-alpha and not for production use: `blood/README.md` line 9.
- The package is young: `blood/README.md` line 442 (version 0.1.0, not published yet).
- Licence MIT or Apache Licence 2.0: `blood/README.md` line 447; `LICENSE-MIT`; `LICENSE-APACHE`.
- Install line: `blood/README.md` line 20. The text uses the same line, with `FULL_COMMIT` to be replaced by a commit that exists (see the checks above).
- Fault report: no issues page of this repository is named in the repository. The link is not verified and is left to the owner (see the checks above).
- Speed numbers: none are in the texts. `blood/PERFORMANCE.md` holds the measured numbers, with their conditions.
- Tags: `git tag -l` shows only `py-v0.1.0`. No Blood tag or release is named in the texts. The install line uses `FULL_COMMIT`, which is a place for a commit and not a tag name.
