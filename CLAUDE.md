@AGENTS.md

## Branch convention

Implement every feature or fix in a new branch, never directly on `main`.

- Create the branch from the most recently updated branch, before making any changes, so each branch sits on top of the last one.
- Merge into `main` with fast-forward only (`git merge --ff-only`), oldest branch first.
- Name it `type/short-description`, using a commit type and lowercase words joined by hyphens: `feat/user-profile`, `fix/session-expiry`.
- Use one branch per feature or fix.

## Commit convention

Every commit message is one line:

```
type(scope): short description
```

Rules:
- One line only: no body and no footer.
- No `Co-Authored-By` or other attribution lines.
- Keep it to 72 characters or fewer.
- Use lowercase and the imperative mood ("add", not "added"), with no trailing period.
- Make one logical change per commit, and split unrelated changes.

Types:

| Type | Use for |
|---|---|
| `feat` | New behaviour |
| `fix` | Bug fix |
| `refactor` | Code change with no behaviour change |
| `perf` | Performance improvement |
| `test` | Adding or changing tests only |
| `docs` | Documentation |
| `build` | Dependencies and build setup |
| `ci` | CI configuration |
| `chore` | Maintenance that fits nothing above |

Scopes:

| Scope | Area |
|---|---|
| `app` | `src/app.rs`, `src/main.rs`, `src/lib.rs`: application configuration and bootstrapping |
| `routes` | `src/routes` (`web.rs`, `api.rs`, `channels.rs`) |
| `http` | `src/http/handlers`, `src/http/middleware` |
| `models` | `src/models`: models, factories and policies |
| `db` | `database/migrations` and seeders |
| `config` | `src/config` |
| `console` | `src/console` |
| `events` | `src/events`, `src/listeners` |
| `ui` | `resources/js`, `resources/css`: Inertia React pages and styles |
| `tests` | `tests`, `src/testing.rs` |

Omit the scope when a change spans several areas: `chore: update dependencies`.

Examples:

```
feat(http): add the posts resource handler
fix(models): scope user queries to the current team
refactor(routes): group auth routes under one middleware
docs: explain the queue setup in the readme
```
