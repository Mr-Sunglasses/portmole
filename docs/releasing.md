# Releasing

1. Update `version` in `Cargo.toml`, run `cargo check` to update `Cargo.lock`, and merge that. The
   npm and pip packages take their version from there.
2. Tag the merged commit and push the tag:

   ```sh
   git checkout master && git pull
   git tag v0.2.0
   git push origin v0.2.0
   ```

   Creating the release and its tag on GitHub's release page works too. The files appear there once
   the workflow is done, after about five minutes.

The [release workflow](../.github/workflows/release.yml) then tests and builds every platform,
test-installs the npm and pip packages, and publishes to:

| Where           | Package                              | Turned on by the repository variable |
| --------------- | ------------------------------------ | ------------------------------------ |
| GitHub releases | binaries, used by `install.sh`       | always on                            |
| PyPI            | `portmole`                           | `PUBLISH_PYPI`                       |
| crates.io       | `portmole`                           | `PUBLISH_CRATES_IO`                  |
| npm             | `portmole-cli` (`portmole` is taken) | `PUBLISH_NPM`                        |

A published version can never be replaced on any of the registries, only followed by a new one.

## Setting up the registries

This is needed once. The registries then trust the workflow itself, so there are no tokens to store
or renew. For each of them, the trusted publisher is:

| Field             | Value           |
| ----------------- | --------------- |
| Owner             | `Mr-Sunglasses` |
| Repository        | `portmole`      |
| Workflow filename | `release.yml`   |
| Environment       | leave empty     |

### PyPI

PyPI can be set up before the first release:

1. Add a pending publisher for the project `portmole` at
   <https://pypi.org/manage/account/publishing/>.
2. Turn it on: `gh variable set PUBLISH_PYPI --body true`

### crates.io

crates.io requires the first version to be published by hand:

1. Create a token at <https://crates.io/settings/tokens>, then run this on the tagged commit:

   ```sh
   cargo login
   cargo publish --locked
   ```

2. Add the trusted publisher in the crate's settings, and revoke the token.
3. Turn it on: `gh variable set PUBLISH_CRATES_IO --body true`

### npm

The package has to exist before it can be set up, so publish the first version by hand, using the
file from the GitHub release:

1. ```sh
   gh release download v0.2.0 --pattern 'portmole-cli-*.tgz'
   npm login
   npm publish ./portmole-cli-0.2.0.tgz
   ```

2. Add the trusted publisher in the package's settings on npmjs.com, and allow it to use
   `npm publish`.
3. Turn it on: `gh variable set PUBLISH_NPM --body true`
