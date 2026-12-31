# Changelog

Version = tag.

## Unreleased

- Added (AI-assisted by Claude Sonnet 5.5): the reader of the self-record `.fs/repo.toml` (format `fsr/1`): `parse` returns a `Record` or every fault; closed keys, `name` and `display` plain (`[a-z0-9-]{1,64}`, a display never starts with `fs-`), the catalog keys `kind` (closed list), `title`, `icon` (a name), `description` optional and bounded; a missing key means not listed. Rows in `tests/record.rs`.
