# Other people's mods in our packs

Each folder is the maker's own repository, as a submodule. `make external` downloads them; a normal clone and the release jobs skip them. One repository can hold several mods.

## Fix a bug in one

1. Get its newest main: `git -C external/<repo> fetch origin`.
2. Look for an open pull request of ours: `gh pr list --repo <owner>/<repo> --author JonathanLStoff`.
   - Open: check out its `rekkit/<mod>` branch and add the fix there.
   - None: start `rekkit/<mod>` from `origin/main`.
3. Is an open branch behind their main? `git log --oneline rekkit/<mod>..origin/main` lists what it lacks. If it lists anything, ask the user whether to rebase and sum up those changes. Do not rebase without a yes.
4. Fix it, build it, and see it work in the game.
5. Push the branch to our fork (`gh repo fork <owner>/<repo>`) and open the pull request to the owner. No release, and no version change unless the owner's rules ask for one.

## Use our fix in the packs

Ours goes before theirs: the internal pack and `make share-pack` take the `.hmod` from the draft release `internal-original-art` and only get a mod from Horizon when that release has none with its id.

- Build the `.hmod` from our branch and upload it to that draft release, in place of any older one of the same mod.
- Once the owner has merged the fix and Horizon lists that version, delete our file there. Until then ours stays, also when they publish a newer version without the fix.
- The public `.hpack` files can only name versions Horizon lists, so they get the fix when the owner publishes it.
