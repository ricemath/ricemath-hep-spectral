# First release

This page lists the steps of the owner. The factory does not publish, push or tag.
The version is `0.1.0`. `Cargo.toml` has no `publish = false`.

## crates.io

Tag: `v<version>`. Workflow: `.github/workflows/release.yml`.

1. Check that the version in `Cargo.toml` is the version to publish. Merge any change.
2. On crates.io, add a trusted publisher: repository `ricemath/ricemath-hep-spectral`, workflow `release.yml`, environment `crates-io`.
3. On GitHub, create the environment `crates-io`.
4. Start `release` by hand (manual start) and check that the job `check` passes.
5. Push the tag `v<version>`. The tag must equal `v` plus the version of `Cargo.toml`.

Check: open `https://crates.io/crates/ricemath-hep-spectral` and see the version. Then run `cargo add ricemath-hep-spectral` in a new project and build it.

## npm

Tag: `npm-v<version>`. Workflow: `.github/workflows/npm.yml`.

1. Set the version in `wasm/js/package.json`. Merge this change.
2. On npmjs.com, add a trusted publisher for `@ricemath/hep-spectral`: workflow `npm.yml`, environment `npm`. For a new package, make the first release by hand, then add the publisher.
3. On GitHub, create the environment `npm`.
4. Start `npm` by hand. It is a dry run.
5. Push the tag `npm-v<version>`.

Check: run `npm view @ricemath/hep-spectral version`. Then install the package in a new folder and call `init()`.

## CPAN

Tag: `perl-v<version>`. Workflow: `.github/workflows/cpan.yml`.

1. Set the version in `perl/lib/Math/RiceMath/HepSpectral.pm`. Merge this change.
2. On GitHub, create the environment `cpan`.
3. Start `CPAN` by hand. It is a dry run.
4. Push the tag `perl-v<version>`. The job `publish` checks the tag and keeps the tarball as the artifact `perl-dist-checked`.
5. PAUSE has no OpenID Connect login and the repository stores no secret. Download the tarball and upload it yourself with `cpan-upload` or the PAUSE web page.

Check: open `https://metacpan.org/dist/Math-RiceMath-HepSpectral`. Then run `cpanm Math::RiceMath::HepSpectral`.

## Go

Tag: `go/v<version>`. The module is in the folder `go/`, so its tags have the prefix `go/`. The module path is `ricemath.com/hep-spectral`.

1. Serve the `go-import` meta tag at `https://ricemath.com/hep-spectral` so that the path points to `https://github.com/ricemath/ricemath-hep-spectral`, subdirectory `go`.
2. Push the tag `go/v<version>`.
3. Ask the proxy once: `GOPROXY=https://proxy.golang.org go list -m ricemath.com/hep-spectral@v<version>`.

Check: open `https://pkg.go.dev/ricemath.com/hep-spectral`. The page shows the licence MIT OR Apache-2.0.

## PyPI

Tag: `py-v<version>`. Workflow: `.github/workflows/wheels.yml`.

1. On PyPI, add a trusted publisher for `pyrmathhepspectral`: workflow `wheels.yml`, environment `pypi`.
2. On GitHub, create the environment `pypi`.
3. Push the tag `py-v<version>`. The job `publish` uploads the wheels.
