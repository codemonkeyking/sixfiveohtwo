---
name: backlog
description: List the proposal backlog — queued requests for /openspec-propose that have not been planned or built yet. Use when the user asks to see the backlog, what is queued, what to build next, to renumber the backlog, or to start a backlog item.
allowed-tools: Bash(cat:*), Read, Edit, Skill
---

This skill has three modes, chosen by the argument after `/backlog`:

## No argument — list

Read `docs/backlog.md` and present its contents to the user. For each item show the number, title, and a one-line summary. If an item notes a dependency, include it. Do not modify the file.

## `renumber`

Run `.claude/skills/backlog/renumber.sh` to renumber the items sequentially from 1. Show the script output to the user.

## A number (e.g. `/backlog 3`)

Read `docs/backlog.md` and find the item with that number. Extract its title and full description text. Then invoke the `openspec-propose` skill, passing that description as the argument so it becomes the proposal request. After the proposal is created, remove the item from `docs/backlog.md`: its entry under "Items" and its row under "Priority". Number the "Order" column from 1 again, and correct what other rows and items say about waiting for this one.
