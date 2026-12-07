# Tasks

## 1. Tool and rules

- [x] 1.1 Add `@commitlint/cli` as a devDependency
- [x] 1.2 Add ESM `commitlint.config.js` with the custom subject parser and rules in design.md
- [x] 1.3 Add `.husky/commit-msg` that runs `mise exec -- npx --no -- commitlint --edit "$1"`

## 2. Records

- [x] 2.1 Add ADR 0015, index it, and mention commitlint in `AGENTS.md`

## 3. Verify

- [x] 3.1 Confirm a representative existing subject passes commitlint and an empty subject fails
- [x] 3.2 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`
