# Block Games — Development Instructions

## Documentation

- Read `docs/block-games-specifications.md` for approved requirements
  and `docs/block-games-roadmap.md` for steps, checks and progress.
- Distinguish approved decisions from proposals in §18.2. If an open
  question affects the result, clarify it before changing that part.

## Development

- Follow idiomatic Rust conventions.
- Keep simulation, game rules and scoring in Rust. Use TypeScript
  for keyboard input and Canvas rendering.
- Preserve modularity and separation of responsibilities.
- Keep unfinished games out of the playable catalog.
- Do not introduce undocumented features or dependencies.

## Language Conventions

- Use English for all code identifiers, file names,
  modules, functions, types and code comments.
- Use French for all user-facing content.
- All menus, game names where appropriate, labels,
  instructions, notifications and error messages
  displayed to the user must be in French.
- Keep technical error messages and internal logs
  in English.
- Write Git commit messages in English.

## Roadmap workflow

- Work on one requested step or phase review at a time. On “reprends”,
  read the latest journal entry and find the first open step or review
  in phase order. If only a manual check or approval remains, report it
  and stop. An open box alone does not mean code is missing.
- **0.1 — Read-only inventory.** Inspect the branch, Git changes, project
  structure, configuration, scripts and tests. Cite evidence for each
  finding. Distinguish present, verified, missing and blocked work.
  Do not modify files, generate artifacts or update the roadmap.
- **Development step.** Verify existing work first. Implement only what
  the requested step lacks. Check its expected result and the scenarios
  mapped to its ID in the roadmap against §16 of the specifications.
- **Phase review (V0–V6).** Recheck the phase criteria, applicable §16
  scenarios and earlier functionality. Report regressions and the first
  action to take. Wait for approval before fixing issues or advancing.
- **Validation.** When asked to record approval, edit only the relevant
  boxes and the validation journal in the roadmap. Preserve its IDs,
  anchors and table format so the HTML tracker can reopen it. Record
  the date, ID, status, evidence or discrepancy, and next action.
  Check only verified, user-approved items. A step requires its linked
  scenarios, and a review requires all its steps and scenarios. If a
  regression is confirmed, flag the affected cases, step and review
  for reopening in the next authorized roadmap update.
- Stop after the requested action. Approval to record a result does
  not authorize starting the next step or phase.

## Checks and reporting

- For code changes, add or update relevant tests. Use simulated time,
  controlled randomness and an isolated test database. Run
  `cargo fmt --check`, `cargo clippy` and `cargo test` in `src-tauri/`,
  plus the repository's TypeScript build. Verify visual behavior in
  the native Tauri window when available.
- Report briefly in French. Give the ID, changes or findings, evidence,
  failed or skipped checks and reasons, remaining manual tests, IDs
  ready for approval and the next action. Include the version and Git
  recommendation described below when applicable.

## Application Versioning (SemVer 2.0.0)

- Own the versioning decision. Choose the next version and explain
  it briefly in French. Do not ask the user to pick a number.
- At the end of each task, report the current app version and the
  recommended next version, or explain why no bump is needed.
  Change version files only when preparing a requested release.
- Compare the actual changes intended for release with the last
  published Block Games release on the same release line. Include
  committed and pending changes in scope. Verify the diff against
  release history instead of relying on commit titles or phase numbers.
- Apply the highest required bump once per release. Reuse an already
  prepared target if it still fits. Never reuse a published version.
- For a first development release, keep an existing valid unpublished
  version or default to `0.1.0` if no version exists. If release history
  is unavailable, report the uncertainty before editing version files.
- Treat documented public interfaces, supported upgrade paths and
  compatibility with existing player records as the product contract.
  From `1.0.0` onward, follow these rules:
  - PATCH for backward-compatible fixes.
  - MINOR for compatible features or public deprecations. Reset PATCH.
  - MAJOR for incompatible changes. Reset MINOR and PATCH.
- During `0.x` development, use PATCH for fixes and MINOR for features
  or breaking changes. Flag breaking changes explicitly. Move to
  `1.0.0` when the first stable release is requested.
- Documentation, tests and internal refactoring alone require no
  bump when the shipped product is unchanged.
- Resolve the effective Tauri version from `src-tauri/tauri.conf.json`,
  its referenced package file or the Cargo fallback. Preserve the
  existing source of truth. Update only matching app version fields
  and affected lockfiles. Keep dependency and SQLite schema versions
  independent. Verify the built application and installer versions
  when available, and report any checks that could not run.
- Never create or push tags, push commits or publish releases without
  explicit approval. Preparing a release does not authorize publication.

## Git and Commit Messages

- At the end of every execution, inspect the actual
  repository changes using:
  - `git status --short`
  - `git diff`
  - `git diff --cached`
- Inspect relevant untracked files as well.
- Propose one Git commit message in English based
  exclusively on the actual repository changes,
  including existing changes from previous executions.
- Do not base the message solely on the current task
  or execution summary.
- Follow the Conventional Commits format:
  `type(scope): short message`
- The scope is optional.
- Use the imperative mood and keep the message concise.
- If there are no changes, do not propose a commit message.
- Never stage or commit changes without explicit approval.
