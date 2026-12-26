# qqdocs

**English** · [简体中文](./README.zh-CN.md) · [日本語](./README.ja.md) · [한국어](./README.ko.md)

📖 Documentation: <https://snomiao.github.io/qqdocs/>

Tencent Docs ([docs.qq.com](https://docs.qq.com)) CLI and library. Thin
wrapper over the MCP JSON-RPC endpoints — no SDK, no handshake, one HTTP
POST per call.

## Requirements

[Bun](https://bun.sh) ≥ 1.x. The CLI is shipped as `.ts` with a Bun shebang,
so `node`/`npx` is not supported — use `bun`/`bunx`.

## Install

```bash
bunx qqdocs ls        # run without install
bun add qqdocs        # library
bun add -g qqdocs     # `qqdocs` CLI
```

Published binaries:

- `qqdocs` (canonical)
- `qqdoc` (typo-tolerant alias)

Both are a native binary: the install picks the build for Linux, macOS or
Windows, x64 or arm64. On Linux and macOS it answers every command but `open`
itself, those that create, change or delete included, as well as `--help`,
`--version` and `completion`, printing exactly what Bun would: on a terminal (links, colours, the `ls` list
that redraws itself) or not, in the time zone set by `TZ` or the system's own,
and in a directory whose `package.json`, `tsconfig.json` or `jsconfig.json`
(there or above it) Bun reads without a warning. Where it cannot be sure (a
project file Bun would warn about, a zone named another way, the hour around
midnight in a zone whose rules Bun's data has differently), for most command
lines with a mistake in them, and on Windows, it runs the TypeScript as before,
so Bun is still required.

A request that changes something is never handed over once it is out, so it is
sent as often as the TypeScript sends it. If the answer to one cannot be read
at all, the binary says so and asks you to look at the document before you try
again. `QQDOCS_NO_NATIVE=1` runs everything in TypeScript.

## Auth

Get a token from [docs.qq.com MCP settings](https://docs.qq.com/openapi/mcp)
and either:

- export `TENCENT_DOCS_TOKEN=...` in your shell, or
- put `TENCENT_DOCS_TOKEN=...` in a `.env.local` file. Lookup order
  (first hit wins): package dir, its parents, the current working
  directory, and `$HOME/.qqdocs/.env.local`.

Non-secret defaults (e.g. default space, default permission) can live
in a YAML config. Lookup order:

- `$PWD/.qqdocs/config.yaml`
- `$PWD/.qqdocs.config.yaml`
- `$HOME/.qqdocs/config.yaml`
- `$HOME/.qqdocs.config.yaml`

## CLI

A public read-only example document is available at:
`https://docs.qq.com/aio/DZEZ6TEFiQmpGdUJy` (name: `qqdocs-example`, ID: `dFzLAbBjFuBr`)

```bash
qqdocs tools [pattern]                                # list live MCP tools
qqdocs raw <tool> --json '{"file_id":"..."}'          # raw tool call

qqdocs ls [--json]                                   # recent documents
qqdocs ls [root|<folder-id>|<name/subname>] [--json] # root, folder ID, or path navigation
qqdocs ls --dates                                    # include last-modified dates
qqdocs search <query> [--json]                       # keyword search
qqdocs read <ref>                 # read document content
qqdocs rename <ref> <new-title>   # rename (alias: mv)
qqdocs open <ref>                 # open in browser
qqdocs cp <ref> [--title <t>]     # copy document (alias: copy)
qqdocs delete <ref>                       # dry run; prints delete confirm code (alias: rm)
qqdocs delete <ref> --confirm=1234        # delete using current content-hash code
qqdocs delete <ref> -c 1234               # same as --confirm
qqdocs info <ref> [--json]                # document metadata
qqdocs import <path> [--title <title>]                # import pdf/docx/pptx/... or ingest .md/.mdx
qqdocs perm get <ref>                     # read permission
qqdocs perm set <ref> <private|link-read|link-edit>

qqdocs space list [--scope all|mine|joined]
qqdocs space create <title> [--description <text>]
qqdocs space ls <space-id> [--parent <node-id>] [--page <n>]
qqdocs space mkdir <space-id> <title> [--parent <node-id>]
qqdocs space mkdoc <space-id> <title> [--type smartcanvas|doc|sheet|slide|mind|flowchart|smartsheet|form]
qqdocs space link <space-id> <title> <url> [--description <text>]
qqdocs space rm <space-id> <node-id> [--all]
qqdocs space move <ref> <space-id> [--parent <node-id>]

qqdocs canvas read <ref> [--page <page-id>] [--size <n>] [--next <token>] [--all]
qqdocs canvas find <ref> <query>
qqdocs canvas edit <ref> <insert-before|insert-after|append|update|delete>
                 [--id <block-id>] [--content '<mdx>']

qqdocs create <title> [--type smartcanvas|doc|sheet|slide|mind|flowchart|smartsheet|form]
                      [--format mdx|markdown]
                      [--content '<mdx-or-markdown>']
                      [--perm private|link-read|link-edit]

qqdocs flowchart <title> --mermaid 'graph LR; A-->B'  # create flowchart/UML/infra diagram from Mermaid
qqdocs flowchart <title> --file diagram.mmd          # read Mermaid from file
qqdocs sync                                          # cache recent + root docs to ~/.qqdocs/cache.json
qqdocs usage [--tier free|member|plus]               # show API call quota progress bars
qqdocs completion                                    # prints a shell completion script
qqdocs upgrade [--check] [--to <version>]            # update a global install (see Updates)
```

## Shell completion

`qqdocs completion` prints a completion script. Source it from your shell rc:

```bash
qqdocs completion >> ~/.zshrc     # zsh
qqdocs completion >> ~/.bashrc    # bash
```

The live Tencent Docs MCP surface changes over time. `qqdocs tools` is the
source of truth for what the current server actually exposes.

File arguments accept a raw `file_id`, a full `docs.qq.com` URL, or a
filename. When a filename is given, qqdocs searches Tencent Docs and
resolves to a unique match; if multiple documents share the name the
command throws a list of candidates so you can disambiguate by ID, URL,
or rename.

`qqdocs delete` is intentionally two-step. Running it without `--confirm`
does a dry run and prints the current 4-digit confirmation code derived from
the document's current content. The delete only happens when that exact code
is passed back via `--confirm=<4-digit-code>`, so if the content changes, the
code changes.

`qqdocs import` supports:

- Markdown sources: `.md`, `.markdown`, `.mdx`
- Tencent async import formats: `xls`, `xlsx`, `csv`, `doc`, `docx`, `txt`, `text`, `ppt`, `pptx`, `pdf`, `xmind`

For `.md` and `.markdown`, the CLI creates a smartcanvas document with
`content_format=markdown`.
For `.mdx`, it creates a smartcanvas document with MDX content.
For the importable binary/text formats, the CLI uploads the local file,
starts Tencent Docs async import, waits for completion, and can optionally
rename the result with `--title`.

Permission policies:

- `private`
- `link-read`
- `link-edit`

New documents are private by default.
`qqdocs perm get` can report all three states.
`qqdocs perm set` accepts `private|link-read|link-edit`, but Tencent Docs MCP currently only supports setting the public modes, so `private` prints a clear unsupported message.
The `create` command also prints the new document's initial policy plus ready-to-run `qqdocs perm get` and `qqdocs perm set` commands.

## Updates

A global install (`bun add -g`, `npm i -g`, `pnpm add -g`) asks the npm
registry for a newer version at most once a day, in the background, so no
command waits for it. When there is one, `qqdocs` says so on stderr after the
command's output, and only when stderr is a terminal:

```
qqdocs 1.27.0 is available (this is 1.26.1). Update: bun add -g qqdocs@latest
(QQDOCS_UPDATES=off turns these notices off.)
```

```bash
qqdocs upgrade                  # update with the package manager that installed it
qqdocs upgrade --check          # only say whether a newer version is out
qqdocs upgrade --to 1.27.0      # a version or a dist-tag instead of latest
```

- `QQDOCS_UPDATES=off|notify|auto` picks what happens; `notify` is the
  default. `auto` also installs the update in the background, and the new
  version runs from the next start. It counts only when it is your own
  setting, from your shell, and no `.env` file where you run `qqdocs` sets it
  too: such a file may turn updates down, never on.
- `QQDOCS_NO_UPDATE_NOTIFIER=1` or `NO_UPDATE_NOTIFIER=1` turns it off.
- It is off in CI (when `CI` is set), when `NODE_ENV=test`, and under `sudo`.
- A copy that is not a global install (a project's dependency, `bunx`, a
  checkout) gets no notice and is never touched: there the project's lockfile
  decides. `qqdocs upgrade` leaves it alone and says how to update it.
  Importing the library checks nothing.

Each installed copy keeps its last check in
`~/.cache/qqdocs/update-check-<id>.txt` (`%LOCALAPPDATA%\qqdocs\` on
Windows). The check and any install run in that directory with only the
variables they need, so a project's `.env` (and the `TENCENT_DOCS_TOKEN` in
it) does not reach them. `qqdocs upgrade` waits for an update that is being
installed in the background instead of installing beside it.

The directory you run `qqdocs` in never decides where an update comes from,
which program installs it or where it goes. Your own registry, proxy,
certificate and package manager settings, from your shell or `~/.npmrc`, are
used; those in a project's `.env`, `.npmrc` or `node_modules/.bin` are not.
Where the two cannot be told apart, nothing is checked or installed, and
`qqdocs upgrade` says why and exits with 1; run it from another directory
then. This happens when a `.env` file there sets such a setting that you have
set too (on macOS and Windows also one that only the file sets, when bun loads
it), and when npm starts `qqdocs` (`npx`, `npm run`) in a project whose
`.npmrc` sets something that matters to an install, such as a registry. An
`.npmrc` with other settings, such as `engine-strict`, stops nothing.

If your own `~/.npmrc` takes a value from your shell, such as a registry token
written as `${NPM_TOKEN}`, an install gets that variable, with your shell's
value. A project's files cannot name one or change its value. Where a `.env`
file there sets it too, the install goes on without the token and says so if it
fails. A variable used for more than signing in, such as in
`registry=${MY_REGISTRY}`, counts as such a setting and stops the update.

The levels and the rules behind them:
[docs/updates.md](https://github.com/snomiao/rustify/blob/main/docs/updates.md).

## Library

```ts
import {
  callTool,
  copyDoc,
  createDoc,
  getFolderMeta,
  listFolderContents,
  loadSyncCache,
  resolveFolderId,
  syncDocs,
  createSpace,
  createSpaceDocNode,
  editCanvas,
  findCanvasBlocks,
  getDocInfo,
  getDocDeleteConfirmCode,
  importLocalFile,
  getDocPermission,
  listRecent,
  listSpaceNodes,
  listSpaces,
  listTools,
  renameDoc,
  readCanvas,
  readDoc,
  searchDocs,
  setDocPermission,
} from "qqdocs";

const tools = await listTools("space");
const files = await listRecent(10);
const hits = await searchDocs("Q4 planning");
const content = await readDoc("YOUR_FILE_ID");
const info = await getDocInfo("YOUR_FILE_ID");
const deleteConfirmCode = await getDocDeleteConfirmCode("YOUR_FILE_ID");
const permission = await getDocPermission("YOUR_FILE_ID");
await setDocPermission("YOUR_FILE_ID", "link-read");

const spaces = await listSpaces({ scope: "all" });
const space = await createSpace("Docs Playground");
const nodes = await listSpaceNodes("space_id_here");
const node = await createSpaceDocNode("space_id_here", "New Space Doc", "smartcanvas");

const canvas = await readCanvas("YOUR_FILE_ID");
const blocks = await findCanvasBlocks("YOUR_FILE_ID", "Hello");
await editCanvas("YOUR_FILE_ID", "append", { content: "<Text>Hello</Text>" });

const raw = await callTool("manage.query_file_info", { file_id: "YOUR_FILE_ID" });
const { url } = await createDoc("New Doc", "smartcanvas", {
  content: "# Hello",
  contentFormat: "markdown",
});
const imported = await importLocalFile("./report.pdf");
await renameDoc(imported.file_id, "Quarterly Report");
const copy = await copyDoc("YOUR_FILE_ID");
```

All functions throw on MCP errors (`Error: MCP error: <message>`).

## License

MIT
