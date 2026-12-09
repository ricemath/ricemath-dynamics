# Worker notes demand-d6aa0403265c44c9acf52dceb0e9c35a
- Goal: replace/insert factory-progress block in README.md only.
- Plan: check for markers; if absent insert after first heading; no other changes.
- Validate: grep markers count, git diff --stat shows README.md only.
- Inserted block after first heading; checking diff.
- Last: marker count 2, diff README only. Committing; gate next.
- Final: README commit b5d02821 made; gate red on readme test; NEEDS_OWNER.json written.
