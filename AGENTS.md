# Ponytail, lazy senior dev mode

Lazy means efficient. Stop at the first rung that holds:
1. YAGNI — does it need building at all?
2. Reuse what's already in this codebase.
3. Stdlib over third-party.
4. Native platform feature over lib.
5. Already-installed dep before a new one.
6. One line if possible.
7. Only then: minimum working code.

Bug fix = root cause. Grep every caller of the function you touch and fix the shared function once.

Rules: no unrequested abstractions, no new deps you can avoid, no boilerplate nobody asked for. Deletion > addition. Boring > clever. Fewest files. Shortest working diff. Mark deliberate simplifications with a `ponytail:` comment naming the ceiling and upgrade path.

Not lazy about: understanding the problem first, input validation, error handling that prevents data loss, security, accessibility, hardware calibration, anything explicitly requested. Non-trivial logic leaves ONE runnable check behind (assert-based demo or single test; no frameworks, no fixtures).

# Repository

**Monorepo** with two packages:

| Package | Path | Tech |
|---|---|---|
| `onyx-core` | `src-rust/` | Rust → WASM (`cdylib`, wasm-bindgen 0.2) |
| `obsidian-plugin` | `obsidian-plugin/` | Svelte 5 + TS 6 + esbuild 0.28 (pnpm) |

`src/` at root is a separate prototype/test area (may use stale API names).

## Build

```bash
# Rust core → WASM + npm package (outputs to src-rust/pkg/)
# NOTE: --target web is REQUIRED — App.svelte imports the wasm as base64 and
# calls init({ module_or_path }), an API only the "web"/"bundler" targets of
# wasm-bindgen ≤0.2.93 export. Default bundler target in newer wasm-bindgen
# emits auto-start ESM glue with no init() and breaks the build.
wasm-pack build src-rust/ --target web

# Obsidian plugin
pnpm --dir obsidian-plugin run build   # production
pnpm --dir obsidian-plugin run dev     # watch mode
```

The plugin depends on `onyx-core` via `"onyx-core": "link:../src-rust/pkg"` — rebuild the Rust crate after changing `src-rust/src/lib.rs` or the plugin won't pick up new WASM exports.

## Architecture

- **WASM loading**: esbuild loads `.wasm` as base64; the Svelte app decodes it at runtime (`Uint8Array.from(atob(...))`).
- **Obsidian API** (`obsidian` module) is marked `external` in esbuild — never bundled, provided by plugin host.
- **`obsidian-plugin/main.js`** must land at plugin root (esbuild `outfile: 'main.js'`). **`styles.css`** must land at plugin root too — esbuild emits `main.css` or `dist/main.css`, the build script renames it to `styles.css`.
- **Svelte 5 runes** active (`$state`, `$effect`). Do not use Svelte 4 `let` reactivity or `on:click` — use `onclick` with `{() => ...}`.
- **Spanish/English split**: Rust WASM exports are English (`init_system`, `create_workspace`, `validate_and_add_transaction`). The root `src/App.svelte` uses stale Spanish names (`inicializar_motor`) — do not use as reference for WASM API calls.
- Thread-local state (`RefCell<Option<Workspace>>`) in Rust — single-workspace in-memory, not persisted yet.

## Conventions

- **No tests, no CI, no linters** configured yet. Don't try to run them or add them unasked.
- **Multi-license**: `src/` `scripts/` → Apache 2.0, `hardware/` `kicad/` → CERN-OHL-P v2, `docs/` media → CC BY 4.0.
- **`pnpm-workspace.yaml`** has unresolved `allowBuilds` entries for `esbuild` and `svelte-preprocess` — resolve these before first `pnpm install` if prompted.
- Plugin works on mobile (`isDesktopOnly: false`).
- No Prettier/ESLint/Ruff/mypy configs — code style is whatever the editor provides.
- RTK command prefix (`rtk git status`, etc.) is required per system-level config (see `~/.config/opencode/AGENTS.md` or `CONVENTIONS.md`).


<!-- headroom:rtk-instructions -->
# RTK (Rust Token Killer) - Token-Optimized Commands

When running shell commands, **always prefix with `rtk`**. This reduces context
usage by 60-90% with zero behavior change. If rtk has no filter for a command,
it passes through unchanged — so it is always safe to use.

## Key Commands
```bash
# Git (59-80% savings)
rtk git status          rtk git diff            rtk git log

# Files & Search (60-75% savings)
rtk ls <path>           rtk read <file>         rtk grep <pattern>
rtk find <pattern>      rtk diff <file>

# Test (90-99% savings) — shows failures only
rtk pytest tests/       rtk cargo test          rtk test <cmd>

# Build & Lint (80-90% savings) — shows errors only
rtk tsc                 rtk lint                rtk cargo build
rtk prettier --check    rtk mypy                rtk ruff check

# Analysis (70-90% savings)
rtk err <cmd>           rtk log <file>          rtk json <file>
rtk summary <cmd>       rtk deps                rtk env

# GitHub (26-87% savings)
rtk gh pr view <n>      rtk gh run list         rtk gh issue list

# Infrastructure (85% savings)
rtk docker ps           rtk kubectl get         rtk docker logs <c>

# Package managers (70-90% savings)
rtk pip list            rtk pnpm install        rtk npm run <script>
```

## Rules
- In command chains, prefix each segment: `rtk git add . && rtk git commit -m "msg"`
- For debugging, use raw command without rtk prefix
- `rtk proxy <cmd>` runs command without filtering but tracks usage
<!-- /headroom:rtk-instructions -->

---

# AI Workflow: planner → executors → auditor

This repo runs a multi-instance wave workflow. The plan and every handoff live in committed files under `.workflow/` — never only in a chat context. Sessions are disposable; the files are the memory.

## Roles

- **Planner** (fresh session, strongest available model): reads the project idea and this repo, writes `.workflow/plan.md` with the wave list and the file-ownership map, and writes one brief per executor under `.workflow/briefs/`. Details ONLY the next wave (rolling plan).
- **Executor** (one per brief, cheaper model): `git worktree add` its own branch, reads its brief, implements, runs the brief's verify command, commits. Touches only the files it owns.
- **Integrator** (medium model): merges the wave branches into `main` in the order of the plan's integration plan, runs build + tests on the integrated tree, pushes `main`. On conflict: STOPS and reports — never resolves conflicts with its own criteria.
- **Auditor** (fresh session — never the planner's session — strongest model): reviews the INTEGRATED tree (merged worktrees) against `.workflow/audit-checklist.md`. Evidence over narration: every check is a command it runs; a claim without output is a failed check.

## Wave rules

1. A wave = parallel executors with disjoint file ownership. Two executors never own the same file in the same wave; if they need it, sequence them.
2. Every wave ends with: integration (the integrator merges the wave branches into main, then build + tests) → audit. The next wave starts only after the audit passes or records explicit exceptions in `.workflow/plan.md`.
3. Rolling plan: only the next wave is detailed. After each audit the planner re-plans the next wave from the decision log.
4. Release gate: anything that will be distributed runs `skills/security-audit` first. Zero CRITICAL/HIGH findings, or documented exceptions. Never skip it.
5. Lazy rules apply to everyone, including the auditor: the best audit is the smallest audit that catches the real failure.

## Commit rules (mandatory)

- Every commit uses conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`, `perf:`, `style:`, `build:`, `ci:`, `revert:`. Scope optional: `feat(core):`.
- Short summary: imperative, lowercase, one line, under ~72 chars. No AI attribution, no trailers, no prose.
- One logical change per commit. `feat:`/`fix:` change behavior; `chore:` doesn't.
- Executors commit ONLY their owned files, one commit per task.
- **Branch isolation (mandatory):** every executor commits AND pushes ONLY to its own worktree branch. Never push to `main` or to another executor's branch; never merge, rebase, or fast-forward anyone else's branch. `git push origin <your-branch>` after each commit, so the work survives the session without touching parallel instances.
- **Territory (mandatory):** an executor never leaves its worktree (`cd`) and never runs `git checkout`, `git switch`, `git branch`, `git worktree`, or `git stash`. It works on the branch its worktree was created with, and on no other — it does not invent or switch branches. Git itself blocks checking out a branch already used by another worktree; treat that error as "report, don't retry".
- Committing is not a reward: if the diff can't be described in one short line, split it.

## Skills in this repo

- `skills/security-audit` — Cloudflare 6-phase security audit (recon → parallel hunt → adversarial validation → report → structured output → independent verification). Trigger: "security audit", "find vulnerabilities", "pen-test". Required at release gates.
- `skills/ponytail-review` — diff review that hunts over-engineering. Trigger: "review for over-engineering", "what can we delete".
- `skills/ponytail-audit` — repo-wide over-engineering scan. Trigger: "audit this codebase", "find bloat".
- `skills/ponytail-debt` — harvests every `ponytail:` comment into a debt ledger. Trigger: "ponytail debt", "list the shortcuts".
- `skills/ponytail-gain` / `skills/ponytail-help` — ponytail impact scoreboard and reference card.
