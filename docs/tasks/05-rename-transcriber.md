# Task 05 — Optional Rename: OpenAIFileTranscriber → OpenAIChatTranscriber

## Description
Rename `OpenAIFileTranscriber` to a more general and descriptive name (e.g., `OpenAIChatTranscriber` or `OpenAIChatAudioTranscriber`) to reflect that it uses a chat+audio flow rather than raw file transcription.

## Steps
1. Rename the type in `src/transcriber/mod.rs`:
   - `pub struct OpenAIFileTranscriber` → `pub struct OpenAIChatTranscriber` (or chosen name).
   - Update `impl` blocks and constructors accordingly.
2. Update all imports and references across the codebase:
   - `use crate::transcriber::OpenAIFileTranscriber` → `OpenAIChatTranscriber`.
   - Update `main.rs` selection logic to construct the renamed type.
3. Consider leaving a type alias temporarily for backwards compatibility if needed:
   ```rust
   pub type OpenAIFileTranscriber = OpenAIChatTranscriber;
   ```
   Remove the alias once all references are fully updated.
4. Ensure no functional behavior changes in this task—rename only.

## Acceptance Criteria
- Code compiles with the new name.
- All references are updated; no lingering uses of the old name in code or docs.
- No functional behavior changes introduced.

## Dependencies
- Independent, but do it after Task 02 to avoid conflicts with constructor changes.

## Handoff
- Communicate the new type name to developers working on Task 03 and Task 04 to reflect the rename in docs and wiring snippets.
