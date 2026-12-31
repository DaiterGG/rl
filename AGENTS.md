Commit all changes after edits.
before editing, if there where uncommited changes, commit them separately
do not build anything untill asked or required for task
if asked to operate in TODO mode, code only what you are explicitly told, using //todo instead of assuming more code or fixing bugs that appear in other parts of the code, just tell at the end about these intruduces bugs and unsupported behaviour
never create tests in TODO mode, unless asked
if asked to 'plan', do not make changes, explore the code first, give plan with implementation details, tradeoff explanations

## Rust style
- Do not add public mutating methods or thin public wrappers on ECS components/resources
  (for example, `Map::generate_walls` or `Map::update`). Keep state changes in the
  owning ECS update system and use private helpers; expose read-only accessors only when needed.