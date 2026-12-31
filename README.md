# fs-format-fsr

The self-record of a repo: `.fs/repo.toml`, format `fsr/1`. Every repo says about itself what only it can say (name, display name, its kind, and for a repo without a description file of its own the title, icon name and description of a catalog; a program or module repo states none of them: the catalog reads program.toml or the sheet); the tools DISCOVER repos by reading these records and nobody keeps a master list. A catalog is a view built from the records and the index releases, never a source of facts. The reader is a pure function: closed keys, bounded values, a missing key means "not listed", every fault is listed. A record key may only ADD a check; statements of another party (a freeze, a security class, an owner pin) never live in the record.

**State: first slice.** The reader and its rows. Not used by anything yet; the first user is `fs-release-chain repo-links` (view and `patch-local`).

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
