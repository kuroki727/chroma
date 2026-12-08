# Obsidian integration

Chroma generates a color-only CSS snippet for Obsidian. It maps semantic
palette roles to Obsidian variables and to the `--field-*` color variables
used by The Field Notes. The snippet leaves the selected theme, typography,
spacing, and other snippets under Obsidian’s control. Both Obsidian appearance
modes accept light and dark Chroma palettes.

## Configure on Linux

Create `${XDG_CONFIG_HOME:-$HOME/.config}/chroma/obsidian.toml` with the vault path.

```toml
vault = "~/Documents/My Vault"
# executable = "obsidian"
# live_vault_id = "VAULT_ID"
```

`vault` points to the directory containing `.obsidian`. Use a local
configuration file on each computer. `executable` can name an Obsidian launcher
on PATH or specify its absolute path. Git vaults need the migration below
before Chroma can write to them.

Run `chroma obsidian status` to check availability, then enable **Obsidian**
under **Appearance → Integrations** in Fieldnote Shell. The switch applies the
current palette immediately and follows Preset, Dynamic, Hybrid, and Custom
updates. It persists on Linux. The CLI provides the same apply and disable operations.

```sh
chroma desktop render --mode preset --preset field-notes | chroma obsidian apply
chroma obsidian disable
chroma obsidian rollback
```

Apply atomically writes `.obsidian/snippets/chroma.css` and adds `chroma` to
`enabledCssSnippets` in `.obsidian/appearance.json`. Disable removes that entry
and replaces the managed CSS with an inert comment so open windows can drop
the colors immediately. The adapter keeps a separate transaction journal per
vault in Chroma’s state directory. Rollback reverts the preceding transaction.
Rolling back the initial apply restores the original file bytes. Chroma reports
conflicts if an affected file was edited outside its journal.

Obsidian Desktop watches the CSS file and refreshes an already active snippet
as its contents change. Activation and deactivation also update the preference
on disk. For automatic window refresh on those transitions, enable the native
Obsidian CLI in Settings → General and set `live_vault_id` to the ID for this
vault in Obsidian’s local registry (`obsidian/obsidian.json` under the XDG
configuration directory). Chroma checks the ID against the configured path
and uses the native `reload` command for a running standard Linux instance.
Palette-only updates use the snippet watcher. With no native CLI connection,
reload the vault window if it was open when you first enabled the integration
or changed the snippet selection.

See [Obsidian CSS snippets](https://help.obsidian.md/snippets) and
[Obsidian CLI](https://help.obsidian.md/cli) for application requirements.

## Migrate a Git-synced vault

Add these patterns to the root `.gitignore`.

```gitignore
# Local Chroma integration
.obsidian/snippets/chroma.css

# Device-specific appearance settings
.obsidian/appearance.json

# Atomic Chroma writes
.obsidian/.chroma-*.tmp
.obsidian/snippets/.chroma-*.tmp
```

Git applies these rules to new files. If either target is already tracked, the
migration commit also needs to remove its index entry with
`git rm --cached -- <path>`. This preserves that device’s working copy. A
different device receiving the commit may have its copy removed during checkout.

1. Pause automatic Git synchronization on both devices. Keep the migration
   commit local until both backups have been verified.
2. Close Obsidian on Linux and iPhone. On each device, copy its own
   `.obsidian/appearance.json` to a private location outside the vault. On
   iPhone, use the Git client or a file manager that can access hidden
   directories and verify the backup opens as JSON.
3. On Linux, commit the ignore rules and the index removals. Check that
   `git ls-files -- .obsidian/appearance.json .obsidian/snippets/chroma.css`
   produces no output and that `git check-ignore` reports both paths. Keep
   the local Linux appearance file in place.
4. Once the iPhone backup is ready, publish the migration and pull it on the
   iPhone while Obsidian is closed. If the Git client reports a local
   appearance conflict, verify the external backup before resolving the
   migration in favor of removing the tracked path.
5. Restore the iPhone’s own backup to `.obsidian/appearance.json`. Check the
   Git client excludes the restored file and then reopen Obsidian to verify
   the iPhone’s theme and CSS snippet selection. Resume automatic sync.

Keep other snippets, themes, notes, attachments, and plugins in their existing
sync setup. The only device-specific Obsidian setting managed by Chroma is the
membership of `chroma` in `enabledCssSnippets`.
