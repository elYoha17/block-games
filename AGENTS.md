# Block Games — Development Instructions

## Documentation

- Read `docs/block-games-specifications.md` before
  implementing or modifying any functionality.
- Treat approved project specifications as the
  source of truth.
- Ask for clarification when requirements are ambiguous.

## Development

- Follow idiomatic Rust conventions.
- Keep game logic in Rust and rendering in TypeScript.
- Preserve modularity and separation of responsibilities.
- Use English for code identifiers.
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

## Workflow

- Follow the development phases defined in the documentation.
- Implement only the phase explicitly requested.
- Write and execute relevant tests.
- Run cargo fmt, cargo clippy and cargo test.
- Report completed work and any deviations.
- Wait for approval before starting the next phase.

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
