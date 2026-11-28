# Contributing to Niron

English · [Русский](CONTRIBUTING.ru.md)

Niron is an early prototype. Read the [README](README.md), [core plan](docs/language-core-plan.en.md) and [growth criteria](docs/design-growth.en.md).

## Build and tests

The portable Windows package is in [Releases](https://github.com/LuwnFM/Niron/releases). For compiler development follow the source build requirements in README.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Add positive and negative regression tests for syntax or semantic changes, including diagnostic code/range. Check formatter idempotence and behavior preservation. FFI changes must document ABI, types, ownership, errors and tested platforms. Keep external runtimes optional for portable use. New ownership, generics and async designs require practical examples, clear errors and resource tests before syntax is fixed.

## Issues and pull requests

Use [Issues](https://github.com/LuwnFM/Niron/issues/new/choose). Include version, OS, minimal source, command, expected and actual output. Review/redact Niron-Check logs before sharing. Do not publish tokens, secrets or personal data.

PRs should record changes, tests, compatibility and known limitations; keep English and Russian usage instructions and specification synchronized. See [localization](docs/localization.md).

By intentionally submitting a contribution for inclusion, you offer the original material under MIT OR Apache-2.0 OR GPL-3.0-only, unless explicitly agreed otherwise. Submit only material you are authorized to license. Preserve third-party notices and identify any separately licensed content. No separate contributor license agreement or copyright assignment is required. See [LICENSING.md](LICENSING.md). Public aliases are sufficient for attribution.

For each release, bump the version in `Cargo.toml` and `Cargo.lock`, update the current release link and changed features or commands in both READMEs, and write English and Russian notes in `docs/releases/<version>.md`. Update examples and the website when their instructions or feature descriptions change. Keep the website download link pointed at the latest release. CI runs `python3 scripts/check-release.py` before publication.

Before publishing, review all changed files, generated assets, commit author and committer metadata, PR text, and release notes for unnecessary identifying information. Use only authorized public aliases and project or GitHub noreply addresses. Exclude private correspondence, personal information, credentials, private links, local absolute paths and unredacted logs. Use synthetic fixtures; keep technical decisions and verification evidence, not private communications. See [privacy guidance](PRIVACY.md).

Preserve Niron's own language identity and the [design acceptance criteria](docs/design-growth.en.md). Evaluate reference-language ideas against Niron's semantics and application scenarios rather than copying syntax or features for their own sake. Keep reproducible behavior comparison on the roadmap and distinguish implemented features from planned experiments.
