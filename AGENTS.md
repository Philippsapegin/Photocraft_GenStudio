# GenGate project rules

## PhotoCraft update workflow

- First install the latest stable official PhotoCraft in an isolated validation
  installation, preserving the user's working installation and profile.
- Attempt to deploy GenGate onto that installed build before reviewing the
  PhotoCraft changelog. Record the actual deployment result and any incompatibility.
- Then review the PhotoCraft release notes since the currently supported version.
  Identify changes that may affect GenGate and test those specific user scenarios
  on the new PhotoCraft. Do not repeat unaffected compatibility checks.
- Fix affected integration paths and rerun the failing or newly affected checks.
  Use synthetic backends and isolated profiles unless real inference is explicitly
  authorized. Keep normal build output in logs; inspect errors and final status.
- After deployment and the affected scenarios pass, build and verify the release
  package, update the user's installation, commit, push and publish the update when
  the user has requested publication. Never publish a known incompatible package.

## Windows installation ownership

- Setup and Direct belong to the signed-in desktop user. Do not elevate the
  whole installer or grant broad ACL access to another account's runtime.
- A protected/shared PhotoCraft host gets a verified personal copy and a user
  shortcut; the shared editor and other users' profiles/shortcuts stay unchanged.
- Elevation is limited to explicitly removing a legacy shared patch.
- See [Windows installation](docs/WINDOWS_INSTALLATION.md) for the account,
  profile, update and recovery boundaries and standard-user validation.

## User-facing release notes

- Write for the person installing and using GenGate: visible improvements,
  implemented fixes and necessary installation/update actions.
- State the supported PhotoCraft version once as compatibility information.
  Omit the engineering work needed to adapt to that version: source hooks,
  buffers, channels, crate changes, build details and internal updater wiring.
- Describe fixes by the user's symptom and resulting behavior.
- Omit unchanged features, absence of a fix, unsuccessful investigations and
  repeated statements that an issue was not reproduced or its cause was not found.
- Keep technical explanations, unresolved investigations and validation evidence
  in development/audit documents. Release notes are not a development log.
- Keep historical release tags and shipped assets immutable.

## Validation scope

Completed real-model coverage and user acceptance are recorded in
[model validation](docs/MODEL_VALIDATION.md). Consult that matrix before claiming
models are untested or planning a repeat inference run.

Automated checks use isolated profiles, synthetic backends and tiny CPU fixtures.
Real model inference requires the user's explicit authorization. Do not load
checkpoints, initialize CUDA for generation or modify the user's GPU Python
dependencies during an audit. Preserve user documents, preferences and models.
