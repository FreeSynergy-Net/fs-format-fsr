# Checklist: fs-format-fsr

- [ ] First release 0.0.1 after the rows (security class: the tools read it).
- [ ] The tool `fs-release-chain repo-links` takes `parse` from this package instead of its own working copy (one wave: the copy is deleted).
- [ ] Add-only rule as a row of the reader once the first key that checks something exists (a key that removes a check is refused).
- [ ] Every repo gets its `.fs/repo.toml` (one head per repo; the creating step writes it).
- [ ] A text object reader for `title` and `description` (texts are objects) once the record needs a language.
- [ ] The row that parses the own record reads `../../../.fs/repo.toml` outside the crate folder, so the packaged crate's tests do not build: fix at the 0.0.1 release (workspace-level check or include the file).
- [ ] K1 (A2 15310): bound the whole text before `toml::from_str` (for example 4 KiB, one fault); before the first tag.
