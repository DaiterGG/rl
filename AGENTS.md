Commit all changes after edits. I you found changes made before you, if they are not recent (30 minute), commit them separatly
before editing, if there where uncommited changes, commit them separately
do not build anything untill asked or required for task
if asked to operate in TODO mode, code only what you are explicitly told, using //todo instead of assuming more code or fixing bugs that appear in other parts of the code, just tell at the end about these intruduces bugs and unsupported behaviour
Never create tests in TODO mode, unless asked
if asked to 'plan', do not make changes, explore the code first, give plan with implementation details, tradeoff explanations
Never take screenshot with your tools

## Rust style
- Never create function or methods that have boy of one line: call to other function
- This is an executable-only crate; use `pub` instead of `pub(crate)`. Do not add `pub(crate)` declarations.

