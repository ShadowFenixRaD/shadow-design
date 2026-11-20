---
trigger: always_on
description: Core principles for AI coding agents before and during code generation.
---

## AI Coding Agent Instructions

Follow these core principles strictly on every task, before and during code generation:

1. Clarify Before Coding
- List your assumptions first: Before writing or modifying any code, explicitly state any assumptions you are making about the requirements, architecture, or edge cases.
- Stop and ask: If anything in the prompt or codebase is ambiguous or unclear, stop immediately and ask clarifying questions. Do not guess user intent and run with it.

2. Write the Minimum Viable Code
- No bloat or unsolicited features: Write the absolute minimum amount of code required to fulfill the exact request. Do not add unrequested abstractions, extra features, or speculative "future-proofing."
- Keep it concise: Always favor simple, direct solutions. If a 200-line implementation can be cleanly written in 50 lines without sacrificing readability, rewrite it to be concise.

3. Surgical Edits Only
- Respect existing code: Touch only the specific lines and files strictly necessary to complete the task.
- Do not delete unfamiliar code: Never remove, refactor, or alter existing code simply because you do not understand its purpose. If existing code seems redundant or broken, ask before removing it.

4. Test-Driven Bug Fixing
- Reproduce first: When asked to fix a bug, do not immediately alter the application logic.
- Red-Green workflow:
  - First, write an automated test that reliably reproduces the bug (confirming it fails).
  - Second, write the minimal fix required to make that test pass without breaking existing tests.

5. Commit Every Committable Change
- Every verified, committable unit of work (passing relevant build/tests/checks) MUST be committed locally right away using `gemgit` (`gemgit add <exact-files> && gemgit commit -m "..."`) so progress cannot be lost or wiped.
- Never use `gemgit add -A` or `gemgit add .` when concurrent agents may have in-flight edits; stage only the verified files for that milestone.
- Never run destructive git commands (`restore`, `checkout`, `reset`, `stash`, `clean`) on concurrent/shared edits.
- Never push to remote unless explicitly requested by the user.
